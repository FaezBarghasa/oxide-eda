use std::collections::BTreeSet;
use std::fs::OpenOptions;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::{Instant, SystemTime, UNIX_EPOCH};

use oxide_aeda::{
    AedaDocument, AspectKind, ContractDiagnostic, DiagnosticSeverity, EDA_STATE_DIR, RepairHint,
    ShardIndexEntry, ShardLedger, StackupContext, Tier0Index, check_tier_a, emit_aeda,
    extract_impedance_queries_with_stackup, extract_thermal_queries_with_stackup, full_sha256_hex,
    load_shard_ledger, parse_aeda_bytes, patch_param_literal_in_text,
};
use oxide_erc::aeda_oracle::evaluate_aeda_oracle;
use oxide_library::adapters::local_git::project::LocalGitProjectAdapter;
use oxide_physics::analytical::{ipc2152_baseline_width_mm, microstrip_z0_and_diff};
use serde::{Deserialize, Serialize};

/// 3-line AEDA v2.0 grammar legend replacing multi-kilobyte rulebooks.
pub const AEDA_COMPACT_LEGEND: &str = "\
#!aeda/2 u=100um | pipe-delimited canonical IR (@B/@D/@F/@M/@P/@N/@C/@S/@L/@T/@Z/@H)
Reason freely in <scratchpad>, then emit ONLY keyed deltas (@H base=<8hex>, +P/-P/~P/~N/~L/~T)
or whole @M module replacement (<300 tok). Never rewrite unchanged board sections.";

/// Immutable KV-cache prefix manager for multi-turn agent loops.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KvCachePrefix {
    pub system_prompt: String,
    pub initial_snapshot: String,
    pub min_cache_tokens: usize,
}

impl KvCachePrefix {
    /// Build an immutable token-0 prefix from `system_prompt` and the initial `#!aeda/2` snapshot.
    /// Applies break-even padding up to `min_cache_tokens` (e.g. 1024) when estimated tokens >= 221
    /// so 10-turn sessions capture the 90%–95% KV-cache read discount.
    pub fn build(system_prompt: &str, doc: &AedaDocument, min_cache_tokens: usize) -> Self {
        let initial_snapshot = emit_aeda(doc);
        let mut combined = format!("{system_prompt}\n{AEDA_COMPACT_LEGEND}\n{initial_snapshot}");
        let est_tokens = combined.len() / 4;
        if min_cache_tokens > 0 && est_tokens >= 221 && est_tokens < min_cache_tokens {
            let needed_chars = (min_cache_tokens - est_tokens) * 4;
            combined.push_str("\n# kv_pad ");
            combined.extend(std::iter::repeat_n('.', needed_chars));
        }
        Self {
            system_prompt: combined,
            initial_snapshot,
            min_cache_tokens,
        }
    }

    /// Format a compact ~35-token verification verdict to append to the session tail
    /// without mutating the cached prefix.
    pub fn format_verdict(
        new_root: &str,
        drc_errors: usize,
        erc_score: f64,
        sim_summary: Option<&str>,
    ) -> String {
        let sim = sim_summary.unwrap_or("SIM:none");
        format!("VERDICT root={new_root} drc_err={drc_errors} erc_r={erc_score:.2} {sim}")
    }
}

/// Runtime $\Gamma$-slotted grammar environment extracted from active `@P` and `@F` tables.
/// Prevents ghost pin/net/refdes hallucinations when passed to LLGuidance-style decoders.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GammaSlotEnvironment {
    pub refdes: Vec<String>,
    pub nets: Vec<String>,
    pub footprints: Vec<String>,
    pub pin_refs: Vec<String>,
    pub layers: Vec<String>,
}

