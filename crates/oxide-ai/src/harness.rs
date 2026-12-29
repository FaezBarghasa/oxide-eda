//! RL-safe in-process Gymnasium-style environment (`OxideEnv`) for training AI agents
//! directly on native `oxide-eda` tools without MCP overhead.
//!
//! Guarantees:
//! - Dynamic state-dependent [`ActionMask`] built from active shards/SIDs/keys every step.
//! - Anti-hack [`RewardVector`]: positive physics/margin rewards are strictly gated by
//!   `connectivity_preserved && tier_a_ok`, and reads are free up to `token_budget`.
//! - Clean Gymnasium `terminated` vs `truncated` semantics with `max_steps` and a
//!   stagnant-Merkle-hash loop detector.
//! - Full 32-byte SHA-256 `merkle_hash` snapshot at every step for deterministic replay
//!   and MCTS transposition tables.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::time::Instant;

use oxide_aeda::{
    ContractDiagnostic, DiagnosticSeverity, VerifyCache, check_tier_a, full_sha256_hex,
    parse_aeda_bytes, patch_param_literal_in_text,
};
use serde::{Deserialize, Serialize};

use crate::aeda_session::ShardSession;

/// Structured error class emitted in [`StepResult`] so RL policies distinguish
/// syntax failures, invalid masked actions, semantic bugs, and physics violations.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ErrorKind {
    InvalidAction,
    SyntaxError,
    SemanticError,
    PhysicsViolation,
    StaleHash,
}

/// Dynamic, state-dependent action mask built from the live index & shard ASTs every step.
/// Feed directly into constrained decoding / token masking so invalid SIDs drop to 0%.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ActionMask {
    pub valid_shards: Vec<String>,
    pub valid_sids: BTreeMap<String, Vec<String>>,
    pub valid_keys: BTreeMap<String, Vec<String>>,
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

    pub fn contains_key(&self, sid: &str, key: &str) -> bool {
        self.valid_keys
            .get(sid)
            .is_some_and(|list| list.iter().any(|k| k == key))
    }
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

/// Configuration for [`OxideEnv`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EnvConfig {
    pub max_steps: u16,
    pub token_budget: u32,
    pub max_stagnant_steps: u16,
}

impl Default for EnvConfig {
    fn default() -> Self {
        Self {
            max_steps: 32,
            token_budget: 2_000,
            max_stagnant_steps: 6,
        }
    }
}

/// In-process RLVR environment wrapping [`ShardSession`] with Merkle-cached Tier-B physics
/// and exact in-memory pre-image checkpoints for deterministic rollback.
pub struct OxideEnv {
    pub session: ShardSession,
    pub config: EnvConfig,
    verify_cache: VerifyCache,
    baseline_net_hash: [u8; 32],
    baseline_contracts: usize,
    checkpoints: BTreeMap<String, BTreeMap<String, Vec<u8>>>,
    seen_hashes: BTreeSet<[u8; 32]>,
    step_index: u16,
    stagnant_steps: u16,
    tokens_used: u32,
    last_merkle: [u8; 32],
}

impl OxideEnv {
    /// Open an environment on a sharded `.ox*` project directory.
    /// Disables per-step git commits during parallel RL rollouts (caller commits promoted episodes).
    pub fn open(project_dir: &Path, config: EnvConfig) -> Result<Self, String> {
        let mut session = ShardSession::open(project_dir)?;
        session.auto_git_commit = false;
        let baseline_net_hash = compute_connectivity_hash(&session);
        let initial_report = session.verify_tier_a_b(None)?;
        let last_merkle = compute_state_merkle(&session);
        let mut seen_hashes = BTreeSet::new();
        seen_hashes.insert(last_merkle);
        Ok(Self {
            session,
            config,
            verify_cache: VerifyCache::new(),
            baseline_net_hash,
            baseline_contracts: initial_report.contracts_evaluated,
            checkpoints: BTreeMap::new(),
            seen_hashes,
            step_index: 0,
            stagnant_steps: 0,
            tokens_used: 0,
            last_merkle,
        })
    }

