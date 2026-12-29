use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::fs::OpenOptions;
use std::io::{BufRead, BufReader, Write};
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::model::AedaError;

/// Per-shard Merkle content hash & SID dependency ledger stored at `.oxide/eda/ledger.json`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ShardLedger {
    pub schema_version: u32,
    pub shard_hashes: BTreeMap<String, String>,
    pub sid_edges: BTreeMap<String, Vec<String>>,
}

/// Atomically persist a [`ShardLedger`] to JSON.
pub fn save_shard_ledger(path: &Path, ledger: &ShardLedger) -> Result<(), AedaError> {
    let bytes = serde_json::to_vec_pretty(ledger)
        .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;
    oxide_types::atomic_io::atomic_write(path, &bytes)?;
    Ok(())
}

/// Load a [`ShardLedger`] from disk (returns empty default if missing).
pub fn load_shard_ledger(path: &Path) -> Result<ShardLedger, AedaError> {
    if !path.exists() {
        return Ok(ShardLedger::default());
    }
    let bytes = std::fs::read(path)?;
    let ledger: ShardLedger = serde_json::from_slice(&bytes)
        .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;
    Ok(ledger)
}

/// One append-only provenance event in the `.jsonl` hardware audit ledger.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProvenanceEvent {
    pub timestamp: String,
    pub event_id: String,
    pub actor: String,
    pub action_type: String,
    pub rationale: String,
    pub requirement_id: Option<String>,
    pub base_root: String,
    pub new_root: String,
    pub delta: String,
    pub validation_status: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub datasheet_sha256: Option<String>,
    #[serde(default)]
    pub override_flag: bool,
}

/// Append a [`ProvenanceEvent`] atomically as a single JSON line to `ledger_path`.
pub fn append_ledger_event(ledger_path: &Path, event: &ProvenanceEvent) -> Result<(), AedaError> {
    if let Some(parent) = ledger_path.parent()
        && !parent.as_os_str().is_empty()
    {
        std::fs::create_dir_all(parent)?;
    }
    let mut file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(ledger_path)?;
    let line = serde_json::to_string(event)
        .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;
    writeln!(file, "{line}")?;
    Ok(())
}

/// Read all provenance events from a `.jsonl` ledger file.
pub fn read_ledger_events(ledger_path: &Path) -> Result<Vec<ProvenanceEvent>, AedaError> {
    if !ledger_path.exists() {
        return Ok(Vec::new());
    }
    let file = std::fs::File::open(ledger_path)?;
    let reader = BufReader::new(file);
    let mut out = Vec::new();
    for line in reader.lines() {
        let line = line?;
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let ev: ProvenanceEvent = serde_json::from_str(trimmed)
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;
        out.push(ev);
    }
    Ok(out)
}

/// Render a human-readable `DESIGN_LOG.md` table from `.jsonl` provenance events.
pub fn render_design_log_md(events: &[ProvenanceEvent]) -> String {
    let mut out = String::from("# DESIGN_LOG — Hardware Provenance Ledger\n\n");
    out.push_str("| Timestamp | Actor | Action | Root Transition | Status | Rationale |\n");
    out.push_str("|---|---|---|---|---|---|\n");
    for ev in events {
        let override_badge = if ev.override_flag { " [OVERRIDE]" } else { "" };
        let _ = writeln!(
            out,
            "| {} | {} | {} | `{}` → `{}` | {}{} | {} |",
            ev.timestamp,
            ev.actor,
            ev.action_type,
            ev.base_root,
            ev.new_root,
            ev.validation_status,
            override_badge,
            ev.rationale.replace('|', "\\|")
        );
    }
    out
}