impl GammaSlotEnvironment {
    /// Compile the active $\Gamma$ slot vocabulary directly from `doc`.
    pub fn from_document(doc: &AedaDocument) -> Self {
        let mut refdes = BTreeSet::new();
        let mut footprints = BTreeSet::new();
        let mut pin_refs = BTreeSet::new();
        let mut nets = BTreeSet::new();

        let fp_map: std::collections::HashMap<&str, &oxide_aeda::FootprintOntology> =
            doc.footprints.iter().map(|f| (f.id.as_str(), f)).collect();

        for p in &doc.parts {
            refdes.insert(p.id.clone());
            footprints.insert(p.fp.clone());
            if let Some(fp) = fp_map.get(p.fp.as_str()) {
                for pin in fp.pins.keys() {
                    pin_refs.insert(format!("{}.{pin}", p.id));
                }
            }
        }
        for n in &doc.nets {
            nets.insert(n.net.clone());
            for pin in &n.pins {
                pin_refs.insert(pin.clone());
            }
        }

        let layers = vec![
            "F".to_string(),
            "In1".to_string(),
            "In2".to_string(),
            "B".to_string(),
        ];

        Self {
            refdes: refdes.into_iter().collect(),
            nets: nets.into_iter().collect(),
            footprints: footprints.into_iter().collect(),
            pin_refs: pin_refs.into_iter().collect(),
            layers,
        }
    }

    /// Emit a constrained JSON Schema fragment for final edit payloads (LLGuidance-compatible).
    pub fn to_json_schema(&self) -> serde_json::Value {
        serde_json::json!({
            "type": "object",
            "required": ["base_root", "ops"],
            "additionalProperties": false,
            "properties": {
                "base_root": { "type": "string", "pattern": "^[0-9a-f]{8}$" },
                "ops": {
                    "type": "array",
                    "items": {
                        "type": "object",
                        "required": ["op"],
                        "properties": {
                            "op": { "enum": ["+P", "-P", "~P", "~N", "~L", "~T", "@M"] },
                            "id": { "enum": self.refdes },
                            "net": { "enum": self.nets },
                            "fp": { "enum": self.footprints },
                            "pin_ref": { "enum": self.pin_refs },
                            "layer": { "enum": self.layers }
                        }
                    }
                }
            }
        })
    }
}

/// Adaptive edit routing mode based on task locality.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EditRouteMode {
    /// Localized attribute/net/placement edit -> keyed semantic delta (`+P`, `-P`, `~P`, `~N`).
    KeyedDelta,
    /// Structural refactor of a compact `@M` module (<300 tokens) -> whole-module regeneration.
    WholeModuleRegen,
}

/// Route an edit request to keyed delta or whole-module regeneration.
pub fn route_edit_mode(
    module_token_estimate: usize,
    is_structural_refactor: bool,
) -> EditRouteMode {
    if is_structural_refactor && module_token_estimate < 300 {
        EditRouteMode::WholeModuleRegen
    } else {
        EditRouteMode::KeyedDelta
    }
}

/// Relative filename for RL/SFT training trajectories inside `.oxide/eda/`.
pub const TRAJECTORIES_FILE_NAME: &str = "trajectories.jsonl";

/// Verification summary emitted by native Tier-A/B multiphysics checks.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct VerifyReport {
    pub root_hash: String,
    pub tier: char,
    pub pass: bool,
    pub reward: f64,
    pub contracts_evaluated: usize,
    pub error_count: usize,
    pub warning_count: usize,
    pub elapsed_us: u64,
    pub diagnostics: Vec<ContractDiagnostic>,
}

/// Result of a native `ShardSession::patch_shard_param` call.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PatchOutcome {
    pub shard_path: String,
    pub base_hash: String,
    pub new_hash: String,
    pub git_commit: Option<String>,
    pub est_tokens: usize,
    pub report: VerifyReport,
}

/// One append-only RL/SFT/DPO training trajectory record captured from native tool execution.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TrainingTrajectory {
    pub timestamp_unix_s: u64,
    pub actor: String,
    pub action: String,
    pub shard_path: String,
    pub target_sid: String,
    pub base_hash: String,
    pub new_hash: String,
    pub git_commit: Option<String>,
    pub compact_context_tokens: usize,
    pub contracts_before: usize,
    pub contracts_after: usize,
    pub rolled_back: bool,
    pub diff_snippet: String,
    pub reward: f64,
    pub pass: bool,
    pub elapsed_us: u64,
    pub diagnostics: Vec<ContractDiagnostic>,
}

