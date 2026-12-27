//! `oxide-kicad-import` — the one-way KiCad read-path companion (Phase 6).
//!
//! Kelvin (reference/kelvin) reads/writes KiCad under GPL; Oxide stays
//! Apache-2.0 clean via this companion: it reads the KiCad file family
//! **one way only** — `.kicad_sch` / `.kicad_pcb` / `.kicad_pro` in,
//! [`.ox*`](https://github.com/alplabai/oxide) (AEDA v2.0) schema out, with
//! a per-file honesty report. Nothing in the Apache-2.0 closure links it;
//! the crate itself is GPL-3.0-or-later (docs/LICENSING.md).
//!
//! # Pinned versions (the Phase 6 SPIKE decision)
//!
//! - **KiCad 10.0.9** — the installed artifact users run, and the version
//!   Kelvin's reference behaviour tracks. The source mirror
//!   (`reference/kicad-source-mirror`) sits at 11.0.0-rc1 + 184 commits of
//!   11-dev; pinning the mirror would chase a moving target. The phase title
//!   says KiCad 10, and 10.0.9 is the last stable 10.0.x.
//! - **s-expression versions** — what 10.0.9 writes: `.kicad_pcb`
//!   [`PINNED_SEXPR_PCB`] = `20260206`, `.kicad_sch` [`PINNED_SEXPR_SCH`] =
//!   `20260306`. The *accepted baseline* is the KiCad 9.0 pair
//!   ([`MIN_SEXPR_PCB`] = `20241229`, [`MIN_SEXPR_SCH`] = `20250114`) — the
//!   era of KiCad's 18-board demo corpus, so corpus fixtures import without
//!   a legacy flag. Files below the baseline read best-effort (degraded);
//!   files above the pinned pair read forward-compatibly (degraded, noted).
//!
//! # Import-only
//!
//! There is no write-back: `.ox*` → `.kicad_pcb` is **deferred to 2028**
//! (the reverse-export decision, README §Reverse-export). Tests and docs
//! make no round-trip claim beyond the AEDA projection itself.
//!
//! # Usage
//!
//! ```no_run
//! use std::path::Path;
//!
//! let pcb = oxide_kicad_import::import_pcb(Path::new("board.kicad_pcb")).unwrap();
//! println!("{}", pcb.report.to_text());
//! let oxpcb = pcb.to_oxpcb(); // canonical .oxpcb text
//! ```

use std::path::Path;

pub mod pcb;
pub mod pro;
pub mod report;
pub mod sch;
pub mod sexpr;

use report::ImportReport;

/// KiCad version this read path is pinned to (Phase 6 SPIKE, task 1).
pub const PINNED_KICAD_VERSION: &str = "10.0.9";

/// `.kicad_pcb` s-expression version written by KiCad 10.0.9.
pub const PINNED_SEXPR_PCB: u32 = 20260206;

/// `.kicad_sch` s-expression version written by KiCad 10.0.9.
pub const PINNED_SEXPR_SCH: u32 = 20260306;

/// Oldest accepted `.kicad_pcb` version — the KiCad 9.0 pair the demo
/// corpus was written with.
pub const MIN_SEXPR_PCB: u32 = 20241229;

/// Oldest accepted `.kicad_sch` version.
pub const MIN_SEXPR_SCH: u32 = 20250114;

/// Where a file's declared s-expression version sits relative to the pin.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VersionClass {
    /// Below the accepted baseline (KiCad ≤ 8 era) — best-effort read.
    Legacy,
    /// At the accepted baseline (KiCad 9.0 era) — corpus-importable.
    Baseline,
    /// At the pinned 10.0.9 version — the supported target.
    Pinned,
    /// Above the pinned version (11-dev files) — forward-compatible read.
    Future,
}

impl VersionClass {
    pub fn as_str(self) -> &'static str {
        match self {
            VersionClass::Legacy => "legacy — below accepted baseline",
            VersionClass::Baseline => "KiCad 9.0 era — accepted baseline",
            VersionClass::Pinned => "pinned 10.0.9 version",
            VersionClass::Future => "newer than pinned 10.0.9 baseline",
        }
    }
}

/// Classify a file's declared version against the pin.
pub fn classify_version(version: u32, min: u32, pinned: u32) -> VersionClass {
    if version < min {
        VersionClass::Legacy
    } else if version < pinned {
        VersionClass::Baseline
    } else if version == pinned {
        VersionClass::Pinned
    } else {
        VersionClass::Future
    }
}

/// Failure modes of the companion readers.
#[derive(Debug, thiserror::Error)]
pub enum KiCadImportError {
    #[error("io error reading {path}: {err}")]
    Io {
        path: String,
        #[source]
        err: std::io::Error,
    },
    #[error("{file}: s-expression parse error: {error}")]
    Sexpr {
        file: String,
        #[source]
        error: sexpr::SexprError,
    },
    #[error("{file}: JSON parse error: {detail}")]
    Json { file: String, detail: String },
    #[error("{file}: unexpected root form — expected {found:?}")]
    UnexpectedRoot { file: String, found: String },
}

/// Read a `.kicad_sch` — hierarchical sheets, labels, symbols, wires →
/// [`sch::SchRead`] (sheet model + `.oxsch` projection + report).
pub fn import_sch(path: &Path) -> Result<sch::SchRead, KiCadImportError> {
    sch::read_sch(path)
}

