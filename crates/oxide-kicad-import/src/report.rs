//! Per-file import report — the companion's honesty surface.
//!
//! Task 3 of the Phase 6 plan: *dropped features must be LISTED, never
//! silent*. Every reader accumulates three tallies per file:
//!
//! - **converted** — the feature parsed and is fully present in the `.ox*`
//!   (AEDA v2.0) projection or the in-memory model;
//! - **degraded** — the feature parsed but is represented lossily (an arc
//!   flattened to a chord, a multi-layer zone collapsed to its first layer,
//!   a stackup over the 128/16 ceiling, a file version outside the pinned
//!   range); the reason travels with the count;
//! - **dropped** — the feature parsed and counted but has no `.ox*` home yet
//!   (pad teardrop settings, filled-polygon geometry, 3D model paths); the
//!   reason says where it will land (e.g. Phase 5 pour work).
//!
//! Machine-readable via [`FileReport::to_json`] (serde), human-readable via
//! [`FileReport::to_text`].

use std::collections::BTreeMap;

use serde::Serialize;

/// Which KiCad file family a [`FileReport`] describes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum SourceKind {
    Sch,
    Pcb,
    Pro,
}

impl SourceKind {
    pub fn as_str(self) -> &'static str {
        match self {
            SourceKind::Sch => "sch",
            SourceKind::Pcb => "pcb",
            SourceKind::Pro => "pro",
        }
    }
}

/// A feature that converted fully: its name and how many items carried it.
#[derive(Debug, Clone, Serialize)]
pub struct Tally {
    pub feature: String,
    pub count: usize,
}

/// A feature that parsed but is represented lossily, with the reason.
#[derive(Debug, Clone, Serialize)]
pub struct DegradedTally {
    pub feature: String,
    pub count: usize,
    pub reason: String,
}

/// A feature that parsed but has no `.ox*` home yet, with the reason.
#[derive(Debug, Clone, Serialize)]
pub struct DroppedTally {
    pub feature: String,
    pub count: usize,
    pub reason: String,
}

/// One file's converted / degraded / dropped summary.
#[derive(Debug, Clone, Serialize)]
pub struct FileReport {
    /// Source path as given to the reader.
    pub source: String,
    pub kind: SourceKind,
    /// The `(version N)` s-expression version the file declared, if any.
    pub file_version: Option<u32>,
    /// Era note for `file_version` (accepted baseline / pinned / legacy /
    /// future). `None` when the file declared no version.
    pub version_era: Option<String>,
    /// `(generator "…")` — e.g. `pcbnew`, `eeschema`, or `oxide-eda`.
    pub generator: String,
    /// `(generator_version "…")` — e.g. `9.0`, `9.99`, `10.0`.
    pub generator_version: String,
    /// `(title_block (title "…"))` when present.
    pub title: Option<String>,
    pub converted: Vec<Tally>,
    pub degraded: Vec<DegradedTally>,
    pub dropped: Vec<DroppedTally>,
}

impl FileReport {
    pub fn new(source: impl Into<String>, kind: SourceKind) -> Self {
        Self {
            source: source.into(),
            kind,
            file_version: None,
            version_era: None,
            generator: String::new(),
            generator_version: String::new(),
            title: None,
            converted: Vec::new(),
            degraded: Vec::new(),
            dropped: Vec::new(),
        }
    }

    /// Record `count` items of `feature` as fully converted.
    pub fn add_converted(&mut self, feature: &str, count: usize) {
        if count == 0 {
            return;
        }
        self.converted.push(Tally {
            feature: feature.to_string(),
            count,
        });
    }

    /// Record `count` items of `feature` as parsed-but-lossy, with `reason`.
    pub fn add_degraded(&mut self, feature: &str, reason: impl Into<String>, count: usize) {
        if count == 0 {
            return;
        }
        self.degraded.push(DegradedTally {
            feature: feature.to_string(),
            count,
            reason: reason.into(),
        });
    }

    /// Record `count` items of `feature` as parsed-but-unhomed, with `reason`.
    pub fn add_dropped(&mut self, feature: &str, reason: impl Into<String>, count: usize) {
        if count == 0 {
            return;
        }
        self.dropped.push(DroppedTally {
            feature: feature.to_string(),
            count,
            reason: reason.into(),
        });
    }

    /// Total converted count for `feature` (0 when absent) — tests and the
    /// CLI assert against these.
    pub fn converted_count(&self, feature: &str) -> usize {
        self.converted
            .iter()
            .find(|t| t.feature == feature)
            .map_or(0, |t| t.count)
    }

