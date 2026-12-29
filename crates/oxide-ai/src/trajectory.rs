//! Trajectory compaction & noise-filtering pipeline for SFT / DPO / GRPO datasets.
//!
//! Raw human GUI sessions and AI rollouts contain repeated drag/trial deltas,
//! net-zero `A -> B -> A` roundtrips, rolled-back branches, and broken intermediate
//! states. [`compact_trajectories`] squashes consecutive updates targeting the same
//! `(shard_path, target_sid, param_or_drag_key)`, drops net-zero roundtrips, and
//! strips all `rolled_back == true` records.

use std::io::{BufRead, BufReader, BufWriter, Write};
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
        fold_trajectory_record(rec, &mut out, &mut stats);
    }

    stats.output_records = out.len();
    (out, stats)
}

fn fold_trajectory_record(
    rec: &TrainingTrajectory,
    out: &mut Vec<TrainingTrajectory>,
    stats: &mut CompactionStats,
) {
    // Strip rolled-back / undone branches so the model never trains on reverted dead-ends.
    if rec.rolled_back {
        stats.dropped_rollbacks += 1;
        return;
    }
    // F-01: scope cycle truncation strictly to the same `shard_path` so two shards
    // sharing a per-shard hash never silently drop each other's edits.
    if !rec.new_hash.is_empty()
        && let Some(pos) = out
            .iter()
            .rposition(|p| p.shard_path == rec.shard_path && p.base_hash == rec.new_hash)
        && out[pos..].iter().all(|p| p.shard_path == rec.shard_path)
    {
        out.truncate(pos);
        stats.dropped_roundtrips += 1;
        return;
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
        let key = action_coalesce_key(&rec.action).unwrap_or("param");
        *prev = rec.clone();
        prev.base_hash = keep_base.clone();
        prev.contracts_before = keep_contracts_before;
        // Keep diff_snippet consistent with the coalesced `base_hash -> new_hash` transition.
        prev.diff_snippet = format!(
            "- {key} (hash={keep_base})\n+ {} (hash={})",
            prev.action, prev.new_hash
        );
        stats.squashed_edits += 1;
        return;
    }
    out.push(rec.clone());
}

/// Stream-compact an append-only `.jsonl` trajectory file into a clean SFT `.jsonl` file (F-03).
pub fn compact_jsonl_file(in_path: &Path, out_path: &Path) -> Result<CompactionStats, String> {
    let file = std::fs::File::open(in_path)
        .map_err(|e| format!("open trajectories `{}`: {e}", in_path.display()))?;
    let reader = BufReader::new(file);
    let mut out: Vec<TrainingTrajectory> = Vec::new();
    let mut stats = CompactionStats::default();
    for line in reader.lines() {
        let line = line.map_err(|e| format!("read trajectory line: {e}"))?;
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        stats.input_records += 1;
        let rec: TrainingTrajectory =
            serde_json::from_str(trimmed).map_err(|e| format!("parse trajectory line: {e}"))?;
        fold_trajectory_record(&rec, &mut out, &mut stats);
    }
    stats.output_records = out.len();

    if let Some(parent) = out_path.parent()
        && !parent.as_os_str().is_empty()
    {
        std::fs::create_dir_all(parent)
            .map_err(|e| format!("create dir `{}`: {e}", parent.display()))?;
    }
    let nonce = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let tmp_name = format!(
        ".{}.{}.{nonce}.tmp",
        out_path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("trajectories"),
        std::process::id(),
    );
    let tmp_path = out_path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."))
        .join(tmp_name);
    let tmp_file = std::fs::File::create(&tmp_path)
        .map_err(|e| format!("create temp trajectories `{}`: {e}", tmp_path.display()))?;
    {
        let mut writer = BufWriter::new(tmp_file);
        for rec in &out {
            let line = serde_json::to_string(rec).map_err(|e| e.to_string())?;
            writeln!(writer, "{line}").map_err(|e| format!("write compacted line: {e}"))?;
        }
        writer
            .flush()
            .map_err(|e| format!("flush compacted trajectories: {e}"))?;
        writer
            .get_ref()
            .sync_all()
            .map_err(|e| format!("sync compacted trajectories: {e}"))?;
    }
    std::fs::rename(&tmp_path, out_path).map_err(|e| {
        format!(
            "rename compacted trajectories `{}`: {e}",
            out_path.display()
        )
    })?;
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

        // Cross-shard hash collision must NOT drop unrelated shard edits (F-03).
        let a = sample("U1", "patch_param U1.w=1", "h0", "h1", false, true);
        let mut b = sample("R1", "patch_param R1.w=2", "h0", "h1", false, true);
        b.shard_path = "other.oxpcb".into();
        let mut b_rev = sample("R1", "patch_param R1.w=0", "h1", "h0", false, true);
        b_rev.shard_path = "other.oxpcb".into();
        let (cross_compacted, cross_stats) = compact_trajectories_with_stats(&[a, b, b_rev]);
        assert_eq!(cross_compacted.len(), 1);
        assert_eq!(cross_compacted[0].shard_path, "buck.oxpcb");
        assert_eq!(cross_stats.dropped_roundtrips, 1);
    }
}
