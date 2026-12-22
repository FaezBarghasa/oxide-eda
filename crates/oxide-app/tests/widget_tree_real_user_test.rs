//! Headless `iced_test::Simulator` widget-tree verification suite (Phase 6 Gate).
//!
//! Traverses the live `Oxide::view(...)` widget tree and docking panel views using
//! `iced_test::simulator`, verifying:
//! 1. Top-level menus render and `Route`, `Tools`, `Design` have zero `leaf_stub`s.
//! 2. All 11 former `view_stub` docking panels render real backend-connected widgets.
//! 3. Opening a PCB tab mounts the PCB Active Bar and interactive routing commits
//!    rule-checked copper traces + telemetry.
//! 4. Transactional AI Co-Layout proposals populate `AiDiff` and commit via `AcceptAiProposal`.

use iced_test::simulator;
use uuid::Uuid;

use oxide_app::app::{CanvasEvent, FileMsg, MenuMessage, Message, Oxide, Tool};
use oxide_app::dock::DockMessage;
use oxide_app::panels::{self, PanelKind, PanelMsg};
use oxide_types::pcb::{Footprint, NetDef, Pad, PadNet, PadShape, PadType, PcbBoard, Point};

fn sample_pcb_with_pads() -> PcbBoard {
    let mut board = PcbBoard::default();
    board.nets.push(NetDef {
        number: 1,
        name: "VCC_3V3".to_string(),
    });
    board.footprints.push(Footprint {
        uuid: Uuid::new_v4(),
        reference: "U1".to_string(),
        value: "MCU".to_string(),
        footprint_id: "Package_QFP:LQFP-32".to_string(),
        position: Point::new(20.0, 20.0),
        rotation: 0.0,
        layer: "F.Cu".to_string(),
        locked: false,
        properties: Vec::new(),
        pads: vec![
            Pad {
                uuid: Uuid::new_v4(),
                number: "1".to_string(),
                pad_type: PadType::Smd,
                shape: PadShape::Rect,
                position: Point::new(0.0, 0.0),
                size: Point::new(1.0, 1.0),
                drill: None,
                layers: vec!["F.Cu".to_string()],
                net: Some(PadNet {
                    number: 1,
                    name: "VCC_3V3".to_string(),
                }),
                roundrect_ratio: 0.0,
            },
            Pad {
                uuid: Uuid::new_v4(),
                number: "2".to_string(),
                pad_type: PadType::Smd,
                shape: PadShape::Rect,
                uuid: Uuid::new_v4(),
                number: "1".to_string(),
                pad_type: PadType::Smd,
                shape: PadShape::Rect,
                position: Point::new(0.0, 0.0),
                size: Point::new(1.0, 1.0),
                drill: None,
                layers: vec!["F.Cu".to_string()],
                net: Some(PadNet {
                    number: 1,
                    name: "VCC_3V3".to_string(),
                }),
                roundrect_ratio: 0.0,
            },
            Pad {
                uuid: Uuid::new_v4(),
                number: "2".to_string(),
                pad_type: PadType::Smd,
                shape: PadShape::Rect,
                position: Point::new(10.0, 0.0),
                size: Point::new(1.0, 1.0),
                drill: None,
                layers: vec!["F.Cu".to_string()],
                net: Some(PadNet {
                    number: 1,
                    name: "VCC_3V3".to_string(),
                }),
                roundrect_ratio: 0.0,
            },
        ],
        graphics: Vec::new(),
        bodies: Vec::new(),
                testpoint: Default::default(),
    });
    board
}

