//! Clean-room S-expression schematic and PCB board importer.
//!
//! Written purely against public S-expression structural grammar without any
//! third-party or copyleft code.

pub mod dru;
pub mod footprint;
pub mod lib_table;
pub mod pcb;
pub mod sch;
pub mod sexpr;

pub use dru::{CustomDesignRule, parse_custom_rules};
pub use lib_table::{LibTableEntry, parse_lib_table};
pub use pcb::parse_sexpr_pcb;
pub use sch::parse_sexpr_schematic;

/// Parsed metadata and sheet/board layout from a JSON `.kicad_pro` / `.oxide_pro` manifest.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SExprProject {
    pub title: String,
    pub sheets: Vec<String>,
    pub netclasses: Vec<(String, f64, f64)>,
}

pub fn parse_sexpr_project(json_str: &str) -> anyhow::Result<SExprProject> {
    let val: serde_json::Value = serde_json::from_str(json_str)?;
    let title = val
        .pointer("/meta/filename")
        .and_then(serde_json::Value::as_str)
        .unwrap_or("Imported Project")
        .to_string();
    let sheets = val
        .get("sheets")
        .and_then(serde_json::Value::as_array)
        .map(|arr| {
            arr.iter()
                .filter_map(|row| row.get(1).and_then(serde_json::Value::as_str))
                .map(ToString::to_string)
                .collect()
        })
        .unwrap_or_default();
    let netclasses = val
        .pointer("/net_settings/classes")
        .and_then(serde_json::Value::as_array)
        .map(|arr| {
            arr.iter()
                .filter_map(|nc| {
                    let name = nc.get("name")?.as_str()?.to_string();
                    let clr = nc
                        .get("clearance")
                        .and_then(serde_json::Value::as_f64)
                        .unwrap_or(0.2);
                    let width = nc
                        .get("track_width")
                        .and_then(serde_json::Value::as_f64)
                        .unwrap_or(0.25);
                    Some((name, clr, width))
                })
                .collect()
        })
        .unwrap_or_default();
    Ok(SExprProject {
        title,
        sheets,
        netclasses,
    })
}
