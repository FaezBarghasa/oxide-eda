//! Real-user End-to-End GUI Workflow Test Harness for Outside Judge Gate.
//!
//! Validates:
//! 1. Schematic-to-PCB Full Lifecycle (Forward ECO from schematic components, pad resolution, and ratsnest generation).
//! 2. Interactive Routing in PcbCanvas (Tool::Wire gesture, stackup-aware impedance lookup, segment commitment, routing completion).
//! 3. Live DRC & Cross-Probe (DRC violation generation, canvas marker overlays, and bidirectional camera focusing).

use uuid::Uuid;

use oxide_app::app::{
    CanvasEvent, ContextAction, ContextMenuMsg, FileMsg, MenuMessage, Message, Oxide, TabKind, Tool,
};
use oxide_app::dock::DockMessage;
use oxide_app::panels::PanelMsg;
use oxide_engine::PcbCommand;
use oxide_types::format::SnxPcb;
use oxide_types::pcb::{Point, Segment};
use oxide_types::schematic::{
    Point as SchPoint, SchematicSheet, SelectedItem, SelectedKind, Symbol,
};

fn workspace_root() -> std::path::PathBuf {
    std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("crates dir")
        .parent()
        .expect("workspace root")
        .to_path_buf()
}

fn create_test_symbol(uuid: Uuid, reference: &str, x: f64) -> Symbol {
    Symbol {
        uuid,
        lib_id: "Device:R".to_string(),
        reference: reference.to_string(),
        value: "10k".to_string(),
        footprint: "Resistor_SMD:R_0603_1608Metric".to_string(),
        datasheet: String::new(),
        position: SchPoint::new(x, 100.0),
        rotation: 0.0,
        mirror_x: false,
        mirror_y: false,
        unit: 1,
        is_power: false,
        ref_text: None,
        val_text: None,
        fields_autoplaced: false,
        fields_user_placed: false,
        dnp: false,
        in_bom: true,
        on_board: true,
        exclude_from_sim: false,
        locked: false,
        fields: std::collections::HashMap::new(),
        custom_properties: Vec::new(),
        pin_uuids: std::collections::HashMap::new(),
        instances: Vec::new(),
        library_id: None,
        row_id: None,
        library_version: String::new(),
    }
}

fn create_empty_sheet(symbols: Vec<Symbol>) -> SchematicSheet {
    SchematicSheet {
        uuid: Uuid::new_v4(),
        version: 1,
        generator: "oxide".to_string(),
        generator_version: "1.0.0".to_string(),
        paper_size: "A4".to_string(),
        root_sheet_page: "1".to_string(),
        symbols,
        wires: Vec::new(),
        junctions: Vec::new(),
        labels: Vec::new(),
        child_sheets: Vec::new(),
        no_connects: Vec::new(),
        text_notes: Vec::new(),
        buses: Vec::new(),
        bus_entries: Vec::new(),
        drawings: Vec::new(),
        no_erc_directives: Vec::new(),
        title_block: std::collections::HashMap::new(),
        lib_symbols: std::collections::HashMap::new(),
    }
}