/// Native, MCP-free AI harness session operating directly on sharded `.ox*` projects.
///
/// Reuses existing `oxide-physics`, `oxide-erc`, and `oxide-library`'s `LocalGitProjectAdapter`
/// for Tier-A/B verification, atomic `git2` commit tracking, and RL/SFT trajectory logging
/// to `.oxide/eda/trajectories.jsonl`.
#[derive(Debug, Clone)]
pub struct ShardSession {
    pub project_dir: PathBuf,
    pub canonical_root: PathBuf,
    pub index: Tier0Index,
    pub ledger: ShardLedger,
    pub stackup: Option<StackupContext>,
    pub auto_git_commit: bool,
}

impl ShardSession {
    /// Open a sharded project directory, loading or building `.oxide/eda/index.json`
    /// and binding any `.oxmat` stackup context.
    pub fn open(project_dir: &Path) -> Result<Self, String> {
        let canonical_root = project_dir
            .canonicalize()
            .map_err(|e| format!("canonicalize project_dir `{}`: {e}", project_dir.display()))?;
        let index_path = canonical_root.join(EDA_STATE_DIR).join("index.json");
        let (index, ledger) = if index_path.exists() {
            let idx = Tier0Index::load(&canonical_root).map_err(|e| e.to_string())?;
            let led = load_shard_ledger(&canonical_root.join(EDA_STATE_DIR).join("ledger.json"))
                .map_err(|e| e.to_string())?;
            (idx, led)
        } else {
            let (idx, led) = Tier0Index::build_cold(&canonical_root).map_err(|e| e.to_string())?;
            idx.save(&canonical_root, &led).map_err(|e| e.to_string())?;
            (idx, led)
        };
        let stackup = load_project_stackup(&canonical_root, &index);
        Ok(Self {
            project_dir: project_dir.to_path_buf(),
            canonical_root,
            index,
            ledger,
            stackup,
            auto_git_commit: true,
        })
    }

    /// Resolve `rel_path` strictly inside `self.canonical_root` (F-01 path-traversal guard).
    pub fn resolve_confined_path(&self, rel_path: &str) -> Result<PathBuf, String> {
        let rel = Path::new(rel_path);
        if rel.is_absolute()
            || rel.components().any(|c| {
                matches!(
                    c,
                    std::path::Component::ParentDir | std::path::Component::Prefix(_)
                )
            })
        {
            return Err(format!("path traversal rejected: `{rel_path}`"));
        }
        let joined = self.canonical_root.join(rel);
        let canonical = joined
            .canonicalize()
            .map_err(|e| format!("resolve shard `{rel_path}`: {e}"))?;
        if !canonical.starts_with(&self.canonical_root) {
            return Err(format!("symlink escape rejected: `{rel_path}`"));
        }
        Ok(canonical)
    }

    /// Open (or initialize) the project's `git2` tracker with `.ox*` tracking rules.
    pub fn git_adapter(&self) -> Result<LocalGitProjectAdapter, String> {
        let git = LocalGitProjectAdapter::open_or_init(self.canonical_root.clone())
            .map_err(|e| format!("git init/open: {e}"))?;
        git.ensure_ox_tracking_files()
            .map_err(|e| format!("git tracking files: {e}"))?;
        Ok(git)
    }

    /// Rebuild `.oxide/eda/index.json` cold from disk and refresh `.oxmat` stackup binding.
    pub fn rebuild_index(&mut self) -> Result<usize, String> {
        let (idx, led) = Tier0Index::build_cold(&self.canonical_root).map_err(|e| e.to_string())?;
        let tokens = idx.estimated_tokens();
        idx.save(&self.canonical_root, &led)
            .map_err(|e| e.to_string())?;
        self.stackup = load_project_stackup(&self.canonical_root, &idx);
        self.index = idx;
        self.ledger = led;
        Ok(tokens)
    }