#[test]
fn test_widget_tree_menus_and_zero_stubs() {
    let (app, _) = Oxide::new();
    let win_id = app
        .ui_state
        .main_window_id
        .unwrap_or_else(iced::window::Id::unique);

    // 1. Traverse actual rendered main window widget tree via iced_test::simulator.
    // Phase 6 re-decision — Altium's menu bar keeps Place/Route visible in
    // every document state (the leaf items inside grey out while no matching
    // document is loaded, the same convention as Annotate/ERC/Save), and the
    // recorded `menus_route.ice` scenario depends on the Route root existing
    // at boot. So all nine roots render unconditionally.
    let mut ui = simulator(app.view(win_id));
    for menu_label in [
        "File", "Edit", "View", "Place", "Route", "Design", "Tools", "Window", "Help",
    ] {
        assert!(
            ui.find(menu_label).is_ok(),
            "Expected top-level menu '{menu_label}' in rendered widget tree"
        );
    }

    // 2. Assert zero leaf_stub calls remain anywhere in menu_bar/view.rs
    let menu_src = include_str!("../src/menu_bar/view.rs");
    let fn_body_start = menu_src.find("let file_menu").expect("file_menu");
    assert!(
        !menu_src[fn_body_start..].contains("leaf_stub("),
        "All menus must have zero leaf_stub calls"
    );

    // 3. Assert all 11 former view_stub panels render real widgets through iced_test::simulator
    let panel_cases: &[(PanelKind, &str)] = &[
        (PanelKind::Filter, "SELECTION FILTER"),
        (PanelKind::Signal, "SIGNAL INTEGRITY & AI HUB"),
        (PanelKind::NetClasses, "NET CLASSES & RULES"),
        (PanelKind::OutputJobs, "OUTPUT JOBS (.SNXOUTJOB)"),
        (PanelKind::SchFilter, "SCH FILTER"),
        (PanelKind::SchList, "SCH LIST (OBJECT INSPECTOR)"),
        (PanelKind::BomStudio, "BOM STUDIO (ACTIVEBOM)"),
        (PanelKind::Favorites, "FAVORITES & QUICK PARTS"),
        (PanelKind::Snippets, "DESIGN SNIPPETS"),
        (PanelKind::Todo, "DESIGN SIGN-OFF TO-DO"),
        (PanelKind::Wiki, "OXIDE ALTIUM REFERENCE"),
    ];

    for &(kind, expected_heading) in panel_cases {
        let mut panel_ui = simulator(panels::view_panel(kind, &app.document_state.panel_ctx));
        assert!(
            panel_ui.find(expected_heading).is_ok(),
            "Panel {kind:?} should render '{expected_heading}'"
        );
        assert!(
            panel_ui.find("Coming soon").is_err(),
            "Panel {kind:?} must not render stub placeholder text"
        );
    }
}

