//! Trajectory compaction & noise-filtering pipeline for SFT / DPO / GRPO datasets.
//!
//! Raw human GUI sessions and AI rollouts contain repeated drag/trial deltas,
//! net-zero `A -> B -> A` roundtrips, rolled-back branches, and broken intermediate
//! states. [`compact_trajectories`] squashes consecutive updates targeting the same
//! `(shard_path, target_sid, param_or_drag_key)`, drops net-zero roundtrips, and
//! strips all `rolled_back == true` records.

use std::io::{BufRead, BufReader};
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::aeda_session::TrainingTrajectory;

/// Summary counts produced by [`compact_jsonl_file`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct CompactionStats {
    pub input_records: usize,
    pub output_records: usize,
    pub dropped_rollbacks: usize,
    pub squashed_edits: usize,
    pub dropped_roundtrips: usize,
}

/// Compact a sequence of raw [`TrainingTrajectory`] records for clean SFT/RL training.
pub fn compact_trajectories(raw: &[TrainingTrajectory]) -> Vec<TrainingTrajectory> {
    compact_trajectories_with_stats(raw).0
}

/// Compact a sequence of raw [`TrainingTrajectory`] records and return [`CompactionStats`].
pub fn compact_trajectories_with_stats(
    raw: &[TrainingTrajectory],
) -> (Vec<TrainingTrajectory>, CompactionStats) {
    let mut out: Vec<TrainingTrajectory> = Vec::new();
    let mut stats = CompactionStats {
        input_records: raw.len(),
        ..Default::default()
    };

    for rec in raw {
        // Strip rolled-back / undone branches so the model never trains on reverted dead-ends.
        if rec.rolled_back {
            stats.dropped_rollbacks += 1;
            continue;
        }
        // F-05: detect interleaved full-state roundtrip cycles (`A -> ... -> A`).
        if !rec.new_hash.is_empty()
            && let Some(pos) = out.iter().rposition(|p| p.base_hash == rec.new_hash)
        {
            out.truncate(pos);
            stats.dropped_roundtrips += 1;
            continue;
        }
        // Coalesce consecutive edits targeting the same `(shard_path, target_sid, key)`
        // for both `patch_param` and noisy GUI `move_entity` drag bursts.
        if let Some(prev) = out.last_mut()
            && prev.shard_path == rec.shard_path
            && prev.target_sid == rec.target_sid
            && action_coalesce_key(&prev.action).is_some()
            && action_coalesce_key(&prev.action) == action_coalesce_key(&rec.action)
        {
            let keep_base = prev.base_hash.clone();
            let keep_contracts_before = prev.contracts_before;
            if keep_base == rec.new_hash {
                // Net-zero `A -> B -> A` roundtrip: drop both edits entirely.
                out.pop();
                stats.dropped_roundtrips += 1;
                continue;
            }
            let key = action_coalesce_key(&rec.action).unwrap_or("param");
            *prev = rec.clone();
            prev.base_hash = keep_base.clone();
            prev.contracts_before = keep_contracts_before;
            // Keep diff_snippet consistent with the coalesced `base_hash -> new_hash` transition (F-07).
            prev.diff_snippet = format!(
                "- {key} (hash={keep_base})\n+ {} (hash={})",
                prev.action, prev.new_hash
            );
            stats.squashed_edits += 1;
            continue;
        }
        out.push(rec.clone());
    }

    stats.output_records = out.len();
    (out, stats)
}

/// Stream-compact an append-only `.jsonl` trajectory file into a clean SFT `.jsonl` file (F-04).
pub fn compact_jsonl_file(in_path: &Path, out_path: &Path) -> Result<CompactionStats, String> {
    let file = std::fs::File::open(in_path)
        .map_err(|e| format!("open trajectories `{}`: {e}", in_path.display()))?;
    let reader = BufReader::new(file);
    let mut raw = Vec::new();
    for line in reader.lines() {
        let line = line.map_err(|e| format!("read trajectory line: {e}"))?;
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let rec: TrainingTrajectory =
            serde_json::from_str(trimmed).map_err(|e| format!("parse trajectory line: {e}"))?;
        raw.push(rec);
    }
    let (compacted, stats) = compact_trajectories_with_stats(&raw);
    let mut buf = String::new();
    for rec in &compacted {
        let line = serde_json::to_string(rec).map_err(|e| e.to_string())?;
        buf.push_str(&line);
        buf.push('\n');
    }
    oxide_types::atomic_io::atomic_write(out_path, buf.as_bytes())
        .map_err(|e| format!("write compacted trajectories `{}`: {e}", out_path.display()))?;
    Ok(stats)
}