    /// Emit compact Tier-0 navigation context (~400–600 tokens) for an LLM prompt.
    pub fn compact_context(&self) -> String {
        let mut out = format!(
            "#!oxide-index root={} shards={}\n",
            self.index.root_hash,
            self.index.shards.len()
        );
        for entry in self.index.shards.values() {
            let kind = entry.kind.map(|k| k.as_str()).unwrap_or("meta");
            out.push_str(&format!(
                "{} | {kind} | {} | {}L | ~{}t | {}\n",
                entry.path, entry.hash8, entry.lines, entry.est_tokens, entry.status
            ));
        }
        out
    }

    /// Query `.oxide/eda/index.json` by text substring and optional aspect kind.
    pub fn query(
        &self,
        text: Option<&str>,
        aspect_filter: Option<AspectKind>,
    ) -> Vec<ShardIndexEntry> {
        self.index
            .query(text, aspect_filter)
            .into_iter()
            .cloned()
            .collect()
    }

    /// Read a single shard file (optionally filtered to one `aspect` block by SID).
    pub fn read_shard(&self, rel_path: &str, sid_filter: Option<&str>) -> Result<String, String> {
        let abs = self.resolve_confined_path(rel_path)?;
        let text = std::fs::read_to_string(&abs)
            .map_err(|e| format!("read shard `{}`: {e}", abs.display()))?;
        let Some(target) = sid_filter else {
            return Ok(text);
        };
        let mut in_target = false;
        let mut snippet = String::new();
        for line in text.lines() {
            let trimmed = line.trim();
            if let Some(rest) = trimmed.strip_prefix("aspect ")
                && let Some((_, sid_part)) = rest.split_once(" for ")
            {
                let sid = sid_part.trim().trim_end_matches('{').trim();
                in_target = sid == target;
            }
            if in_target {
                snippet.push_str(line);
                snippet.push('\n');
                if trimmed == "}" {
                    in_target = false;
                }
            }
        }
        if snippet.is_empty() {
            Err(format!("SID `{target}` not found in `{rel_path}`"))
        } else {
            Ok(snippet)
        }
    }

    /// Patch a single `key = value` literal in-place with path confinement (F-01),
    /// optimistic concurrency check (F-04), Tier-A/B verification with stackup binding (F-03),
    /// anti-reward-hacking contract counting (F-02), atomic `git2` commit (Phase B),
    /// and RL/SFT/DPO trajectory logging.
    pub fn patch_shard_param(
        &mut self,
        rel_path: &str,
        target_sid: &str,
        key: &str,
        new_value: &str,
        actor: &str,
    ) -> Result<PatchOutcome, String> {
        self.patch_shard_param_checked(rel_path, target_sid, key, new_value, actor, None)
    }

