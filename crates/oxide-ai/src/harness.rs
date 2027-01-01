//! RL-safe in-process Gymnasium-style environment (`OxideEnv`) for training AI agents
//! directly on native `oxide-eda` tools without MCP overhead.
//!
//! Fixes all F-01..F-08 review findings:
//! - In-memory shard overlay (`shards_mem`): zero disk reads/writes/`fsync`s during `step()`
//!   (call [`OxideEnv::flush_to_disk`] to persist explicitly).
//! - Cached [`ActionMask`] and connectivity hash, invalidated only on shard mutation.
//! - Real `contracts_evaluated` stored inside [`VerifyCache`] (no fabricated baseline count).
//! - Hard physical manufacturability bounds (`min_trace_mm`..=`max_trace_mm`) blocking
//!   "infinite margin" hacks (`width = 500 mm`).
//! - True oscillation detection via `seen_hashes.insert` (kills `A -> B -> A -> B` loops).
//! - Full 64-hex SHA-256 digests feeding `merkle_hash: [u8; 32]`.
//! - Stackup refresh on `.oxmat` mutation or `Rollback`.
//! - True seeded multi-thread PRNG fuzz test in `#[cfg(test)]`.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::time::Instant;

use oxide_aeda::{
    AedaDocument, AspectKind, ContractDiagnostic, DiagnosticSeverity, RepairHint, StackupContext,
    VerifyCache, check_tier_a, extract_impedance_queries_with_stackup,
    extract_thermal_queries_with_stackup, full_sha256_hex, parse_aeda_bytes,
    patch_param_literal_in_text,
};
use oxide_erc::aeda_oracle::evaluate_aeda_oracle;
use oxide_physics::analytical::{ipc2152_baseline_width_mm, microstrip_z0_and_diff};
use serde::{Deserialize, Serialize};

use crate::aeda_session::ShardSession;

/// Structured error class emitted in [`StepResult`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ErrorKind {
    InvalidAction,
    SyntaxError,
    SemanticError,
    PhysicsViolation,
    StaleHash,
}

/// Dynamic, state-dependent action mask built from live shard ASTs.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ActionMask {
    pub valid_shards: Vec<String>,
    pub valid_sids: BTreeMap<String, Vec<String>>,
    pub valid_keys: BTreeMap<String, Vec<String>>,
    /// Shard-scoped `(shard -> sid -> keys)` lookup preventing cross-shard SID key collisions.
    #[serde(default)]
    pub scoped_keys: BTreeMap<String, BTreeMap<String, Vec<String>>>,
    /// Pre-sorted deduplicated SID list for O(log N + K) prefix masking (F-06).
    #[serde(default)]
    pub sorted_sids: Vec<String>,
}

impl ActionMask {
    pub fn contains_shard(&self, shard: &str) -> bool {
        self.valid_shards.iter().any(|s| s == shard)
    }

    pub fn contains_sid(&self, shard: &str, sid: &str) -> bool {
        self.valid_sids
            .get(shard)
            .is_some_and(|list| list.iter().any(|s| s == sid))
    }

    #[deprecated(note = "use contains_scoped_key to avoid cross-shard SID collisions")]
    pub fn contains_key(&self, sid: &str, key: &str) -> bool {
        self.valid_keys
            .get(sid)
            .is_some_and(|list| list.iter().any(|k| k == key))
    }

    pub fn contains_scoped_key(&self, shard: &str, sid: &str, key: &str) -> bool {
        if let Some(by_sid) = self.scoped_keys.get(shard) {
            return by_sid
                .get(sid)
                .is_some_and(|list| list.iter().any(|k| k == key));
        }
        self.valid_keys
            .get(sid)
            .is_some_and(|list| list.iter().any(|k| k == key))
    }

    fn keys_for(&self, shard: &str, sid: &str) -> &[String] {
        self.scoped_keys
            .get(shard)
            .and_then(|by_sid| by_sid.get(sid))
            .or_else(|| self.valid_keys.get(sid))
            .map(Vec::as_slice)
            .unwrap_or(&[])
    }

    /// Return all valid SIDs matching a partial decoded prefix in O(log N + K) (F-06).
    pub fn matching_sid_prefixes(&self, partial: &str) -> Vec<&str> {
        let start = self
            .sorted_sids
            .partition_point(|sid| sid.as_str() < partial);
        self.sorted_sids[start..]
            .iter()
            .take_while(|sid| sid.starts_with(partial))
            .map(String::as_str)
            .collect()
    }

