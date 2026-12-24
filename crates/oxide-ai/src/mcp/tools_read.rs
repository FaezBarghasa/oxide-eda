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
    pub(super) fn tool_read_schematic(args: &Value, ctx: &McpContext) -> Result<Value, (i32, String)> {
        let Some(sheet) = &ctx.schematic else {
            return Ok(json!({
                "status": "ok",
                "loaded": false,
                "symbols_count": 0,
                "wires_count": 0,
                "labels_count": 0,
                "note": "No active schematic sheet loaded in context"
            }));
        };

        let query = args
            .get("query")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .trim()
            .to_ascii_lowercase();
        let include_netlist = args
            .get("include_netlist")
            .and_then(|v| v.as_bool())
            .unwrap_or(true);

        let symbols: Vec<Value> = sheet
            .symbols
            .iter()
            .filter(|s| {
                query.is_empty()
                    || s.reference.to_ascii_lowercase().contains(&query)
                    || s.value.to_ascii_lowercase().contains(&query)
                    || s.lib_id.to_ascii_lowercase().contains(&query)
            })
            .map(|s| {
                json!({
                    "reference": s.reference,
                    "value": s.value,
                    "footprint": s.footprint,
                    "lib_id": s.lib_id,
                    "x": s.position.x,
                    "y": s.position.y,
                    "dnp": s.dnp
                })
            })
            .collect();

        let nets = if include_netlist {
            let nl = build_netlist(sheet);
            nl.nets
                .iter()
                .filter(|n| query.is_empty() || n.name.to_ascii_lowercase().contains(&query))
                .map(|n| {
                    json!({
                        "name": n.name,
                        "terminals": n.terminals.len()
                    })
                })
                .collect::<Vec<_>>()
        } else {
            Vec::new()
        };

        Ok(json!({
            "status": "ok",
            "loaded": true,
            "paper_size": sheet.paper_size,
            "symbols_count": sheet.symbols.len(),
            "wires_count": sheet.wires.len(),
            "labels_count": sheet.labels.len(),
            "buses_count": sheet.buses.len(),
            "child_sheets_count": sheet.child_sheets.len(),
            "symbols": symbols,
            "nets": nets
        }))
    }

    pub(super) fn tool_read_pcb(args: &Value, ctx: &McpContext) -> Result<Value, (i32, String)> {
        let Some(board) = &ctx.board else {
            return Err((-32000, "No active PCB layout loaded".to_string()));
        };

        let net_filter = args
            .get("net")
            .and_then(|v| v.as_str())
            .map(|s| s.trim().to_ascii_lowercase());
        let include_details = args
            .get("include_details")
            .and_then(|v| v.as_bool())
            .unwrap_or(false);

        let matching_net_ids: Vec<u32> = if let Some(ref nf) = net_filter {
            board
                .nets
                .iter()
                .filter(|n| n.name.to_ascii_lowercase().contains(nf))
                .map(|n| n.number)
                .collect()
        } else {
            Vec::new()
        };

        let filtered_segments = if net_filter.is_some() {
            board
                .segments
                .iter()
                .filter(|s| matching_net_ids.contains(&s.net))
                .count()
        } else {
            board.segments.len()
        };

        let filtered_vias = if net_filter.is_some() {
            board
                .vias
                .iter()
                .filter(|v| matching_net_ids.contains(&v.net))
                .count()
        } else {
            board.vias.len()
        };

        let mut payload = json!({
            "status": "ok",
            "thickness": board.thickness,
            "layers_count": board.layers.len(),
            "nets_count": board.nets.len(),
            "footprints_count": board.footprints.len(),
            "segments_count": filtered_segments,
            "vias_count": filtered_vias,
            "zones_count": board.zones.len(),
        });

        if include_details {
            payload["layers"] = json!(
                board
                    .layers
                    .iter()
                    .map(|l| json!({"id": l.id, "name": l.name, "type": l.layer_type}))
                    .collect::<Vec<_>>()
            );
            payload["footprints"] = json!(
                board
                    .footprints
                    .iter()
                    .map(|fp| json!({
                        "reference": fp.reference,
                        "value": fp.value,
                        "footprint_id": fp.footprint_id,
                        "x": fp.position.x,
                        "y": fp.position.y,
                        "rotation": fp.rotation,
                        "layer": fp.layer,
                        "pads": fp.pads.len()
                    }))
                    .collect::<Vec<_>>()
            );
            payload["nets"] = json!(
                board
                    .nets
                    .iter()
                    .map(|n| json!({"number": n.number, "name": n.name}))
                    .collect::<Vec<_>>()
            );
        }

        Ok(payload)
    }

    pub(super) fn tool_query_design(args: &Value, ctx: &McpContext) -> Result<Value, (i32, String)> {
        let query = args
            .get("nl_query")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .trim()
            .to_ascii_lowercase();
        let kind = args.get("kind").and_then(|v| v.as_str()).unwrap_or("all");

        let mut matches = Vec::new();
        if let Some(sheet) = &ctx.schematic {
            if kind == "all" || kind == "symbol" {
                for sym in &sheet.symbols {
                    if query.is_empty()
                        || sym.reference.to_ascii_lowercase().contains(&query)
                        || sym.value.to_ascii_lowercase().contains(&query)
                        || sym.footprint.to_ascii_lowercase().contains(&query)
                    {
                        matches.push(json!({
                            "domain": "schematic",
                            "kind": "symbol",
                            "reference": sym.reference,
                            "value": sym.value,
                            "footprint": sym.footprint,
                            "x": sym.position.x,
                            "y": sym.position.y
                        }));
                    }
                }
            }
            if kind == "all" || kind == "label" {
                for lbl in &sheet.labels {
                    if query.is_empty() || lbl.text.to_ascii_lowercase().contains(&query) {
                        matches.push(json!({
                            "domain": "schematic",
                            "kind": "label",
                            "text": lbl.text,
                            "x": lbl.position.x,
                            "y": lbl.position.y
                        }));
                    }
                }
            }
        }

        if let Some(board) = &ctx.board {
            if kind == "all" || kind == "footprint" {
                for fp in &board.footprints {
                    if query.is_empty()
                        || fp.reference.to_ascii_lowercase().contains(&query)
                        || fp.value.to_ascii_lowercase().contains(&query)
                        || fp.footprint_id.to_ascii_lowercase().contains(&query)
                    {
                        matches.push(json!({
                            "domain": "pcb",
                            "kind": "footprint",
                            "reference": fp.reference,
                            "value": fp.value,
                            "footprint_id": fp.footprint_id,
                            "layer": fp.layer,
                            "x": fp.position.x,
                            "y": fp.position.y
                        }));
                    }
                }
            }
            if kind == "all" || kind == "net" {
                for net in &board.nets {
                    if query.is_empty() || net.name.to_ascii_lowercase().contains(&query) {
                        matches.push(json!({
                            "domain": "pcb",
                            "kind": "net",
                            "number": net.number,
                            "name": net.name
                        }));
                    }
                }
            }
        }

        Ok(json!({
            "status": "ok",
            "query": query,
            "count": matches.len(),
            "matches": matches
        }))
    }

    pub(super) fn tool_quicknav(_args: &Value, ctx: &McpContext) -> Result<Value, (i32, String)> {
        let classes =
            oxide_types::quicknav::build_classes(ctx.schematic.as_ref(), ctx.board.as_ref());
        if classes.is_empty() {
            return Ok(json!({
                "classes": [],
                "note": "no schematic or PCB loaded",
            }));
        }
        let class_values: Vec<Value> = classes
            .iter()
            .map(|class| {
                let instances: Vec<Value> = class
                    .instances
                    .iter()
                    .map(|item| {
                        json!({
                            "uuid": item.uuid.to_string(),
                            "label": item.label,
                        })
                    })
                    .collect();
                json!({
                    "key": class.key,
                    "label": class.label,
                    "count": class.instances.len(),
                    "instances": instances,
                })
            })
            .collect();
        Ok(json!({ "classes": class_values }))
    }

    /// MCAD co-design bridge (H2H-PLAN B4 — OrCAD parity): STEP +
    /// DXF + IDX from the active board.
    /// I6 agentic mode (H2H-PLAN §I, the AuraStack "Level-5
    /// autonomous agentic AI" counterpart): the agent-swarm design
    /// review entry point. One call aggregates ERC, DRC and 3D MID-DRC
    /// into a single verdict — a review swarm calls this first, then
    /// fans out to the per-check tools (`run_erc`, `run_drc`,
    /// `mid_drc`, `fix_violation`) for the details.
    pub(super) fn tool_design_review(args: &Value, ctx: &McpContext) -> Result<Value, (i32, String)> {
        let limit = args.get("limit").and_then(|v| v.as_u64()).unwrap_or(20) as usize;

        // ERC verdict — needs a schematic.
        let erc = match &ctx.schematic {
            Some(sheet) => {
                let violations = oxide_erc::run(sheet);
                json!({
                    "loaded": true,
                    "violations": violations.len(),
                    "pass": violations.is_empty(),
                    "items": violations.iter().take(limit).map(|v| json!({
                        "rule": format!("{:?}", v.rule),
                        "severity": format!("{:?}", v.severity),
                        "message": v.message,
                    })).collect::<Vec<_>>(),
                })
            }
            None => json!({ "loaded": false, "note": "no active schematic in context" }),
        };

        // DRC + MID-DRC verdicts — need a board.
        let (drc, mid_drc) = match &ctx.board {
            Some(board) => {
                let cm = ctx.effective_rules(board);
                let drc_violations = cm.run_drc_parallel(board);
                let colliding = oxide_physics::clearance_3d::board_mid_drc_collisions(board);
                let mut refs: Vec<&str> = colliding.iter().map(|s| s.as_str()).collect();
                refs.sort();
                (
                    json!({
                        "loaded": true,
                        "violations": drc_violations.len(),
                        "pass": drc_violations.is_empty(),
                        "items": drc_violations.iter().take(limit).map(|v| json!({
                            "type": format!("{:?}", v.violation_type),
                            "message": v.message,
                        })).collect::<Vec<_>>(),
                    }),
                    json!({
                        "loaded": true,
                        "collisions": refs.len(),
                        "pass": refs.is_empty(),
                        "colliding": refs,
                    }),
                )
            }
            None => (
                json!({ "loaded": false, "note": "no active PCB layout in context" }),
                json!({ "loaded": false, "note": "no active PCB layout in context" }),
            ),
        };

        // The swarm's first-pass verdict: every loaded check passes.
        let erc_pass = erc.get("pass").and_then(|v| v.as_bool()).unwrap_or(true);
        let drc_pass = drc.get("pass").and_then(|v| v.as_bool()).unwrap_or(true);
        let mid_pass = mid_drc
            .get("pass")
            .and_then(|v| v.as_bool())
            .unwrap_or(true);
        let loaded_any =
            erc["loaded"].as_bool().unwrap_or(false) || drc["loaded"].as_bool().unwrap_or(false);
        let verdict = if !loaded_any {
            "empty"
        } else if erc_pass && drc_pass && mid_pass {
            "pass"
        } else {
            "review"
        };

        Ok(json!({
            "status": "ok",
            "verdict": verdict,
            "erc": erc,
            "drc": drc,
            "mid_drc": mid_drc,
        }))
    }
}