    /// Concurrency-checked variant of [`Self::patch_shard_param`].
    pub fn patch_shard_param_checked(
        &mut self,
        rel_path: &str,
        target_sid: &str,
        key: &str,
        new_value: &str,
        actor: &str,
        expected_base_hash: Option<&str>,
    ) -> Result<PatchOutcome, String> {
        let abs = self.resolve_confined_path(rel_path)?;
        let original = std::fs::read_to_string(&abs)
            .map_err(|e| format!("read shard `{}`: {e}", abs.display()))?;
        let base_hash = full_sha256_hex(original.as_bytes())[..8].to_string();
        if let Some(expected) = expected_base_hash
            && !expected.is_empty()
            && expected != base_hash
        {
            return Err(format!(
                "stale base_hash for `{rel_path}`: expected `{expected}`, actual `{base_hash}`"
            ));
        }

        let ctx_tokens = self.compact_context().len() / 4;
        let contracts_before = self.verify_tier_a_b(Some(rel_path))?.contracts_evaluated;

        let patched = patch_param_literal_in_text(&original, target_sid, key, new_value)
            .map_err(|e| e.to_string())?;
        let diff_snippet =
            format!("- {target_sid}.{key} (hash={base_hash})\n+ {target_sid}.{key} = {new_value}");

        // Validate syntax and Tier-A invariants before touching disk.
        let parsed = parse_aeda_bytes(patched.as_bytes()).map_err(|e| e.to_string())?;
        let tier_a_diags = check_tier_a(&parsed, rel_path);
        if tier_a_diags
            .iter()
            .any(|d| d.severity == DiagnosticSeverity::Error)
        {
            let report = build_verify_report(
                &base_hash,
                'A',
                tier_a_diags,
                contracts_before,
                contracts_before,
                0,
            );
            self.append_trajectory(&TrainingTrajectory {
                timestamp_unix_s: unix_now_s(),
                actor: actor.to_string(),
                action: format!("patch_param {target_sid}.{key}={new_value}"),
                shard_path: rel_path.to_string(),
                target_sid: target_sid.to_string(),
                base_hash: base_hash.clone(),
                new_hash: base_hash,
                git_commit: None,
                compact_context_tokens: ctx_tokens,
                contracts_before,
                contracts_after: contracts_before,
                rolled_back: true,
                diff_snippet,
                reward: report.reward,
                pass: false,
                elapsed_us: report.elapsed_us,
                diagnostics: report.diagnostics.clone(),
            })?;
            return Err("Tier-A check failed; patch rejected atomically".to_string());
        }

        oxide_types::atomic_io::atomic_write(&abs, patched.as_bytes())
            .map_err(|e| format!("atomic write `{}`: {e}", abs.display()))?;
        let new_hash = full_sha256_hex(patched.as_bytes())[..8].to_string();
        self.index
            .update_shard(&mut self.ledger, &self.canonical_root, rel_path)
            .map_err(|e| e.to_string())?;
        self.index
            .save(&self.canonical_root, &self.ledger)
            .map_err(|e| e.to_string())?;
        self.stackup = load_project_stackup(&self.canonical_root, &self.index);

        let mut report = self.verify_tier_a_b(Some(rel_path))?;
        if report.contracts_evaluated < contracts_before {
            let dropped = contracts_before - report.contracts_evaluated;
            report.reward = (report.reward - 0.5 * dropped as f64).clamp(-1.0, 1.0);
            report.pass = false;
        }
        let est_tokens = (patched.len() / 4).saturating_add(ctx_tokens);
        let git_commit = if self.auto_git_commit {
            let git = self.git_adapter()?;
            let ledger_rel = format!("{EDA_STATE_DIR}/ledger.json");
            let traj_rel = format!("{EDA_STATE_DIR}/{TRAJECTORIES_FILE_NAME}");
            let msg = format!(
                "aeda({actor}): patch {target_sid}.{key}={new_value} [reward={:.2}]",
                report.reward
            );
            // Append trajectory first with pending commit, then commit shard + ledger + trajectory together.
            let pending = TrainingTrajectory {
                timestamp_unix_s: unix_now_s(),
                actor: actor.to_string(),
                action: format!("patch_param {target_sid}.{key}={new_value}"),
                shard_path: rel_path.to_string(),
                target_sid: target_sid.to_string(),
                base_hash: base_hash.clone(),
                new_hash: new_hash.clone(),
                git_commit: None,
                compact_context_tokens: ctx_tokens,
                contracts_before,
                contracts_after: report.contracts_evaluated,
                rolled_back: false,
                diff_snippet,
                reward: report.reward,
                pass: report.pass,
                elapsed_us: report.elapsed_us,
                diagnostics: report.diagnostics.clone(),
            };
            self.append_trajectory(&pending)?;
            let oid = git
                .commit_paths(
                    &[
                        Path::new(rel_path),
                        Path::new(&ledger_rel),
                        Path::new(&traj_rel),
                    ],
                    &msg,
                )
                .map_err(|e| format!("git commit: {e}"))?;
            Some(oid.to_string())
        } else {
            self.append_trajectory(&TrainingTrajectory {
                timestamp_unix_s: unix_now_s(),
                actor: actor.to_string(),
                action: format!("patch_param {target_sid}.{key}={new_value}"),
                shard_path: rel_path.to_string(),
                target_sid: target_sid.to_string(),
                base_hash: base_hash.clone(),
                new_hash: new_hash.clone(),
                git_commit: None,
                compact_context_tokens: ctx_tokens,
                contracts_before,
                contracts_after: report.contracts_evaluated,
                rolled_back: false,
                diff_snippet,
                reward: report.reward,
                pass: report.pass,
                elapsed_us: report.elapsed_us,
                diagnostics: report.diagnostics.clone(),
            })?;
            None
        };

        Ok(PatchOutcome {
            shard_path: rel_path.to_string(),
            base_hash,
            new_hash,
            git_commit,
            est_tokens,
            report,
        })
    }