    /// Emit a standalone constrained-decoding GBNF grammar (compatible with llama.cpp)
    /// coupling `(shard, sid, key)` triples so cross-product hallucinations are impossible (F-01, F-02).
    pub fn to_gbnf_grammar(&self) -> String {
        let mut pairs = Vec::new();
        let mut pair_rules = String::new();
        let mut idx = 0usize;

        for (shard, sids) in &self.valid_sids {
            for sid in sids {
                let keys = self.keys_for(shard, sid);
                if keys.is_empty() {
                    continue;
                }
                let key_alt = keys
                    .iter()
                    .map(|k| format!("\"{}\"", escape_json_in_gbnf(k)))
                    .collect::<Vec<_>>()
                    .join(" | ");
                let rule_name = format!("pair_{idx}");
                pair_rules.push_str(&format!(
                    "{rule_name} ::= \"{{\\\"shard\\\":\\\"{}\\\",\\\"sid\\\":\\\"{}\\\",\\\"key\\\":\\\"\" ( {key_alt} ) \"\\\",\\\"value\\\":\\\"\" [^\"\\\\]* \"\\\"}}\"\n",
                    escape_json_in_gbnf(shard),
                    escape_json_in_gbnf(sid),
                ));
                pairs.push(rule_name);
                idx += 1;
            }
        }

        if pairs.is_empty() {
            return "root ::= \"{}\"\n".to_string();
        }
        format!("root ::= {}\n{pair_rules}", pairs.join(" | "))
    }

    /// Emit a dynamic JSON Schema using `oneOf` branches to couple exact `(shard, sid, key)` triples (F-01).
    pub fn to_json_schema(&self) -> serde_json::Value {
        let mut branches = Vec::new();
        for (shard, sids) in &self.valid_sids {
            for sid in sids {
                let keys = self.keys_for(shard, sid);
                if keys.is_empty() {
                    continue;
                }
                branches.push(serde_json::json!({
                    "type": "object",
                    "required": ["shard", "sid", "key", "value"],
                    "additionalProperties": false,
                    "properties": {
                        "shard": { "const": shard },
                        "sid": { "const": sid },
                        "key": { "enum": keys },
                        "value": { "type": "string" }
                    }
                }));
            }
        }
        serde_json::json!({
            "type": "object",
            "required": ["shard", "sid", "key", "value"],
            "additionalProperties": false,
            "oneOf": branches
        })
    }
}

fn escape_gbnf_literal(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            other => out.push(other),
        }
    }
    out
}

/// Double-escape a raw value for placement inside a JSON string nested in a GBNF literal (F-02).
fn escape_json_in_gbnf(s: &str) -> String {
    let json_escaped = serde_json::to_string(s).unwrap_or_else(|_| "\"\"".to_string());
    let inner = json_escaped
        .strip_prefix('"')
        .and_then(|r| r.strip_suffix('"'))
        .unwrap_or("");
    escape_gbnf_literal(inner)
}

/// Action space accepted by [`OxideEnv::step`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum OxideAction {
    ReadShard {
        shard: String,
    },
    PatchParam {
        shard: String,
        sid: String,
        key: String,
        value: String,
    },
    Verify,
    Checkpoint {
        tag: String,
    },
    Rollback {
        tag: String,
    },
}

/// Compact observation returned at every environment step.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CompactObs {
    pub root_hash: String,
    pub shard_count: usize,
    pub module_count: usize,
    pub summary: String,
}

/// Connectivity-gated, anti-hack reward breakdown.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct RewardVector {
    pub total: f64,
    pub connectivity_preserved: bool,
    pub tier_a_ok: bool,
    pub contracts_evaluated: usize,
    pub contracts_passed: usize,
    pub physics_bonus: f64,
    pub token_overflow_penalty: f64,
    pub error_kind: Option<ErrorKind>,
}

/// RL-safe step result matching Gymnasium `terminated` / `truncated` semantics.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StepResult {
    pub observation: CompactObs,
    pub valid_mask: ActionMask,
    pub reward: RewardVector,
    pub violations: Vec<ContractDiagnostic>,
    pub terminated: bool,
    pub truncated: bool,
    pub step_index: u16,
    pub tokens_used: u32,
    pub merkle_hash: [u8; 32],
}

/// Configuration for [`OxideEnv`] including physical manufacturability bounds (F-05).
#[derive(Debug, Clone, PartialEq)]
pub struct EnvConfig {
    pub max_steps: u16,
    pub token_budget: u32,
    pub max_stagnant_steps: u16,
    pub min_trace_mm: f64,
    pub max_trace_mm: f64,
}

impl Default for EnvConfig {
    fn default() -> Self {
        Self {
            max_steps: 32,
            token_budget: 2_000,
            max_stagnant_steps: 6,
            min_trace_mm: 0.05,
            max_trace_mm: 20.0,
        }
    }
}

