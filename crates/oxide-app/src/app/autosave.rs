//! Crash-safe autosave journal (P1).
//!
//! Every [`AUTOSAVE_INTERVAL_SECS`] the app snapshots each dirty
//! document's serialised bytes into a sidecar recovery directory
//! (`$XDG_STATE_HOME/oxide-eda/recovery`, overridable with
//! `OXIDE_RECOVERY_DIR` for tests/embedders). Writes go through
//! `oxide_types::atomic_io::atomic_write` (temp + fsync + rename), so a
//! crash mid-snapshot can never truncate a previous good snapshot.
//!
//! On startup any snapshot still present means the previous run exited
//! without a clean save of that file; [`list_recoveries`] surfaces them
//! for the Recover / Discard banner. An explicit successful Save (or
//! Save As) discards the snapshot for that source path — see
//! `handlers/document_files/save.rs`.
//!
//! Recovery never overwrites a foreign-format source (`.kicad_pcb`,
//! `.PcbDoc`, `.kicad_sch`, `.SchDoc`): the payload is native
//! `.oxpcb`/`.oxsch` text, so for foreign sources it lands at
//! `<stem>.recovered.<native-ext>` next to the original instead.

use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use anyhow::{Context, Result};

/// Autosave cadence wired into the app subscription (`time::every`).
pub const AUTOSAVE_INTERVAL_SECS: u64 = 60;

const HEADER_MAGIC: &str = "OXIDE-AUTOSAVE-v1\n";
const HEADER_SEP: &str = "---\n";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SnapshotKind {
    Schematic,
    Pcb,
}