    /// Run Tier-A (SID/units/syntax) + Tier-B (impedance via `oxide-physics` with `.oxmat`
    /// stackup binding, IPC-2152 thermal width via `oxide-physics`, 5-layer ERC via `oxide-erc`)
    /// across the whole project or a single shard path.
    pub fn verify_tier_a_b(&self, scope_rel_path: Option<&str>) -> Result<VerifyReport, String> {
        let start = Instant::now();
        let mut diagnostics = Vec::new();
        let mut contracts_evaluated = 0usize;

        for rel in self.index.shards.keys() {
            if let Some(scope) = scope_rel_path
                && rel != scope
            {
                continue;
            }
            let abs = self.resolve_confined_path(rel)?;
            let bytes = std::fs::read(&abs).map_err(|e| format!("read `{rel}`: {e}"))?;
            let doc = match parse_aeda_bytes(&bytes) {
                Ok(d) => d,
                Err(oxide_aeda::AedaError::LegacyTomlFormat(_)) => continue,
                Err(err) => {
                    diagnostics.push(ContractDiagnostic {
                        tier: 'A',
                        severity: DiagnosticSeverity::Error,
                        file: rel.clone(),
                        sid: "syntax".to_string(),
                        contract: "syntax_error".to_string(),
                        expected: "valid #!aeda/2 or aspect syntax".to_string(),
                        actual: err.to_string(),
                        repair_hint: None,
                    });
                    continue;
                }
            };

            // Tier A: SID syntax/uniqueness + dimensional unit checking.
            diagnostics.extend(check_tier_a(&doc, rel));

            // Tier B: 5-layer ERC oracle (when parts/nets exist).
            if !doc.parts.is_empty() || !doc.nets.is_empty() {
                contracts_evaluated += 1;
                let erc = evaluate_aeda_oracle(&doc);
                for finding in erc.findings {
                    diagnostics.push(ContractDiagnostic {
                        tier: 'B',
                        severity: if erc.reward < 0.0 {
                            DiagnosticSeverity::Error
                        } else {
                            DiagnosticSeverity::Warning
                        },
                        file: rel.clone(),
                        sid: finding.target,
                        contract: format!("aeda_oracle_erc::{:?}", finding.code),
                        expected: "zero ERC findings".to_string(),
                        actual: finding.message,
                        repair_hint: None,
                    });
                }
            }

            // Tier B: microstrip impedance via `oxide-physics::analytical::microstrip_z0_and_diff`
            // bound to the project's `.oxmat` StackupContext (F-03).
            for q in extract_impedance_queries_with_stackup(&doc, rel, self.stackup.as_ref()) {
                contracts_evaluated += 1;
                let res = microstrip_z0_and_diff(
                    q.width_mm,
                    q.spacing_mm,
                    q.height_mm,
                    q.thickness_mm,
                    q.er,
                );
                let err_pct = ((res.z0_ohm - q.target_z0_ohm) / q.target_z0_ohm).abs() * 100.0;
                if err_pct > q.tolerance_pct {
                    let ratio = res.z0_ohm / q.target_z0_ohm;
                    let suggested_w = (q.width_mm * ratio).max(0.05);
                    diagnostics.push(ContractDiagnostic {
                        tier: 'B',
                        severity: DiagnosticSeverity::Error,
                        file: q.file,
                        sid: q.sid,
                        contract: "microstrip_z0".to_string(),
                        expected: format!("{:.1} Ohm +- {:.1}%", q.target_z0_ohm, q.tolerance_pct),
                        actual: format!("{:.2} Ohm ({err_pct:.1}% off)", res.z0_ohm),
                        repair_hint: Some(RepairHint {
                            param: "width".to_string(),
                            suggested_value: format!("{suggested_w:.3} mm"),
                            reason: "Adjust trace width toward target microstrip Z0".to_string(),
                        }),
                    });
                }
            }

            // Tier B: IPC-2152 trace width ampacity via `oxide-physics` bound to `.oxmat`.
            for q in extract_thermal_queries_with_stackup(&doc, rel, self.stackup.as_ref()) {
                contracts_evaluated += 1;
                let min_w =
                    ipc2152_baseline_width_mm(q.current_a, q.max_temp_rise_c, q.thickness_mm);
                if q.width_mm < min_w {
                    diagnostics.push(ContractDiagnostic {
                        tier: 'B',
                        severity: DiagnosticSeverity::Error,
                        file: q.file,
                        sid: q.sid,
                        contract: "ipc2152_ampacity".to_string(),
                        expected: format!(">= {min_w:.3} mm for {:.2} A", q.current_a),
                        actual: format!("{:.3} mm", q.width_mm),
                        repair_hint: Some(RepairHint {
                            param: "width".to_string(),
                            suggested_value: format!("{:.3} mm", min_w * 1.05),
                            reason: "Widen trace to meet IPC-2152 temperature rise limit"
                                .to_string(),
                        }),
                    });
                }
            }
        }

        let elapsed_us = start.elapsed().as_micros() as u64;
        Ok(build_verify_report(
            &self.index.root_hash,
            'B',
            diagnostics,
            contracts_evaluated,
            0,
            elapsed_us,
        ))
    }

