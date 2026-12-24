use std::collections::HashMap;
use std::path::{Path, PathBuf};

use oxide_altium_importer::{AltiumImportResult, import_altium_file};
use oxide_net::{EcoEngine, build_netlist, prune_wire_redundancies};
use oxide_output::{
    ExcellonExporter, GerberExporter, GerberOptions, PickAndPlaceExporter, PickAndPlaceOptions,
    export_ipc2581, export_odbpp_package,
};
use oxide_physics::ImpedanceCalculator;
use oxide_router::{SpatialIndex, TeardropGenerator, TopologicalAutorouter};
use oxide_types::atomic_io::atomic_write;
use oxide_types::pcb::{Footprint, PcbBoard, Point};
use serde_json::{Value, json};
use uuid::Uuid;

use crate::altium_catalog::AltiumCatalog;
use super::{McpContext, McpServer, load_board_file, load_schematic_file, write_board_file, write_schematic_file};

impl McpServer {
    pub(super) fn tool_run_erc(args: &Value, ctx: &McpContext) -> Result<Value, (i32, String)> {
        let Some(sheet) = &ctx.schematic else {
            return Err((-32000, "No active schematic sheet loaded".to_string()));
        };
        let severity_filter = args
            .get("severity")
            .and_then(|v| v.as_str())
            .unwrap_or("all")
            .to_ascii_lowercase();

        let violations = oxide_erc::run(sheet);
        let serialized: Vec<Value> = violations
            .iter()
            .filter(|v| {
                severity_filter == "all"
                    || format!("{:?}", v.severity).to_ascii_lowercase() == severity_filter
            })
            .map(|v| {
                json!({
                    "rule": format!("{:?}", v.rule),
                    "severity": format!("{:?}", v.severity),
                    "message": v.message,
                    "location": { "x": v.location.x, "y": v.location.y }
                })
            })
            .collect();

        let errors = violations
            .iter()
            .filter(|v| v.severity == oxide_erc::Severity::Error)
            .count();

        Ok(json!({
            "status": if errors == 0 { "passed" } else { "failed" },
            "total": serialized.len(),
            "errors": errors,
            "violations": serialized
        }))
    }

    /// 3D MID DRC (Altium `3DMID_DRC1..3_AD26`, H2H-PLAN B3): the
    /// footprint bodies colliding in 3D — the same collision set the
    /// wgpu 3D viewport tints red and `oxide-cli render --mid-drc`
    /// snapshots.
    pub(super) fn tool_mid_drc(_args: &Value, ctx: &McpContext) -> Result<Value, (i32, String)> {
        let Some(board) = &ctx.board else {
            return Err((-32000, "No active PCB layout loaded".to_string()));
        };
        let colliding = oxide_physics::clearance_3d::board_mid_drc_collisions(board);
        let mut refs: Vec<&str> = colliding.iter().map(|s| s.as_str()).collect();
        refs.sort();
        Ok(json!({
            "colliding": refs,
            "collision_count": refs.len(),
            "pass": refs.is_empty(),
        }))
    }

    /// Assembly-variant BOM (H2H-PLAN J2): the fitted-component BOM for
    /// one named variant. The caller supplies the variant's DNP set —
    /// the same source the GUI Variant Manager's `Export Variant BOM`
    /// reads — and this returns the rows that survive it. Mirrors
    /// `tool_export_bom`'s schematic-first / board-fallback source order.
    pub(super) fn tool_parse_dru(args: &Value) -> Result<Value, (i32, String)> {
        let source = args.get("source").and_then(|v| v.as_str()).ok_or((
            -32602,
            "parse_dru requires a string `source` argument".to_string(),
        ))?;
        let file = oxide_rules::dru::DruFile::parse(source)
            .map_err(|e| (-32603, format!("dru parse error: {e}")))?;
        let rules: Vec<Value> = file
            .rules
            .iter()
            .map(|r| {
                json!({
                    "name": r.name,
                    "severity": match r.severity {
                        oxide_rules::dru::DruSeverity::Error => "error",
                        oxide_rules::dru::DruSeverity::Warning => "warning",
                        oxide_rules::dru::DruSeverity::Ignore => "ignore",
                    },
                    "disallow": r.disallow,
                    "constraints": r.constraints.iter().map(|c| json!({
                        "kind": c.kind,
                        "min_um": c.min_um,
                        "max_um": c.max_um,
                    })).collect::<Vec<_>>(),
                })
            })
            .collect();
        Ok(json!({
            "version": file.version,
            "rule_count": rules.len(),
            "rules": rules,
        }))
    }