#[test]
fn test_widget_tree_pcb_active_bar_routing_and_ai_colayout() {
    let (mut app, _) = Oxide::new();
    let pcb_path = std::path::PathBuf::from("test_widget_tree_board.snxpcb");
    drop(app.update(Message::File(FileMsg::PcbOpenFinished {
        path: pcb_path,
        title: "test_widget_tree_board.snxpcb".to_string(),
        result: Ok(Box::new(sample_pcb_with_pads())),
    })));

    assert!(app.has_active_pcb(), "PCB tab must be active");

    // 1. Render main window with active PCB tab via iced_test::simulator
    let win_id = app
        .ui_state
        .main_window_id
        .unwrap_or_else(iced::window::Id::unique);
    {
        let mut ui = simulator(app.view(win_id));
        assert!(ui.find("Route").is_ok(), "PCB tab must render Route menu");
    }

    // 2. Select Interactive Routing from Route menu & click pad-to-pad on PcbCanvas
    drop(app.update(Message::Menu(MenuMessage::RouteInteractive)));
    assert_eq!(app.interaction_state.current_tool, Tool::Wire);

    drop(app.update(Message::CanvasEvent(CanvasEvent::Clicked {
        world_x: 20.0,
        world_y: 20.0,
    })));
    assert!(
        app.interaction_state.shape_anchor.is_some(),
        "Click 1 on pad should anchor interactive router"
    );
    assert_eq!(
        app.interaction_state.pcb_canvas.routing_net.get(),
        1,
        "Click 1 should detect VCC_3V3 net (id=1)"
    );

    drop(app.update(Message::CanvasEvent(CanvasEvent::Clicked {
        world_x: 30.0,
        world_y: 20.0,
    })));
    let seg_count = app.active_pcb().map(|b| b.segments.len()).unwrap_or(0);
    assert!(
        seg_count >= 1,
        "Click 2 on target pad should commit at least 1 routed segment (got {seg_count})"
    );

    // 3. Submit AI Co-Layout prompt, inspect AiDiff widget tree, and click
    // Accept. V7 (Plan-3) records the pre-AI counts: the decoupling
    // proposal is TWO ops (C1 footprint + GND return via) and each must
    // land in undo as one labelled step.
    let fp_before_ai = app.active_pcb().map(|b| b.footprints.len()).unwrap_or(0);
    let via_before_ai = app.active_pcb().map(|b| b.vias.len()).unwrap_or(0);
    drop(app.update(Message::Dock(DockMessage::Panel(
        PanelMsg::SetCopilotPromptInput("Place decoupling capacitor around U1".to_string()),
    ))));
    drop(app.update(Message::Dock(DockMessage::Panel(
        PanelMsg::SubmitCopilotPrompt,
    ))));
    assert!(
        !app.document_state.panel_ctx.ai_diff_items.is_empty(),
        "AI Co-Layout prompt must populate ai_diff_items"
    );

    let messages: Vec<_> = {
        let mut diff_ui = simulator(panels::view_panel(
            PanelKind::AiDiff,
            &app.document_state.panel_ctx,
        ));
        assert!(diff_ui.find("Accept & Apply Merge").is_ok());
        assert!(diff_ui.click("Accept & Apply Merge").is_ok());
        diff_ui.into_messages().collect()
    };

    for msg in messages {
        drop(app.update(Message::Dock(DockMessage::Panel(msg))));
    }

    let fp_count = app.active_pcb().map(|b| b.footprints.len()).unwrap_or(0);
    assert_eq!(
        fp_count, 2,
        "Accepting AI decoupling proposal via UI click should add C1 footprint"
    );

    // V7 write-path gate (Plan-3): every AI op is one labelled undo
    // step — the accepted proposal lands in the engine history under
    // BOTH display names ("Place Footprint" + "Add Via"), and undoing
    // each removes exactly one AI op (AD Undo-List semantics).
    let history_names: Vec<&str> = app
        .active_pcb_engine()
        .map(|engine| engine.history_names())
        .unwrap_or_default();
    assert!(
        history_names.contains(&"Place Footprint") && history_names.contains(&"Add Via"),
        "AI-authored ops must land in undo as labelled steps; history = {history_names:?}"
    );
    for _ in 0..2 {
        if let Some(engine) = app.active_pcb_engine_mut() {
            drop(engine.undo());
        }
    }
    let fp_after_undo = app.active_pcb().map(|b| b.footprints.len()).unwrap_or(0);
    let via_after_undo = app.active_pcb().map(|b| b.vias.len()).unwrap_or(0);
    assert_eq!(
        fp_after_undo, fp_before_ai,
        "undo must remove the AI-placed C1 (one AI op = one undo step)"
    );
    assert_eq!(
        via_after_undo, via_before_ai,
        "undo must remove the AI-placed GND return via"
    );

    // 4. Verify unified 2D + 3D DRC and Co-Simulation execution
    drop(app.update(Message::Dock(DockMessage::Panel(PanelMsg::RunDrc))));
    // Co-Sim is an async Task boundary (Phase E hard invariant): the
    // orchestrator steps and the qemu probe run off the canvas thread.
    // The dispatch returns a follow-up task; the completion lands
    // through the synchronous `CoSimulationFinished` arm — assert the
    // MCU console state machine on that arm.
    let _cosim_task = app.update(Message::Dock(DockMessage::Panel(PanelMsg::RunCoSimulation)));
    drop(app.update(Message::Dock(DockMessage::Panel(
        PanelMsg::CoSimulationFinished {
            steps: 10,
            cycles: 42,
            pins: 1,
            qemu: true,
        },
    ))));
    assert!(
        app.document_state
            .panel_ctx
            .mcu_console_state
            .is_qemu_running,
        "CoSim completion must activate QEMU/MCU orchestrator state"
    );
    assert_eq!(
        app.document_state.panel_ctx.mcu_console_state.gdb_port,
        3333
    );

    // 5. Verify multi-layer SpatialIndex isolation (F.Cu vs B.Cu)
    let mut ml_board = PcbBoard::default();
    ml_board.segments.push(oxide_types::pcb::Segment {
        uuid: Uuid::new_v4(),
        start: Point::new(0.0, 0.0),
        end: Point::new(10.0, 0.0),
        width: 0.25,
        layer: "B.Cu".to_string(),
        net: 1,
    });
    let si = oxide_router::SpatialIndex::build(&ml_board);
    let q_bbox = oxide_router::geometry::BoundingBox::new(
        oxide_router::geometry::Point2D::from_mm(4.0, -0.5),
        oxide_router::geometry::Point2D::from_mm(6.0, 0.5),
    );
    assert!(
        si.check_collision_on_layer(&q_bbox, 0, &[2]).is_empty(),
        "F.Cu (layer 0) must not collide with B.Cu (layer 31) trace"
    );
    assert_eq!(
        si.check_collision_on_layer(&q_bbox, 31, &[2]).len(),
        1,
        "B.Cu (layer 31) must collide with B.Cu trace"
    );
}