/// Filter compacted trajectories to verified, positive, non-regressing steps (F-03).
pub fn filter_verified_improvements(records: &[TrainingTrajectory]) -> Vec<TrainingTrajectory> {
    let mut best_reward = 0.0_f64;
    let mut out = Vec::new();
    for r in records {
        if !r.rolled_back
            && r.pass
            && r.contracts_after >= r.contracts_before
            && r.reward > 0.0
            && r.reward >= best_reward
        {
            best_reward = r.reward;
            out.push(r.clone());
        }
    }
    out
}

fn action_coalesce_key(action: &str) -> Option<&str> {
    if let Some(rest) = action.strip_prefix("patch_param ") {
        let (lhs, _) = rest.split_once('=')?;
        return Some(lhs.trim());
    }
    if action.starts_with("move_entity ") {
        return Some("move_entity");
    }
    None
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

    #[test]
    fn squashes_gui_drag_bursts_and_drops_net_zero_roundtrips() {
        let raw = vec![
            sample("U1", "move_entity U1 x=10 y=10", "a", "b", false, false),
            sample("U1", "move_entity U1 x=12 y=10", "b", "c", false, false),
            sample("U1", "move_entity U1 x=10 y=10", "c", "a", false, true),
        ];
        let (compacted, stats) = compact_trajectories_with_stats(&raw);
        assert!(compacted.is_empty());
        assert_eq!(stats.dropped_roundtrips, 1);
        assert_eq!(stats.squashed_edits, 1);
    }

    #[test]
    fn interleaved_roundtrip_filter_monotonic_and_jsonl_compaction() {
        // Interleaved A -> B -> C -> A cancels the full cycle (F-05).
        let cycle = vec![
            sample("U1", "move_entity U1 x=1 y=1", "A", "B", false, true),
            sample("R1", "move_entity R1 x=2 y=2", "B", "C", false, true),
            sample("U1", "move_entity U1 x=0 y=0", "C", "A", false, true),
        ];
        let (compacted, stats) = compact_trajectories_with_stats(&cycle);
        assert!(compacted.is_empty());
        assert_eq!(stats.dropped_roundtrips, 1);

        // Regressing passing step (1.0 -> 0.5) must be dropped by filter_verified_improvements (F-03).
        let mut r_hi = sample("U1", "patch_param U1.w=1", "h1", "h2", false, true);
        r_hi.reward = 1.0;
        let mut r_lo = sample("U1", "patch_param U1.w=2", "h2", "h3", false, true);
        r_lo.reward = 0.5;
        let kept = filter_verified_improvements(&[r_hi, r_lo]);
        assert_eq!(kept.len(), 1);
        assert_eq!(kept[0].reward, 1.0);

        // Streaming JSONL compaction roundtrip test (F-04).
        let dir = std::env::temp_dir().join(format!(
            "oxide_traj_compact_{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or(0)
        ));
        std::fs::create_dir_all(&dir).unwrap();
        let in_p = dir.join("raw.jsonl");
        let out_p = dir.join("clean.jsonl");
        let raw_lines = format!(
            "{}\n{}\n",
            serde_json::to_string(&sample("U1", "patch_param U1.w=1", "a", "b", false, false))
                .unwrap(),
            serde_json::to_string(&sample("U1", "patch_param U1.w=2", "b", "c", false, true))
                .unwrap(),
        );
        std::fs::write(&in_p, raw_lines).unwrap();
        let fstats = compact_jsonl_file(&in_p, &out_p).expect("compact jsonl");
        assert_eq!(fstats.input_records, 2);
        assert_eq!(fstats.output_records, 1);
        assert_eq!(fstats.squashed_edits, 1);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