/// Read a `.kicad_pcb` — stackup, nets, footprints, tracks, vias, zones →
/// [`pcb::PcbRead`] (board model + `.oxpcb` projection + report).
pub fn import_pcb(path: &Path) -> Result<pcb::PcbRead, KiCadImportError> {
    pcb::read_pcb(path)
}

/// Read a `.kicad_pro` — net classes and assignment patterns →
/// [`pro::ProRead`].
pub fn import_pro(path: &Path) -> Result<pro::ProRead, KiCadImportError> {
    pro::read_pro(path)
}

/// A whole-project import: the `.kicad_pro` found in `dir` (net classes),
/// plus any sibling `.kicad_sch` / `.kicad_pcb`. The `Default` net class's
/// rule values seed the board's [`oxide_types::pcb::PcbSetup`] defaults —
/// KiCad keeps rule defaults in the project file, not the board.
pub struct ProjectImport {
    pub pro: Option<pro::ProRead>,
    pub sch: Option<sch::SchRead>,
    pub pcb: Option<pcb::PcbRead>,
    /// Every file report, in read order.
    pub report: ImportReport,
}

/// Import a KiCad project directory: `.kicad_pro` + sibling `.kicad_sch` +
/// sibling `.kicad_pcb` (whichever exist). Sibling selection prefers the
/// `.kicad_pro` stem (`multichannel_mixer.kicad_pro` →
/// `multichannel_mixer.kicad_sch`, not an arbitrary child sheet), falling
/// back to the first sorted match when no stem match exists.
pub fn import_project(dir: &Path) -> Result<ProjectImport, KiCadImportError> {
    let mut out = ProjectImport {
        pro: None,
        sch: None,
        pcb: None,
        report: ImportReport::new(),
    };
    let pro_path = find_sibling(dir, "kicad_pro");
    let stem = pro_path.as_deref().and_then(|p| p.file_stem()).map(|s| s.to_string_lossy().into_owned());
    if let Some(path) = &pro_path {
        let read = import_pro(path)?;
        out.report.push(read.report.clone());
        out.pro = Some(read);
    }
    if let Some(path) = pick_stem_sibling(dir, "kicad_sch", stem.as_deref()) {
        let read = import_sch(&path)?;
        out.report.push(read.report.clone());
        out.sch = Some(read);
    }
    if let Some(path) = pick_stem_sibling(dir, "kicad_pcb", stem.as_deref()) {
        let mut read = import_pcb(&path)?;
        if let Some(pro) = &out.pro {
            if let Some(def) = pro.default_class() {
                read.board.setup = Some(oxide_types::pcb::PcbSetup {
                    grid_size: 0.0,
                    trace_width: def.track_width,
                    via_diameter: def.via_diameter,
                    via_drill: def.via_drill,
                    clearance: def.clearance,
                    track_min_width: def.track_width,
                    via_min_diameter: def.via_diameter,
                    via_min_drill: def.via_drill,
                });
            }
        }
        out.report.push(read.report.clone());
        out.pcb = Some(read);
    }
    Ok(out)
}

impl ProjectImport {
    /// Human-readable report of every read file.
    pub fn to_text(&self) -> String {
        self.report.to_text()
    }

    /// Machine-readable report of every read file.
    pub fn to_json(&self) -> String {
        self.report.to_json()
    }
}

/// First `*.{ext}` file in `dir` (deterministic: sorted, first match).
fn find_sibling(dir: &Path, ext: &str) -> Option<std::path::PathBuf> {
    sorted_matches(dir, ext).into_iter().next()
}

/// Prefer `<stem>.{ext}` when `stem` is given, else the first sorted match.
fn pick_stem_sibling(dir: &Path, ext: &str, stem: Option<&str>) -> Option<std::path::PathBuf> {
    if let Some(stem) = stem {
        let preferred = dir.join(format!("{stem}.{ext}"));
        if preferred.is_file() {
            return Some(preferred);
        }
    }
    find_sibling(dir, ext)
}

fn sorted_matches(dir: &Path, ext: &str) -> Vec<std::path::PathBuf> {
    let Ok(rd) = std::fs::read_dir(dir) else { return Vec::new() };
    let mut matches: Vec<_> = rd
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().and_then(|e| e.to_str()) == Some(ext))
        .collect();
    matches.sort();
    matches
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn version_classification() {
        assert_eq!(classify_version(20230819, MIN_SEXPR_SCH, PINNED_SEXPR_SCH), VersionClass::Legacy);
        assert_eq!(classify_version(20250114, MIN_SEXPR_SCH, PINNED_SEXPR_SCH), VersionClass::Baseline);
        assert_eq!(classify_version(20260306, MIN_SEXPR_SCH, PINNED_SEXPR_SCH), VersionClass::Pinned);
        assert_eq!(classify_version(20260629, MIN_SEXPR_SCH, PINNED_SEXPR_SCH), VersionClass::Future);
    }

    #[test]
    fn pin_constants_match_the_spike() {
        assert_eq!(PINNED_KICAD_VERSION, "10.0.9");
        assert_eq!(PINNED_SEXPR_PCB, 20260206);
        assert_eq!(PINNED_SEXPR_SCH, 20260306);
        assert_eq!(MIN_SEXPR_PCB, 20241229);
        assert_eq!(MIN_SEXPR_SCH, 20250114);
    }
}