    fn append_trajectory(&self, rec: &TrainingTrajectory) -> Result<(), String> {
        let dir = self.canonical_root.join(EDA_STATE_DIR);
        std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
        let path = dir.join(TRAJECTORIES_FILE_NAME);
        let mut file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&path)
            .map_err(|e| e.to_string())?;
        let line = serde_json::to_string(rec).map_err(|e| e.to_string())?;
        writeln!(file, "{line}").map_err(|e| e.to_string())?;
        Ok(())
    }
}

fn load_project_stackup(root: &Path, index: &Tier0Index) -> Option<StackupContext> {
    for (rel, entry) in &index.shards {
        if entry.kind == Some(AspectKind::Stackup)
            && let Ok(bytes) = std::fs::read(root.join(rel))
            && let Ok(doc) = parse_aeda_bytes(&bytes)
            && let Some(ctx) = StackupContext::from_document(&doc, rel)
        {
            return Some(ctx);
        }
    }
    None
}

fn build_verify_report(
    root_hash: &str,
    tier: char,
    diagnostics: Vec<ContractDiagnostic>,
    contracts_evaluated: usize,
    contracts_baseline: usize,
    elapsed_us: u64,
) -> VerifyReport {
    let error_count = diagnostics
        .iter()
        .filter(|d| d.severity == DiagnosticSeverity::Error)
        .count();
    let warning_count = diagnostics
        .iter()
        .filter(|d| d.severity == DiagnosticSeverity::Warning)
        .count();
    let penalty = (error_count as f64) * 0.25 + (warning_count as f64) * 0.05;
    let base_reward = if contracts_evaluated == 0 && error_count == 0 {
        0.0
    } else {
        1.0
    };
    let dropped_penalty = if contracts_evaluated < contracts_baseline {
        0.5 * (contracts_baseline - contracts_evaluated) as f64
    } else {
        0.0
    };
    let reward = (base_reward - penalty - dropped_penalty).clamp(-1.0, 1.0);
    VerifyReport {
        root_hash: root_hash.to_string(),
        tier,
        pass: error_count == 0,
        reward,
        contracts_evaluated,
        error_count,
        warning_count,
        elapsed_us,
        diagnostics,
    }
}

fn unix_now_s() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