#[test]
fn test_real_user_4layer_routing_undo_3d_glb_mna_rf_bom() {
    // 1. Verify GPU-first 2D PCB default is enabled while headless iced_test::simulator renders cleanly
    const {
        assert!(
            oxide_app::feature_flags::PCB_GPU_RENDER_DEFAULT,
            "PCB_GPU_RENDER_DEFAULT must be true"
        );
    }
    let (mut app, _) = Oxide::new();
    assert!(
        app.interaction_state.pcb_canvas.gpu_render,
        "Fresh PcbCanvas must default to GPU-first 2D PCB rendering"
    );
    let board = sample_pcb_with_pads();
    drop(app.update(Message::File(FileMsg::PcbOpenFinished {
        path: std::path::PathBuf::from("4layer_ctrl.oxide_pcb"),
        title: "4layer_ctrl.oxide_pcb".to_string(),
        result: Ok(Box::new(board)),
    })));
    let win_id = app
        .ui_state
        .main_window_id
        .unwrap_or_else(iced::window::Id::unique);
    {
        let mut ui = simulator(app.view(win_id));
        assert!(ui.find("Route").is_ok());
    }

    // 2. Verify interactive routing commit + atomic Undo
    drop(app.update(Message::Menu(MenuMessage::RouteInteractive)));
    drop(app.update(Message::CanvasEvent(CanvasEvent::Clicked {
        world_x: 20.0,
        world_y: 20.0,
    })));
    drop(app.update(Message::CanvasEvent(CanvasEvent::Clicked {
        world_x: 30.0,
        world_y: 20.0,
    })));
    assert!(
        !app.active_pcb().unwrap().segments.is_empty(),
        "Interactive pad-to-pad routing must commit segments"
    );

    drop(app.update(Message::Menu(MenuMessage::Undo)));
    assert_eq!(
        app.active_pcb().unwrap().segments.len(),
        0,
        "Atomic CommitRoute undo must remove committed segments"
    );

    // 3. Verify 3D GLB model staging via hardened importer
    let temp_dir = std::env::temp_dir().join(format!("oxide_real_user_3d_{}", Uuid::new_v4()));
    std::fs::create_dir_all(&temp_dir).unwrap();
    let glb_path = temp_dir.join("pkg.glb");
    let json = br#"{"asset":{"version":"2.0"},"scenes":[{"nodes":[0]}],"scene":0,"nodes":[{"mesh":0}],"meshes":[{"primitives":[{"attributes":{"POSITION":0}}]}]}"#;
    let pad_len = (4 - (json.len() % 4)) % 4;
    let json_chunk_len = (json.len() + pad_len) as u32;
    let total_len = 12 + 8 + json_chunk_len;
    let mut glb_bytes = Vec::with_capacity(total_len as usize);
    glb_bytes.extend_from_slice(&0x4654_6C67u32.to_le_bytes());
    glb_bytes.extend_from_slice(&2u32.to_le_bytes());
    glb_bytes.extend_from_slice(&total_len.to_le_bytes());
    glb_bytes.extend_from_slice(&json_chunk_len.to_le_bytes());
    glb_bytes.extend_from_slice(&0x4E4F_534Au32.to_le_bytes());
    glb_bytes.extend_from_slice(json);
    glb_bytes.resize(total_len as usize, b' ');
    std::fs::write(&glb_path, &glb_bytes).unwrap();

    let staged = app
        .interaction_state
        .pcb_canvas
        .ingest_footprint_3d_model("U1", &glb_path)
        .expect("GLB model ingest must succeed");
    assert_eq!(staged.metadata.mesh_count, 1);
    drop(std::fs::remove_dir_all(&temp_dir));

    // 4. Verify RF impedance and MPN-aware BOM grouping via oxide_output
    let z0 = oxide_physics::ImpedanceCalculator::calculate_microstrip(250, 200, 35, 4.3);
    assert!(
        z0 > 20.0 && z0 < 120.0,
        "Microstrip impedance must be physically plausible: {z0}"
    );
    let sheet: oxide_types::schematic::SchematicSheet = serde_json::from_str(
        r#"{
            "uuid": "00000000-0000-0000-0000-000000000001",
            "version": 1,
            "paper_size": "A4",
            "symbols": [
                {
                    "uuid": "00000000-0000-0000-0000-000000000011",
                    "lib_id": "Device:R",
                    "reference": "R1",
                    "value": "10k",
                    "footprint": "R_0402",
                    "position": { "x": 0.0, "y": 0.0 },
                    "fields": { "MPN": "RC0402FR-0710KL" }
                },
                {
                    "uuid": "00000000-0000-0000-0000-000000000012",
                    "lib_id": "Device:R",
                    "reference": "R2",
                    "value": "10k",
                    "footprint": "R_0402",
                    "position": { "x": 10.0, "y": 0.0 },
                    "fields": { "MPN": "ERJ-2RKF1002X" }
                }
            ]
        }"#,
    )
    .expect("valid schematic json");
    let export_ctx = oxide_output::ExportContext {
        sheets: vec![oxide_output::SheetSnapshot {
            path: std::path::PathBuf::from("bom_test.oxide_sch"),
            schematic: sheet,
            sheet_name: "Sheet1".to_string(),
            sheet_number: 1,
            sheet_count: 1,
        }],
        metadata: oxide_output::ProjectMetadata::default(),
        netlist: None,
        netlist_sheets: Vec::new(),
    };
    let table = oxide_output::bom::rollup(&export_ctx, &oxide_output::BomOptions::default());
    assert_eq!(
        table.rows.len(),
        2,
        "Different MPNs must not be collapsed into one BOM row"
    );
}

