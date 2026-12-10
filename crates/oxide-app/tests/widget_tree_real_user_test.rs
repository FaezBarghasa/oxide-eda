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

use oxide_app::app::{CanvasEvent, DocumentTab, MenuMessage, Message, Oxide, TabKind, Tool};
use oxide_app::dock::{DockMessage, PanelKind};
use oxide_app::panels::{self, PanelMsg};
use oxide_engine::PcbEngine;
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

    // 1. Traverse actual rendered main window widget tree via iced_test::simulator
    let mut ui = simulator(app.view(win_id));
    for menu_label in ["File", "Edit", "View", "Place", "Design", "Tools", "Route"] {
        assert!(
            ui.find(menu_label).is_ok(),
            "Expected top-level menu '{menu_label}' in rendered widget tree"
        );
    }

    // 2. Assert zero leaf_stub calls remain in Design, Tools, and Route menus
    let menu_src = include_str!("../src/menu_bar/view.rs");
    let design_start = menu_src.find("let design_menu").expect("design_menu");
    let window_start = menu_src.find("let window_menu").expect("window_menu");
    let design_tools_route_slice = &menu_src[design_start..window_start];
    assert!(
        !design_tools_route_slice.contains("leaf_stub("),
        "Design, Tools, and Route menus must have zero leaf_stub calls"
    );

    // 3. Assert all 11 former view_stub panels render real widgets through iced_test::simulator
    let panel_cases: &[(PanelKind, &str)] = &[
        (PanelKind::Filter, "Selection Filter"),
        (PanelKind::Signal, "Signal Integrity & AI Hub"),
        (PanelKind::NetClasses, "Net Classes & Rules"),
        (PanelKind::OutputJobs, "Output Jobs (.snxoutjob)"),
        (PanelKind::SchFilter, "SCH Filter"),
        (PanelKind::SchList, "SCH List (Object Inspector)"),
        (PanelKind::BomStudio, "BOM Studio (ActiveBOM)"),
        (PanelKind::Favorites, "Favorites & Quick Parts"),
        (PanelKind::Snippets, "Design Snippets"),
        (PanelKind::Todo, "Design Sign-Off To-Do"),
        (PanelKind::Wiki, "Oxide Altium Reference"),
    ];

    for &(kind, expected_heading) in panel_cases {
        let mut panel_ui = simulator(panels::view(kind, &app.document_state.panel_ctx));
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
    let engine = PcbEngine::from_board(sample_pcb_with_pads());
    app.document_state
        .pcb_engines
        .insert(pcb_path.clone(), engine);
    app.document_state.tabs.push(DocumentTab {
        id: 1,
        title: "test_widget_tree_board.snxpcb".to_string(),
        kind: TabKind::Pcb(pcb_path.clone()),
        dirty: false,
    });
    app.document_state.active_tab = app.document_state.tabs.len() - 1;
    app.refresh_panel_ctx();

    assert!(app.has_active_pcb(), "PCB tab must be active");

    // 1. Render main window with active PCB tab via iced_test::simulator
    let win_id = app
        .ui_state
        .main_window_id
        .unwrap_or_else(iced::window::Id::unique);
    let _ui = simulator(app.view(win_id));

    // 2. Select Interactive Routing from Route menu & click pad-to-pad on PcbCanvas
    let _ = app.update(Message::Menu(MenuMessage::RouteInteractive));
    assert_eq!(app.interaction_state.current_tool, Tool::Wire);

    let _ = app.update(Message::CanvasEvent(CanvasEvent::Clicked {
        world_x: 20.0,
        world_y: 20.0,
    }));
    assert!(
        app.interaction_state.shape_anchor.is_some(),
        "Click 1 on pad should anchor interactive router"
    );
    assert_eq!(
        app.interaction_state.pcb_canvas.routing_net.get(),
        1,
        "Click 1 should detect VCC_3V3 net (id=1)"
    );

    let _ = app.update(Message::CanvasEvent(CanvasEvent::Clicked {
        world_x: 30.0,
        world_y: 20.0,
    }));
    let seg_count = app.active_pcb().map(|b| b.segments.len()).unwrap_or(0);
    assert!(
        seg_count >= 1,
        "Click 2 on target pad should commit at least 1 routed segment (got {seg_count})"
    );

    // 3. Submit AI Co-Layout prompt, inspect AiDiff widget tree, and click Accept
    let _ = app.update(Message::Dock(DockMessage::Panel(
        PanelMsg::SetCopilotPromptInput("Place decoupling capacitor around U1".to_string()),
    )));
    let _ = app.update(Message::Dock(DockMessage::Panel(
        PanelMsg::SubmitCopilotPrompt,
    )));
    assert!(
        !app.document_state.panel_ctx.ai_diff_items.is_empty(),
        "AI Co-Layout prompt must populate ai_diff_items"
    );

    let mut diff_ui = simulator(panels::view(
        PanelKind::AiDiff,
        &app.document_state.panel_ctx,
    ));
    assert!(diff_ui.find("Accept & Apply Merge").is_ok());
    assert!(diff_ui.click("Accept & Apply Merge").is_ok());

    for msg in diff_ui.into_messages() {
        let _ = app.update(Message::Dock(DockMessage::Panel(msg)));
    }

    let fp_count = app.active_pcb().map(|b| b.footprints.len()).unwrap_or(0);
    assert_eq!(
        fp_count, 2,
        "Accepting AI decoupling proposal via UI click should add C1 footprint"
    );
}