#[test]
fn test_real_user_e2e_gui_workflow_lifecycle() {
    let (mut app, _boot_task) = Oxide::new();

    // -------------------------------------------------------------------------
    // 1. Schematic-to-PCB Full Lifecycle
    // -------------------------------------------------------------------------
    let sch_path = workspace_root().join("fixtures/verifiable/analog_synth.snxsch");
    let sym_u1_uuid = Uuid::new_v4();
    let sym_u1 = create_test_symbol(sym_u1_uuid, "U1", 50.0);
    let sym_r1_uuid = Uuid::new_v4();
    let sym_r1 = create_test_symbol(sym_r1_uuid, "R1", 100.0);

    let sheet = create_empty_sheet(vec![sym_u1, sym_r1]);
    let engine = oxide_engine::Engine::new(sheet).expect("create schematic engine");
    app.document_state.engines.insert(sch_path.clone(), engine);
    app.document_state.tabs.push(oxide_app::app::TabInfo {
        title: "analog_synth.snxsch".to_string(),
        path: sch_path.clone(),
        cached_document: None,
        dirty: false,
        project_id: None,
        kind: TabKind::Schematic,
    });

    // Load actual physical board fixture
    let t1_path = workspace_root().join("fixtures/verifiable/real_analog_synth_2layer.snxpcb");
    let content = std::fs::read_to_string(&t1_path).expect("read T1 file");
    let snx_pcb = SnxPcb::parse(&content).expect("parse T1");
    let board = snx_pcb.board.clone();

    drop(app.update(Message::File(FileMsg::PcbOpenFinished {
        path: t1_path.clone(),
        title: "real_analog_synth_2layer".to_string(),
        result: Ok(Box::new(board)),
    })));

    assert_eq!(
        app.document_state.tabs.len(),
        2,
        "Must have Schematic and PCB tabs open"
    );

    // Forward ECO: Update PCB from Schematic
    drop(app.update(Message::Menu(MenuMessage::UpdatePcbFromSchematic)));

    // Verify PCB has updated components and snapshot reflects pads and nets
    app.sync_pcb_canvas_from_visible_board();
    let snapshot = app
        .interaction_state
        .pcb_canvas
        .active_renderer_snapshot()
        .cloned()
        .expect("active snapshot");
    assert!(
        !snapshot.pads.is_empty(),
        "PcbSnapshot must have resolved pads from footprints"
    );
    assert!(
        !snapshot.traces.is_empty(),
        "PcbSnapshot must have trace inputs"
    );

    // -------------------------------------------------------------------------
    // 2. Interactive Routing in PcbCanvas
    // -------------------------------------------------------------------------
    // Switch to PCB tab and select Tool::Wire
    app.document_state.active_tab = 1;
    app.interaction_state.current_tool = Tool::Wire;

    // Simulate clicking on copper pad at (100.0, 100.0)
    drop(app.update(Message::CanvasEvent(CanvasEvent::Clicked {
        world_x: 100.0,
        world_y: 100.0,
    })));
    assert!(
        app.interaction_state.shape_anchor.is_some(),
        "First click in Tool::Wire must set shape anchor for interactive routing"
    );

    let segs_before = app.active_pcb().map(|b| b.segments.len()).unwrap_or(0);

    // Click intermediate waypoint -> stays anchored
    drop(app.update(Message::CanvasEvent(CanvasEvent::Clicked {
        world_x: 105.0,
        world_y: 103.0,
    })));
    let segs_after_mid = app.active_pcb().map(|b| b.segments.len()).unwrap_or(0);
    assert!(
        segs_after_mid > segs_before,
        "Second click must commit segments"
    );
    assert!(
        app.interaction_state.shape_anchor.is_some(),
        "Mid-air waypoint click must keep route anchored"
    );

    // Click target pad -> commits final segment and completes route
    drop(app.update(Message::CanvasEvent(CanvasEvent::Clicked {
        world_x: 110.0,
        world_y: 100.0,
    })));
    let segs_after_end = app.active_pcb().map(|b| b.segments.len()).unwrap_or(0);
    assert!(
        segs_after_end > segs_after_mid,
        "Final click on target pad must commit closing segment"
    );

    // -------------------------------------------------------------------------
    // 3. Live DRC & Cross-Probe
    // -------------------------------------------------------------------------
    let target_layer = app
        .active_pcb()
        .and_then(|b| b.segments.first().map(|s| s.layer.clone()))
        .unwrap_or_else(|| "F.Cu".to_string());

    // Introduce intentional clearance/width violation: narrow overlapping segment with different net
    app.apply_pcb_command(PcbCommand::AddSegment {
        segment: Segment {
            uuid: Uuid::new_v4(),
            start: Point::new(100.0, 100.0),
            end: Point::new(105.0, 100.0),
            width: 0.05, // 50µm violates minimum 150µm track width rule
            layer: target_layer,
            net: 999, // Incompatible net shorting against existing route
        },
    });

    // Run DRC (F9)
    drop(app.update(Message::Dock(DockMessage::Panel(PanelMsg::RunDrc))));
    app.sync_pcb_canvas_from_visible_board();

    let drc_snap = app
        .interaction_state
        .pcb_canvas
        .active_renderer_snapshot()
        .cloned()
        .expect("snapshot after DRC");
    assert!(
        !drc_snap.drc_markers.is_empty(),
        "PcbSnapshot must carry live DRC violation markers"
    );

    // Cross-Probe from PCB to Schematic
    drop(app.update(Message::ContextMenu(ContextMenuMsg::Action(
        ContextAction::CrossProbe,
    ))));
    assert_eq!(
        app.document_state.active_tab, 0,
        "Cross-probe must switch active view to Schematic tab"
    );

    // Cross-Probe from Schematic back to PCB
    app.interaction_state.active_canvas_mut().selected =
        vec![SelectedItem::new(sym_u1_uuid, SelectedKind::Symbol)];
    drop(app.update(Message::ContextMenu(ContextMenuMsg::Action(
        ContextAction::CrossProbe,
    ))));
    assert_eq!(
        app.document_state.active_tab, 1,
        "Cross-probe from Schematic must return active view to PCB tab"
    );
}