    /// PSpice deck export (H2H-PLAN E3): build the simulation deck
    /// from the active schematic. Writes to `out` when given, else
    /// returns the deck inline.
    pub(super) fn tool_measure_distance(args: &Value) -> Result<Value, (i32, String)> {
        let point = |key: &str| -> Result<(f64, f64), (i32, String)> {
            let arr = args.get(key).and_then(|v| v.as_array()).ok_or((
                -32602,
                format!("measure_distance requires `{key}` as [x, y] in mm"),
            ))?;
            let x = arr
                .first()
                .and_then(|v| v.as_f64())
                .ok_or((-32602, format!("`{key}` must be [x, y] numbers")))?;
            let y = arr
                .get(1)
                .and_then(|v| v.as_f64())
                .ok_or((-32602, format!("`{key}` must be [x, y] numbers")))?;
            Ok((x, y))
        };
        let (fx, fy) = point("from")?;
        let (tx, ty) = point("to")?;
        let mode = args.get("mode").and_then(|v| v.as_str()).unwrap_or("p2pss");
        let measure_mode = match mode {
            "p2pms" | "manhattan" => oxide_types::measure::MeasureMode::P2pms,
            _ => oxide_types::measure::MeasureMode::P2pss,
        };
        let length_mm = oxide_types::measure::measurement_length_mm(
            measure_mode,
            &[
                oxide_types::schematic::Point::new(fx, fy),
                oxide_types::schematic::Point::new(tx, ty),
            ],
        );
        Ok(json!({
            "mode": measure_mode.label(),
            "length_mm": length_mm,
            "from": [fx, fy],
            "to": [tx, ty],
        }))
    }

    /// Harness design validation (H2H-PLAN F1): the GUI harness
    /// designer's engine, headless. Entries arrive as objects; the
    /// verdict lists violations + the manufacturing cut list.
    pub(super) fn tool_harness_validate(args: &Value) -> Result<Value, (i32, String)> {
        let entries_value = args.get("entries").and_then(|v| v.as_array()).ok_or((
            -32602,
            "harness_validate requires an `entries` array".to_string(),
        ))?;
        let mut entries = Vec::with_capacity(entries_value.len());
        for (index, entry) in entries_value.iter().enumerate() {
            let connector = entry
                .get("connector")
                .and_then(|v| v.as_str())
                .ok_or((
                    -32602,
                    format!("entry {index}: `connector` string required"),
                ))?
                .to_string();
            let signal = entry
                .get("signal")
                .and_then(|v| v.as_str())
                .ok_or((-32602, format!("entry {index}: `signal` string required")))?
                .to_string();
            let gauge = entry.get("gauge_mm2").and_then(|v| v.as_f64()).ok_or((
                -32602,
                format!("entry {index}: `gauge_mm2` number required"),
            ))?;
            entries.push(oxide_types::harness::HarnessEntry {
                connector,
                signal,
                wire_gauge_mm2: gauge,
                twist_pair: entry
                    .get("twist_pair")
                    .and_then(|v| v.as_bool())
                    .unwrap_or(false),
                shielded: entry
                    .get("shielded")
                    .and_then(|v| v.as_bool())
                    .unwrap_or(false),
            });
        }
        let design = oxide_types::harness::HarnessDesign { entries };
        let violations: Vec<Value> = design
            .validate()
            .iter()
            .map(|v| json!({ "describe": v.describe() }))
            .collect();
        let cut_list: Vec<Value> = design
            .cut_list()
            .iter()
            .map(|(gauge, count)| json!({ "gauge": gauge, "count": count }))
            .collect();
        Ok(json!({
            "entry_count": design.entries.len(),
            "valid": violations.is_empty(),
            "violations": violations,
            "cut_list": cut_list,
        }))
    }

    pub(super) fn tool_run_drc(args: &Value, ctx: &McpContext) -> Result<Value, (i32, String)> {
        let Some(board) = &ctx.board else {
            return Err((-32000, "No active PCB layout loaded".to_string()));
        };
        let limit = args.get("limit").and_then(|v| v.as_u64()).unwrap_or(100) as usize;
        let cm = ctx.effective_rules(board);
        let violations = cm.run_drc_parallel(board);
        let total = violations.len();

        let items: Vec<Value> = violations
            .into_iter()
            .take(limit)
            .enumerate()
            .map(|(idx, v)| {
                json!({
                    "id": format!("DRC-{}", idx + 1),
                    "type": format!("{:?}", v.violation_type),
                    "message": v.message,
                    "required": v.required_value,
                    "actual": v.actual_value,
                    "location": v.location.map(|(x, y)| json!({"x": x, "y": y})),
                    "object_ids": v.object_ids
                })
            })
            .collect();

        Ok(json!({
            "status": if total == 0 { "passed" } else { "failed" },
            "total": total,
            "returned": items.len(),
            "violations": items
        }))
    }