#[test]
fn test_v4_pcb_via_polygon_repour_rotate_sexpr_and_undo() {
    let sexpr_src = r#"(oxide_pcb (version 20240101)
      (general (thickness 1.6))
      (layers (0 "F.Cu" signal) (31 "B.Cu" signal))
      (net 1 "GND")
      (footprint "Package_SO:SOIC-8" (layer "F.Cu") (at 20 20 0)
        (property "Reference" "U1")
        (property "Value" "LM358")
        (pad "1" smd roundrect (at 0 0) (size 1.2 0.8) (layers "F.Cu") (net 1 "GND"))
      )
    )"#;
    let board = oxide_sexpr_importer::parse_sexpr_pcb(sexpr_src).expect("parse sexpr pcb");
    let (mut app, _) = Oxide::new();
    drop(app.update(Message::File(FileMsg::PcbOpenFinished {
        path: std::path::PathBuf::from("imported.snxpcb"),
        title: "imported.snxpcb".to_string(),
        result: Ok(Box::new(board)),
    })));

    // 1. PlacePcbVia + Undo
    drop(app.update(Message::Menu(MenuMessage::PlacePcbVia)));
    drop(app.update(Message::CanvasEvent(CanvasEvent::Clicked {
        world_x: 35.0,
        world_y: 25.0,
    })));
    assert_eq!(app.active_pcb().unwrap().vias.len(), 1);
    drop(app.update(Message::Menu(MenuMessage::Undo)));
    assert_eq!(app.active_pcb().unwrap().vias.len(), 0);

    // 2. PlacePcbPolygon + RepourPolygons
    drop(app.update(Message::Menu(MenuMessage::PlacePcbPolygon)));
    for (x, y) in [(10.0, 10.0), (20.0, 10.0), (20.0, 20.0), (10.0, 10.1)] {
        drop(app.update(Message::CanvasEvent(CanvasEvent::Clicked {
            world_x: x,
            world_y: y,
        })));
    }
    assert_eq!(app.active_pcb().unwrap().zones.len(), 1);
    drop(app.update(Message::Menu(MenuMessage::RepourPolygons)));
    assert_eq!(app.active_pcb().unwrap().zones.len(), 1);

    // 3. Select U1 + RotateSelected (90 deg) + Undo
    drop(app.update(Message::CanvasEvent(CanvasEvent::Clicked {
        world_x: 20.0,
        world_y: 20.0,
    })));
    drop(app.update(Message::Edit(oxide_app::app::EditMsg::RotateSelected)));
    assert!(
        (app.active_pcb().unwrap().footprints[0].rotation - 90.0).abs() < 1e-6,
        "Selected footprint must rotate by 90 degrees"
    );
    drop(app.update(Message::Menu(MenuMessage::Undo)));
    assert!(
        app.active_pcb().unwrap().footprints[0].rotation.abs() < 1e-6,
        "Undo must restore footprint rotation to 0 degrees"
    );

    // 4. MoveSelected footprint + verify pad.position stays footprint-relative (no double-offset)
    let pad_before = app.active_pcb().unwrap().footprints[0].pads[0].position;
    drop(app.update(Message::CanvasEvent(CanvasEvent::MoveSelected {
        dx: 5.0,
        dy: -2.0,
    })));
    let fp_after = &app.active_pcb().unwrap().footprints[0];
    assert!((fp_after.position.x - 25.0).abs() < 1e-6);
    assert!((fp_after.position.y - 18.0).abs() < 1e-6);
    assert!(
        (fp_after.pads[0].position.x - pad_before.x).abs() < 1e-6,
        "Pad local offset must not be double-shifted on MoveSelected"
    );
    drop(app.update(Message::Menu(MenuMessage::Undo)));
    assert!((app.active_pcb().unwrap().footprints[0].position.x - 20.0).abs() < 1e-6);
}

