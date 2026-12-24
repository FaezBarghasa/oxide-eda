use serde_json::json;

use super::{McpServer, McpToolInfo};

impl McpServer {
    pub fn list_tools() -> Vec<McpToolInfo> {
        vec![
            McpToolInfo {
                name: "read_schematic".to_string(),
                description: "Read active schematic hierarchy, symbols, wires, labels, and derived netlist".to_string(),
                category: "schematic".to_string(),
                input_schema: json!({
                    "type": "object",
                    "properties": {
                        "query": { "type": "string", "description": "Optional filter matching symbol designator, value, or net name" },
                        "include_netlist": { "type": "boolean", "description": "Include derived electrical nets", "default": true }
                    }
                }),
            },
            McpToolInfo {
                name: "read_pcb".to_string(),
                description: "Query PCB board stackup, layers, footprints, routed segments, vias, and zones".to_string(),
                category: "pcb".to_string(),
                input_schema: json!({
                    "type": "object",
                    "properties": {
                        "net": { "type": "string", "description": "Filter primitives by net name" },
                        "include_details": { "type": "boolean", "description": "Include footprint and net summary arrays", "default": false }
                    }
                }),
            },
            McpToolInfo {
                name: "query_design".to_string(),
                description: "Execute structured search across loaded schematic and PCB layout objects".to_string(),
                category: "design".to_string(),
                input_schema: json!({
                    "type": "object",
                    "properties": {
                        "nl_query": { "type": "string", "description": "Search term or object pattern (e.g. U1, GND, 10k)" },
                        "kind": { "type": "string", "enum": ["all", "symbol", "footprint", "net", "label"], "default": "all" }
                    },
                    "required": ["nl_query"]
                }),
            },
            McpToolInfo {
                name: "run_erc".to_string(),
                description: "Run Electrical Rules Check (ERC) on the active schematic sheet".to_string(),
                category: "validation".to_string(),
                input_schema: json!({
                    "type": "object",
                    "properties": {
                        "severity": { "type": "string", "enum": ["all", "error", "warning", "info"], "default": "all" }
                    }
                }),
            },
            McpToolInfo {
                name: "run_drc".to_string(),
                description: "Run parallel Design Rule Check (DRC) on the active PCB board".to_string(),
                category: "validation".to_string(),
                input_schema: json!({
                    "type": "object",
                    "properties": {
                        "limit": { "type": "integer", "description": "Max violations to return", "default": 100 }
                    }
                }),
            },
            McpToolInfo {
                name: "mid_drc".to_string(),
                description: "3D MID DRC (Altium 3DMID_DRC parity): the footprint bodies colliding in 3D — the collision set the wgpu 3D viewport tints red and `oxide-cli render --mid-drc` snapshots".to_string(),
                category: "validation".to_string(),
                input_schema: json!({
                    "type": "object",
                    "properties": {}
                }),
            },
            McpToolInfo {
                name: "variant_bom".to_string(),
                description: "Assembly-variant BOM (H2H-PLAN J2): the fitted-component BOM for one named variant, given the variant's DNP (not-fitted) reference set — the same diff the GUI Variant Manager applies before `Export Variant BOM`.".to_string(),
                category: "export".to_string(),
                input_schema: json!({
                    "type": "object",
                    "required": ["variant"],
                    "properties": {
                        "variant": { "type": "string", "description": "Variant name (e.g. \"Low Cost\", \"Debug\"); echoed back in the report" },
                        "dnp": {
                            "type": "array",
                            "items": { "type": "string" },
                            "description": "Reference designators NOT fitted in this variant (omitted from the BOM rows)"
                        }
                    }
                }),
            },
            McpToolInfo {
                name: "quicknav".to_string(),
                description: "Per-object-class navigation inventory (H2H-PLAN J3, Altium QuickNav parity): every object class of the active document (schematic wins when both are open) with its instances in document order — the same list the QuickNav panel renders and `oxide-cli quicknav` prints. Only uuid-bearing selectable classes are listed.".to_string(),
                category: "design".to_string(),
                input_schema: json!({
                    "type": "object",
                    "properties": {}
                }),
            },
            McpToolInfo {
                name: "export_mcad".to_string(),
                description: "MCAD co-design bridge (OrCAD parity, H2H-PLAN B4): the board as STEP AP242 B-Rep + AutoCAD DXF + OrCAD IDX V6 exchange. With `out_dir` the three artifacts are written there; otherwise they are returned inline.".to_string(),
                category: "export".to_string(),
                input_schema: json!({
                    "type": "object",
                    "properties": {
                        "out_dir": { "type": "string", "description": "Directory to write board.step / board.dxf / board.idx into (optional; omit to return the artifacts inline)" }
                    }
                }),
            },
            McpToolInfo {
                name: "parse_dru".to_string(),
                description: "Parse a KiCad .kicad_dru custom-rules file (H2H-PLAN D1) and return its structured rule summary (name, severity, disallow, constraints). Malformed input returns a structured parse error, never a panic.".to_string(),
                category: "validation".to_string(),
                input_schema: json!({
                    "type": "object",
                    "properties": {
                        "source": { "type": "string", "description": "Full .kicad_dru source text" }
                    },
                    "required": ["source"]
                }),
            },
            McpToolInfo {
                name: "export_sim_deck".to_string(),
                description: "Build the PSpice simulation deck for the active schematic (H2H-PLAN E3); write to `out` or return inline".to_string(),
                category: "simulation".to_string(),
                input_schema: json!({
                    "type": "object",
                    "properties": {
                        "out": { "type": "string", "description": "Output .cir deck path; omit to return the deck inline" }
                    }
                }),
            },
            McpToolInfo {
                name: "measure_distance".to_string(),
                description: "Point-to-point measurement with the GUI measure overlay's engine (H2H-PLAN C11): p2pss (straight first→last) or p2pms (chained sum of consecutive segments)".to_string(),
                category: "design".to_string(),
                input_schema: json!({
                    "type": "object",
                    "properties": {
                        "mode": { "type": "string", "enum": ["p2pss", "p2pms"], "default": "p2pss" },
                        "from": { "type": "array", "items": { "type": "number" }, "description": "[x, y] in mm" },
                        "to": { "type": "array", "items": { "type": "number" }, "description": "[x, y] in mm" }
                    },
                    "required": ["from", "to"]
                }),
            },
            McpToolInfo {
                name: "harness_validate".to_string(),
                description: "Validate a harness wiring-diagram design (H2H-PLAN F1): entries get connector/signal/gauge checks plus the manufacturing cut list".to_string(),
                category: "design".to_string(),
                input_schema: json!({
                    "type": "object",
                    "properties": {
                        "entries": {
                            "type": "array",
                            "description": "Harness entries: {connector, signal, gauge_mm2, twist_pair?, shielded?}",
                            "items": {
                                "type": "object",
                                "properties": {
                                    "connector": { "type": "string" },
                                    "signal": { "type": "string" },
                                    "gauge_mm2": { "type": "number" },
                                    "twist_pair": { "type": "boolean" },
                                    "shielded": { "type": "boolean" }
                                },
                                "required": ["connector", "signal", "gauge_mm2"]
                            }
                        }
                    },
                    "required": ["entries"]
                }),
            },
            McpToolInfo {
                name: "list_violations".to_string(),
                description: "List all active ERC and DRC violations with geometric coordinates and severity".to_string(),
                category: "validation".to_string(),
                input_schema: json!({
                    "type": "object",
                    "properties": {
                        "category": { "type": "string", "enum": ["All", "Electrical", "Clearance", "Manufacturing"], "default": "All" }
                    }
                }),
            },
            McpToolInfo {
                name: "place_component".to_string(),
                description: "Place a new footprint or move/rotate an existing component footprint on the PCB".to_string(),
                category: "pcb".to_string(),
                input_schema: json!({
                    "type": "object",
                    "properties": {
                        "reference": { "type": "string" },
                        "x": { "type": "number" },
                        "y": { "type": "number" },
                        "rotation": { "type": "number", "default": 0.0 },
                        "value": { "type": "string" },
                        "footprint_id": { "type": "string" },
                        "layer": { "type": "string", "default": "F.Cu" }
                    },
                    "required": ["reference", "x", "y"]
                }),
            },
            McpToolInfo {
                name: "route_net".to_string(),
                description: "Execute topological autorouting for a net (or '*' for all nets) on the active PCB".to_string(),
                category: "routing".to_string(),
                input_schema: json!({
                    "type": "object",
                    "properties": {
                        "net_name": { "type": "string" },
                        "strategy": { "type": "string", "enum": ["WalkAround", "PushAndShove", "DiffPair"], "default": "PushAndShove" }
                    },
                    "required": ["net_name"]
                }),
            },
            McpToolInfo {
                name: "fix_violation".to_string(),
                description: "Apply automated repair strategies (teardrops, min_track_width, prune_wires, auto) to resolve violations".to_string(),
                category: "validation".to_string(),
                input_schema: json!({
                    "type": "object",
                    "properties": {
                        "violation_id": { "type": "string" },
                        "strategy": { "type": "string", "enum": ["auto", "teardrops", "min_track_width", "prune_wires"], "default": "auto" }
                    },
                    "required": ["strategy"]
                }),
            },
            McpToolInfo {
                name: "run_eco".to_string(),
                description: "Diff active schematic against active PCB and apply Forward Engineering Change Order (ECO)".to_string(),
                category: "eco".to_string(),
                input_schema: json!({
                    "type": "object",
                    "properties": {
                        "dry_run": { "type": "boolean", "default": false }
                    }
                }),
            },
            McpToolInfo {
                name: "import_altium".to_string(),
                description: "Import Altium Designer files (.SchDoc, .PcbDoc, .SchLib, .PcbLib, .IntLib) into Oxide types".to_string(),
                category: "altium".to_string(),
                input_schema: json!({
                    "type": "object",
                    "properties": {
                        "input_path": { "type": "string" },
                        "out_path": { "type": "string", "description": "Optional output file path (.snxsch, .snxpcb, or .json)" },
                        "load_into_session": { "type": "boolean", "default": true }
                    },
                    "required": ["input_path"]
                }),
            },
            McpToolInfo {
                name: "export_bom".to_string(),
                description: "Generate Bill of Materials (BOM) from active schematic or PCB".to_string(),
                category: "output".to_string(),
                input_schema: json!({
                    "type": "object",
                    "properties": {
                        "grouped": { "type": "boolean", "default": true },
                        "include_dnp": { "type": "boolean", "default": false },
                        "out_path": { "type": "string" }
                    }
                }),
            },
            McpToolInfo {
                name: "export_netlist".to_string(),
                description: "Derive and export authoritative electrical netlist from active schematic".to_string(),
                category: "output".to_string(),
                input_schema: json!({
                    "type": "object",
                    "properties": {
                        "out_path": { "type": "string" }
                    }
                }),
            },
            McpToolInfo {
                name: "export_cam".to_string(),
                description: "Export manufacturing files (gerber, drill, pnp, ipc2581, odbpp, all) for the active PCB".to_string(),
                category: "output".to_string(),
                input_schema: json!({
                    "type": "object",
                    "properties": {
                        "format": { "type": "string", "enum": ["gerber", "drill", "pnp", "ipc2581", "odbpp", "all"], "default": "all" },
                        "out_dir": { "type": "string" }
                    },
                    "required": ["out_dir"]
                }),
            },
            McpToolInfo {
                name: "calculate_impedance".to_string(),
                description: "Calculate PCB trace impedance (microstrip, embedded_microstrip, stripline, differential)".to_string(),
                category: "physics".to_string(),
                input_schema: json!({
                    "type": "object",
                    "properties": {
                        "mode": { "type": "string", "enum": ["microstrip", "embedded_microstrip", "stripline", "differential"], "default": "microstrip" },
                        "trace_width_um": { "type": "number", "default": 150.0 },
                        "dielectric_height_um": { "type": "number", "default": 100.0 },
                        "copper_thickness_um": { "type": "number", "default": 35.0 },
                        "er": { "type": "number", "default": 4.3 },
                        "spacing_um": { "type": "number", "default": 150.0 },
                        "coating_height_um": { "type": "number", "default": 25.0 },
                        "coating_er": { "type": "number", "default": 3.5 }
                    }
                }),
            },
            McpToolInfo {
                name: "altium_catalog_search".to_string(),
                description: "Search the 3,017-entry Altium Designer .rcs UI catalog by keyword, namespace, or file".to_string(),
                category: "altium".to_string(),
                input_schema: json!({
                    "type": "object",
                    "properties": {
                        "query": { "type": "string", "default": "" },
                        "namespace": { "type": "string" },
                        "rcs_file": { "type": "string" },
                        "limit": { "type": "integer", "default": 25 }
                    }
                }),
            },
            McpToolInfo {
                name: "altium_command_describe".to_string(),
                description: "Inspect full metadata, shortcuts, params, and .rcs provenance for an Altium Designer command".to_string(),
                category: "altium".to_string(),
                input_schema: json!({
                    "type": "object",
                    "properties": {
                        "command": { "type": "string" }
                    },
                    "required": ["command"]
                }),
            },
            McpToolInfo {
                name: "save_design".to_string(),
                description: "Atomically save active PCB board and/or schematic sheet to disk (.snxpcb/.snxsch/.json)".to_string(),
                category: "io".to_string(),
                input_schema: json!({
                    "type": "object",
                    "properties": {
                        "board_out": { "type": "string" },
                        "schematic_out": { "type": "string" }
                    }
                }),
            },
            McpToolInfo {
                name: "design_review".to_string(),
                description: "Agent-swarm design review (H2H-PLAN I6, the AuraStack 'Level-5 agentic AI' counterpart): one call aggregates ERC, DRC and 3D MID-DRC into a single review verdict — the entry point a review swarm calls first. BOM health rides `export_bom`.".to_string(),
                category: "design".to_string(),
                input_schema: json!({
                    "type": "object",
                    "properties": {
                        "limit": { "type": "integer", "description": "Max violations per check to return", "default": 20 }
                    }
                }),
            },
        ]
    }

    /// Stateless convenience wrapper preserving the original `handle_request` signature.
}