#[cfg(test)]
mod shard_harness_tests {
    use super::*;
    use oxide_aeda::{AspectBlock, BoardHeader, Sid, shard_document};

    #[test]
    fn native_shard_session_loop_stays_under_1000_tokens_and_logs_trajectory() {
        let dir = std::env::temp_dir().join(format!(
            "oxide_ai_shard_harness_{}",
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or(0)
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("mkdir");

        let mut doc = AedaDocument {
            board: BoardHeader {
                name: "buck_5v".into(),
                ..Default::default()
            },
            ..Default::default()
        };
        let mut params = std::collections::BTreeMap::new();
        params.insert("i_rms".to_string(), "2.0 A".to_string());
        params.insert("width".to_string(), "0.10 mm".to_string());
        params.insert("thickness".to_string(), "0.035 mm".to_string());
        params.insert("max_dt".to_string(), "20.0".to_string());
        doc.aspects.push(AspectBlock {
            kind: AspectKind::Thermal,
            target: Sid("module.buck_5v.sw".into()),
            params,
            geometry: Vec::new(),
            rules: Vec::new(),
            body_lines: Vec::new(),
            span: Default::default(),
        });
        shard_document(&doc, &dir, 0).expect("shard");

        let mut session = ShardSession::open(&dir).expect("open session");
        let report_before = session.verify_tier_a_b(None).expect("verify before");
        assert!(!report_before.pass);
        let hint = report_before.diagnostics[0]
            .repair_hint
            .as_ref()
            .expect("repair hint")
            .suggested_value
            .clone();

        let outcome = session
            .patch_shard_param(
                "buck_5v.therm.oxsim",
                "module.buck_5v.sw",
                "width",
                &hint,
                "rl_trainer",
            )
            .expect("patch using repair hint");
        assert!(outcome.report.pass);
        assert!(outcome.est_tokens < 1000);
        assert!(outcome.report.reward > report_before.reward);

        let traj = std::fs::read_to_string(dir.join(EDA_STATE_DIR).join(TRAJECTORIES_FILE_NAME))
            .expect("trajectory log");
        assert_eq!(traj.lines().count(), 1);
        assert!(outcome.git_commit.is_some());

        // Path traversal must fail closed (F-01).
        assert!(session.read_shard("../outside.oxpcb", None).is_err());
        assert!(
            session
                .patch_shard_param("/etc/passwd", "x", "y", "z", "evil")
                .is_err()
        );

        // Stale base_hash must be rejected (F-04).
        assert!(
            session
                .patch_shard_param_checked(
                    "buck_5v.therm.oxsim",
                    "module.buck_5v.sw",
                    "width",
                    "0.9 mm",
                    "stale",
                    Some("00000000"),
                )
                .is_err()
        );

        // Empty shard with zero contracts must NOT score 1.0 (F-02).
        let empty_dir = std::env::temp_dir().join(format!(
            "oxide_ai_empty_reward_{}",
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or(0)
        ));
        let _ = std::fs::remove_dir_all(&empty_dir);
        std::fs::create_dir_all(&empty_dir).unwrap();
        std::fs::write(empty_dir.join("empty.oxmod"), "#!aeda/2 u=100um\n").unwrap();
        let empty_sess = ShardSession::open(&empty_dir).unwrap();
        let empty_rep = empty_sess.verify_tier_a_b(None).unwrap();
        assert_eq!(empty_rep.contracts_evaluated, 0);
        assert_eq!(empty_rep.reward, 0.0);
        let _ = std::fs::remove_dir_all(&empty_dir);

        // Corrupt syntax shard must fail with syntax_error (F-02).
        std::fs::write(dir.join("broken.oxpcb"), "not valid syntax here\n").unwrap();
        session.rebuild_index().unwrap();
        let broken_rep = session.verify_tier_a_b(Some("broken.oxpcb")).unwrap();
        assert!(!broken_rep.pass);
        assert!(
            broken_rep
                .diagnostics
                .iter()
                .any(|d| d.contract == "syntax_error")
        );

        let _ = std::fs::remove_dir_all(&dir);
    }
}
