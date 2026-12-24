use std::path::{Path, PathBuf};
use std::sync::Arc;
use oxide_rules::ConstraintManager;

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
    pub(super) fn tool_place_component(args: &Value, ctx: &mut McpContext) -> Result<Value, (i32, String)> {
        let refdes = args
            .get("reference")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .trim();
        if refdes.is_empty() {
            return Err((-32602, "reference must not be empty".to_string()));
        }
        let x = args
            .get("x")
            .and_then(|v| v.as_f64())
            .ok_or_else(|| (-32602, "numeric x coordinate required".to_string()))?;
        let y = args
            .get("y")
            .and_then(|v| v.as_f64())
            .ok_or_else(|| (-32602, "numeric y coordinate required".to_string()))?;
        let rotation = args.get("rotation").and_then(|v| v.as_f64()).unwrap_or(0.0);
        let value = args
            .get("value")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();
        let footprint_id = args
            .get("footprint_id")
            .and_then(|v| v.as_str())
            .unwrap_or("Generic:SMD")
            .to_string();
        let layer = args
            .get("layer")
            .and_then(|v| v.as_str())
            .unwrap_or("F.Cu")
            .to_string();

        let action = if let Some(board) = ctx.board.as_mut() {
            if let Some(existing) = board.footprints.iter_mut().find(|f| f.reference == refdes) {
                existing.position = Point::new(x, y);
                existing.rotation = rotation;
                if !value.is_empty() {
                    existing.value = value.clone();
                }
                ctx.dirty_board = true;
                "moved"
            } else {
                board.footprints.push(Footprint {
                    uuid: Uuid::new_v4(),
                    reference: refdes.to_string(),
                    value,
                    footprint_id,
                    position: Point::new(x, y),
                    rotation,
                    layer,
                    locked: false,
                    pads: Vec::new(),
                    graphics: Vec::new(),
                    properties: Vec::new(),
                    bodies: Vec::new(),
                    cavity: None,
                });
                ctx.dirty_board = true;
                "placed"
            }
        } else {
            "simulated"
        };

        Ok(json!({
            "status": "ok",
            "action": action,
            "placed": {
                "reference": refdes,
                "position": { "x": x, "y": y },
                "rotation": rotation
            }
        }))
    }

    pub(super) fn tool_route_net(args: &Value, ctx: &mut McpContext) -> Result<Value, (i32, String)> {
        let net_name = args
            .get("net_name")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .trim();
        let strategy = args
            .get("strategy")
            .and_then(|v| v.as_str())
            .unwrap_or("PushAndShove");

        let Some(board) = ctx.board.as_mut() else {
            return Err((-32000, "No active PCB layout loaded".to_string()));
        };

        let target_ids: Vec<u32> = if net_name == "*" || net_name.is_empty() {
            board.nets.iter().map(|n| n.number).collect()
        } else {
            board
                .nets
                .iter()
                .filter(|n| n.name.eq_ignore_ascii_case(net_name))
                .map(|n| n.number)
                .collect()
        };

        if target_ids.is_empty() {
            return Err((
                -32602,
                format!("Net '{net_name}' not found on active PCB board"),
            ));
        }

        let before_segments = board.segments.len();
        let cm = Arc::new(ConstraintManager::standard_default());
        let spatial = Arc::new(SpatialIndex::build(board));
        let mut autorouter = TopologicalAutorouter::new(cm, spatial);
        let _ = autorouter.build_topological_map(board);
        let results = autorouter.route_board(board, &target_ids);
        let added = board.segments.len().saturating_sub(before_segments);
        if added > 0 {
            ctx.dirty_board = true;
        }

        Ok(json!({
            "status": "ok",
            "net_name": net_name,
            "strategy": strategy,
            "nets_targeted": target_ids.len(),
            "routed_paths": results.len(),
            "routed_segments": added
        }))
    }

    pub(super) fn tool_fix_violation(args: &Value, ctx: &mut McpContext) -> Result<Value, (i32, String)> {
        let violation_id = args
            .get("violation_id")
            .and_then(|v| v.as_str())
            .unwrap_or("");
        let strategy = args
            .get("strategy")
            .and_then(|v| v.as_str())
            .unwrap_or("auto");

        let mut changes = 0usize;
        let mut before_drc = 0usize;
        let mut after_drc = 0usize;

        if matches!(strategy, "prune_wires" | "auto")
            && let Some(sheet) = ctx.schematic.as_mut()
        {
            let removed = prune_wire_redundancies(&mut sheet.wires);
            if removed > 0 {
                ctx.dirty_schematic = true;
                changes += removed;
            }
        }

        if let Some(board) = ctx.board.take() {
            let mut board = board;
            let cm = ctx.effective_rules(&board);
            before_drc = cm.run_drc_parallel(&board).len();

            match strategy {
                "teardrops" | "auto" => {
                    let added = TeardropGenerator::apply_teardrops_to_board(&mut board);
                    if added > 0 {
                        ctx.dirty_board = true;
                        changes += added;
                    }
                }
                "min_track_width" => {
                    let min_w = board
                        .setup
                        .as_ref()
                        .map(|s| s.track_min_width)
                        .filter(|w| *w > 0.0)
                        .unwrap_or(0.15);
                    for seg in &mut board.segments {
                        if seg.width < min_w {
                            seg.width = min_w;
                            changes += 1;
                            ctx.dirty_board = true;
                        }
                    }
                }
                _ => {}
            }

            after_drc = cm.run_drc_parallel(&board).len();
            ctx.board = Some(board);
        }

        Ok(json!({
            "status": "ok",
            "violation_id": violation_id,
            "strategy": strategy,
            "changes_applied": changes,
            "drc_before": before_drc,
            "drc_after": after_drc,
            "resolved": after_drc <= before_drc
        }))
    }

    pub(super) fn tool_run_eco(args: &Value, ctx: &mut McpContext) -> Result<Value, (i32, String)> {
        let dry_run = args
            .get("dry_run")
            .and_then(|v| v.as_bool())
            .unwrap_or(false);
        let Some(sheet) = &ctx.schematic else {
            return Err((-32000, "No active schematic sheet loaded".to_string()));
        };
        let board = ctx.board.get_or_insert_with(PcbBoard::default);
        let netlist = build_netlist(sheet);
        let components: Vec<(String, String, String)> = sheet
            .symbols
            .iter()
            .map(|s| (s.reference.clone(), s.value.clone(), s.footprint.clone()))
            .collect();

        let report = EcoEngine::diff_schematic_to_pcb(&netlist, board, &components);
        let actions_count = report.len();
        if !dry_run && actions_count > 0 {
            EcoEngine::apply_eco(board, &report);
            ctx.dirty_board = true;
        }

        Ok(json!({
            "status": "ok",
            "dry_run": dry_run,
            "actions_count": actions_count,
            "board_footprints": board.footprints.len(),
            "board_nets": board.nets.len()
        }))
    }

    pub(super) fn tool_import_altium(args: &Value, ctx: &mut McpContext) -> Result<Value, (i32, String)> {
        let input_path = args
            .get("input_path")
            .and_then(|v| v.as_str())
            .ok_or_else(|| (-32602, "input_path is required".to_string()))?;
        let load_into_session = args
            .get("load_into_session")
            .and_then(|v| v.as_bool())
            .unwrap_or(true);
        let out_path = args.get("out_path").and_then(|v| v.as_str());

        let result = import_altium_file(Path::new(input_path))
            .map_err(|e| (-32001, format!("Altium import failed: {e}")))?;

        match result {
            AltiumImportResult::Schematic(sheet) => {
                let summary = json!({
                    "kind": "Schematic",
                    "symbols": sheet.symbols.len(),
                    "wires": sheet.wires.len(),
                    "labels": sheet.labels.len()
                });
                if let Some(out) = out_path {
                    write_schematic_file(Path::new(out), &sheet).map_err(|e| (-32001, e))?;
                }
                if load_into_session {
                    ctx.schematic = Some(sheet);
                    ctx.dirty_schematic = true;
                }
                Ok(json!({ "status": "ok", "imported": summary }))
            }
            AltiumImportResult::Pcb(board) => {
                let summary = json!({
                    "kind": "Pcb",
                    "footprints": board.footprints.len(),
                    "segments": board.segments.len(),
                    "vias": board.vias.len(),
                    "zones": board.zones.len()
                });
                if let Some(out) = out_path {
                    write_board_file(Path::new(out), &board).map_err(|e| (-32001, e))?;
                }
                if load_into_session {
                    ctx.board = Some(board);
                    ctx.dirty_board = true;
                }
                Ok(json!({ "status": "ok", "imported": summary }))
            }
            AltiumImportResult::SymbolLibrary(symbols) => {
                if let Some(out) = out_path {
                    let json = serde_json::to_string_pretty(&symbols)
                        .map_err(|e| (-32001, e.to_string()))?;
                    atomic_write(Path::new(out), json.as_bytes())
                        .map_err(|e| (-32001, e.to_string()))?;
                }
                Ok(json!({
                    "status": "ok",
                    "imported": { "kind": "SymbolLibrary", "symbols": symbols.len() }
                }))
            }
            AltiumImportResult::FootprintLibrary(fps) => {
                if let Some(out) = out_path {
                    let json =
                        serde_json::to_string_pretty(&fps).map_err(|e| (-32001, e.to_string()))?;
                    atomic_write(Path::new(out), json.as_bytes())
                        .map_err(|e| (-32001, e.to_string()))?;
                }
                Ok(json!({
                    "status": "ok",
                    "imported": { "kind": "FootprintLibrary", "footprints": fps.len() }
                }))
            }
            AltiumImportResult::IntegratedLibrary(intlib) => {
                if let Some(out) = out_path {
                    let json = serde_json::to_string_pretty(&intlib)
                        .map_err(|e| (-32001, e.to_string()))?;
                    atomic_write(Path::new(out), json.as_bytes())
                        .map_err(|e| (-32001, e.to_string()))?;
                }
                Ok(json!({
                    "status": "ok",
                    "imported": {
                        "kind": "IntegratedLibrary",
                        "symbols": intlib.symbols.len(),
                        "footprints": intlib.footprints.len()
                    }
                }))
            }
        }
    }

    pub(super) fn tool_save_design(args: &Value, ctx: &mut McpContext) -> Result<Value, (i32, String)> {
        let board_out = args
            .get("board_out")
            .and_then(|v| v.as_str())
            .map(Path::new);
        let sch_out = args
            .get("schematic_out")
            .and_then(|v| v.as_str())
            .map(Path::new);
        let saved = ctx
            .save_targets(board_out, sch_out)
            .map_err(|e| (-32001, e))?;
        Ok(json!({
            "status": "ok",
            "saved_files": saved
        }))
    }
}
