//! Crash-safe periodic autosave journal for dirty documents.
//!
//! Writes sidecar recovery snapshots atomically (`temp + sync_all + rename`)
//! so a crash, SIGKILL, or power loss mid-write never corrupts either the
//! user's original file or the previous valid recovery snapshot.

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};

/// Metadata stored alongside each sidecar recovery payload.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RecoveryEntry {
    pub doc_id: String,
    pub original_path: Option<PathBuf>,
    pub payload_path: PathBuf,
    pub timestamp_unix_s: u64,
}

/// Manages atomic sidecar recovery files in a dedicated directory.
#[derive(Debug, Clone)]
pub struct AutosaveJournal {
    dir: PathBuf,
}

impl AutosaveJournal {
    pub fn new(dir: PathBuf) -> Self {
        Self { dir }
    }

    /// Default per-user recovery directory under `$XDG_STATE_HOME/oxide/autosave`.
    pub fn default_dir() -> PathBuf {
        if let Ok(state) = std::env::var("XDG_STATE_HOME")
            && !state.trim().is_empty()
        {
            return PathBuf::from(state).join("oxide").join("autosave");
        }
        if let Ok(home) = std::env::var("HOME")
            && !home.trim().is_empty()
        {
            return PathBuf::from(home)
                .join(".local")
                .join("state")
                .join("oxide")
                .join("autosave");
        }
        std::env::temp_dir().join("oxide-autosave")
    }

    pub fn dir(&self) -> &Path {
        &self.dir
    }

    fn meta_path(&self, doc_id: &str) -> PathBuf {
        self.dir.join(format!("{doc_id}.recovery.json"))
    }

    fn payload_path(&self, doc_id: &str) -> PathBuf {
        self.dir.join(format!("{doc_id}.recovery.bin"))
    }

    /// Atomically write `payload` and its metadata sidecar for `doc_id`.
    pub fn save_snapshot(
        &self,
        doc_id: &str,
        original_path: Option<PathBuf>,
        payload: &[u8],
    ) -> Result<RecoveryEntry> {
        fs::create_dir_all(&self.dir)
            .with_context(|| format!("create autosave dir {}", self.dir.display()))?;
        let payload_path = self.payload_path(doc_id);
        atomic_write(&payload_path, payload)?;

        let timestamp_unix_s = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        let entry = RecoveryEntry {
            doc_id: doc_id.to_string(),
            original_path,
            payload_path,
            timestamp_unix_s,
        };
        let meta_bytes = serde_json::to_vec(&entry).context("serialize recovery entry")?;
        atomic_write(&self.meta_path(doc_id), &meta_bytes)?;
        Ok(entry)
    }

    /// List all pending recovery entries left after an unclean exit.
    pub fn list_pending(&self) -> Vec<RecoveryEntry> {
        let Ok(rd) = fs::read_dir(&self.dir) else {
            return Vec::new();
        };
        let mut entries = Vec::new();
        for item in rd.flatten() {
            let path = item.path();
            if path
                .file_name()
                .and_then(|s| s.to_str())
                .is_some_and(|n| n.ends_with(".recovery.json"))
                && let Ok(bytes) = fs::read(&path)
                && let Ok(entry) = serde_json::from_slice::<RecoveryEntry>(&bytes)
                && entry.payload_path.exists()
            {
                entries.push(entry);
            }
        }
        entries.sort_by_key(|e| std::cmp::Reverse(e.timestamp_unix_s));
        entries
    }

    /// Remove the sidecar recovery snapshot after an explicit successful save or discard.
    pub fn clear(&self, doc_id: &str) {
        let _ = fs::remove_file(self.meta_path(doc_id));
        let _ = fs::remove_file(self.payload_path(doc_id));
    }
}

/// Write `bytes` to `target` via sibling temp file + `sync_all` + atomic `rename`.
pub fn atomic_write(target: &Path, bytes: &[u8]) -> Result<()> {
    let parent = target.parent().unwrap_or_else(|| Path::new("."));
    let tmp = parent.join(format!(
        ".{}.tmp-{}",
        target
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("oxide"),
        std::process::id()
    ));
    let mut f =
        fs::File::create(&tmp).with_context(|| format!("create temp file {}", tmp.display()))?;
    f.write_all(bytes)
        .with_context(|| format!("write temp file {}", tmp.display()))?;
    f.sync_all()
        .with_context(|| format!("fsync temp file {}", tmp.display()))?;
    drop(f);
    fs::rename(&tmp, target)
        .with_context(|| format!("rename {} -> {}", tmp.display(), target.display()))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn autosave_round_trip_and_clear() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let journal = AutosaveJournal::new(tmp.path().join("autosave"));
        assert!(journal.list_pending().is_empty());

        let entry = journal
            .save_snapshot("doc-1", Some(PathBuf::from("board.oxpcb")), b"OXPCB_DATA")
            .expect("save snapshot");
        let pending = journal.list_pending();
        assert_eq!(pending.len(), 1);
        assert_eq!(pending[0].doc_id, entry.doc_id);
        assert_eq!(fs::read(&pending[0].payload_path).unwrap(), b"OXPCB_DATA");

        journal.clear("doc-1");
        assert!(journal.list_pending().is_empty());
    }

    #[test]
    fn atomic_write_overwrites_cleanly() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let target = tmp.path().join("design.oxpcb");
        atomic_write(&target, b"v1").expect("write v1");
        atomic_write(&target, b"v2-longer").expect("write v2");
        assert_eq!(fs::read(&target).unwrap(), b"v2-longer");
    }
}