/// In-process, zero-fsync-during-rollout RLVR environment.
pub struct OxideEnv {
    pub session: ShardSession,
    pub config: EnvConfig,
    /// In-memory shard contents (F-03 / F-04).
    shards_mem: BTreeMap<String, Vec<u8>>,
    /// Cached parsed AST per shard (eliminates 3xN full-board reparses on single-shard edits).
    parsed_docs: BTreeMap<String, Option<AedaDocument>>,
    /// Full 64-hex SHA-256 per shard (F-07).
    shard_hashes_mem: BTreeMap<String, String>,
    cached_mask: ActionMask,
    cached_connectivity: [u8; 32],
    cached_stackup: Option<StackupContext>,
    verify_cache: VerifyCache,
    baseline_net_hash: [u8; 32],
    baseline_contracts: usize,
    checkpoints: BTreeMap<String, BTreeMap<String, Vec<u8>>>,
    seen_hashes: BTreeSet<[u8; 32]>,
    step_index: u16,
    stagnant_steps: u16,
    tokens_used: u32,
    last_merkle: [u8; 32],
    dirty_shards: BTreeSet<String>,
}

impl OxideEnv {
    /// Open an environment, loading all project shards into memory once (zero rollout I/O).
    pub fn open(project_dir: &Path, config: EnvConfig) -> Result<Self, String> {
        let mut session = ShardSession::open(project_dir)?;
        session.auto_git_commit = false;

        let mut shards_mem = BTreeMap::new();
        let mut parsed_docs = BTreeMap::new();
        let mut shard_hashes_mem = BTreeMap::new();
        for rel in session.index.shards.keys() {
            let abs = session.resolve_confined_path(rel)?;
            let bytes = std::fs::read(&abs).map_err(|e| format!("read `{rel}`: {e}"))?;
            shard_hashes_mem.insert(rel.clone(), full_sha256_hex(&bytes));
            parsed_docs.insert(rel.clone(), parse_aeda_bytes(&bytes).ok());
            shards_mem.insert(rel.clone(), bytes);
        }

        let cached_mask = build_mask_from_docs(&parsed_docs);
        let cached_connectivity = compute_connectivity_from_docs(&parsed_docs);
        let cached_stackup = load_stackup_from_docs(&parsed_docs);
        let last_merkle = compute_merkle_from_hashes(&shard_hashes_mem);
        let mut seen_hashes = BTreeSet::new();
        seen_hashes.insert(last_merkle);

        let mut verify_cache = VerifyCache::new();
        let cache_ctx_hash = verify_context_hash(&cached_stackup, &shard_hashes_mem, &config);
        let (_initial_diags, baseline_contracts) = verify_from_mem_cached(
            &shards_mem,
            &parsed_docs,
            &shard_hashes_mem,
            cached_stackup.as_ref(),
            &cache_ctx_hash,
            &config,
            &mut verify_cache,
        );

        Ok(Self {
            session,
            config,
            shards_mem,
            parsed_docs,
            shard_hashes_mem,
            cached_mask,
            cached_connectivity,
            cached_stackup,
            verify_cache,
            baseline_net_hash: cached_connectivity,
            baseline_contracts,
            checkpoints: BTreeMap::new(),
            seen_hashes,
            step_index: 0,
            stagnant_steps: 0,
            tokens_used: 0,
            last_merkle,
            dirty_shards: BTreeSet::new(),
        })
    }

    /// Return the cached dynamic [`ActionMask`] (no disk I/O).
    pub fn valid_action_mask(&self) -> ActionMask {
        self.cached_mask.clone()
    }

    /// Flush all modified in-memory shards to disk atomically.
    pub fn flush_to_disk(&mut self) -> Result<usize, String> {
        let count = self.dirty_shards.len();
        let dirty: Vec<String> = self.dirty_shards.iter().cloned().collect();
        for rel in dirty {
            if let Some(bytes) = self.shards_mem.get(&rel) {
                let abs = self.session.resolve_confined_path(&rel)?;
                oxide_types::atomic_io::atomic_write(&abs, bytes)
                    .map_err(|e| format!("flush `{rel}`: {e}"))?;
                let _ = self.session.index.update_shard(
                    &mut self.session.ledger,
                    &self.session.canonical_root,
                    &rel,
                );
            }
        }
        self.dirty_shards.clear();
        Ok(count)
    }

