//! Headless CLI binary for Oxide EDA CI/CD and automation.

mod aeda_cli;
mod mcad_cli;
mod protocol_cli;
mod render_cli;

use aeda_cli::{AedaArgs, run_aeda_command};
use clap::{Parser, Subcommand};
use oxide_output::{
    ExcellonExporter, GerberExporter, GerberOptions, OutputJobConfig, OutputJobRunner,
    PickAndPlaceExporter, PickAndPlaceOptions,
};
use oxide_rules::ConstraintManager;
use oxide_types::pcb::PcbBoard;
use protocol_cli::{
    AltiumCatalogArgs, McpArgs, UtcpArgs, run_altium_catalog_command, run_mcp_command,
    run_utcp_command,
};
use render_cli::RenderArgs;
use std::path::{Path, PathBuf};

fn load_board(path: &Path) -> Result<PcbBoard, Box<dyn std::error::Error>> {
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    if ext == "kicad_pcb" || ext.ends_with("_pcb") {
        let content = std::fs::read_to_string(path)?;
        return Ok(oxide_sexpr_importer::parse_sexpr_pcb(&content)?);
    }
    if ext == "pcbdoc" {
        let bytes = std::fs::read(path)?;
        return Ok(oxide_altium_importer::import_pcbdoc_bytes(&bytes)?);
    }
    // Phase F niche: mmap + zero-copy slicing for `.snx*` / `.oxpcb` payloads —
    // the parser reads the mapped page-cache slice directly (no
    // `read()` staging copy). Falls back to `read_to_string` when the
    // map fails (empty file, exotic filesystem).
    if let Ok(mapped) = oxide_types::format::mmap_load_bytes(path) {
        let content: &str = std::str::from_utf8(&mapped)?;
        if let Ok(snx) = oxide_types::format::SnxPcb::parse(content) {
            return Ok(snx.board);
        }
        let pcb: PcbBoard = serde_json::from_str(content)?;
        return Ok(pcb);
    }
    let content = std::fs::read_to_string(path)?;
    if let Ok(snx) = oxide_types::format::SnxPcb::parse(&content) {
        Ok(snx.board)
    } else {
        let pcb: PcbBoard = serde_json::from_str(&content)?;
        Ok(pcb)
    }
}

/// Bounding extent of the board outline: `(min_x, min_y, max_x,
/// max_y)` in mm. Fails honestly on an outlineless board (the flex
/// preview has no length/width to fold).
fn outline_bounds(board: &PcbBoard) -> Result<(f64, f64, f64, f64), Box<dyn std::error::Error>> {
    let mut min_x = f64::MAX;
    let mut min_y = f64::MAX;
    let mut max_x = f64::MIN;
    let mut max_y = f64::MIN;
    if board.outline.is_empty() {
        return Err("board has no outline — flex preview needs an extent".into());
    }
    for p in &board.outline {
        min_x = min_x.min(p.x);
        min_y = min_y.min(p.y);
        max_x = max_x.max(p.x);
        max_y = max_y.max(p.y);
    }
    Ok((min_x, min_y, max_x, max_y))
}

fn load_schematic(
    path: &Path,
) -> Result<oxide_types::schematic::SchematicSheet, Box<dyn std::error::Error>> {
    // F1 dispatch — AEDA v2.0 (`.oxsch` canonical, `.aeda` bundle) and
    // the legacy token codec (`.docsch`) load through their own codecs;
    // everything else takes the `.snxsch` / JSON path below.
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    match ext.as_str() {
        "oxsch" | "aeda" => {
            let doc = oxide_aeda::mmap_load_aeda(path)?;
            return Ok(oxide_aeda::aeda_to_sheet(&doc));
        }
        "docsch" => {
            let doc = oxide_doc::read_doc(path)?;
            return Ok(oxide_engine::doc_io::doc_to_sheet(&doc));
        }
        "kicad_sch" => {
            let content = std::fs::read_to_string(path)?;
            return Ok(oxide_sexpr_importer::parse_sexpr_schematic(&content)?);
        }
        _ if ext.ends_with("_sch") => {
            let content = std::fs::read_to_string(path)?;
            return Ok(oxide_sexpr_importer::parse_sexpr_schematic(&content)?);
        }
        _ => {}
    }
    // Phase F niche: mmap + zero-copy slicing for `.snx*` payloads
    // (see `load_board`).
    if let Ok(mapped) = oxide_types::format::mmap_load_bytes(path) {
        let content: &str = std::str::from_utf8(&mapped)?;
        if let Ok(snx) = oxide_types::format::SnxSchematic::parse(content) {
            return Ok(snx.sheet);
        }
        let sheet = serde_json::from_str(content)?;
        return Ok(sheet);
    }
    let content = std::fs::read_to_string(path)?;
    if let Ok(snx) = oxide_types::format::SnxSchematic::parse(&content) {
        Ok(snx.sheet)
    } else {
        let sheet = serde_json::from_str(&content)?;
        Ok(sheet)
    }
}

#[derive(serde::Deserialize, serde::Serialize)]
struct GoldenBomItem {
    pub refdes: String,
    pub value: String,
    pub footprint: String,
}

/// One harness entry in the `harness` op's JSON input (F1).
#[derive(serde::Deserialize, serde::Serialize)]
struct HarnessEntryJson {
    pub connector: String,
    pub signal: String,
    pub gauge_mm2: f64,
    #[serde(default)]
    pub twist_pair: bool,
    #[serde(default)]
    pub shielded: bool,
}

