//! Trajectory compaction & noise-filtering pipeline for SFT / DPO / GRPO datasets.
//!
//! Raw human or AI sessions contain repeated drag/trial deltas, rolled-back branches,
//! and broken intermediate states. [`compact_trajectories`] squashes consecutive
//! updates targeting the same `(shard_path, target_sid, param_key)` and strips all
//! `rolled_back == true` records.

use crate::aeda_session::TrainingTrajectory;

/// Compact a sequence of raw [`TrainingTrajectory`] records for clean SFT/RL training.
pub fn compact_trajectories(raw: &[TrainingTrajectory]) -> Vec<TrainingTrajectory> {
    let mut out: Vec<TrainingTrajectory> = Vec::new();

    for rec in raw {
        // Strip rolled-back / undone branches so the model never trains on reverted dead-ends.
        if rec.rolled_back {
            continue;
        }
        // Coalesce consecutive edits targeting the same `(shard_path, target_sid, action_prefix)`.
        if let Some(prev) = out.last_mut()
            && prev.shard_path == rec.shard_path
            && prev.target_sid == rec.target_sid
            && action_param_key(&prev.action).is_some()
            && action_param_key(&prev.action) == action_param_key(&rec.action)
        {
            let keep_base = prev.base_hash.clone();
            let keep_contracts_before = prev.contracts_before;
            *prev = rec.clone();
            prev.base_hash = keep_base;
            prev.contracts_before = keep_contracts_before;
            continue;
        }
        out.push(rec.clone());
    }

    out
}

/// Filter compacted trajectories to verified reward-improving steps (for positive SFT).
pub fn filter_verified_improvements(records: &[TrainingTrajectory]) -> Vec<TrainingTrajectory> {
    records
        .iter()
        .filter(|r| !r.rolled_back && r.pass && r.contracts_after >= r.contracts_before)
        .cloned()
        .collect()
}

fn action_param_key(action: &str) -> Option<&str> {
    let rest = action.strip_prefix("patch_param ")?;
    let (lhs, _) = rest.split_once('=')?;
    Some(lhs.trim())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample(
        sid: &str,
        action: &str,
        base: &str,
        new: &str,
        rolled_back: bool,
        pass: bool,
    ) -> TrainingTrajectory {
        TrainingTrajectory {
            timestamp_unix_s: 0,
            actor: "human".into(),
            action: action.into(),
            shard_path: "buck.oxpcb".into(),
            target_sid: sid.into(),
            base_hash: base.into(),
            new_hash: new.into(),
            git_commit: None,
            compact_context_tokens: 100,
            contracts_before: 2,
            contracts_after: 2,
            rolled_back,
            diff_snippet: String::new(),
            reward: if pass { 1.0 } else { -0.25 },
            pass,
            elapsed_us: 100,
            diagnostics: Vec::new(),
        }
    }

    #[test]
    fn coalesces_repeated_param_edits_and_drops_rollbacks() {
        let raw = vec![
            sample(
                "m.sw",
                "patch_param m.sw.width=0.2 mm",
                "h0",
                "h1",
                false,
                false,
            ),
            sample(
                "m.sw",
                "patch_param m.sw.width=0.3 mm",
                "h1",
                "h2",
                false,
                false,
            ),
            sample(
                "m.sw",
                "patch_param m.sw.width=99 mm",
                "h2",
                "h2",
                true,
                false,
            ),
            sample(
                "m.sw",
                "patch_param m.sw.width=0.5 mm",
                "h2",
                "h3",
                false,
                true,
            ),
        ];
        let compacted = compact_trajectories(&raw);
        assert_eq!(compacted.len(), 1);
        assert_eq!(compacted[0].base_hash, "h0");
        assert_eq!(compacted[0].new_hash, "h3");
        assert!(compacted[0].pass);
        assert_eq!(filter_verified_improvements(&compacted).len(), 1);
    }
}