    /// Execute one action completely in memory (zero rollout `fsync`).
    pub fn step(&mut self, action: OxideAction) -> StepResult {
        self.step_index = self.step_index.saturating_add(1);
        let mut error_kind: Option<ErrorKind> = None;
        let mut extra_violations: Vec<ContractDiagnostic> = Vec::new();
        let mut mutated = false;
        let mut stackup_dirty = false;

        match action {
            OxideAction::ReadShard { ref shard } => {
                if !self.cached_mask.contains_shard(shard) {
                    error_kind = Some(ErrorKind::InvalidAction);
                } else if let Some(bytes) = self.shards_mem.get(shard) {
                    self.tokens_used = self.tokens_used.saturating_add((bytes.len() / 4) as u32);
                } else {
                    error_kind = Some(ErrorKind::SemanticError);
                }
            }
            OxideAction::PatchParam {
                ref shard,
                ref sid,
                ref key,
                ref value,
            } => {
                if !self.cached_mask.contains_shard(shard)
                    || !self.cached_mask.contains_sid(shard, sid)
                    || !self.cached_mask.contains_scoped_key(shard, sid, key)
                {
                    error_kind = Some(ErrorKind::InvalidAction);
                } else if let Some(orig_bytes) = self.shards_mem.get(shard)
                    && let Ok(orig) = std::str::from_utf8(orig_bytes)
                {
                    match patch_param_literal_in_text(orig, sid, key, value) {
                        Ok(patched) => match parse_aeda_bytes(patched.as_bytes()) {
                            Ok(parsed) => {
                                let tier_a = check_tier_a(&parsed, shard);
                                if tier_a
                                    .iter()
                                    .any(|d| d.severity == DiagnosticSeverity::Error)
                                {
                                    error_kind = Some(ErrorKind::SemanticError);
                                    extra_violations.extend(tier_a);
                                } else {
                                    let new_bytes = patched.into_bytes();
                                    let had_stackup = self
                                        .parsed_docs
                                        .get(shard)
                                        .and_then(Option::as_ref)
                                        .is_some_and(|d| {
                                            d.aspects.iter().any(|a| a.kind == AspectKind::Stackup)
                                        });
                                    let has_stackup = parsed
                                        .aspects
                                        .iter()
                                        .any(|a| a.kind == AspectKind::Stackup);
                                    if had_stackup || has_stackup {
                                        stackup_dirty = true;
                                    }
                                    self.shard_hashes_mem
                                        .insert(shard.clone(), full_sha256_hex(&new_bytes));
                                    self.parsed_docs.insert(shard.clone(), Some(parsed));
                                    self.shards_mem.insert(shard.clone(), new_bytes);
                                    self.dirty_shards.insert(shard.clone());
                                    self.tokens_used = self
                                        .tokens_used
                                        .saturating_add((value.len() / 4 + 4) as u32);
                                    mutated = true;
                                }
                            }
                            Err(_) => {
                                error_kind = Some(ErrorKind::SyntaxError);
                            }
                        },
                        Err(_) => {
                            error_kind = Some(ErrorKind::SemanticError);
                        }
                    }
                } else {
                    error_kind = Some(ErrorKind::InvalidAction);
                }
            }
            OxideAction::Verify => {}
            OxideAction::Checkpoint { ref tag } => {
                self.checkpoints
                    .insert(tag.clone(), self.shards_mem.clone());
            }
            OxideAction::Rollback { ref tag } => {
                if let Some(snapshot) = self.checkpoints.get(tag).cloned() {
                    self.shards_mem = snapshot;
                    self.parsed_docs.clear();
                    self.shard_hashes_mem.clear();
                    for (rel, bytes) in &self.shards_mem {
                        self.shard_hashes_mem
                            .insert(rel.clone(), full_sha256_hex(bytes));
                        self.parsed_docs
                            .insert(rel.clone(), parse_aeda_bytes(bytes).ok());
                        self.dirty_shards.insert(rel.clone());
                    }
                    mutated = true;
                    stackup_dirty = true;
                } else {
                    error_kind = Some(ErrorKind::InvalidAction);
                }
            }
        }

        if mutated {
            self.cached_mask = build_mask_from_docs(&self.parsed_docs);
            self.cached_connectivity = compute_connectivity_from_docs(&self.parsed_docs);
            if stackup_dirty {
                self.cached_stackup = load_stackup_from_docs(&self.parsed_docs);
            }
        }

        let current_merkle = compute_merkle_from_hashes(&self.shard_hashes_mem);
        // F-06: true cycle/oscillation detection via `seen_hashes.insert`.
        if mutated {
            if self.seen_hashes.insert(current_merkle) {
                self.stagnant_steps = 0;
            } else {
                self.stagnant_steps = self.stagnant_steps.saturating_add(1);
            }
        } else {
            self.stagnant_steps = self.stagnant_steps.saturating_add(1);
        }
        self.last_merkle = current_merkle;

        let cache_ctx_hash =
            verify_context_hash(&self.cached_stackup, &self.shard_hashes_mem, &self.config);
        let merkle_hex = hex_digest(&current_merkle);
        // Per-shard Merkle-keyed cache: mutating 1 shard only re-evaluates that shard.
        let (violations, contracts_evaluated) = verify_from_mem_cached(
            &self.shards_mem,
            &self.parsed_docs,
            &self.shard_hashes_mem,
            self.cached_stackup.as_ref(),
            &cache_ctx_hash,
            &self.config,
            &mut self.verify_cache,
        );

        let mut all_violations = violations;
        all_violations.extend(extra_violations);
        let error_count = all_violations
            .iter()
            .filter(|d| d.severity == DiagnosticSeverity::Error)
            .count();

        let connectivity_preserved = self.cached_connectivity == self.baseline_net_hash;
        let tier_a_ok = !all_violations
            .iter()
            .any(|d| d.tier == 'A' && d.severity == DiagnosticSeverity::Error);
        let contracts_kept = contracts_evaluated >= self.baseline_contracts;

        let token_overflow_penalty = if self.tokens_used > self.config.token_budget {
            let over = (self.tokens_used - self.config.token_budget) as f64;
            (over / 1000.0) * 0.1
        } else {
            0.0
        };

        let (total, physics_bonus, contracts_passed) = if error_kind
            == Some(ErrorKind::InvalidAction)
            || error_kind == Some(ErrorKind::SyntaxError)
            || !connectivity_preserved
            || !tier_a_ok
            || !contracts_kept
        {
            (-1.0, 0.0, 0)
        } else if error_count == 0 && contracts_evaluated > 0 {
            let bonus = 1.0;
            (
                (bonus - token_overflow_penalty).clamp(-1.0, 1.0),
                bonus,
                contracts_evaluated,
            )
        } else {
            if error_kind.is_none() && error_count > 0 {
                error_kind = Some(ErrorKind::PhysicsViolation);
            }
            let passed = contracts_evaluated.saturating_sub(error_count);
            let frac = if contracts_evaluated > 0 {
                passed as f64 / contracts_evaluated as f64
            } else {
                0.0
            };
            (
                (frac - 0.5 - token_overflow_penalty).clamp(-1.0, 1.0),
                frac,
                passed,
            )
        };

        let solved = connectivity_preserved
            && tier_a_ok
            && contracts_kept
            && error_count == 0
            && contracts_evaluated > 0;
        let terminated = solved || !connectivity_preserved;
        let truncated = !terminated
            && (self.step_index >= self.config.max_steps
                || self.stagnant_steps >= self.config.max_stagnant_steps);

        StepResult {
            observation: CompactObs {
                root_hash: merkle_hex[..8].to_string(),
                shard_count: self.shards_mem.len(),
                module_count: self.session.index.modules.len(),
                summary: format!("root={} shards={}", &merkle_hex[..8], self.shards_mem.len()),
            },
            valid_mask: self.cached_mask.clone(),
            reward: RewardVector {
                total,
                connectivity_preserved,
                tier_a_ok,
                contracts_evaluated,
                contracts_passed,
                physics_bonus,
                token_overflow_penalty,
                error_kind,
            },
            violations: all_violations,
            terminated,
            truncated,
            step_index: self.step_index,
            tokens_used: self.tokens_used,
            merkle_hash: current_merkle,
        }
    }