#[derive(Parser)]
#[command(name = "oxide")]
#[command(about = "Headless CLI tool for Oxide EDA: DRC, ERC, CAM and Release automation", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// AEDA v2.0 neuro-symbolic file verify & keyed-delta patch loop
    Aeda(AedaArgs),
    /// Run Design Rule Check (DRC) against PCB board and rules
    Drc {
        #[arg(short, long)]
        board: PathBuf,
        #[arg(short, long)]
        rules: Option<PathBuf>,
    },
    /// Generate CAM manufacturing outputs (Gerber, Drill, Pick-and-Place)
    Cam {
        #[arg(short, long)]
        board: PathBuf,
        #[arg(short, long)]
        out_dir: PathBuf,
    },
    /// Run an automated Output Job file (.snxoutjob)
    Outjob {
        #[arg(short, long)]
        job: PathBuf,
        #[arg(short, long)]
        board: PathBuf,
        #[arg(short, long)]
        out_dir: PathBuf,
    },
    /// Generate IPC-2581C intelligent manufacturing package
    Ipc2581 {
        #[arg(short, long)]
        board: PathBuf,
        #[arg(short, long)]
        out: PathBuf,
    },
    /// Generate ODB++ v8.1 manufacturing package
    Odbpp {
        #[arg(short, long)]
        board: PathBuf,
        #[arg(short, long)]
        out_dir: PathBuf,
    },
    /// Import an Altium Designer file (.SchDoc, .PcbDoc, .SchLib, .PcbLib, .IntLib) to native Oxide format
    ImportAltium {
        #[arg(short, long)]
        input: PathBuf,
        #[arg(short, long)]
        out: Option<PathBuf>,
    },
    /// Import a Gerber/NC-Drill fabrication set to an editable board
    /// (P1/C1 — CAMtastic-equivalent fab-data intake).
    ImportGerber {
        /// Directory containing Gerber + NC Drill files.
        #[arg(short, long)]
        input: PathBuf,
        /// Output board path (`.snxpcb` or `.json`).
        #[arg(short, long)]
        out: Option<PathBuf>,
    },
    /// Export a board to Altium `.PcbDoc` (P14/B11 write-back slice).
    ExportAltium {
        /// Input board (`.snxpcb`, or JSON).
        #[arg(short, long)]
        board: PathBuf,
        /// Output `.PcbDoc` path.
        #[arg(short, long)]
        out: PathBuf,
    },
    /// Export a schematic to Altium `.SchDoc` (P3 write-back slice).
    ExportSchdoc {
        /// Input schematic (`.snxsch`, `.oxsch`, `.docsch`, or JSON).
        #[arg(short, long)]
        schematic: PathBuf,
        /// Output `.SchDoc` path.
        #[arg(short, long)]
        out: PathBuf,
    },
    /// Compare board connectivity against an IPC-D-356 reference netlist
    /// (C2 — Altium `Tools → Netlist → Extract + Compare`, the
    /// Netlist-Compare.rpt equivalent). Exit code 1 when the report is
    /// not clean.
    NetlistCompare {
        /// Input board (`.snxpcb`, or JSON) to extract connectivity from.
        #[arg(long)]
        board: PathBuf,
        /// IPC-D-356-A reference netlist file.
        #[arg(long)]
        reference: PathBuf,
        /// Also write the report to this path.
        #[arg(long)]
        out: Option<PathBuf>,
    },
    /// Run holistic CI/CD quality gate checking ERC, DRC, stackup impedance, and BOM drift
    Check {
        #[arg(short, long)]
        board: PathBuf,
        #[arg(short, long)]
        schematic: Option<PathBuf>,
        #[arg(short, long)]
        rules: Option<PathBuf>,
        #[arg(long)]
        golden_bom: Option<PathBuf>,
        #[arg(long)]
        target_z0: Option<f64>,
        #[arg(long, default_value_t = 5.0)]
        max_z0_error_pct: f64,
    },
    /// Automated panelization with rails, tooling holes, fiducials, and V-scores
    Panel {
        #[arg(short, long)]
        board: PathBuf,
        #[arg(short, long)]
        out: PathBuf,
        #[arg(long, default_value_t = 2)]
        cols: u32,
        #[arg(long, default_value_t = 2)]
        rows: u32,
        #[arg(long, default_value_t = 2.0)]
        spacing_x: f64,
        #[arg(long, default_value_t = 2.0)]
        spacing_y: f64,
        #[arg(long, default_value_t = 5.0)]
        rail_width: f64,
    },
    /// Generate Pick-and-Place (CPL / Centroid) XY placement file
    PickAndPlace {
        #[arg(short, long)]
        board: PathBuf,
        #[arg(short, long)]
        out: PathBuf,
    },
    /// Generate Bill of Materials (BOM) and assert zero drift against golden specification
    Bom {
        #[arg(short, long)]
        board: PathBuf,
        #[arg(short, long)]
        out: Option<PathBuf>,
        #[arg(long)]
        golden: Option<PathBuf>,
    },
    /// Per-object-class navigation inventory (H2H-PLAN J3, Altium
    /// QuickNav parity): every object class of the active document with
    /// its instances in document order. The same
    /// `oxide_types::quicknav::build_classes` derivation the QuickNav
    /// panel renders and the MCP `quicknav` tool returns.
    Quicknav {
        /// Input board (`.snxpcb`, or JSON).
        #[arg(short, long)]
        board: Option<PathBuf>,
        /// Input schematic (`.snxsch`, or JSON). Wins when both given.
        #[arg(short, long)]
        schematic: Option<PathBuf>,
    },
    /// Rich Model Context Protocol (MCP) server, tool caller, schema inspector, and batch runner
    Mcp(McpArgs),
    /// Rich Universal Tool Call Protocol (UTCP) manifest, tool caller, validator, and batch pipeline
    Utcp(UtcpArgs),
    /// Search, inspect, and audit the 3,017-entry command compatibility catalog
    #[command(alias = "altium")]
    AltiumCatalog(AltiumCatalogArgs),
    /// Headless 3D board render to PNG (KiCad `pcb render` parity subset)
    Render(RenderArgs),
    /// MCAD co-design bridge (H2H-PLAN B4 — OrCAD parity): STEP AP242
    /// B-Rep + AutoCAD DXF + OrCAD IDX V6 exchange from one board.
    Mcad {
        /// Input board (`.snxpcb`, or JSON).
        board: PathBuf,
        /// Output directory for the three artifacts.
        out_dir: PathBuf,
    },
    /// KiCad `.kicad_dru` custom-rules surface (H2H-PLAN D1):
    /// parse + summarize a rules file; `--toml` also writes the
    /// git-diffable TOML carrier twin.
    Dru {
        /// Input `.kicad_dru` (or TOML-carrier) rules file.
        file: PathBuf,
        /// Also write the TOML carrier to this path.
        #[arg(long)]
        toml: Option<PathBuf>,
    },
    /// PSpice deck export (H2H-PLAN E3): build the simulation deck
    /// for a schematic sheet and write it for external PSpice/ngspice
    /// runs.
    SimDeck {
        /// Input schematic (`.snxsch` or JSON).
        schematic: PathBuf,
        /// Output `.cir` deck path.
        out: PathBuf,
    },
    /// Point-to-point measurement (H2H-PLAN C11): the same engine the
    /// GUI measure overlay uses, headless.
    Measure {
        /// `p2pss` (straight first→last distance) or `p2pms` (chained
        /// sum of consecutive segments).
        mode: String,
        /// First point as `x,y` in mm.
        from: String,
        /// Second point as `x,y` in mm.
        to: String,
    },
    /// Harness design validation (H2H-PLAN F1): validate a
    /// wiring-diagram entry list (JSON) and print the manufacturing
    /// cut list.
    Harness {
        /// JSON array of harness entries
        /// (`{connector, signal, gauge_mm2, twist_pair?, shielded?}`).
        entries: PathBuf,
    },
    /// Draftsman engineering drawing export (H2H-PLAN G1): ASME
    /// Y14.5 SVG sheet — fabrication view, drill-table legend,
    /// GD&T callout block.
    Draftsman {
        /// Input board (`.snxpcb`, or JSON).
        board: PathBuf,
        /// Output `.svg` sheet path.
        out: PathBuf,
    },
    /// List all 17 natively supported 2D vector, CAD, and font formats.
    VectorFormats,
    /// Convert between any of the 17 supported 2D vector/CAD/font formats.
    VectorConvert {
        input: PathBuf,
        output: PathBuf,
    },
    /// Board statistics report (H2H-PLAN G5: KiCad's `stats` export
    /// parity — the matrix's evidence row).
    Stats {
        /// Input board (`.snxpcb`, or JSON).
        board: PathBuf,
    },
    /// Web review surface (H2H-PLAN I3 — the OrCAD web-viewer /
    /// Altium snapshot-sharing counterpart): render a self-contained
    /// HTML review page (board summary + ERC/DRC violations) a
    /// reviewer opens in any browser, or CI diffs like any golden.
    ReviewHtml {
        /// Input board (`.snxpcb`, or JSON).
        board: PathBuf,
        /// Optional schematic (`.snxsch`) for ERC violations.
        #[arg(long)]
        schematic: Option<PathBuf>,
        /// Output HTML path (default: `<board>.review.html`).
        #[arg(long)]
        out: Option<PathBuf>,
    },
    #[command(visible_alias = "upgrade")]
    Migrate {
        file: PathBuf,
        #[arg(long)]
        out: Option<PathBuf>,
    },
    /// Export the board's 3D mesh as a glTF 2.0 binary (Blender /
    /// Meshy / any glTF consumer) — H2H-PLAN B5.
    ExportGlb {
        /// Input board (`.snxpcb`, or JSON).
        board: PathBuf,
        /// Output `.glb` path.
        out: PathBuf,
    },
    /// Flex bend preview (H2H-PLAN B6): fold the board's flex
    /// substacks to `angle_deg` and export the folded ribbon as GLB.
    /// One bend zone per flex substack, board length divided evenly
    /// (documented interpretation — substacks carry no x-extent).
    FlexPreview {
        /// Input board (`.snxpcb`, or JSON).
        board: PathBuf,
        /// Fold angle in degrees (0 = flat, 90 = vertical fold).
        angle_deg: f32,
        /// Output `.glb` path.
        out: PathBuf,
    },
    /// MCAD / STEP / DFM / sheet-metal / CPU PBR oracle subcommands.
    #[command(flatten)]
    McadSuite(mcad_cli::McadCommand),
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let cli = Cli::parse();

    match cli.command {
        Commands::Aeda(args) => {
            run_aeda_command(args)?;
        }
        Commands::Drc { board, rules } => {
            println!("Oxide EDA DRC Validator");
            println!("Loading PCB: {}", board.display());
            let pcb = load_board(&board)?;

            let cm = match rules {
                Some(r_path) => {
                    println!("Loading rules: {}", r_path.display());
                    ConstraintManager::from_file(r_path)
                        .map_err(|e| format!("Failed to read rules: {e}"))?
                }
                None => {
                    if pcb.layers.len() > 6 || pcb.vias.iter().any(|v| v.drill < 0.25) {
                        println!(
                            "Using HDI advanced default rules (board has {} layers, microvias)",
                            pcb.layers.len()
                        );
                        ConstraintManager::hdi_advanced_default()
                    } else {
                        println!("Using standard default rules");
                        ConstraintManager::standard_default()
                    }
                }
            };

            println!(
                "Loaded PCB with {} footprints, {} segments, {} vias",
                pcb.footprints.len(),
                pcb.segments.len(),
                pcb.vias.len()
            );

            println!("Running DRC validation across {} rules...", cm.rules.len());
            let violations = cm.run_drc(&pcb);

            if violations.is_empty() {
                println!("DRC Check Passed: 0 violations found.");
            } else {
                eprintln!("\n=======================================================");
                eprintln!("DRC FAILED: {} violation(s) detected", violations.len());
                eprintln!("=======================================================");
                for (idx, v) in violations.iter().enumerate() {
                    eprintln!(
                        "[{}] {:?}: {} (Required: {}, Actual: {})",
                        idx + 1,
                        v.violation_type,
                        v.message,
                        v.required_value,
                        v.actual_value
                    );
                    if let Some((x, y)) = v.location {
                        eprintln!("    Location: ({:.3} mm, {:.3} mm)", x, y);
                    }
                    if !v.object_ids.is_empty() {
                        eprintln!("    Objects: {}", v.object_ids.join(", "));
                    }
                }
                std::process::exit(1);
            }
        }
        Commands::Cam { board, out_dir } => {
            println!("Oxide EDA CAM Release Exporter");
            std::fs::create_dir_all(&out_dir)?;

            let pcb = load_board(&board)?;

            // 1. Gerbers
            let gerber_exp = GerberExporter::new(GerberOptions::default());
            let g_outputs = gerber_exp.export_board(&pcb)?;
            for g in g_outputs {
                let p = out_dir.join(&g.filename);
                oxide_types::atomic_io::atomic_write(&p, g.content.as_bytes())?;
                println!("Exported Gerber: {}", p.display());
            }

            // 2. Excellon Drill
            let drill_exp = ExcellonExporter::new();
            let d_outputs = drill_exp.export_board(&pcb)?;
            for d in d_outputs {
                let p = out_dir.join(&d.filename);
                oxide_types::atomic_io::atomic_write(&p, d.content.as_bytes())?;
                println!("Exported Drill: {}", p.display());
            }

            // 3. Pick and Place
            let pnp_exp = PickAndPlaceExporter::new(PickAndPlaceOptions::default());
            let pnp_csv = pnp_exp.export(&pcb)?;
            let pnp_path = out_dir.join("pick_and_place.csv");
            oxide_types::atomic_io::atomic_write(&pnp_path, pnp_csv.as_bytes())?;
            println!("Exported Pick and Place: {}", pnp_path.display());

            println!("CAM Export Completed Successfully to {}", out_dir.display());
        }
        Commands::Outjob {
            job,
            board,
            out_dir,
        } => {
            println!("Oxide EDA Output Job Runner: {}", job.display());
            std::fs::create_dir_all(&out_dir)?;

            let pcb = load_board(&board)?;

            let job_content = std::fs::read_to_string(&job)?;
            let config: OutputJobConfig = serde_json::from_str(&job_content)?;

            let empty_ctx = oxide_output::ExportContext {
                sheets: Vec::new(),
                metadata: oxide_output::ProjectMetadata::default(),
                netlist: None,
                netlist_sheets: Vec::new(),
            };
            let pkg = OutputJobRunner::run(&config, &empty_ctx, &pcb)?;
            pkg.write_to_disk(&out_dir)?;

            println!(
                "Output Job Completed: Package written to {}",
                out_dir.display()
            );
        }
        Commands::Ipc2581 { board, out } => {
            println!("Oxide EDA IPC-2581C Exporter: {}", board.display());
            let pcb = load_board(&board)?;

            let opts = oxide_output::Ipc2581Options::default();
            let res = oxide_output::export_ipc2581(&pcb, &opts)?;
            oxide_types::atomic_io::atomic_write(&out, res.xml_content.as_bytes())?;
            println!("IPC-2581C Export written to {}", out.display());
        }
        Commands::Odbpp { board, out_dir } => {
            println!("Oxide EDA ODB++ v8.1 Exporter: {}", board.display());
            std::fs::create_dir_all(&out_dir)?;

            let pcb = load_board(&board)?;

            let pkg = oxide_output::export_odbpp_package(&pcb)?;
            for file in &pkg.files {
                let full_path = out_dir.join(&file.relative_path);
                if let Some(parent) = full_path.parent() {
                    std::fs::create_dir_all(parent)?;
                }
                oxide_types::atomic_io::atomic_write(&full_path, file.content.as_bytes())?;
            }
            println!(
                "ODB++ Export Completed: {} files written to {}",
                pkg.files.len(),
                out_dir.display()
            );
        }
        Commands::ImportAltium { input, out } => {
            println!("Oxide EDA Altium Importer: {}", input.display());
            let result = oxide_altium_importer::import_altium_file(&input)
                .map_err(|e| format!("Altium import failed: {e}"))?;

            match &result {
                oxide_altium_importer::AltiumImportResult::Schematic(sheet) => {
                    println!(
                        "Successfully parsed Schematic Sheet: {} symbols, {} wires, {} labels",
                        sheet.symbols.len(),
                        sheet.wires.len(),
                        sheet.labels.len()
                    );
                    if let Some(out_path) = out {
                        let content = oxide_types::format::SnxSchematic::new(sheet.clone())
                            .write_string()
                            .map_err(|e| format!("Failed to serialize schematic: {e}"))?;
                        oxide_types::atomic_io::atomic_write(&out_path, content.as_bytes())?;
                        println!("Wrote native schematic to {}", out_path.display());
                    }
                }
                oxide_altium_importer::AltiumImportResult::Pcb(board) => {
                    println!(
                        "Successfully parsed PCB Board: {} footprints, {} tracks, {} vias, {} zones",
                        board.footprints.len(),
                        board.segments.len(),
                        board.vias.len(),
                        board.zones.len()
                    );
                    if let Some(out_path) = out {
                        let content = oxide_types::format::SnxPcb::new(board.clone())
                            .write_string()
                            .map_err(|e| format!("Failed to serialize PCB: {e}"))?;
                        oxide_types::atomic_io::atomic_write(&out_path, content.as_bytes())?;
                        println!("Wrote native PCB board to {}", out_path.display());
                    }
                }
                oxide_altium_importer::AltiumImportResult::SymbolLibrary(symbols) => {
                    println!(
                        "Successfully parsed Schematic Symbol Library: {} symbols",
                        symbols.len()
                    );
                    if let Some(out_path) = out {
                        let json = serde_json::to_string_pretty(symbols)?;
                        oxide_types::atomic_io::atomic_write(&out_path, json.as_bytes())?;
                        println!("Wrote native symbol library to {}", out_path.display());
                    }
                }
                oxide_altium_importer::AltiumImportResult::FootprintLibrary(fps) => {
                    println!(
                        "Successfully parsed PCB Footprint Library: {} footprints",
                        fps.len()
                    );
                    if let Some(out_path) = out {
                        let json = serde_json::to_string_pretty(fps)?;
                        oxide_types::atomic_io::atomic_write(&out_path, json.as_bytes())?;
                        println!("Wrote native footprint library to {}", out_path.display());
                    }
                }
                oxide_altium_importer::AltiumImportResult::IntegratedLibrary(intlib) => {
                    println!(
                        "Successfully parsed Integrated Library: {} symbols, {} footprints",
                        intlib.symbols.len(),
                        intlib.footprints.len()
                    );
                    if let Some(out_path) = out {
                        let json = serde_json::to_string_pretty(intlib)?;
                        oxide_types::atomic_io::atomic_write(&out_path, json.as_bytes())?;
                        println!("Wrote native integrated library to {}", out_path.display());
                    }
                }
            }
        }
        Commands::ExportAltium { board, out } => {
            let pcb = load_board(&board)?;
            let bytes = oxide_altium_importer::export_pcbdoc_bytes(&pcb)
                .map_err(|e| format!("Altium export failed: {e}"))?;
            oxide_types::atomic_io::atomic_write(&out, &bytes)?;
            println!("Wrote {} bytes to {}", bytes.len(), out.display());
        }
        Commands::ExportSchdoc { schematic, out } => {
            let sheet = load_schematic(&schematic)?;
            let bytes = oxide_altium_importer::export_schdoc_bytes(&sheet)
                .map_err(|e| format!("Altium .SchDoc export failed: {e}"))?;
            oxide_types::atomic_io::atomic_write(&out, &bytes)?;
            println!("Wrote {} bytes to {}", bytes.len(), out.display());
        }
        Commands::ImportGerber { input, out } => {
            let template = oxide_gerber_import::default_layer_template();
            let set = oxide_gerber_import::import_gerber_set(&input, &template)
                .map_err(|e| format!("Gerber import failed: {e}"))?;
            let hits = set.drill.as_ref().map(|d| d.hits.len()).unwrap_or(0);
            let segs: usize = set.gerbers.iter().map(|g| g.segments.len()).sum();
            let flashes: usize = set.gerbers.iter().map(|g| g.flashes.len()).sum();
            println!(
                "Gerber set: {} layer file(s), {} segments, {} flashes, {} drill hits",
                set.gerbers.len(),
                segs,
                flashes,
                hits
            );
            for g in &set.gerbers {
                println!(
                    "  {} -> {:?} ({} apertures)",
                    g.source,
                    g.layer_role,
                    g.apertures.len()
                );
            }
            if let Some(out_path) = out {
                let board = oxide_gerber_import::gerber_set_to_board(&set);
                oxide_ai::mcp::write_board_file(&out_path, &board)
                    .map_err(|e| format!("board write failed: {e}"))?;
                println!("Wrote board skeleton to {}", out_path.display());
            }
        }
        Commands::NetlistCompare {
            board,
            reference,
            out,
        } => {
            let pcb = load_board(&board)?;
            let reference_nl = oxide_net::ipcd356::Ipcd356Netlist::parse_file(&reference)
                .map_err(|e| format!("IPC-D-356 reference parse failed: {e}"))?;
            let extracted = oxide_net::extract_connectivity(&pcb);
            let report = oxide_net::compare_netlists(&reference_nl, &extracted);
            let text = report.format_report();
            print!("{text}");
            if let Some(out_path) = out {
                oxide_types::atomic_io::atomic_write(&out_path, text.as_bytes())?;
                eprintln!("Report written to {}", out_path.display());
            }
            if !report.is_clean() {
                std::process::exit(1);
            }
        }
        Commands::Check {
            board,
            schematic,
            rules,
            golden_bom,
            target_z0,
            max_z0_error_pct,
        } => {
            println!("=======================================================");
            println!("Oxide EDA Headless CI/CD Holistic Quality Gate");
            println!("=======================================================");

            // 1. ERC (Electrical Rules Check)
            if let Some(sch_path) = schematic {
                println!(
                    "--> [Gate 1/4] Running Electrical Rules Check (ERC): {}",
                    sch_path.display()
                );
                let sheet = load_schematic(&sch_path)?;
                let erc_violations = oxide_erc::run(&sheet);
                let err_count = erc_violations
                    .iter()
                    .filter(|v| v.severity == oxide_erc::Severity::Error)
                    .count();

                if err_count > 0 {
                    eprintln!("ERC GATE FAILED: {} error(s) detected", err_count);
                    for v in erc_violations
                        .iter()
                        .filter(|v| v.severity == oxide_erc::Severity::Error)
                    {
                        eprintln!("  [ERC ERROR] {:?}: {}", v.rule, v.message);
                    }
                    std::process::exit(2);
                } else {
                    println!(
                        "    ERC Gate: PASSED (0 errors, {} warnings)",
                        erc_violations.len()
                    );
                }
            } else {
                println!("--> [Gate 1/4] ERC: Skipped (no schematic provided)");
            }

            // 2. DRC (Design Rule Check)
            println!(
                "--> [Gate 2/4] Running Design Rule Check (DRC): {}",
                board.display()
            );
            let pcb = load_board(&board)?;
            let cm = match rules {
                Some(r_path) => ConstraintManager::from_file(r_path)
                    .map_err(|e| format!("Failed to read rules: {e}"))?,
                None => {
                    if pcb.layers.len() > 6 || pcb.vias.iter().any(|v| v.drill < 0.25) {
                        println!(
                            "    Using HDI advanced default rules (board has {} layers, microvias)",
                            pcb.layers.len()
                        );
                        ConstraintManager::hdi_advanced_default()
                    } else {
                        println!("    Using standard default rules");
                        ConstraintManager::standard_default()
                    }
                }
            };
            let drc_violations = cm.run_drc_parallel(&pcb);
            if !drc_violations.is_empty() {
                eprintln!(
                    "DRC GATE FAILED: {} violation(s) detected",
                    drc_violations.len()
                );
                for (idx, v) in drc_violations.iter().enumerate() {
                    eprintln!(
                        "  [{}] {:?}: {} (Required: {}, Actual: {})",
                        idx + 1,
                        v.violation_type,
                        v.message,
                        v.required_value,
                        v.actual_value
                    );
                }
                std::process::exit(1);
            } else {
                println!("    DRC Gate: PASSED (0 violations)");
            }

            // 3. Impedance Check
            if let Some(target) = target_z0 {
                println!(
                    "--> [Gate 3/4] Running Stackup Impedance Check (Target: {:.1} Ω)",
                    target
                );
                let default_trace_w = pcb.segments.first().map(|s| s.width).unwrap_or(0.15);
                let width_um = (default_trace_w * 1000.0).round() as i64;
                let calc_z0 = oxide_physics::ImpedanceCalculator::calculate_microstrip(
                    width_um, 100, // 100µm (0.10mm dielectric height above plane)
                    35,  // 35µm (1oz copper)
                    4.3, // Standard FR-4 permittivity
                );
                let error_pct = ((calc_z0 - target).abs() / target) * 100.0;
                println!(
                    "    Calculated Single-Ended Z0: {:.2} Ω (Deviation: {:.2}%)",
                    calc_z0, error_pct
                );
                if error_pct > max_z0_error_pct {
                    eprintln!(
                        "IMPEDANCE GATE FAILED: Z0 = {:.2} Ω deviates by {:.2}% (exceeds max {:.2}%)",
                        calc_z0, error_pct, max_z0_error_pct
                    );
                    std::process::exit(3);
                } else {
                    println!(
                        "    Impedance Gate: PASSED (Within {:.1}% tolerance)",
                        max_z0_error_pct
                    );
                }
            } else {
                println!("--> [Gate 3/4] Impedance Check: Skipped (no target specified)");
            }

            // 4. BOM Drift Gate
            if let Some(bom_path) = golden_bom {
                println!(
                    "--> [Gate 4/4] Running BOM Drift Gate: {}",
                    bom_path.display()
                );
                let golden_content = std::fs::read_to_string(&bom_path)?;
                let golden_items: Vec<GoldenBomItem> = serde_json::from_str(&golden_content)?;

                let mut golden_map: std::collections::HashMap<String, &GoldenBomItem> =
                    golden_items
                        .iter()
                        .map(|item| (item.refdes.clone(), item))
                        .collect();

                let mut drift_errors = Vec::new();
                for fp in &pcb.footprints {
                    if let Some(golden) = golden_map.remove(&fp.reference) {
                        if !golden.value.is_empty()
                            && !fp.value.is_empty()
                            && golden.value != fp.value
                        {
                            drift_errors.push(format!(
                                "Value mismatch on '{}': board has '{}', golden requires '{}'",
                                fp.reference, fp.value, golden.value
                            ));
                        }
                        if !golden.footprint.is_empty()
                            && !fp.footprint_id.is_empty()
                            && golden.footprint != fp.footprint_id
                        {
                            drift_errors.push(format!(
                                "Footprint mismatch on '{}': board has '{}', golden requires '{}'",
                                fp.reference, fp.footprint_id, golden.footprint
                            ));
                        }
                    } else {
                        drift_errors.push(format!(
                            "Untracked component on board: '{}' (Value: '{}', Footprint: '{}')",
                            fp.reference, fp.value, fp.footprint_id
                        ));
                    }
                }

                for (missing_ref, _) in golden_map {
                    drift_errors.push(format!("Missing component from board: '{missing_ref}'"));
                }

                if !drift_errors.is_empty() {
                    eprintln!(
                        "BOM DRIFT GATE FAILED: {} discrepancy(ies) detected",
                        drift_errors.len()
                    );
                    for err in &drift_errors {
                        eprintln!("  [BOM DRIFT] {err}");
                    }
                    std::process::exit(4);
                } else {
                    println!("    BOM Drift Gate: PASSED (0 drift against golden spec)");
                }
            } else {
                println!("--> [Gate 4/4] BOM Drift Gate: Skipped (no golden BOM provided)");
            }

            println!("\n=======================================================");
            println!("ALL CI/CD QUALITY GATES PASSED (Exit Code: 0)");
            println!("=======================================================");
        }
        Commands::Panel {
            board,
            out,
            cols,
            rows,
            spacing_x,
            spacing_y,
            rail_width,
        } => {
            println!("Oxide EDA Panelization Engine");
            let pcb = load_board(&board)?;
            let b_width = pcb
                .setup
                .as_ref()
                .map(|s| s.grid_size)
                .unwrap_or(50.0)
                .max(30.0);
            let b_height = pcb
                .setup
                .as_ref()
                .map(|s| s.grid_size)
                .unwrap_or(50.0)
                .max(30.0);

            let panel = oxide_output::PanelLayout::create_step_and_repeat(
                b_width, b_height, cols, rows, spacing_x, spacing_y, rail_width,
            );
            let violations = panel.validate();
            if !violations.is_empty() {
                eprintln!("Warning: Panel DFM violations detected: {:?}", violations);
            }

            let json = serde_json::to_string_pretty(&panel)?;
            oxide_types::atomic_io::atomic_write(&out, json.as_bytes())?;
            println!(
                "Successfully generated panel ({} boards) to {}",
                panel.boards.len(),
                out.display()
            );
        }
        Commands::PickAndPlace { board, out } => {
            println!("Oxide EDA Pick-and-Place (CPL) Exporter");
            let pcb = load_board(&board)?;
            let exp = PickAndPlaceExporter::new(PickAndPlaceOptions::default());
            let csv = exp.export(&pcb)?;
            oxide_types::atomic_io::atomic_write(&out, csv.as_bytes())?;
            println!("Exported Centroid Pick-and-Place file to {}", out.display());
        }
        Commands::Bom { board, out, golden } => {
            println!("Oxide EDA BOM Exporter & Verification");
            let pcb = load_board(&board)?;
            let items: Vec<GoldenBomItem> = pcb
                .footprints
                .iter()
                .map(|fp| GoldenBomItem {
                    refdes: fp.reference.clone(),
                    value: fp.value.clone(),
                    footprint: fp.footprint_id.clone(),
                })
                .collect();

            if let Some(golden_path) = golden {
                let golden_content = std::fs::read_to_string(&golden_path)?;
                let golden_items: Vec<GoldenBomItem> = serde_json::from_str(&golden_content)?;
                let mut golden_map: std::collections::HashMap<String, &GoldenBomItem> =
                    golden_items
                        .iter()
                        .map(|item| (item.refdes.clone(), item))
                        .collect();

                let mut diffs = Vec::new();
                for item in &items {
                    if let Some(g) = golden_map.remove(&item.refdes) {
                        if g.value != item.value || g.footprint != item.footprint {
                            diffs.push(format!(
                                "Mismatch on '{}': Board({}/{}) vs Golden({}/{})",
                                item.refdes, item.value, item.footprint, g.value, g.footprint
                            ));
                        }
                    } else {
                        diffs.push(format!("Untracked component on board: '{}'", item.refdes));
                    }
                }
                for (rem, _) in golden_map {
                    diffs.push(format!("Missing component from board: '{rem}'"));
                }

                if !diffs.is_empty() {
                    eprintln!("BOM DRIFT DETECTED: {} discrepancy(ies)", diffs.len());
                    for d in &diffs {
                        eprintln!("  {d}");
                    }
                    std::process::exit(4);
                } else {
                    println!(
                        "BOM verification PASSED: Zero drift against {}",
                        golden_path.display()
                    );
                }
            }

            if let Some(out_path) = out {
                let json = serde_json::to_string_pretty(&items)?;
                oxide_types::atomic_io::atomic_write(&out_path, json.as_bytes())?;
                println!("Wrote BOM to {}", out_path.display());
            }
        }
        Commands::Quicknav { board, schematic } => {
            println!("Oxide EDA QuickNav — per-object-class navigation inventory");
            let sheet = match &schematic {
                Some(p) => Some(load_schematic(p)?),
                None => None,
            };
            let pcb = match &board {
                Some(p) => Some(load_board(p)?),
                None => None,
            };
            let classes = oxide_types::quicknav::build_classes(sheet.as_ref(), pcb.as_ref());
            if classes.is_empty() {
                println!("  (no schematic or board given — nothing to navigate)");
                return Ok(());
            }
            let total = classes.iter().map(|c| c.instances.len()).sum::<usize>();
            for class in &classes {
                println!(
                    "  {} [{}]: {}",
                    class.label,
                    class.key,
                    if class.instances.is_empty() {
                        "(none)".to_string()
                    } else {
                        class
                            .instances
                            .iter()
                            .map(|i| i.label.clone())
                            .collect::<Vec<_>>()
                            .join(", ")
                    }
                );
            }
            println!(
                "  {} object class(es), {} instance(s)",
                classes.len(),
                total
            );
        }
        Commands::Mcp(args) => {
            run_mcp_command(args).await?;
        }
        Commands::Utcp(args) => {
            run_utcp_command(args)?;
        }
        Commands::AltiumCatalog(args) => {
            run_altium_catalog_command(args)?;
        }
        Commands::Render(args) => {
            render_cli::run_render_command(args).await?;
        }
        Commands::Mcad { board, out_dir } => {
            println!("Oxide EDA MCAD Co-Design Bridge (OrCAD parity, H2H-PLAN B4)");
            let pcb = load_board(&board)?;
            std::fs::create_dir_all(&out_dir)?;
            let artifacts = oxide_output::mcad_bundle::export_mcad_bundle(&pcb)?;
            let step_path = out_dir.join("board.step");
            oxide_types::atomic_io::atomic_write(&step_path, artifacts.step.as_bytes())?;
            println!("Exported STEP AP242 B-Rep: {}", step_path.display());
            let dxf_path = out_dir.join("board.dxf");
            oxide_types::atomic_io::atomic_write(&dxf_path, artifacts.dxf.as_bytes())?;
            println!("Exported DXF (AutoCAD R12): {}", dxf_path.display());
            let idx_path = out_dir.join("board.idx");
            oxide_types::atomic_io::atomic_write(&idx_path, artifacts.idx.as_bytes())?;
            println!("Exported IDX V6 (OrCAD exchange): {}", idx_path.display());
        }
        Commands::Dru { file, toml } => {
            let src = std::fs::read_to_string(&file)?;
            // `.toml` inputs are the carrier twin; everything else is `.dru` source.
            let parsed = if file.extension().is_some_and(|e| e == "toml") {
                oxide_rules::dru::DruFile::from_toml(&src)
                    .map_err(|e| format!("dru toml parse: {e}"))?
            } else {
                oxide_rules::dru::DruFile::parse(&src).map_err(|e| format!("dru parse: {e}"))?
            };
            println!(
                "dru file {}: version {}, {} rule(s)",
                file.display(),
                parsed.version,
                parsed.rules.len()
            );
            for rule in &parsed.rules {
                let cons: Vec<String> = rule
                    .constraints
                    .iter()
                    .map(|c| format!("{} [min {:?}µm, max {:?}µm]", c.kind, c.min_um, c.max_um))
                    .collect();
                println!(
                    "  - {} (severity {:?}{}): {}",
                    rule.name,
                    rule.severity,
                    if rule.disallow { ", disallow" } else { "" },
                    cons.join("; ")
                );
            }
            if let Some(out) = toml {
                let toml_text = parsed.to_toml().map_err(|e| format!("dru toml: {e}"))?;
                oxide_types::atomic_io::atomic_write(&out, toml_text.as_bytes())?;
                println!("Wrote TOML carrier: {}", out.display());
            }
        }
        Commands::SimDeck { schematic, out } => {
            println!("Oxide EDA PSpice Deck Export");
            let sheet = load_schematic(&schematic)?;
            let netlist = oxide_net::build_netlist(&sheet);
            let models = std::collections::HashMap::new();
            let config = oxide_types::sim::SimulationConfig::default();
            let deck = oxide_sim::PSpiceDeckBuilder::new(
                &netlist,
                std::slice::from_ref(&sheet),
                &models,
                &config,
            )
            .build();
            oxide_types::atomic_io::atomic_write(&out, deck.as_bytes())?;
            println!(
                "  deck: {} ({} bytes, {} net(s), {} symbol(s))",
                out.display(),
                deck.len(),
                netlist.nets.len(),
                sheet.symbols.len()
            );
        }
        Commands::Measure { mode, from, to } => {
            let measure_mode = match mode.to_ascii_lowercase().as_str() {
                "p2pss" | "point" | "straight" => oxide_types::measure::MeasureMode::P2pss,
                "p2pms" | "chained" => oxide_types::measure::MeasureMode::P2pms,
                other => {
                    return Err(format!(
                        "unknown measure mode '{other}' (expected p2pss or p2pms)"
                    )
                    .into());
                }
            };
            let parse_point = |s: &str| -> Option<(f64, f64)> {
                let (x, y) = s.split_once(',')?;
                Some((x.trim().parse().ok()?, y.trim().parse().ok()?))
            };
            let (fx, fy) = parse_point(&from).ok_or("bad `from` point (expected x,y)")?;
            let (tx, ty) = parse_point(&to).ok_or("bad `to` point (expected x,y)")?;
            let length_mm = oxide_types::measure::measurement_length_mm(
                measure_mode,
                &[
                    oxide_types::schematic::Point::new(fx, fy),
                    oxide_types::schematic::Point::new(tx, ty),
                ],
            );
            println!(
                "Measurement ({}): {:.3} mm  [({}, {}) → ({}, {})]",
                measure_mode.label(),
                length_mm,
                fx,
                fy,
                tx,
                ty
            );
        }
        Commands::Harness { entries } => {
            println!("Oxide EDA Harness Design Validation");
            let raw = std::fs::read_to_string(&entries)?;
            let items: Vec<HarnessEntryJson> =
                serde_json::from_str(&raw).map_err(|e| format!("harness entries JSON: {e}"))?;
            let design = oxide_types::harness::HarnessDesign {
                entries: items
                    .into_iter()
                    .map(|i| oxide_types::harness::HarnessEntry {
                        connector: i.connector,
                        signal: i.signal,
                        wire_gauge_mm2: i.gauge_mm2,
                        twist_pair: i.twist_pair,
                        shielded: i.shielded,
                    })
                    .collect(),
            };
            println!("  entries: {}", design.entries.len());
            let violations = design.validate();
            if violations.is_empty() {
                println!("  design: valid");
            } else {
                println!("  design: {} violation(s)", violations.len());
                for violation in &violations {
                    println!("    - {}", violation.describe());
                }
            }
            for (gauge, count) in design.cut_list() {
                println!("  cut: {gauge} x{count}");
            }
        }
        Commands::Draftsman { board, out } => {
            println!("Oxide EDA Draftsman Export (ASME Y14.5 / ISO 128)");
            let pcb = load_board(&board)?;
            let name = board
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("Oxide EDA");
            let mut draftsman = oxide_output::draftsman::DraftsmanDocument::new(name);
            draftsman.sync_with_board(&pcb);
            let svg = draftsman
                .generate_sheet_svg(0, &pcb)
                .map_err(|e| format!("draftsman svg: {e}"))?;
            oxide_types::atomic_io::atomic_write(&out, svg.as_bytes())?;
            let asm_path = out.with_extension("assembly.svg");
            if let Ok(asm_svg) = draftsman.generate_sheet_svg(1, &pcb) {
                let _ = oxide_types::atomic_io::atomic_write(&asm_path, asm_svg.as_bytes());
            }
            let report = oxide_output::draftsman::audit_draftsman_document(&draftsman, &pcb);
            let audit_path = out.with_extension("audit.json");
            if let Ok(json) = serde_json::to_string_pretty(&report) {
                let _ = oxide_types::atomic_io::atomic_write(&audit_path, json.as_bytes());
            }
            println!(
                "  sheet 0: {} ({} bytes, {} GD&T frame(s))",
                out.display(),
                svg.len(),
                draftsman.sheets[0].gdt_frames.len()
            );
            println!("  sheet 1: {}", asm_path.display());
            println!("  audit  : {} ({})", audit_path.display(), report.summary);
            for g in &report.gates {
                let tag = if g.passed { "PASS" } else { "FAIL" };
                println!("    [{tag}] {:02} {:22} {}", g.id, g.name, g.message);
            }
        }
        Commands::VectorFormats => {
            for f in oxide_output::vector2d::supported_formats() {
                println!(".{:<4} {:<28} imp={:<5} exp={:<5} {}", f.ext, f.name, f.can_import, f.can_export, f.fidelity);
            }
        }
        Commands::VectorConvert { input, output } => {
            let in_ext = input.extension().and_then(|e| e.to_str()).ok_or("missing input ext")?;
            let out_ext = output.extension().and_then(|e| e.to_str()).ok_or("missing output ext")?;
            let in_fmt = oxide_output::vector2d::VectorFormat::from_extension(in_ext)
                .ok_or_else(|| format!("unsupported input format: .{in_ext}"))?;
            let out_fmt = oxide_output::vector2d::VectorFormat::from_extension(out_ext)
                .ok_or_else(|| format!("unsupported output format: .{out_ext}"))?;
            let bytes = std::fs::read(&input).map_err(|e| format!("read {}: {e}", input.display()))?;
            let doc = oxide_output::vector2d::read_vector2d(&bytes, in_fmt)?;
            let out_bytes = oxide_output::vector2d::write_vector2d(&doc, out_fmt)?;
            oxide_types::atomic_io::atomic_write(&output, &out_bytes)?;
            println!("Converted {} ({} prims) -> {} ({} bytes)", input.display(), doc.primitives.len(), output.display(), out_bytes.len());
        }
        Commands::Stats { board } => {
            let pcb = load_board(&board)?;
            print!(
                "{}",
                oxide_output::stats::BoardStats::from_board(&pcb).render()
            );
        }
        Commands::ReviewHtml {
            board,
            schematic,
            out,
        } => {
            let pcb = load_board(&board)?;
            let sheet = match &schematic {
                Some(path) => Some(load_schematic(path)?),
                None => None,
            };
            let html = oxide_output::review::render_review_html(&pcb, sheet.as_ref());
            let dest = out.unwrap_or_else(|| board.with_extension("review.html"));
            oxide_types::atomic_io::atomic_write(&dest, html.as_bytes())?;
            println!("  wrote {}: {} bytes", dest.display(), html.len());
        }
        Commands::Migrate { file, out } => {
            println!("Oxide EDA Format Migrate");
            let content = std::fs::read_to_string(&file)?;
            let ext = file.extension().and_then(|e| e.to_str()).unwrap_or("");
            let upgraded = match ext {
                "snxsch" => {
                    let mut snx = oxide_types::format::SnxSchematic::parse(&content)
                        .map_err(|e| format!("snxsch parse: {e}"))?;
                    println!(
                        "  {}: version {} → current ({})",
                        file.display(),
                        snx.sheet.version,
                        oxide_types::format::CURRENT_FORMAT_VERSION
                    );
                    oxide_types::format::migrate_sheet(&mut snx.sheet);
                    snx.write_string()
                        .map_err(|e| format!("snxsch write: {e}"))?
                }
                "snxpcb" => {
                    let mut snx = oxide_types::format::SnxPcb::parse(&content)
                        .map_err(|e| format!("snxpcb parse: {e}"))?;
                    println!(
                        "  {}: version {} → current ({})",
                        file.display(),
                        snx.board.version,
                        oxide_types::format::CURRENT_FORMAT_VERSION
                    );
                    oxide_types::format::migrate_board(&mut snx.board);
                    snx.write_string()
                        .map_err(|e| format!("snxpcb write: {e}"))?
                }
                other => {
                    return Err(format!("migrate expects .snxsch/.snxpcb, got .{other}").into());
                }
            };
            let dest = out.unwrap_or_else(|| file.clone());
            // F4: the in-place default overwrites a user document, so
            // the write goes through the shared crash-safe atomic writer.
            oxide_types::atomic_io::atomic_write(&dest, upgraded.as_bytes())?;
            println!("  wrote {}: {} bytes", dest.display(), upgraded.len());
            // Round-trip proof: the migrated payload re-parses. The
            // payload's shape follows the INPUT file's format, not the
            // output path's extension (`--out foo.txt` of a schematic
            // is still schematic TOML).
            let reparsed = match ext {
                "snxsch" => oxide_types::format::SnxSchematic::parse(&upgraded)
                    .map(|s| s.sheet.version)
                    .map_err(|e| format!("round-trip: {e}"))?,
                _ => oxide_types::format::SnxPcb::parse(&upgraded)
                    .map(|s| s.board.version)
                    .map_err(|e| format!("round-trip: {e}"))?,
            };
            println!("  round-trip: version {reparsed} ✓");
        }
        Commands::ExportGlb { board, out } => {
            let pcb = load_board(&board)?;
            let mesh = oxide_renderer::pcb3d::build_board_mesh(
                &pcb,
                &oxide_renderer::pcb3d::BoardMeshOptions::default(),
            );
            let glb =
                oxide_renderer::pcb3d::write_glb(&mesh).map_err(|e| format!("GLB export: {e}"))?;
            oxide_types::atomic_io::atomic_write(&out, &glb)?;
            println!(
                "Exported GLB: {} ({} vertices, {} indices)",
                out.display(),
                mesh.vertices.len(),
                mesh.indices.len()
            );
        }
        Commands::FlexPreview {
            board,
            angle_deg,
            out,
        } => {
            let pcb = load_board(&board)?;
            let (min_x, min_y, max_x, max_y) = outline_bounds(&pcb)?;
            let glb = mcad_cli::build_flex_preview_glb(&pcb, min_x, min_y, max_x, max_y, angle_deg)?;
            oxide_types::atomic_io::atomic_write(&out, &glb)?;
            println!(
                "Exported flex preview @ {angle_deg}°: {} ({} bend zones)",
                out.display(),
                pcb.flex_substacks.len()
            );
        }
        Commands::McadSuite(cmd) => mcad_cli::run_mcad_command(cmd)?,
    }

    Ok(())
}
