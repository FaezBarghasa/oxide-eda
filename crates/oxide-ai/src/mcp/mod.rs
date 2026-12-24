//! Oxide Model Context Protocol (MCP) Server Surface.
//!
//! Exposes structured EDA queries, ERC/DRC validation, routing, ECO, Altium import,
//! manufacturing CAM export, physics calculations, and the 3,017-entry Altium UI
//! catalog over standard JSON-RPC 2.0 / MCP for automated agent and CLI interaction.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use oxide_altium_importer::{AltiumImportResult, import_altium_file};
use oxide_net::{EcoEngine, build_netlist, prune_wire_redundancies};
use oxide_output::{
    ExcellonExporter, GerberExporter, GerberOptions, PickAndPlaceExporter, PickAndPlaceOptions,
    export_ipc2581, export_odbpp_package,
};
use oxide_physics::ImpedanceCalculator;
use oxide_router::{SpatialIndex, TeardropGenerator, TopologicalAutorouter};
use oxide_rules::ConstraintManager;
use oxide_types::atomic_io::atomic_write;
use oxide_types::format::{SnxPcb, SnxSchematic};
use oxide_types::pcb::{Footprint, PcbBoard, Point};
use oxide_types::schematic::SchematicSheet;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use uuid::Uuid;

use crate::altium_catalog::AltiumCatalog;

/// Standard MCP Request Envelope (compatible with JSON-RPC 2.0).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct McpRequest {
    #[serde(default = "default_req_id")]
    pub id: Value,
    pub method: String,
    #[serde(default)]
    pub params: Value,
}

fn default_req_id() -> Value {
    Value::String("0".to_string())
}

/// Standard MCP Response Envelope.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct McpResponse {
    pub jsonrpc: String,
    pub id: Value,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub result: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<McpError>,
}

impl McpResponse {
    pub fn ok(id: Value, result: Value) -> Self {
        Self {
            jsonrpc: "2.0".to_string(),
            id,
            result: Some(result),
            error: None,
        }
    }