    /// Build the dynamic [`ActionMask`] from the live `.oxide/eda/index.json` + parsed ASTs.
    pub fn valid_action_mask(&self) -> ActionMask {
        let mut valid_shards = Vec::new();
        let mut valid_sids: BTreeMap<String, Vec<String>> = BTreeMap::new();
        let mut valid_keys: BTreeMap<String, Vec<String>> = BTreeMap::new();

        for rel in self.session.index.shards.keys() {
            valid_shards.push(rel.clone());
            let Ok(abs) = self.session.resolve_confined_path(rel) else {
                continue;
            };
            let Ok(bytes) = std::fs::read(&abs) else {
                continue;
            };
            let Ok(doc) = parse_aeda_bytes(&bytes) else {
                continue;
            };
            let mut sids = Vec::new();
            for a in &doc.aspects {
                sids.push(a.target.0.clone());
                let keys: Vec<String> = a.params.keys().cloned().collect();
                valid_keys.insert(a.target.0.clone(), keys);
            }
            sids.sort();
            sids.dedup();
            valid_sids.insert(rel.clone(), sids);
        }

        ActionMask {
            valid_shards,
            valid_sids,
            valid_keys,
        }
    }

    /// Execute one action and return an RL-safe [`StepResult`].
    pub fn step(&mut self, action: OxideAction) -> StepResult {
        self.step_index = self.step_index.saturating_add(1);
        let mask_before = self.valid_action_mask();
        let mut error_kind: Option<ErrorKind> = None;
        let mut extra_violations: Vec<ContractDiagnostic> = Vec::new();

        match action {
            OxideAction::ReadShard { ref shard } => {
                if !mask_before.contains_shard(shard) {
                    error_kind = Some(ErrorKind::InvalidAction);
                } else if let Ok(text) = self.session.read_shard(shard, None) {
                    self.tokens_used = self.tokens_used.saturating_add((text.len() / 4) as u32);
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
                if !mask_before.contains_shard(shard)
                    || !mask_before.contains_sid(shard, sid)
                    || !mask_before.contains_key(sid, key)
                {
                    error_kind = Some(ErrorKind::InvalidAction);
                } else if let Ok(abs) = self.session.resolve_confined_path(shard)
                    && let Ok(orig) = std::fs::read_to_string(&abs)
                {
                    match patch_param_literal_in_text(&orig, sid, key, value) {
                        Ok(patched) => match parse_aeda_bytes(patched.as_bytes()) {
                            Ok(parsed) => {
                                let tier_a = check_tier_a(&parsed, shard);
                                if tier_a
                                    .iter()
                                    .any(|d| d.severity == DiagnosticSeverity::Error)
                                {
                                    error_kind = Some(ErrorKind::SemanticError);
                                    extra_violations.extend(tier_a);
                                } else if oxide_types::atomic_io::atomic_write(
                                    &abs,
                                    patched.as_bytes(),
                                )
                                .is_ok()
                                {
                                    let _ = self.session.index.update_shard(
                                        &mut self.session.ledger,
                                        &self.session.canonical_root,
                                        shard,
                                    );
                                    self.tokens_used = self
                                        .tokens_used
                                        .saturating_add((value.len() / 4 + 4) as u32);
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
            OxideAction::Verify => {
                // Uses Merkle-cached Tier-B verification below.
            }
            OxideAction::Checkpoint { ref tag } => {
                self.save_checkpoint(tag);
            }
            OxideAction::Rollback { ref tag } => {
                if !self.restore_checkpoint(tag) {
                    error_kind = Some(ErrorKind::InvalidAction);
                }
            }
        }

        let current_merkle = compute_state_merkle(&self.session);
        if current_merkle == self.last_merkle {
            self.stagnant_steps = self.stagnant_steps.saturating_add(1);
        } else {
            self.stagnant_steps = 0;
            self.last_merkle = current_merkle;
            self.seen_hashes.insert(current_merkle);
        }

        let stackup_hash = self
            .session
            .stackup
            .as_ref()
            .and_then(|s| self.session.ledger.shard_hashes.get(&s.source_file))
            .map(String::as_str)
            .unwrap_or("none");

        let cache_key = (hex_digest(&current_merkle), stackup_hash.to_string());
        let (violations, contracts_evaluated, error_count) =
            if let Some(cached) = self.verify_cache.get(&cache_key.0, &cache_key.1) {
                let errs = cached
                    .iter()
                    .filter(|d| d.severity == DiagnosticSeverity::Error)
                    .count();
                (cached.to_vec(), self.baseline_contracts, errs)
            } else {
                let report = self.session.verify_tier_a_b(None).unwrap_or_else(|_| {
                    crate::aeda_session::VerifyReport {
                        root_hash: self.session.index.root_hash.clone(),
                        tier: 'B',
                        pass: false,
                        reward: -1.0,
                        contracts_evaluated: 0,
                        error_count: 1,
                        warning_count: 0,
                        elapsed_us: 0,
                        diagnostics: Vec::new(),
                    }
                });
                self.verify_cache
                    .insert(cache_key.0, cache_key.1, report.diagnostics.clone());
                (
                    report.diagnostics,
                    report.contracts_evaluated,
                    report.error_count,
                )
            };

        let mut all_violations = violations;
        all_violations.extend(extra_violations);

        let connectivity_preserved =
            compute_connectivity_hash(&self.session) == self.baseline_net_hash;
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
        {
            (-1.0, 0.0, 0)
        } else if !connectivity_preserved || !tier_a_ok || !contracts_kept {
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
                root_hash: self.session.index.root_hash.clone(),
                shard_count: self.session.index.shards.len(),
                module_count: self.session.index.modules.len(),
                summary: self.session.compact_context(),
            },
            valid_mask: self.valid_action_mask(),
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

    fn save_checkpoint(&mut self, tag: &str) {
        let mut snapshot = BTreeMap::new();
        for rel in self.session.index.shards.keys() {
            if let Ok(abs) = self.session.resolve_confined_path(rel)
                && let Ok(bytes) = std::fs::read(&abs)
            {
                snapshot.insert(rel.clone(), bytes);
            }
        }
        self.checkpoints.insert(tag.to_string(), snapshot);
    }

    fn restore_checkpoint(&mut self, tag: &str) -> bool {
        let Some(snapshot) = self.checkpoints.get(tag).cloned() else {
            return false;
        };
        for (rel, bytes) in snapshot {
            if let Ok(abs) = self.session.resolve_confined_path(&rel) {
                let _ = oxide_types::atomic_io::atomic_write(&abs, &bytes);
                let _ = self.session.index.update_shard(
                    &mut self.session.ledger,
                    &self.session.canonical_root,
                    &rel,
                );
            }
        }
        true
    }

    /// Measure throughput across `steps` verify/mask ticks.
    pub fn benchmark_steps_per_sec(&mut self, steps: usize) -> f64 {
        let start = Instant::now();
        for _ in 0..steps {
            let _ = self.step(OxideAction::Verify);
        }
        let secs = start.elapsed().as_secs_f64().max(1e-6);
        steps as f64 / secs
    }
}

fn compute_connectivity_hash(session: &ShardSession) -> [u8; 32] {
    let mut buf = String::new();
    for rel in session.index.shards.keys() {
        let Ok(abs) = session.resolve_confined_path(rel) else {
            continue;
        };
        let Ok(bytes) = std::fs::read(&abs) else {
            continue;
        };
        let Ok(doc) = parse_aeda_bytes(&bytes) else {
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
    sha256_bytes(buf.as_bytes())
}

fn compute_state_merkle(session: &ShardSession) -> [u8; 32] {
    let mut buf = String::new();
    for (rel, entry) in &session.index.shards {
        buf.push_str(rel);
        buf.push(':');
        buf.push_str(&entry.hash8);
        buf.push('\n');
    }
    sha256_bytes(buf.as_bytes())
}

fn sha256_bytes(data: &[u8]) -> [u8; 32] {
    let hex = full_sha256_hex(data);
    let mut out = [0u8; 32];
    for i in 0..32 {
        out[i] = u8::from_str_radix(&hex[i * 2..i * 2 + 2], 16).unwrap_or(0);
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
    fn dynamic_action_mask_and_connectivity_gated_reward() {
        let dir = make_temp_project("mask");
        let mut env = OxideEnv::open(&dir, EnvConfig::default()).expect("open env");
        let mask = env.valid_action_mask();
        assert!(mask.contains_shard("buck.therm.oxsim"));
        assert!(mask.contains_sid("buck.therm.oxsim", "module.buck.sw"));
        assert!(mask.contains_key("module.buck.sw", "width"));

        // Invalid SID must return InvalidAction & -1.0 without panicking.
        let bad = env.step(OxideAction::PatchParam {
            shard: "buck.therm.oxsim".into(),
            sid: "module.ghost".into(),
            key: "width".into(),
            value: "1.0 mm".into(),
        });
        assert_eq!(bad.reward.error_kind, Some(ErrorKind::InvalidAction));
        assert_eq!(bad.reward.total, -1.0);

        // Reading within token budget incurs zero penalty.
        let read_res = env.step(OxideAction::ReadShard {
            shard: "buck.therm.oxsim".into(),
        });
        assert_eq!(read_res.reward.token_overflow_penalty, 0.0);

        // Fixing width passes IPC-2152 and terminates as solved.
        let fix = env.step(OxideAction::PatchParam {
            shard: "buck.therm.oxsim".into(),
            sid: "module.buck.sw".into(),
            key: "width".into(),
            value: "1.0 mm".into(),
        });
        assert!(fix.terminated);
        assert!(!fix.truncated);
        assert!(fix.reward.total > 0.9);
        assert!(fix.reward.connectivity_preserved);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn fuzz_100_rollouts_deterministic_merkle_replay() {
        let seq = [
            OxideAction::Checkpoint { tag: "c0".into() },
            OxideAction::ReadShard {
                shard: "buck.therm.oxsim".into(),
            },
            OxideAction::PatchParam {
                shard: "buck.therm.oxsim".into(),
                sid: "module.buck.sw".into(),
                key: "width".into(),
                value: "0.25 mm".into(),
            },
            OxideAction::Verify,
            OxideAction::Rollback { tag: "c0".into() },
            OxideAction::Verify,
        ];

        let run_once = |tag: &str| -> Vec<[u8; 32]> {
            let dir = make_temp_project(tag);
            let mut env = OxideEnv::open(
                &dir,
                EnvConfig {
                    max_steps: 200,
                    ..Default::default()
                },
            )
            .expect("open env");
            let mut hashes = Vec::new();
            for i in 0..100 {
                let act = seq[i % seq.len()].clone();
                hashes.push(env.step(act).merkle_hash);
            }
            let _ = std::fs::remove_dir_all(&dir);
            hashes
        };

        let h1 = run_once("det_a");
        let h2 = run_once("det_b");
        assert_eq!(h1.len(), 100);
        assert_eq!(
            h1, h2,
            "merkle_hash sequence must be bit-identical on replay"
        );

        let dir = make_temp_project("bench");
        let mut env = OxideEnv::open(
            &dir,
            EnvConfig {
                max_steps: 500,
                ..Default::default()
            },
        )
        .expect("open env");
        let sps = env.benchmark_steps_per_sec(100);
        assert!(
            sps > 100.0,
            "expected fast cached verify throughput, got {sps:.1} steps/s"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }
}