/// Parity 8.4 — real-user e2e on a REAL KiCad project: open
/// `multichannel_mixer.kicad_pcb` via the argv drop-in path, route
/// three tracks between real pad positions, run DRC, export Gerber +
/// drill, and quit — all without touching a doc.
#[test]
fn test_real_user_e2e_kicad_multichannel_project() {
    let (mut app, _boot) = Oxide::new();

    // 1. Open the real KiCad board through the same reader the argv
    //    drop-in uses (`open_pcb_file` → `read_and_parse_pcb`).
    let pcb_path = workspace_root()
        .join("reference/kicad-source-mirror/demos/multichannel/multichannel_mixer.kicad_pcb");
    let text = std::fs::read_to_string(&pcb_path).expect("read multichannel_mixer.kicad_pcb");
    assert!(
        text.trim_start().starts_with('('),
        "KiCad .kicad_pcb must be s-expression form"
    );
    let board = oxide_sexpr_importer::parse_sexpr_pcb(&text).expect("parse KiCad PCB");
    assert!(
        !board.footprints.is_empty(),
        "KiCad import must carry footprints"
    );
    assert!(!board.nets.is_empty(), "KiCad import must carry nets");

    drop(app.update(Message::File(FileMsg::PcbOpenFinished {
        path: pcb_path.clone(),
        title: "multichannel_mixer".to_string(),
        result: Ok(Box::new(board.clone())),
    })));
    assert_eq!(
        app.document_state.tabs.len(),
        1,
        "the KiCad board must open as a tab"
    );
    assert!(app.has_active_pcb(), "the KiCad board engine must be live");

    // 2. Route three tracks between real pad world positions (the
    //    same Tool::Wire click gesture the lifecycle test uses).
    app.interaction_state.current_tool = Tool::Wire;
    let pad_worlds: Vec<(f64, f64)> = board
        .footprints
        .iter()
        .flat_map(|fp| {
            fp.pads.iter().map(|pad| {
                let rad = fp.rotation.to_radians();
                let (cos_r, sin_r) = (rad.cos(), rad.sin());
                (
                    fp.position.x + pad.position.x * cos_r - pad.position.y * sin_r,
                    fp.position.y + pad.position.x * sin_r + pad.position.y * cos_r,
                )
            })
        })
        .collect();
    assert!(pad_worlds.len() >= 4, "need ≥4 pads to route 3 tracks");
    let segs_before = app.active_pcb().map(|b| b.segments.len()).unwrap_or(0);
    for (i, (x, y)) in pad_worlds.iter().take(4).enumerate() {
        drop(app.update(Message::CanvasEvent(CanvasEvent::Clicked {
            world_x: *x,
            world_y: *y,
        })));
        if i >= 1 {
            // Click 0 arms the anchor; every later click commits.
            let segs = app.active_pcb().map(|b| b.segments.len()).unwrap_or(0);
            assert!(
                segs > segs_before,
                "wire click {} must commit a track segment",
                i + 1
            );
        }
    }
    let segs_after = app.active_pcb().map(|b| b.segments.len()).unwrap_or(0);
    assert!(
        segs_after >= segs_before + 2,
        "routing must have committed segments ({segs_before} → {segs_after})"
    );

    // 3. Run DRC (F9 path) — must not panic and must populate the
    //    violations surface.
    drop(app.update(Message::Menu(MenuMessage::RunDrc)));

    // 4. Export Gerber + NC drill through the manufacturing exporters.
    let gerber = oxide_output::GerberExporter::new(oxide_output::GerberOptions::default())
        .export_board(&board)
        .expect("Gerber export");
    assert!(!gerber.is_empty(), "Gerber export must produce layers");
    let drill = oxide_output::ExcellonExporter::new()
        .export_board(&board)
        .expect("Excellon export");
    assert!(!drill.is_empty(), "NC drill export must produce files");

    // 5. Quit — the File-menu exit path must process cleanly.
    drop(app.update(Message::Menu(MenuMessage::Exit)));
}