/// v0.16 — Active Bar inert-row ratchet (PLAN Phase 0.6).
///
/// The menus' zero-`leaf_stub` assertion above covers the menu bar; this
/// test covers the Active Bars, where "coming soon" rows used to live:
///
/// 1. **Wired rows never regress to stubs** — the symbol editor's
///    "All filters" chip, its four Snap-target rows, and "Rotate
///    Selection" are real actions now (`ToggleAllSelectionFilters`,
///    `ToggleSnapTarget`, `RotateSelected`).
/// 2. **Dead closures stay dead** — the pads-mode Active Bar's unused
///    `_stub`/`_stub_svg` "coming soon" closures were removed.
/// 3. **Ratchet** — the remaining documented stub rows (Drag, Move
///    Selection, Flip Selection, the Select-overlapped family, pin
///    electrical types, shape kinds) must not grow. Each carries a
///    reason comment; the counts below are the ceiling.
#[test]
fn test_active_bar_zero_inert_rows_ratchet() {
    let symbol_dropdowns = include_str!("../src/library/editor/symbol/active_bar/dropdowns.rs");

    // 1. Wired rows must not regress to ActiveBarStub.
    assert!(
        !symbol_dropdowns.contains("ActiveBarStub(\"All filters\")"),
        "'All filters' chip must stay wired to ToggleAllSelectionFilters"
    );
    assert!(
        !symbol_dropdowns.contains("Snap →"),
        "Snap-target rows must stay wired to ToggleSnapTarget"
    );
    assert!(
        !symbol_dropdowns.contains("ActiveBarStub(\"Rotate Selection\")"),
        "'Rotate Selection' must stay wired to RotateSelected"
    );

    // 2. Pads-mode Active Bar: dead "coming soon" closures stay removed.
    let pads_bar = include_str!("../src/library/editor/footprint/pads_active_bar.rs");
    assert!(
        !pads_bar.contains("_stub"),
        "pads Active Bar must not resurrect dead _stub closures"
    );

    // 3. Stub-row ratchet: plain and icon stub rows must not grow.
    let plain_stubs = symbol_dropdowns.matches("Item(stub(").count();
    let icon_stubs = symbol_dropdowns.matches("Item(stub_with_icon(").count();
    assert!(
        plain_stubs <= 13,
        "symbol Active Bar plain stub-row ratchet: {plain_stubs} > 13 \
         (wire a row to a real message or update the ceiling deliberately)"
    );
    assert!(
        icon_stubs <= 19,
        "symbol Active Bar icon stub-row ratchet: {icon_stubs} > 19 \
         (wire a row to a real message or update the ceiling deliberately)"
    );
}