    pub(super) fn tool_list_violations(args: &Value, ctx: &McpContext) -> Result<Value, (i32, String)> {
        let category = args
            .get("category")
            .and_then(|v| v.as_str())
            .unwrap_or("All");
        let mut all = Vec::new();

        if (category == "All" || category == "Electrical")
            && let Some(sheet) = &ctx.schematic
        {
            for (i, v) in oxide_erc::run(sheet).into_iter().enumerate() {
                all.push(json!({
                    "id": format!("ERC-{}", i + 1),
                    "category": "Electrical",
                    "rule": format!("{:?}", v.rule),
                    "severity": format!("{:?}", v.severity),
                    "message": v.message,
                    "location": { "x": v.location.x, "y": v.location.y }
                }));
            }
        }

        if (category == "All" || category == "Clearance" || category == "Manufacturing")
            && let Some(board) = &ctx.board
        {
            let cm = ctx.effective_rules(board);
            for (i, v) in cm.run_drc_parallel(board).into_iter().enumerate() {
                let kind = format!("{:?}", v.violation_type);
                let cat =
                    if kind.contains("Acid") || kind.contains("Sliver") || kind.contains("Annular")
                    {
                        "Manufacturing"
                    } else {
                        "Clearance"
                    };
                if category == "All" || category == cat {
                    all.push(json!({
                        "id": format!("DRC-{}", i + 1),
                        "category": cat,
                        "rule": kind,
                        "severity": "Error",
                        "message": v.message,
                        "required": v.required_value,
                        "actual": v.actual_value,
                        "location": v.location.map(|(x, y)| json!({"x": x, "y": y})),
                        "object_ids": v.object_ids
                    }));
                }
            }
        }

        Ok(json!({
            "status": "ok",
            "category": category,
            "count": all.len(),
            "violations": all
        }))
    }

    pub(super) fn tool_calculate_impedance(args: &Value) -> Result<Value, (i32, String)> {
        let mode = args
            .get("mode")
            .and_then(|v| v.as_str())
            .unwrap_or("microstrip");
        let w = args
            .get("trace_width_um")
            .and_then(|v| v.as_f64())
            .unwrap_or(150.0)
            .round() as i64;
        let h = args
            .get("dielectric_height_um")
            .and_then(|v| v.as_f64())
            .unwrap_or(100.0)
            .round() as i64;
        let t = args
            .get("copper_thickness_um")
            .and_then(|v| v.as_f64())
            .unwrap_or(35.0)
            .round() as i64;
        let er = args.get("er").and_then(|v| v.as_f64()).unwrap_or(4.3);
        let s = args
            .get("spacing_um")
            .and_then(|v| v.as_f64())
            .unwrap_or(150.0)
            .round() as i64;
        let c_h = args
            .get("coating_height_um")
            .and_then(|v| v.as_f64())
            .unwrap_or(25.0)
            .round() as i64;
        let c_er = args
            .get("coating_er")
            .and_then(|v| v.as_f64())
            .unwrap_or(3.5);

        let z0 = match mode {
            "microstrip" => ImpedanceCalculator::calculate_microstrip(w, h, t, er),
            "embedded_microstrip" => {
                ImpedanceCalculator::calculate_embedded_microstrip(w, h, c_h, t, er, c_er)
            }
            "stripline" => ImpedanceCalculator::calculate_stripline(w, h, t, er),
            "differential" => {
                let z0_se = ImpedanceCalculator::calculate_microstrip(w, h, t, er);
                ImpedanceCalculator::calculate_differential_microstrip(z0_se, s, h)
            }
            other => return Err((-32602, format!("Unsupported impedance mode: {other}"))),
        };

        Ok(json!({
            "status": "ok",
            "mode": mode,
            "z0_ohms": z0,
            "inputs": {
                "trace_width_um": w,
                "dielectric_height_um": h,
                "copper_thickness_um": t,
                "er": er
            }
        }))
    }

}