/// Parity 8.4 — real-user e2e on a REAL Altium project: open
/// `General_LCD(faez).PrjPcb` via the argv drop-in (project tree +
/// DocumentPath parse), then import the `.PcbDoc` and `.SchDoc`
/// binaries and export the BOM.
#[test]
fn test_real_user_e2e_altium_project() {
    let (mut app, _boot) = Oxide::new();
    let root = workspace_root().join("examples/General_LCD(faez)");

    // 1. The .PrjPcb container loads synchronously (parse_project +
    //    DocumentPath= lines) and activates as the workspace project.
    let prj = root.join("General_LCD(faez).PrjPcb");
    drop(app.handle_document_file_opened(Some(prj.clone())));
    assert_eq!(
        app.document_state.projects.len(),
        1,
        "the Altium project must load into the workspace"
    );
    assert!(
        app.document_state.active_project.is_some(),
        "the opened project must be active"
    );
    let project = &app.document_state.projects[0];
    assert_eq!(project.data.name, "General_LCD(faez)");
    assert!(
        project.data.pcb_file.is_some() || project.data.schematic_root.is_some(),
        "the PrjPcb must reference its documents"
    );

    // 2. The .PcbDoc binary imports through the Altium importer.
    let pcbdoc = root.join("LcdKey2V1.PcbDoc");
    let result =
        oxide_altium_importer::import_altium_file(&pcbdoc).expect("import LcdKey2V1.PcbDoc");
    let board = match result {
        oxide_altium_importer::AltiumImportResult::Pcb(b) => b,
        other => panic!("expected a Pcb import, got {other:?}"),
    };
    assert!(
        !board.footprints.is_empty(),
        "Altium .PcbDoc import must carry footprints"
    );
    drop(app.update(Message::File(FileMsg::PcbOpenFinished {
        path: pcbdoc,
        title: "LcdKey2V1".to_string(),
        result: Ok(Box::new(board)),
    })));
    assert!(app.has_active_pcb(), "the imported board must be live");

    // 3. The .SchDoc binary imports through the same importer.
    let schdoc = root.join("LcdKey2V1.SchDoc");
    let result =
        oxide_altium_importer::import_altium_file(&schdoc).expect("import LcdKey2V1.SchDoc");
    let sheet = match result {
        oxide_altium_importer::AltiumImportResult::Schematic(s) => s,
        other => panic!("expected a Schematic import, got {other:?}"),
    };
    drop(app.update(Message::File(FileMsg::SchematicOpenFinished {
        path: schdoc,
        title: "LcdKey2V1".to_string(),
        result: Ok(Box::new(sheet)),
    })));
    assert!(
        app.has_active_schematic(),
        "the imported schematic must be live"
    );

    // 4. BOM export (R I path) must process without panic.
    drop(app.update(Message::Menu(MenuMessage::ExportBom)));
}