impl SnapshotKind {
    fn as_str(self) -> &'static str {
        match self {
            SnapshotKind::Schematic => "sch",
            SnapshotKind::Pcb => "pcb",
        }
    }
    fn parse(s: &str) -> Option<Self> {
        match s {
            "sch" => Some(SnapshotKind::Schematic),
            "pcb" => Some(SnapshotKind::Pcb),
            _ => None,
        }
    }
    /// Native extension a recovered payload is written with.
    fn native_ext(self) -> &'static str {
        match self {
            SnapshotKind::Schematic => "oxsch",
            SnapshotKind::Pcb => "oxpcb",
        }
    }
    /// Extensions that may be overwritten in place by recovery.
    fn is_native_source(self, ext: &str) -> bool {
        match self {
            SnapshotKind::Schematic => matches!(ext, "oxsch" | "snxsch" | "aeda" | "docsch"),
            SnapshotKind::Pcb => matches!(ext, "oxpcb" | "snxpcb"),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecoveryRecord {
    pub snapshot_path: PathBuf,
    pub source_path: PathBuf,
    pub kind: SnapshotKind,
    pub saved_unix_secs: u64,
}

/// Sidecar recovery directory. `OXIDE_RECOVERY_DIR` wins (tests, embeds);
/// otherwise `$XDG_STATE_HOME/oxide-eda/recovery`, falling back to
/// `~/.local/state/oxide-eda/recovery` and finally the system temp dir.
pub fn recovery_dir() -> PathBuf {
    if let Ok(dir) = std::env::var("OXIDE_RECOVERY_DIR")
        && !dir.is_empty()
    {
        return PathBuf::from(dir);
    }
    if let Ok(state) = std::env::var("XDG_STATE_HOME")
        && !state.is_empty()
    {
        return PathBuf::from(state).join("oxide-eda").join("recovery");
    }
    if let Ok(home) = std::env::var("HOME")
        && !home.is_empty()
    {
        return PathBuf::from(home).join(".local/state/oxide-eda/recovery");
    }
    std::env::temp_dir().join("oxide-eda-recovery")
}

fn snapshot_path(dir: &Path, source: &Path) -> PathBuf {
    use std::hash::{Hash, Hasher};
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    source.to_string_lossy().hash(&mut hasher);
    let stem = source
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "document".to_string());
    dir.join(format!("{stem}-{:016x}.autosave", hasher.finish()))
}

fn now_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

/// Atomically snapshot `payload` (already-serialised document bytes) as
/// the recovery copy for `source`. Returns the snapshot path.
pub fn write_snapshot(
    dir: &Path,
    source: &Path,
    kind: SnapshotKind,
    payload: &[u8],
) -> Result<PathBuf> {
    std::fs::create_dir_all(dir)
        .with_context(|| format!("create recovery dir {}", dir.display()))?;
    let mut bytes = format!(
        "{HEADER_MAGIC}kind={}\nsource={}\nsaved={}\n{HEADER_SEP}",
        kind.as_str(),
        source.display(),
        now_secs()
    )
    .into_bytes();
    bytes.extend_from_slice(payload);
    let path = snapshot_path(dir, source);
    oxide_types::atomic_io::atomic_write(&path, &bytes)
        .with_context(|| format!("write autosave snapshot {}", path.display()))?;
    Ok(path)
}

/// Drop the snapshot for `source` (explicit Save succeeded). Missing
/// snapshot is fine.
pub fn discard_snapshot(dir: &Path, source: &Path) {
    let path = snapshot_path(dir, source);
    if path.exists() {
        let _removed = std::fs::remove_file(&path).ok();
    }
}

fn parse_snapshot(bytes: &[u8]) -> Option<(SnapshotKind, PathBuf, u64, &[u8])> {
    let text = std::str::from_utf8(bytes).ok()?;
    let rest = text.strip_prefix(HEADER_MAGIC)?;
    let (header, payload) = rest.split_once(HEADER_SEP)?;
    let mut kind = None;
    let mut source = None;
    let mut saved = 0u64;
    for line in header.lines() {
        if let Some(v) = line.strip_prefix("kind=") {
            kind = SnapshotKind::parse(v.trim());
        } else if let Some(v) = line.strip_prefix("source=") {
            source = Some(PathBuf::from(v.trim()));
        } else if let Some(v) = line.strip_prefix("saved=") {
            saved = v.trim().parse().unwrap_or(0);
        }
    }
    Some((kind?, source?, saved, payload.as_bytes()))
}

/// List every valid recovery snapshot in `dir`. Corrupt/foreign files
/// are skipped rather than surfaced — a half-written snapshot must never
/// be offered as recoverable work.
pub fn list_recoveries(dir: &Path) -> Vec<RecoveryRecord> {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for entry in entries.flatten() {
        let path = entry.path();
        if path.extension().and_then(|e| e.to_str()) != Some("autosave") {
            continue;
        }
        let Ok(bytes) = std::fs::read(&path) else {
            continue;
        };
        if let Some((kind, source_path, saved_unix_secs, _)) = parse_snapshot(&bytes) {
            out.push(RecoveryRecord {
                snapshot_path: path,
                source_path,
                kind,
                saved_unix_secs,
            });
        }
    }
    out.sort_by(|a, b| a.source_path.cmp(&b.source_path));
    out
}

/// Where a recovered payload lands: in place for native sources,
/// `<stem>.recovered.<native-ext>` for foreign ones (never clobber the
/// foreign original with native text).
pub fn recovery_target(record: &RecoveryRecord) -> PathBuf {
    let ext = record
        .source_path
        .extension()
        .map(|e| e.to_string_lossy().to_ascii_lowercase())
        .unwrap_or_default();
    if record.kind.is_native_source(&ext) {
        return record.source_path.clone();
    }
    record
        .source_path
        .with_extension(format!("recovered.{}", record.kind.native_ext()))
}

/// Write the snapshot payload to [`recovery_target`] atomically, then
/// discard the snapshot. Returns the path written.
pub fn recover(record: &RecoveryRecord) -> Result<PathBuf> {
    let bytes = std::fs::read(&record.snapshot_path)
        .with_context(|| format!("read snapshot {}", record.snapshot_path.display()))?;
    let (_, _, _, payload) =
        parse_snapshot(&bytes).context("snapshot header corrupt — refusing to recover")?;
    let target = recovery_target(record);
    oxide_types::atomic_io::atomic_write(&target, payload)
        .with_context(|| format!("write recovered document {}", target.display()))?;
    discard_record(record);
    Ok(target)
}

/// Discard one recovery record's snapshot file.
pub fn discard_record(record: &RecoveryRecord) {
    let _removed = std::fs::remove_file(&record.snapshot_path).ok();
}

impl crate::app::Oxide {
    /// Drop the autosave snapshot for `source` after an explicit
    /// successful Save / Save As. Missing snapshot is fine.
    pub(crate) fn discard_autosave_for(&self, source: &Path) {
        discard_snapshot(&recovery_dir(), source);
    }

    /// 60 s tick: snapshot every dirty schematic/PCB document.
    /// Serialisation happens under the engine borrows; the (atomic)
    /// disk writes happen after, so a slow disk never stalls input.
    pub(crate) fn handle_autosave_tick(&mut self) {
        let dirty: Vec<PathBuf> = self.document_state.dirty_paths.iter().cloned().collect();
        if dirty.is_empty() {
            return;
        }
        let dir = recovery_dir();
        let mut payloads: Vec<(PathBuf, SnapshotKind, Vec<u8>)> = Vec::new();
        for path in &dirty {
            if let Some(engine) = self.document_state.engines.get(path) {
                match oxide_types::format::SnxSchematic::new(engine.document().clone())
                    .write_string()
                {
                    Ok(text) => {
                        payloads.push((path.clone(), SnapshotKind::Schematic, text.into_bytes()))
                    }
                    Err(e) => {
                        crate::diagnostics::log_error(
                            "Autosave: schematic serialise failed",
                            &anyhow::Error::msg(e.to_string()),
                        );
                    }
                }
            } else if let Some(engine) = self.document_state.pcb_engines.get(path) {
                match oxide_types::format::SnxPcb::new(engine.board().clone()).write_string() {
                    Ok(text) => payloads.push((path.clone(), SnapshotKind::Pcb, text.into_bytes())),
                    Err(e) => {
                        crate::diagnostics::log_error(
                            "Autosave: PCB serialise failed",
                            &anyhow::Error::msg(e.to_string()),
                        );
                    }
                }
            }
        }
        for (source, kind, bytes) in &payloads {
            if let Err(e) = write_snapshot(&dir, source, *kind, bytes) {
                crate::diagnostics::log_error("Autosave snapshot failed", &e);
            }
        }
        if !payloads.is_empty() {
            crate::diagnostics::log_info(format!(
                "[autosave] snapshotted {} dirty document(s) into {}",
                payloads.len(),
                dir.display()
            ));
        }
    }

    pub(crate) fn handle_autosave_recover(&mut self, snapshot: &Path) {
        let Some(idx) = self
            .document_state
            .pending_recoveries
            .iter()
            .position(|r| r.snapshot_path == snapshot)
        else {
            return;
        };
        let record = self.document_state.pending_recoveries.remove(idx);
        match recover(&record) {
            Ok(target) => crate::diagnostics::log_info(format!(
                "[autosave] recovered unsaved work to {} (reopen it to continue editing)",
                target.display()
            )),
            Err(e) => crate::diagnostics::log_error("Autosave recovery failed", &e),
        }
    }

    pub(crate) fn handle_autosave_discard(&mut self, snapshot: &Path) {
        let before = self.document_state.pending_recoveries.len();
        self.document_state
            .pending_recoveries
            .retain(|r| r.snapshot_path != snapshot);
        if self.document_state.pending_recoveries.len() != before {
            let _removed = std::fs::remove_file(snapshot).ok();
        }
    }

    /// Recover / Discard banner shown under the chrome while startup
    /// snapshots are pending. Empty (zero-height) when none.
    pub(crate) fn view_recovery_banner(&self) -> iced::Element<'_, crate::app::Message> {
        use iced::widget::{button, row, text};
        let Some(first) = self.document_state.pending_recoveries.first() else {
            return iced::widget::Space::new().height(0).into();
        };
        let tokens = &self.document_state.panel_ctx.tokens;
        let text_c = crate::styles::ti(tokens.text);
        let mut rows = iced::widget::column![].spacing(6);
        for record in &self.document_state.pending_recoveries {
            let kind = match record.kind {
                SnapshotKind::Schematic => "schematic",
                SnapshotKind::Pcb => "PCB",
            };
            rows = rows.push(
                row![
                    text(format!(
                        "Recovered autosave: unsaved {kind} work for {} was found from an earlier session.",
                        record.source_path.display()
                    ))
                    .size(12)
                    .color(text_c),
                    iced::widget::Space::new().width(12),
                    button(text("Recover").size(12))
                        .padding([4, 12])
                        .on_press(crate::app::Message::Ui(crate::app::UiMsg::AutosaveRecover(
                            record.snapshot_path.clone(),
                        ))),
                    iced::widget::Space::new().width(8),
                    button(text("Discard").size(12))
                        .padding([4, 12])
                        .on_press(crate::app::Message::Ui(crate::app::UiMsg::AutosaveDiscard(
                            record.snapshot_path.clone(),
                        ))),
                ]
                .align_y(iced::Alignment::Center),
            );
        }
        let _ = first;
        iced::widget::container(rows)
            .padding([6, 12])
            .width(iced::Length::Fill)
            .style(move |_: &iced::Theme| iced::widget::container::Style {
                background: Some(crate::styles::ti(tokens.panel_bg).into()),
                border: iced::Border {
                    color: crate::styles::ti(tokens.border),
                    width: 1.0,
                    ..iced::Border::default()
                },
                ..iced::widget::container::Style::default()
            })
            .into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "oxide-autosave-test-{}-{tag}-{}",
            std::process::id(),
            now_secs()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn snapshot_roundtrip_and_discard() {
        let dir = scratch("roundtrip");
        let source = dir.join("board.kicad_pcb");
        write_snapshot(&dir, &source, SnapshotKind::Pcb, b"(kicad_pcb v9)").unwrap();

        let found = list_recoveries(&dir);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].source_path, source);
        assert_eq!(found[0].kind, SnapshotKind::Pcb);

        // Foreign source: recovery must NOT overwrite the .kicad_pcb.
        let target = recover(&found[0]).unwrap();
        assert_eq!(target, dir.join("board.recovered.oxpcb"));
        assert_eq!(std::fs::read(&target).unwrap(), b"(kicad_pcb v9)");
        assert!(!source.exists(), "foreign original untouched");
        assert!(list_recoveries(&dir).is_empty(), "snapshot consumed");

        // Native source recovers in place; explicit save discards.
        write_snapshot(&dir, &source, SnapshotKind::Pcb, b"v2").unwrap();
        discard_snapshot(&dir, &source);
        assert!(list_recoveries(&dir).is_empty());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn corrupt_snapshot_is_never_offered() {
        let dir = scratch("corrupt");
        std::fs::write(dir.join("junk-1.autosave"), b"not a snapshot").unwrap();
        std::fs::write(dir.join("notes.txt"), b"ignore me").unwrap();
        assert!(list_recoveries(&dir).is_empty());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn native_source_recovers_in_place() {
        let dir = scratch("native");
        let source = dir.join("sheet.oxsch");
        write_snapshot(&dir, &source, SnapshotKind::Schematic, b"(sheet)").unwrap();
        let found = list_recoveries(&dir);
        let target = recover(&found[0]).unwrap();
        assert_eq!(target, source);
        assert_eq!(std::fs::read(&source).unwrap(), b"(sheet)");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