    /// Measure throughput across `steps` cached verify ticks.
    pub fn benchmark_steps_per_sec(&mut self, steps: usize) -> f64 {
        let start = Instant::now();
        for _ in 0..steps {
            let _ = self.step(OxideAction::Verify);
        }
        let secs = start.elapsed().as_secs_f64().max(1e-6);
        steps as f64 / secs
    }
}

fn build_mask_from_docs(parsed_docs: &BTreeMap<String, Option<AedaDocument>>) -> ActionMask {
    let mut valid_shards = Vec::with_capacity(parsed_docs.len());
    let mut valid_sids: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let mut valid_keys: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let mut scoped_keys: BTreeMap<String, BTreeMap<String, Vec<String>>> = BTreeMap::new();

    for (rel, doc_opt) in parsed_docs {
        valid_shards.push(rel.clone());
        let Some(doc) = doc_opt.as_ref() else {
            continue;
        };
        let mut sids = Vec::new();
        let shard_keys = scoped_keys.entry(rel.clone()).or_default();
        for a in &doc.aspects {
            sids.push(a.target.0.clone());
            let keys: Vec<String> = a.params.keys().cloned().collect();
            let scoped = shard_keys.entry(a.target.0.clone()).or_default();
            scoped.extend(keys.iter().cloned());
            scoped.sort();
            scoped.dedup();
            let merged = valid_keys.entry(a.target.0.clone()).or_default();
            merged.extend(keys);
            merged.sort();
            merged.dedup();
        }
        sids.sort();
        sids.dedup();
        valid_sids.insert(rel.clone(), sids);
    }
    let mut sorted_sids: Vec<String> = valid_sids.values().flatten().cloned().collect();
    sorted_sids.sort();
    sorted_sids.dedup();

    ActionMask {
        valid_shards,
        valid_sids,
        valid_keys,
        scoped_keys,
        sorted_sids,
    }
}

fn compute_connectivity_from_docs(
    parsed_docs: &BTreeMap<String, Option<AedaDocument>>,
) -> [u8; 32] {
    let mut buf = String::new();
    for doc_opt in parsed_docs.values() {
        let Some(doc) = doc_opt.as_ref() else {
            continue;
        };
        for n in &doc.nets {
            buf.push_str(&n.net);
            buf.push('|');
            buf.push_str(&n.pins.join(","));
            buf.push('\n');
        }
        for a in &doc.aspects {
            if let Some(ports) = a.params.get("ports") {
                buf.push_str(&a.target.0);
                buf.push(':');
                buf.push_str(ports);
                buf.push('\n');
            }
        }
    }
    sha256_bytes_raw(buf.as_bytes())
}