    pub fn err(id: Value, code: i32, message: impl Into<String>) -> Self {
        Self {
            jsonrpc: "2.0".to_string(),
            id,
            result: None,
            error: Some(McpError {
                code,
                message: message.into(),
            }),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct McpError {
    pub code: i32,
    pub message: String,
}

/// Available Tool Descriptor in Oxide EDA MCP Server.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct McpToolInfo {
    pub name: String,
    pub description: String,
    pub category: String,
    pub input_schema: Value,
}

/// Mutable session context shared across MCP/UTCP tool invocations.
#[derive(Default)]
pub struct McpContext {
    pub schematic: Option<SchematicSheet>,
    pub schematic_path: Option<PathBuf>,
    pub board: Option<PcbBoard>,
    pub board_path: Option<PathBuf>,
    pub rules: Option<ConstraintManager>,
    pub dirty_schematic: bool,
    pub dirty_board: bool,
}

impl McpContext {
    /// Load board, schematic, and optional rules from disk into a live MCP context.
    pub fn load(
        board_path: Option<&Path>,
        schematic_path: Option<&Path>,
        rules_path: Option<&Path>,
    ) -> Result<Self, String> {
        let mut ctx = Self::default();
        if let Some(p) = board_path {
            let board = load_board_file(p)?;
            ctx.board = Some(board);
            ctx.board_path = Some(p.to_path_buf());
        }
        if let Some(p) = schematic_path {
            let sheet = load_schematic_file(p)?;
            ctx.schematic = Some(sheet);
            ctx.schematic_path = Some(p.to_path_buf());
        }
        if let Some(p) = rules_path {
            let cm = ConstraintManager::from_file(p)
                .map_err(|e| format!("Failed to read rules '{}': {e}", p.display()))?;
            ctx.rules = Some(cm);
        }
        Ok(ctx)
    }

    /// Resolve effective DRC constraint manager for the loaded board.
    pub fn effective_rules(&self, board: &PcbBoard) -> ConstraintManager {
        if let Some(cm) = &self.rules {
            return cm.clone();
        }
        if board.layers.len() > 6 || board.vias.iter().any(|v| v.drill < 0.25) {
            ConstraintManager::hdi_advanced_default()
        } else {
            ConstraintManager::standard_default()
        }
    }

    /// Save dirty or explicitly requested board/schematic outputs atomically.
    pub fn save_targets(
        &mut self,
        board_out: Option<&Path>,
        schematic_out: Option<&Path>,
    ) -> Result<Vec<String>, String> {
        let mut saved = Vec::new();
        if let Some(board) = &self.board
            && let Some(target) = board_out.or(self.board_path.as_deref())
        {
            write_board_file(target, board)?;
            self.dirty_board = false;
            saved.push(target.display().to_string());
        }
        if let Some(sheet) = &self.schematic
            && let Some(target) = schematic_out.or(self.schematic_path.as_deref())
        {
            write_schematic_file(target, sheet)?;
            self.dirty_schematic = false;
            saved.push(target.display().to_string());
        }
        Ok(saved)
    }
}

pub fn load_board_file(path: &Path) -> Result<PcbBoard, String> {
    let content = std::fs::read_to_string(path)
        .map_err(|e| format!("Failed to read board '{}': {e}", path.display()))?;
    if let Ok(snx) = SnxPcb::parse(&content) {
        Ok(snx.board)
    } else {
        serde_json::from_str(&content)
            .map_err(|e| format!("Failed to parse board '{}': {e}", path.display()))
    }
}

pub fn load_schematic_file(path: &Path) -> Result<SchematicSheet, String> {
    let content = std::fs::read_to_string(path)
        .map_err(|e| format!("Failed to read schematic '{}': {e}", path.display()))?;
    if let Ok(snx) = SnxSchematic::parse(&content) {
        Ok(snx.sheet)
    } else {
        serde_json::from_str(&content)
            .map_err(|e| format!("Failed to parse schematic '{}': {e}", path.display()))
    }
}

pub fn write_board_file(path: &Path, board: &PcbBoard) -> Result<(), String> {
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    let payload = if ext == "json" {
        serde_json::to_string_pretty(board)
            .map_err(|e| format!("Failed to serialize PCB JSON: {e}"))?
    } else {
        SnxPcb::new(board.clone())
            .write_string()
            .map_err(|e| format!("Failed to serialize SnxPcb: {e}"))?
    };
    atomic_write(path, payload.as_bytes())
        .map_err(|e| format!("Failed to write board '{}': {e}", path.display()))
}

pub fn write_schematic_file(path: &Path, sheet: &SchematicSheet) -> Result<(), String> {
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    let payload = if ext == "json" {
        serde_json::to_string_pretty(sheet)
            .map_err(|e| format!("Failed to serialize Schematic JSON: {e}"))?
    } else {
        SnxSchematic::new(sheet.clone())
            .write_string()
            .map_err(|e| format!("Failed to serialize SnxSchematic: {e}"))?
    };
    atomic_write(path, payload.as_bytes())
        .map_err(|e| format!("Failed to write schematic '{}': {e}", path.display()))
}

/// Oxide MCP Handler dispatching agent requests to core document engines.
pub struct McpServer;


mod tools_checks;
mod tools_export;
mod tools_mutate;
mod tools_read;
mod tools_schema;

impl McpServer {
    /// Dispatch a single MCP JSON-RPC request.
    pub fn handle_request(
        req: &McpRequest,
        sheet: Option<&SchematicSheet>,
        board: Option<&PcbBoard>,
    ) -> McpResponse {
        let mut ctx = McpContext {
            schematic: sheet.cloned(),
            board: board.cloned(),
            ..McpContext::default()
        };
        Self::handle_request_with_context(req, &mut ctx)
    }

    /// Dispatch any MCP JSON-RPC request against a mutable [`McpContext`].
    pub fn handle_request_with_context(req: &McpRequest, ctx: &mut McpContext) -> McpResponse {
        match req.method.as_str() {
            "initialize" => McpResponse::ok(
                req.id.clone(),
                json!({
                    "protocolVersion": "2024-11-05",
                    "capabilities": {
                        "tools": { "listChanged": false },
                        "resources": { "subscribe": false, "listChanged": false },
                        "prompts": { "listChanged": false }
                    },
                    "serverInfo": {
                        "name": "oxide-eda-mcp",
                        "version": env!("CARGO_PKG_VERSION")
                    }
                }),
            ),
            "notifications/initialized" | "initialized" | "ping" => {
                McpResponse::ok(req.id.clone(), json!({}))
            }
            "tools/list" => {
                let tools: Vec<Value> = Self::list_tools()
                    .into_iter()
                    .map(|t| {
                        json!({
                            "name": t.name,
                            "description": t.description,
                            "category": t.category,
                            "inputSchema": t.input_schema,
                            "input_schema": t.input_schema,
                        })
                    })
                    .collect();
                McpResponse::ok(req.id.clone(), json!({ "tools": tools }))
            }
            "resources/list" => {
                let mut resources = vec![json!({
                    "uri": "oxide://altium/catalog/stats",
                    "name": "Altium Designer UI Catalog Statistics",
                    "mimeType": "application/json"
                })];
                if ctx.schematic.is_some() {
                    resources.push(json!({
                        "uri": "oxide://schematic/active",
                        "name": "Active Schematic Sheet",
                        "mimeType": "application/json"
                    }));
                }
                if ctx.board.is_some() {
                    resources.push(json!({
                        "uri": "oxide://pcb/active",
                        "name": "Active PCB Board",
                        "mimeType": "application/json"
                    }));
                }
                McpResponse::ok(req.id.clone(), json!({ "resources": resources }))
            }
            "resources/read" => {
                let uri = req.params.get("uri").and_then(|v| v.as_str()).unwrap_or("");
                match uri {
                    "oxide://altium/catalog/stats" => {
                        let stats = AltiumCatalog::global().stats();
                        McpResponse::ok(
                            req.id.clone(),
                            json!({
                                "contents": [{
                                    "uri": uri,
                                    "mimeType": "application/json",
                                    "text": serde_json::to_string_pretty(&stats).unwrap_or_default()
                                }]
                            }),
                        )
                    }
                    "oxide://schematic/active" => match &ctx.schematic {
                        Some(sheet) => McpResponse::ok(
                            req.id.clone(),
                            json!({
                                "contents": [{
                                    "uri": uri,
                                    "mimeType": "application/json",
                                    "text": serde_json::to_string_pretty(sheet).unwrap_or_default()
                                }]
                            }),
                        ),
                        None => McpResponse::err(req.id.clone(), -32002, "No schematic loaded"),
                    },
                    "oxide://pcb/active" => match &ctx.board {
                        Some(board) => McpResponse::ok(
                            req.id.clone(),
                            json!({
                                "contents": [{
                                    "uri": uri,
                                    "mimeType": "application/json",
                                    "text": serde_json::to_string_pretty(board).unwrap_or_default()
                                }]
                            }),
                        ),
                        None => McpResponse::err(req.id.clone(), -32002, "No PCB board loaded"),
                    },
                    _ => McpResponse::err(
                        req.id.clone(),
                        -32602,
                        format!("Unknown resource URI: {uri}"),
                    ),
                }
            }
            "prompts/list" => McpResponse::ok(
                req.id.clone(),
                json!({
                    "prompts": [
                        {
                            "name": "drc_audit",
                            "description": "Audit active PCB design rules, clearances, and manufacturing readiness"
                        },
                        {
                            "name": "altium_migration",
                            "description": "Import Altium Designer binaries and verify schematic/PCB parity"
                        },
                        {
                            "name": "impedance_budget",
                            "description": "Compute controlled impedance stackup parameters for target Z0"
                        }
                    ]
                }),
            ),
            "prompts/get" => {
                let name = req
                    .params
                    .get("name")
                    .and_then(|v| v.as_str())
                    .unwrap_or("drc_audit");
                let text = match name {
                    "drc_audit" => {
                        "1. Call read_pcb with include_details=true.\n2. Call run_drc and list_violations.\n3. Propose or apply fix_violation strategies and re-run run_drc."
                    }
                    "altium_migration" => {
                        "1. Call import_altium with input_path.\n2. Run run_erc / run_drc.\n3. Verify BOM via export_bom and netlist via export_netlist."
                    }
                    "impedance_budget" => {
                        "1. Inspect board layers via read_pcb.\n2. Compute microstrip/stripline/differential Z0 via calculate_impedance."
                    }
                    _ => {
                        "Inspect design with read_schematic and read_pcb, then validate with run_erc and run_drc."
                    }
                };
                McpResponse::ok(
                    req.id.clone(),
                    json!({
                        "description": format!("Oxide EDA workflow prompt: {name}"),
                        "messages": [{
                            "role": "user",
                            "content": { "type": "text", "text": text }
                        }]
                    }),
                )
            }
            "tools/call" => {
                let tool_name = req
                    .params
                    .get("name")
                    .and_then(|v| v.as_str())
                    .unwrap_or("");
                let args = req
                    .params
                    .get("arguments")
                    .cloned()
                    .unwrap_or_else(|| json!({}));

                match Self::call_tool(tool_name, &args, ctx) {
                    Ok(value) => McpResponse::ok(req.id.clone(), value),
                    Err((code, msg)) => McpResponse::err(req.id.clone(), code, msg),
                }
            }
            _ => McpResponse::err(
                req.id.clone(),
                -32601,
                format!("Invalid MCP request method: {}", req.method),
            ),
        }
    }

    /// Execute a named MCP/UTCP tool against [`McpContext`].
    pub fn call_tool(
        tool_name: &str,
        args: &Value,
        ctx: &mut McpContext,
    ) -> Result<Value, (i32, String)> {
        match tool_name {
            "read_schematic" => Self::tool_read_schematic(args, ctx),
            "read_pcb" => Self::tool_read_pcb(args, ctx),
            "query_design" => Self::tool_query_design(args, ctx),
            "run_erc" => Self::tool_run_erc(args, ctx),
            "run_drc" => Self::tool_run_drc(args, ctx),
            "mid_drc" => Self::tool_mid_drc(args, ctx),
            "variant_bom" => Self::tool_variant_bom(args, ctx),
            "quicknav" => Self::tool_quicknav(args, ctx),
            "export_mcad" => Self::tool_export_mcad(args, ctx),
            "parse_dru" => Self::tool_parse_dru(args),
            "export_sim_deck" => Self::tool_export_sim_deck(args, ctx),
            "measure_distance" => Self::tool_measure_distance(args),
            "harness_validate" => Self::tool_harness_validate(args),
            "list_violations" => Self::tool_list_violations(args, ctx),
            "place_component" => Self::tool_place_component(args, ctx),
            "route_net" => Self::tool_route_net(args, ctx),
            "fix_violation" => Self::tool_fix_violation(args, ctx),
            "run_eco" => Self::tool_run_eco(args, ctx),
            "import_altium" => Self::tool_import_altium(args, ctx),
            "export_bom" => Self::tool_export_bom(args, ctx),
            "export_netlist" => Self::tool_export_netlist(args, ctx),
            "export_cam" => Self::tool_export_cam(args, ctx),
            "calculate_impedance" => Self::tool_calculate_impedance(args),
            "altium_catalog_search" => Self::tool_altium_catalog_search(args),
            "altium_command_describe" => Self::tool_altium_command_describe(args),
            "save_design" => Self::tool_save_design(args, ctx),
            "design_review" => Self::tool_design_review(args, ctx),
            _ => Err((-32601, format!("Unknown MCP tool: {tool_name}"))),
        }
    }

}

#[cfg(test)]
mod tests;
