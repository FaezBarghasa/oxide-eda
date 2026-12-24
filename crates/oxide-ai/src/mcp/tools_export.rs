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
    pub(super) fn tool_variant_bom(args: &Value, ctx: &McpContext) -> Result<Value, (i32, String)> {
        let variant = args
            .get("variant")
            .and_then(|v| v.as_str())
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .ok_or_else(|| {
                (
                    -32602,
                    "variant_bom requires a non-empty `variant` name".to_string(),
                )
            })?
            .to_string();
        let dnp: std::collections::HashSet<String> = args
            .get("dnp")
            .and_then(|v| v.as_array())
            .map(|arr| {
                arr.iter()
                    .filter_map(|v| v.as_str())
                    .map(str::to_string)
                    .collect()
            })
            .unwrap_or_default();

        let mut rows: Vec<(String, String, String, bool)> = Vec::new();
        if let Some(sheet) = &ctx.schematic {
            for s in &sheet.symbols {
                if s.is_power {
                    continue;
                }
                let fitted = !dnp.contains(&s.reference);
                rows.push((
                    s.reference.clone(),
                    s.value.clone(),
                    s.footprint.clone(),
                    !fitted,
                ));
            }
        } else if let Some(board) = &ctx.board {
            for fp in &board.footprints {
                let fitted = !dnp.contains(&fp.reference);
                rows.push((
                    fp.reference.clone(),
                    fp.value.clone(),
                    fp.footprint_id.clone(),
                    !fitted,
                ));
            }
        } else {
            return Err((
                -32000,
                "No schematic or PCB loaded for variant BOM".to_string(),
            ));
        }

        let fitted_count = rows.iter().filter(|(_, _, _, dnp)| !*dnp).count();
        let row_values: Vec<Value> = rows
            .into_iter()
            .map(|(reference, value, footprint, dnp)| {
                json!({
                    "reference": reference,
                    "value": value,
                    "footprint": footprint,
                    "dnp": dnp,
                })
            })
            .collect();
        Ok(json!({
            "variant": variant,
            "dnp_count": dnp.len(),
            "fitted_count": fitted_count,
            "rows": row_values,
        }))
    }

    /// Per-object-class navigation inventory (H2H-PLAN J3). The same
    /// `oxide_types::quicknav::build_classes` derivation the QuickNav
    /// panel renders and `oxide-cli quicknav` prints — one spec, three
    /// surfaces. Schematic wins when both documents are loaded.
    pub(super) fn tool_export_mcad(args: &Value, ctx: &McpContext) -> Result<Value, (i32, String)> {
        let Some(board) = &ctx.board else {
            return Err((-32000, "No active PCB layout loaded".to_string()));
        };
        let artifacts = oxide_output::mcad_bundle::export_mcad_bundle(board)
            .map_err(|e| (-32603, e.to_string()))?;
        if let Some(out_dir) = args.get("out_dir").and_then(|v| v.as_str()) {
            let dir = std::path::PathBuf::from(out_dir);
            std::fs::create_dir_all(&dir).map_err(|e| (-32603, e.to_string()))?;
            let step_path = dir.join("board.step");
            let dxf_path = dir.join("board.dxf");
            let idx_path = dir.join("board.idx");
            std::fs::write(&step_path, &artifacts.step).map_err(|e| (-32603, e.to_string()))?;
            std::fs::write(&dxf_path, &artifacts.dxf).map_err(|e| (-32603, e.to_string()))?;
            std::fs::write(&idx_path, &artifacts.idx).map_err(|e| (-32603, e.to_string()))?;
            return Ok(json!({
                "step": step_path.display().to_string(),
                "dxf": dxf_path.display().to_string(),
                "idx": idx_path.display().to_string(),
                "written": true,
            }));
        }
        Ok(json!({
            "step": artifacts.step,
            "dxf": artifacts.dxf,
            "idx": artifacts.idx,
            "written": false,
        }))
    }

    /// KiCad `.kicad_dru` parser surface (H2H-PLAN D1).
    pub(super) fn tool_export_sim_deck(args: &Value, ctx: &McpContext) -> Result<Value, (i32, String)> {
        let sheet = ctx
            .schematic
            .as_ref()
            .ok_or((-32000, "No active schematic loaded".to_string()))?;
        let netlist = oxide_net::build_netlist(sheet);
        let models = std::collections::HashMap::new();
        let config = oxide_types::sim::SimulationConfig::default();
        let deck = oxide_sim::PSpiceDeckBuilder::new(
            &netlist,
            std::slice::from_ref(sheet),
            &models,
            &config,
        )
        .build();
        if let Some(out) = args.get("out").and_then(|v| v.as_str()) {
            let path = std::path::PathBuf::from(out);
            if let Some(parent) = path.parent() {
                std::fs::create_dir_all(parent).map_err(|e| (-32603, e.to_string()))?;
            }
            std::fs::write(&path, &deck).map_err(|e| (-32603, e.to_string()))?;
            return Ok(json!({
                "out": path.display().to_string(),
                "bytes": deck.len(),
                "nets": netlist.nets.len(),
                "written": true,
            }));
        }
        Ok(json!({
            "deck": deck,
            "bytes": deck.len(),
            "nets": netlist.nets.len(),
            "written": false,
        }))
    }

    /// Point-to-point measurement (H2H-PLAN C11): the same engine the
    /// GUI measure overlay uses, headless.
    pub(super) fn tool_export_bom(args: &Value, ctx: &McpContext) -> Result<Value, (i32, String)> {
        let grouped = args
            .get("grouped")
            .and_then(|v| v.as_bool())
            .unwrap_or(true);
        let include_dnp = args
            .get("include_dnp")
            .and_then(|v| v.as_bool())
            .unwrap_or(false);

        let mut rows: Vec<(String, String, String, bool)> = Vec::new();
        if let Some(sheet) = &ctx.schematic {
            for s in &sheet.symbols {
                if !s.is_power && (include_dnp || !s.dnp) {
                    rows.push((
                        s.reference.clone(),
                        s.value.clone(),
                        s.footprint.clone(),
                        s.dnp,
                    ));
                }
            }
        } else if let Some(board) = &ctx.board {
            for fp in &board.footprints {
                rows.push((
                    fp.reference.clone(),
                    fp.value.clone(),
                    fp.footprint_id.clone(),
                    false,
                ));
            }
        } else {
            return Err((
                -32000,
                "No schematic or PCB loaded for BOM export".to_string(),
            ));
        }

        let bom_items: Vec<Value> = if grouped {
            let mut groups: HashMap<(String, String, bool), Vec<String>> = HashMap::new();
            for (r, v, fp, dnp) in rows {
                groups.entry((v, fp, dnp)).or_default().push(r);
            }
            let mut sorted: Vec<_> = groups.into_iter().collect();
            sorted.sort_by(|a, b| a.1.cmp(&b.1));
            sorted
                .into_iter()
                .map(|((val, fp, dnp), mut refs)| {
                    refs.sort();
                    json!({
                        "qty": refs.len(),
                        "designators": refs,
                        "value": val,
                        "footprint": fp,
                        "dnp": dnp
                    })
                })
                .collect()
        } else {
            rows.into_iter()
                .map(|(r, v, fp, dnp)| {
                    json!({
                        "qty": 1,
                        "designators": [r],
                        "value": v,
                        "footprint": fp,
                        "dnp": dnp
                    })
                })
                .collect()
        };

        if let Some(out_path) = args.get("out_path").and_then(|v| v.as_str()) {
            let payload =
                serde_json::to_string_pretty(&bom_items).map_err(|e| (-32001, e.to_string()))?;
            atomic_write(Path::new(out_path), payload.as_bytes())
                .map_err(|e| (-32001, e.to_string()))?;
        }

        Ok(json!({
            "status": "ok",
            "grouped": grouped,
            "row_count": bom_items.len(),
            "items": bom_items
        }))
    }

    pub(super) fn tool_export_netlist(args: &Value, ctx: &McpContext) -> Result<Value, (i32, String)> {
        let Some(sheet) = &ctx.schematic else {
            return Err((-32000, "No active schematic sheet loaded".to_string()));
        };
        let nl = build_netlist(sheet);
        let nets: Vec<Value> = nl
            .nets
            .iter()
            .map(|n| {
                json!({
                    "name": n.name,
                    "terminals": n.terminals.iter().map(|node| format!("{}.{}", node.reference, node.pin)).collect::<Vec<_>>()
                })
            })
            .collect();

        if let Some(out_path) = args.get("out_path").and_then(|v| v.as_str()) {
            let payload =
                serde_json::to_string_pretty(&nets).map_err(|e| (-32001, e.to_string()))?;
            atomic_write(Path::new(out_path), payload.as_bytes())
                .map_err(|e| (-32001, e.to_string()))?;
        }

        Ok(json!({
            "status": "ok",
            "nets_count": nets.len(),
            "nets": nets
        }))
    }

    pub(super) fn tool_export_cam(args: &Value, ctx: &McpContext) -> Result<Value, (i32, String)> {
        let Some(board) = &ctx.board else {
            return Err((-32000, "No active PCB layout loaded".to_string()));
        };
        let format = args.get("format").and_then(|v| v.as_str()).unwrap_or("all");
        let out_dir_str = args
            .get("out_dir")
            .and_then(|v| v.as_str())
            .ok_or_else(|| (-32602, "out_dir is required".to_string()))?;
        let out_dir = Path::new(out_dir_str);
        std::fs::create_dir_all(out_dir).map_err(|e| (-32001, e.to_string()))?;

        let mut files_written = Vec::new();
        if format == "gerber" || format == "all" {
            let exp = GerberExporter::new(GerberOptions::default());
            let outputs = exp
                .export_board(board)
                .map_err(|e| (-32001, e.to_string()))?;
            for g in outputs {
                let p = out_dir.join(&g.filename);
                std::fs::write(&p, &g.content).map_err(|e| (-32001, e.to_string()))?;
                files_written.push(p.display().to_string());
            }
        }
        if format == "drill" || format == "all" {
            let exp = ExcellonExporter::new();
            let outputs = exp
                .export_board(board)
                .map_err(|e| (-32001, e.to_string()))?;
            for d in outputs {
                let p = out_dir.join(&d.filename);
                std::fs::write(&p, &d.content).map_err(|e| (-32001, e.to_string()))?;
                files_written.push(p.display().to_string());
            }
        }
        if format == "pnp" || format == "all" {
            let exp = PickAndPlaceExporter::new(PickAndPlaceOptions::default());
            let csv = exp.export(board).map_err(|e| (-32001, e.to_string()))?;
            let p = out_dir.join("pick_and_place.csv");
            std::fs::write(&p, &csv).map_err(|e| (-32001, e.to_string()))?;
            files_written.push(p.display().to_string());
        }
        if format == "ipc2581" {
            let res = export_ipc2581(board, &oxide_output::Ipc2581Options::default())
                .map_err(|e| (-32001, e.to_string()))?;
            let p = out_dir.join("board.ipc2581.xml");
            std::fs::write(&p, &res.xml_content).map_err(|e| (-32001, e.to_string()))?;
            files_written.push(p.display().to_string());
        }
        if format == "odbpp" {
            let pkg = export_odbpp_package(board).map_err(|e| (-32001, e.to_string()))?;
            for f in &pkg.files {
                let p = out_dir.join(&f.relative_path);
                if let Some(parent) = p.parent() {
                    std::fs::create_dir_all(parent).map_err(|e| (-32001, e.to_string()))?;
                }
                std::fs::write(&p, &f.content).map_err(|e| (-32001, e.to_string()))?;
                files_written.push(p.display().to_string());
            }
        }

        Ok(json!({
            "status": "ok",
            "format": format,
            "files_count": files_written.len(),
            "files": files_written
        }))
    }

    pub(super) fn tool_altium_catalog_search(args: &Value) -> Result<Value, (i32, String)> {
        let query = args.get("query").and_then(|v| v.as_str()).unwrap_or("");
        let namespace = args.get("namespace").and_then(|v| v.as_str());
        let rcs_file = args.get("rcs_file").and_then(|v| v.as_str());
        let limit = args.get("limit").and_then(|v| v.as_u64()).unwrap_or(25) as usize;

        let hits = AltiumCatalog::global().search(query, namespace, rcs_file, limit);
        let items: Vec<Value> = hits
            .into_iter()
            .map(|e| {
                json!({
                    "command": e.cmd.command,
                    "caption": e.cmd.plain_caption(),
                    "namespace": e.cmd.namespace(),
                    "shortcut1": e.cmd.shortcut1,
                    "shortcut2": e.cmd.shortcut2,
                    "params": e.cmd.params,
                    "description": e.cmd.description,
                    "source_file": e.source_file
                })
            })
            .collect();

        Ok(json!({
            "status": "ok",
            "count": items.len(),
            "commands": items
        }))
    }

    pub(super) fn tool_altium_command_describe(args: &Value) -> Result<Value, (i32, String)> {
        let command = args
            .get("command")
            .and_then(|v| v.as_str())
            .ok_or_else(|| (-32602, "command is required".to_string()))?;

        let entries = AltiumCatalog::global().inspect(command);
        if entries.is_empty() {
            return Err((
                -32602,
                format!("Altium command '{command}' not found in catalog"),
            ));
        }
        let definitions: Vec<Value> = entries
            .into_iter()
            .map(|e| {
                json!({
                    "command": e.cmd.command,
                    "caption": e.cmd.plain_caption(),
                    "raw_caption": e.cmd.caption,
                    "namespace": e.cmd.namespace(),
                    "action": e.cmd.action(),
                    "image": e.cmd.image,
                    "shortcut1": e.cmd.shortcut1,
                    "shortcut2": e.cmd.shortcut2,
                    "params": e.cmd.params,
                    "description": e.cmd.description,
                    "object": e.cmd.object,
                    "source_file": e.source_file
                })
            })
            .collect();

        Ok(json!({
            "status": "ok",
            "command": command,
            "definitions": definitions
        }))
    }

}