    /// Total dropped count for `feature` (0 when absent).
    pub fn dropped_count(&self, feature: &str) -> usize {
        self.dropped
            .iter()
            .find(|t| t.feature == feature)
            .map_or(0, |t| t.count)
    }

    /// Total degraded count for `feature` (0 when absent).
    pub fn degraded_count(&self, feature: &str) -> usize {
        self.degraded
            .iter()
            .find(|t| t.feature == feature)
            .map_or(0, |t| t.count)
    }

    /// Machine-readable summary (pretty JSON).
    pub fn to_json(&self) -> String {
        serde_json::to_string_pretty(self).unwrap_or_else(|_| "{\"error\": \"serialize\"}".into())
    }

    /// Human-readable summary — the shape a migration log prints.
    pub fn to_text(&self) -> String {
        let mut out = String::new();
        out.push_str(&format!("── {} ──\n", self.source));
        match self.file_version {
            Some(v) => out.push_str(&format!(
                "kind: {} · file version: {}{}\n",
                self.kind.as_str(),
                v,
                self.version_era
                    .as_deref()
                    .map_or_else(String::new, |e| format!(" ({e})"))
            )),
            None => out.push_str(&format!(
                "kind: {} · file version: (none)\n",
                self.kind.as_str()
            )),
        }
        if !self.generator.is_empty() {
            out.push_str(&format!(
                "generator: {}{}\n",
                self.generator,
                if self.generator_version.is_empty() {
                    String::new()
                } else {
                    format!(" {}", self.generator_version)
                }
            ));
        }
        if let Some(title) = &self.title {
            out.push_str(&format!("title: {title}\n"));
        }
        let converted: Vec<String> = self
            .converted
            .iter()
            .map(|t| format!("{} × {}", t.feature, t.count))
            .collect();
        Self::section(&mut out, "converted", &converted);
        Self::section(
            &mut out,
            "degraded",
            &self
                .degraded
                .iter()
                .map(|t| format!("{} × {} — {}", t.feature, t.count, t.reason))
                .collect::<Vec<_>>(),
        );
        Self::section(
            &mut out,
            "dropped",
            &self
                .dropped
                .iter()
                .map(|t| format!("{} × {} — {}", t.feature, t.count, t.reason))
                .collect::<Vec<_>>(),
        );
        out
    }

    fn section(out: &mut String, name: &str, lines: &[String]) {
        if lines.is_empty() {
            out.push_str(&format!("{name}: (none)\n"));
            return;
        }
        out.push_str(&format!("{name}:\n"));
        for line in lines {
            out.push_str(&format!("    {line}\n"));
        }
    }
}

/// Every file report of one import run — machine- and human-readable.
#[derive(Debug, Clone, Serialize)]
pub struct ImportReport {
    pub files: Vec<FileReport>,
}

impl ImportReport {
    pub fn new() -> Self {
        Self { files: Vec::new() }
    }

    pub fn push(&mut self, report: FileReport) {
        self.files.push(report);
    }

    /// Look up one file report by source path.
    pub fn find(&self, source: &str) -> Option<&FileReport> {
        self.files.iter().find(|f| f.source == source)
    }

    /// Machine-readable summary (pretty JSON array of file reports).
    pub fn to_json(&self) -> String {
        serde_json::to_string_pretty(self).unwrap_or_else(|_| "[]".into())
    }

    /// Human-readable summary — all file reports, consecutively.
    pub fn to_text(&self) -> String {
        self.files
            .iter()
            .map(FileReport::to_text)
            .collect::<Vec<_>>()
            .join("\n")
    }
}

impl Default for ImportReport {
    fn default() -> Self {
        Self::new()
    }
}

/// Internal helper: accumulate dropped counts per feature name across a
/// parse, so unknown item kinds collect into one tallied line.
pub(crate) struct DropCounter {
    counts: BTreeMap<String, usize>,
}

impl DropCounter {
    pub(crate) fn new() -> Self {
        Self {
            counts: BTreeMap::new(),
        }
    }

    pub(crate) fn bump(&mut self, feature: &str) {
        *self.counts.entry(feature.to_string()).or_default() += 1;
    }

    /// Drain into `report` under one shared reason.
    pub(crate) fn flush(self, report: &mut FileReport, reason: impl Into<String>) {
        let reason = reason.into();
        for (feature, count) in self.counts {
            report.add_dropped(&feature, reason.clone(), count);
        }
    }
}