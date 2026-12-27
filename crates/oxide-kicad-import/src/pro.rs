//! `.kicad_pro` reader — the KiCad project file (JSON) carries what the
//! s-expression family does not: **net classes** (rule bundles), net-class
//! patterns/assignments, and the sheet list. Task 2 of the Phase 6 plan puts
//! netclasses in scope; they live here, beside the schematic and board
//! readers, and [`crate::import_project`] stitches the three together.

use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::report::{FileReport, SourceKind};

/// One KiCad net class — a rule bundle (clearance, trace width, via sizes)
/// that nets are assigned to by name or pattern.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct NetClass {
    pub name: String,
    /// Net-to-net clearance, mm.
    pub clearance: f64,
    /// Default track width, mm.
    pub track_width: f64,
    /// Default via pad diameter, mm.
    pub via_diameter: f64,
    /// Default via drill, mm.
    pub via_drill: f64,
}

/// A net-class pattern: net names matching `pattern` belong to `netclass`
/// (KiCad glob patterns, e.g. `GND`, `/12Vext`, `-V*`).
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct NetClassPattern {
    pub netclass: String,
    pub pattern: String,
}

/// A fully read `.kicad_pro`: net classes, their assignment patterns, and
/// the report.
pub struct ProRead {
    pub net_classes: Vec<NetClass>,
    pub patterns: Vec<NetClassPattern>,
    pub report: FileReport,
}

impl ProRead {
    /// The net class named `Default` — KiCad's fall-through class. Its rule
    /// values seed a board's [`oxide_types::pcb::PcbSetup`] defaults when
    /// the board file itself carries none (KiCad keeps rule defaults in the
    /// project, not the board).
    pub fn default_class(&self) -> Option<&NetClass> {
        self.net_classes.iter().find(|c| c.name == "Default")
    }
}

/// Read a `.kicad_pro` file from disk.
pub fn read_pro(path: &Path) -> Result<ProRead, crate::KiCadImportError> {
    let text = std::fs::read_to_string(path).map_err(|e| crate::KiCadImportError::Io {
        path: path.display().to_string(),
        err: e,
    })?;
    read_pro_str(&text, &path.display().to_string())
}

/// Read a `.kicad_pro` from an in-memory string.
pub fn read_pro_str(text: &str, source: &str) -> Result<ProRead, crate::KiCadImportError> {
    let file: ProFile = serde_json::from_str(text).map_err(|e| {
        crate::KiCadImportError::Json {
            file: source.to_string(),
            detail: e.to_string(),
        }
    })?;
    let mut report = FileReport::new(source, SourceKind::Pro);
    let net_classes = file
        .net_settings
        .classes
        .into_iter()
        .map(|c| NetClass {
            name: c.name,
            clearance: c.clearance,
            track_width: c.track_width,
            via_diameter: c.via_diameter,
            via_drill: c.via_drill,
        })
        .collect::<Vec<_>>();
    let patterns = file
        .net_settings
        .netclass_patterns
        .into_iter()
        .map(|p| NetClassPattern {
            netclass: p.netclass,
            pattern: p.pattern,
        })
        .collect::<Vec<_>>();
    report.add_converted("net_classes", net_classes.len());
    report.add_converted("netclass_patterns", patterns.len());
    Ok(ProRead {
        net_classes,
        patterns,
        report,
    })
}

// ─── JSON shapes (deserialize-only; the reader re-exposes the subset) ───

#[derive(Deserialize)]
struct ProFile {
    #[serde(default)]
    net_settings: NetSettings,
}

#[derive(Deserialize, Default)]
struct NetSettings {
    #[serde(default)]
    classes: Vec<ProNetClass>,
    #[serde(default)]
    netclass_patterns: Vec<ProPattern>,
}

#[derive(Deserialize)]
struct ProNetClass {
    #[serde(default)]
    name: String,
    #[serde(default)]
    clearance: f64,
    #[serde(default)]
    track_width: f64,
    #[serde(default)]
    via_diameter: f64,
    #[serde(default)]
    via_drill: f64,
}

#[derive(Deserialize)]
struct ProPattern {
    #[serde(default)]
    netclass: String,
    #[serde(default)]
    pattern: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_netclasses_and_patterns() {
        let pro = r#"{
            "net_settings": {
                "classes": [
                    {"name": "Default", "clearance": 0.2, "track_width": 0.2,
                     "via_diameter": 0.6, "via_drill": 0.3},
                    {"name": "power", "clearance": 0.3, "track_width": 0.5,
                     "via_diameter": 0.9, "via_drill": 0.5}
                ],
                "netclass_patterns": [
                    {"netclass": "power", "pattern": "GND"},
                    {"netclass": "power", "pattern": "/12Vext"}
                ]
            }
        }"#;
        let read = read_pro_str(pro, "synthetic.kicad_pro").unwrap();
        assert_eq!(read.net_classes.len(), 2);
        assert_eq!(read.net_classes[0].name, "Default");
        assert_eq!(read.net_classes[1].track_width, 0.5);
        assert_eq!(read.patterns.len(), 2);
        assert_eq!(read.patterns[0].netclass, "power");
        assert_eq!(read.default_class().map(|c| c.via_drill), Some(0.3));
        assert_eq!(read.report.converted_count("net_classes"), 2);
    }

    #[test]
    fn empty_project_reads_clean() {
        let read = read_pro_str("{}", "empty.kicad_pro").unwrap();
        assert!(read.net_classes.is_empty());
        assert!(read.patterns.is_empty());
        assert_eq!(read.default_class(), None);
    }

    #[test]
    fn malformed_json_is_an_error() {
        assert!(read_pro_str("{not json", "x.kicad_pro").is_err());
    }
}