fn load_stackup_from_docs(
    parsed_docs: &BTreeMap<String, Option<AedaDocument>>,
) -> Option<StackupContext> {
    for (rel, doc_opt) in parsed_docs {
        if let Some(doc) = doc_opt.as_ref()
            && doc.aspects.iter().any(|a| a.kind == AspectKind::Stackup)
            && let Some(ctx) = StackupContext::from_document(doc, rel)
        {
            return Some(ctx);
        }
    }
    None
}

fn verify_from_mem_cached(
    shards_mem: &BTreeMap<String, Vec<u8>>,
    parsed_docs: &BTreeMap<String, Option<AedaDocument>>,
    shard_hashes: &BTreeMap<String, String>,
    stackup: Option<&StackupContext>,
    context_hash: &str,
    config: &EnvConfig,
    cache: &mut VerifyCache,
) -> (Vec<ContractDiagnostic>, usize) {
    let mut diagnostics = Vec::new();
    let mut contracts_evaluated = 0usize;

    for (rel, bytes) in shards_mem {
        let shard_hash = shard_hashes.get(rel).map(String::as_str).unwrap_or("");
        if let Some(cached) = cache.get(shard_hash, context_hash) {
            diagnostics.extend(cached.diagnostics.iter().cloned().map(|mut d| {
                // Re-stamp file path so identical-content shards keep deduplication
                // without misattributing diagnostics to the first-seen path.
                d.file = rel.clone();
                d
            }));
            contracts_evaluated += cached.contracts_evaluated;
            continue;
        }
        let cached_doc = parsed_docs.get(rel).and_then(Option::as_ref);
        let (shard_diags, shard_contracts) =
            verify_single_shard(rel, bytes, cached_doc, stackup, config);
        cache.insert(
            shard_hash.to_string(),
            context_hash.to_string(),
            shard_diags.clone(),
            shard_contracts,
        );
        diagnostics.extend(shard_diags);
        contracts_evaluated += shard_contracts;
    }

    (diagnostics, contracts_evaluated)
}

fn verify_single_shard(
    rel: &str,
    bytes: &[u8],
    cached_doc: Option<&AedaDocument>,
    stackup: Option<&StackupContext>,
    config: &EnvConfig,
) -> (Vec<ContractDiagnostic>, usize) {
    let mut diagnostics = Vec::new();
    let mut contracts_evaluated = 0usize;

    let owned_doc;
    let doc = match cached_doc {
        Some(d) => d,
        None => match parse_aeda_bytes(bytes) {
            Ok(d) => {
                owned_doc = d;
                &owned_doc
            }
            Err(oxide_aeda::AedaError::LegacyTomlFormat(_)) => return (diagnostics, 0),
            Err(err) => {
                diagnostics.push(ContractDiagnostic {
                    tier: 'A',
                    severity: DiagnosticSeverity::Error,
                    file: rel.to_string(),
                    sid: "syntax".to_string(),
                    contract: "syntax_error".to_string(),
                    expected: "valid #!aeda/2 or aspect syntax".to_string(),
                    actual: err.to_string(),
                    repair_hint: None,
                });
                return (diagnostics, 0);
            }
        },
    };

    diagnostics.extend(check_tier_a(&doc, rel));

    // F-05: manufacturability bounds check on any `width` param.
    for a in &doc.aspects {
        if let Some(w_str) = a.params.get("width")
            && let Ok(q) = oxide_aeda::parse_quantity(w_str)
            && let Some(w_mm) = q.to_mm_f64()
            && (w_mm < config.min_trace_mm || w_mm > config.max_trace_mm)
        {
            contracts_evaluated += 1;
            diagnostics.push(ContractDiagnostic {
                tier: 'B',
                severity: DiagnosticSeverity::Error,
                file: rel.to_string(),
                sid: a.target.0.clone(),
                contract: "trace_width_bounds".to_string(),
                expected: format!(
                    "[{:.2} mm .. {:.2} mm]",
                    config.min_trace_mm, config.max_trace_mm
                ),
                actual: format!("{w_mm:.3} mm"),
                repair_hint: Some(RepairHint {
                    param: "width".to_string(),
                    suggested_value: format!(
                        "{:.2} mm",
                        w_mm.clamp(config.min_trace_mm, config.max_trace_mm)
                    ),
                    reason: "Clamp trace width to manufacturable bounds".to_string(),
                }),
            });
        }
    }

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
                file: rel.to_string(),
                sid: finding.target,
                contract: format!("aeda_oracle_erc::{:?}", finding.code),
                expected: "zero ERC findings".to_string(),
                actual: finding.message,
                repair_hint: None,
            });
        }
    }

    for q in extract_impedance_queries_with_stackup(&doc, rel, stackup) {
        contracts_evaluated += 1;
        let res =
            microstrip_z0_and_diff(q.width_mm, q.spacing_mm, q.height_mm, q.thickness_mm, q.er);
        let err_pct = ((res.z0_ohm - q.target_z0_ohm) / q.target_z0_ohm).abs() * 100.0;
        if err_pct > q.tolerance_pct {
            let ratio = res.z0_ohm / q.target_z0_ohm;
            let suggested_w = (q.width_mm * ratio).clamp(config.min_trace_mm, config.max_trace_mm);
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

    for q in extract_thermal_queries_with_stackup(&doc, rel, stackup) {
        contracts_evaluated += 1;
        let min_w = ipc2152_baseline_width_mm(q.current_a, q.max_temp_rise_c, q.thickness_mm);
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
                    reason: "Widen trace to meet IPC-2152 temperature rise limit".to_string(),
                }),
            });
        }
    }

    (diagnostics, contracts_evaluated)
}

fn verify_context_hash(
    stackup: &Option<StackupContext>,
    hashes: &BTreeMap<String, String>,
    config: &EnvConfig,
) -> String {
    let stackup_part = stackup
        .as_ref()
        .and_then(|s| hashes.get(&s.source_file))
        .map(String::as_str)
        .unwrap_or("none");
    format!(
        "{stackup_part}:{:016x}:{:016x}",
        config.min_trace_mm.to_bits(),
        config.max_trace_mm.to_bits()
    )
}

fn compute_merkle_from_hashes(hashes: &BTreeMap<String, String>) -> [u8; 32] {
    let mut buf = String::new();
    for (rel, full_hash) in hashes {
        buf.push_str(rel);
        buf.push(':');
        buf.push_str(full_hash);
        buf.push('\n');
    }
    sha256_bytes_raw(buf.as_bytes())
}

fn sha256_bytes_raw(data: &[u8]) -> [u8; 32] {
    let hex = full_sha256_hex(data);
    let mut out = [0u8; 32];
    for (i, slot) in out.iter_mut().enumerate() {
        *slot = u8::from_str_radix(&hex[i * 2..i * 2 + 2], 16).unwrap_or(0);
    }
    out
}

fn hex_digest(bytes: &[u8; 32]) -> String {
    let mut s = String::with_capacity(64);
    for b in bytes {
        use std::fmt::Write;
        let _ = write!(s, "{b:02x}");
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn make_temp_project(name: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "oxide_env_{name}_{}",
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or(0)
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(
            dir.join("buck.oxmod"),
            "#!aeda/2 u=100um\naspect iface for module.buck {\n  ports = VIN,VOUT,GND\n}\n",
        )
        .unwrap();
        std::fs::write(
            dir.join("buck.therm.oxsim"),
            "#!aeda/2 u=100um\naspect thermal for module.buck.sw {\n  i_rms = 2.0 A\n  width = 0.10 mm\n  thickness = 0.035 mm\n  max_dt = 20.0\n}\n",
        )
        .unwrap();
        dir
    }

    #[test]
    fn dynamic_mask_bounds_gate_and_oscillation_truncation() {
        let dir = make_temp_project("mask_bounds");
        let mut env = OxideEnv::open(&dir, EnvConfig::default()).expect("open env");

        // F-05: infinite-margin hack (`width = 500 mm`) must fail with PhysicsViolation.
        let huge = env.step(OxideAction::PatchParam {
            shard: "buck.therm.oxsim".into(),
            sid: "module.buck.sw".into(),
            key: "width".into(),
            value: "500 mm".into(),
        });
        assert_eq!(huge.reward.error_kind, Some(ErrorKind::PhysicsViolation));
        assert!(!huge.terminated);
        assert!(huge.reward.total < 1.0);

        // Invalid SID rejected via dynamic mask.
        let bad = env.step(OxideAction::PatchParam {
            shard: "buck.therm.oxsim".into(),
            sid: "module.ghost".into(),
            key: "width".into(),
            value: "1.0 mm".into(),
        });
        assert_eq!(bad.reward.error_kind, Some(ErrorKind::InvalidAction));
        assert_eq!(bad.reward.total, -1.0);

        // F-06: oscillating A -> B -> A -> B triggers truncation via `seen_hashes`.
        let mut osc_env = OxideEnv::open(
            &dir,
            EnvConfig {
                max_steps: 50,
                max_stagnant_steps: 3,
                ..Default::default()
            },
        )
        .unwrap();
        let _ = osc_env.step(OxideAction::Checkpoint { tag: "c".into() });
        let mut hit_truncated = false;
        for _ in 0..10 {
            let r1 = osc_env.step(OxideAction::PatchParam {
                shard: "buck.therm.oxsim".into(),
                sid: "module.buck.sw".into(),
                key: "width".into(),
                value: "0.25 mm".into(),
            });
            let r2 = osc_env.step(OxideAction::Rollback { tag: "c".into() });
            if r1.truncated || r2.truncated {
                hit_truncated = true;
                break;
            }
        }
        assert!(hit_truncated, "oscillation loop must truncate");

        // Valid manufacturable fix solves and terminates.
        let fix = env.step(OxideAction::PatchParam {
            shard: "buck.therm.oxsim".into(),
            sid: "module.buck.sw".into(),
            key: "width".into(),
            value: "1.0 mm".into(),
        });
        assert!(fix.terminated);
        assert!(fix.reward.total > 0.9);

        // Dynamic coupled (shard, sid, key) masking + GBNF + JSON Schema `oneOf` + O(log N) prefix.
        let mask = env.valid_action_mask();
        assert_eq!(
            mask.matching_sid_prefixes("module.buck.s"),
            vec!["module.buck.sw"]
        );
        assert!(mask.matching_sid_prefixes("module.ghost").is_empty());
        let gbnf = mask.to_gbnf_grammar();
        assert!(gbnf.starts_with("root ::= pair_0"));
        assert!(gbnf.contains("module.buck.sw"));
        assert!(!gbnf.contains("module.ghost"));
        assert_eq!(escape_gbnf_literal("a\\b\"c\nd"), "a\\\\b\\\"c\\nd");
        assert_eq!(
            escape_json_in_gbnf("a\\b\"c\nd"),
            "a\\\\\\\\b\\\\\\\"c\\\\nd"
        );
        let schema = mask.to_json_schema();
        assert_eq!(schema["additionalProperties"], serde_json::json!(false));
        assert!(schema["oneOf"].as_array().is_some_and(|a| !a.is_empty()));
        assert_eq!(fix.reward.token_overflow_penalty, 0.0);

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn prng_100_step_multithreaded_fuzz_is_deterministic() {
        fn next_u64(state: &mut u64) -> u64 {
            // SplitMix64 deterministic PRNG
            *state = state.wrapping_add(0x9e3779b97f4a7c15);
            let mut z = *state;
            z = (z ^ (z >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
            z = (z ^ (z >> 27)).wrapping_mul(0x94d049bb133111eb);
            z ^ (z >> 31)
        }

        let widths = ["0.01 mm", "0.15 mm", "0.35 mm", "1.0 mm", "500 mm", "bad"];
        let sids = ["module.buck.sw", "module.ghost"];

        let build_actions = |seed: u64| -> Vec<OxideAction> {
            let mut st = seed;
            let mut acts = vec![OxideAction::Checkpoint { tag: "c0".into() }];
            for _ in 0..99 {
                let r = next_u64(&mut st) % 5;
                acts.push(match r {
                    0 => OxideAction::ReadShard {
                        shard: "buck.therm.oxsim".into(),
                    },
                    1 | 2 => OxideAction::PatchParam {
                        shard: "buck.therm.oxsim".into(),
                        sid: sids[(next_u64(&mut st) as usize) % sids.len()].into(),
                        key: "width".into(),
                        value: widths[(next_u64(&mut st) as usize) % widths.len()].into(),
                    },
                    3 => OxideAction::Verify,
                    _ => OxideAction::Rollback { tag: "c0".into() },
                });
            }
            acts
        };

        let actions = build_actions(0xDEC0_DEED_2026);
        let (h1, h2) = std::thread::scope(|s| {
            let t1 = s.spawn(|| {
                let dir = make_temp_project("mt_a");
                let mut env = OxideEnv::open(
                    &dir,
                    EnvConfig {
                        max_steps: 200,
                        ..Default::default()
                    },
                )
                .unwrap();
                let out: Vec<[u8; 32]> = actions
                    .iter()
                    .cloned()
                    .map(|a| env.step(a).merkle_hash)
                    .collect();
                let _ = std::fs::remove_dir_all(&dir);
                out
            });
            let t2 = s.spawn(|| {
                let dir = make_temp_project("mt_b");
                let mut env = OxideEnv::open(
                    &dir,
                    EnvConfig {
                        max_steps: 200,
                        ..Default::default()
                    },
                )
                .unwrap();
                let out: Vec<[u8; 32]> = actions
                    .iter()
                    .cloned()
                    .map(|a| env.step(a).merkle_hash)
                    .collect();
                let _ = std::fs::remove_dir_all(&dir);
                out
            });
            (t1.join().unwrap(), t2.join().unwrap())
        });

        assert_eq!(h1.len(), 100);
        assert_eq!(h1, h2, "multi-thread replay hashes must be bit-identical");

        let dir = make_temp_project("bench_mem");
        let mut env = OxideEnv::open(
            &dir,
            EnvConfig {
                max_steps: 5_000,
                ..Default::default()
            },
        )
        .unwrap();
        let sps = env.benchmark_steps_per_sec(500);
        assert!(
            sps > 1_000.0,
            "expected >1k steps/s in-memory, got {sps:.1}"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }
}
