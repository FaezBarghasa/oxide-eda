//! Phase 5 — Panels & Dock Layout: muscle-memory positions.
//!
//! 5.1 — the fresh-config dock layout is Altium's (Projects left,
//!       Properties right, Messages bottom, editor centre).
//! 5.2 — every panel kind is reachable: the View ▸ Panels submenu,
//!       the status-bar Panels list, and the `OpenPanel` dispatch.

use oxide_app::app::{MenuMessage, Message, Oxide};
use oxide_app::dock::PanelPosition;
use oxide_app::panels::{ALL_PANELS, PanelKind};

fn win_id(app: &Oxide) -> iced::window::Id {
    app.ui_state
        .main_window_id
        .unwrap_or_else(iced::window::Id::unique)
}

#[test]
fn boot_dock_layout_matches_altium() {
    let (app, _) = Oxide::new();
    let dock = &app.document_state.dock;
    assert!(
        dock.panel_kinds(PanelPosition::Left)
            .contains(&PanelKind::Projects),
        "Altium pins the Projects panel left on first launch"
    );
    assert!(
        dock.panel_kinds(PanelPosition::Right)
            .contains(&PanelKind::Properties),
        "Properties docks right (Altium's design space)"
    );
    assert!(
        dock.panel_kinds(PanelPosition::Bottom)
            .contains(&PanelKind::Messages),
        "Messages docks bottom (Altium's design space)"
    );
}

#[test]
fn view_panels_submenu_lists_every_panel_kind() {
    let (mut app, _) = Oxide::new();
    app.ui_state.first_run_tour_open = false;
    // A tall window: the submenu lists ALL 34 panel kinds (~850 px),
    // more than the 768 px default simulator height — clipped rows
    // would never become findable candidates.
    let mut ui = iced_test::Simulator::with_size(
        iced::Settings::default(),
        iced::Size::new(1920.0, 1400.0),
        app.view(win_id(&app)),
    );
    // Two-click pattern (same as `keyboard_mouse_test.rs`): the root
    // click opens the View menu — iced_aw's open state lives in the
    // iced runtime, so both steps share this simulator instance.
    ui.click("View").ok();
    // Two "Panels" texts exist once the menu is open: the status-bar
    // button (right edge) and the menu's submenu launcher (left, under
    // the View root). Pick the launcher by bounds — then HOVER it:
    // iced_aw opens nested submenus on CursorMoved, and the click
    // would instead close the menu (close_on_item_click_global).
    if let Ok(target) = ui.find(|c: iced_test::selector::Candidate| match c {
        iced_test::selector::Candidate::Text {
            content, bounds, ..
        } if content == "Panels" && bounds.x < 400.0 => Some(iced_test::selector::Target::from(c)),
        _ => None,
    }) {
        let center = target
            .visible_bounds()
            .map(|b| b.center())
            .unwrap_or_else(|| target.bounds().center());
        ui.point_at(center);
        ui.simulate(vec![iced::event::Event::Mouse(
            iced::mouse::Event::CursorMoved { position: center },
        )]);
    }
    for &kind in ALL_PANELS {
        assert!(
            ui.find(kind.label()).is_ok(),
            "View ▸ Panels must list every panel kind — missing {}",
            kind.label()
        );
    }
}

#[test]
fn status_bar_panel_list_follows_the_active_editor() {
    let (mut app, _) = Oxide::new();
    // Open a schematic tab (index 0), then a PCB tab — the PCB tab
    // ends up active, which is the context the first panel-list pass
    // asserts against.
    let sch = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .join("fixtures/verifiable/analog_synth.snxsch");
    let engine = oxide_engine::Engine::new(oxide_types::schematic::SchematicSheet::empty())
        .expect("create schematic engine");
    app.document_state.engines.insert(sch.clone(), engine);
    app.document_state.tabs.push(oxide_app::app::TabInfo {
        title: "analog_synth.snxsch".to_string(),
        path: sch.clone(),
        cached_document: None,
        dirty: false,
        project_id: None,
        kind: oxide_app::app::TabKind::Schematic,
    });
    let pcb = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .join("fixtures/verifiable/real_analog_synth_2layer.snxpcb");
    let content = std::fs::read_to_string(&pcb).expect("read PCB fixture");
    let snx = oxide_types::format::SnxPcb::parse(&content).expect("parse PCB fixture");
    drop(
        app.update(Message::File(oxide_app::app::FileMsg::PcbOpenFinished {
            path: pcb,
            title: "real_analog_synth_2layer".to_string(),
            result: Ok(Box::new(snx.board)),
        })),
    );
    app.refresh_panel_ctx();

    // The status-bar "Panels" button is the only "Panels" text while
    // the View menu is closed. Its click publishes a Message — drain
    // it into the app like `keyboard_mouse_test.rs` does.
    let mut ui = iced_test::Simulator::with_size(
        iced::Settings::default(),
        iced::Size::new(1920.0, 1400.0),
        app.view(win_id(&app)),
    );
    ui.click("Panels").ok();
    let messages: Vec<_> = ui.into_messages().collect();
    for msg in messages {
        drop(app.update(msg));
    }
    assert!(
        app.ui_state.panel_list_open,
        "clicking the status-bar Panels button must open the panel list"
    );

    // PCB active: the PCB panels list, the schematic-only ones hide.
    let mut ui = iced_test::Simulator::with_size(
        iced::Settings::default(),
        iced::Size::new(1920.0, 1400.0),
        app.view(win_id(&app)),
    );
    assert!(
        ui.find("DRC").is_ok() && ui.find("Layer Stack Manager").is_ok(),
        "the PCB-active panel list offers DRC + Layer Stack Manager"
    );
    assert!(
        ui.find("Navigator").is_err() && ui.find("SCH Filter").is_err(),
        "schematic-only panels hide while the PCB editor is active"
    );

    // Switch to the schematic tab — the list re-filters for it. The
    // previous simulator borrows `app`, so it must die first.
    drop(ui);
    app.document_state.active_tab = 0;
    app.document_state.active_path = Some(sch);
    app.refresh_panel_ctx();
    let mut ui = iced_test::Simulator::with_size(
        iced::Settings::default(),
        iced::Size::new(1920.0, 1400.0),
        app.view(win_id(&app)),
    );
    assert!(
        ui.find("Navigator").is_ok()
            && ui.find("SCH Filter").is_ok()
            && ui.find("SCH List").is_ok()
            && ui.find("Harness").is_ok(),
        "the schematic-active panel list offers the schematic panels"
    );
    assert!(
        ui.find("DRC").is_err(),
        "PCB-only panels hide while the schematic editor is active"
    );
}

#[test]
fn open_panel_message_opens_any_panel_kind() {
    let (mut app, _) = Oxide::new();
    // Wiki has no editor-tab dependency — OpenPanel must dock it
    // wherever `default_for` places it, exactly like the menu rows.
    drop(app.update(Message::Menu(MenuMessage::OpenPanel(PanelKind::Wiki))));
    assert!(
        app.document_state.dock.locate(PanelKind::Wiki).is_some(),
        "MenuMessage::OpenPanel(Wiki) must dock the Wiki panel"
    );
}

#[test]
fn selected_footprint_shows_object_properties_and_pad_table() {
    let (mut app, _) = Oxide::new();
    // Open the real PCB and select its first footprint — the
    // Properties panel must switch from board properties to the
    // object's identity + pad table (Altium's "selected = object
    // properties"), with no dialog anywhere.
    let pcb = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .join("fixtures/verifiable/real_analog_synth_2layer.snxpcb");
    let content = std::fs::read_to_string(&pcb).expect("read PCB fixture");
    let snx = oxide_types::format::SnxPcb::parse(&content).expect("parse PCB fixture");
    drop(
        app.update(Message::File(oxide_app::app::FileMsg::PcbOpenFinished {
            path: pcb,
            title: "real_analog_synth_2layer".to_string(),
            result: Ok(Box::new(snx.board.clone())),
        })),
    );
    let fp_uuid = {
        let board = app.active_pcb().expect("active PCB");
        let fp = board
            .footprints
            .first()
            .expect("fixture carries footprints");
        fp.uuid
    };
    {
        let engine = app.active_pcb_engine_mut().expect("pcb engine");
        engine
            .selected_items_mut()
            .push(oxide_engine::SelectedPcbItem {
                uuid: fp_uuid,
                kind: oxide_engine::SelectedPcbKind::Footprint,
                name: Some("U1".to_string()),
            });
    }
    app.refresh_panel_ctx();
    assert!(
        app.document_state.panel_ctx.selected_footprint.is_some(),
        "refresh_panel_ctx must sync the selected footprint"
    );

    // Render the Properties panel directly (the dock hosts it in the
    // live app; the golden empty-states suite does the same).
    let mut ui = iced_test::Simulator::with_size(
        iced::Settings::default(),
        iced::Size::new(1920.0, 1400.0),
        oxide_app::panels::view_panel(
            oxide_app::panels::PanelKind::Properties,
            &app.document_state.panel_ctx,
        ),
    );
    assert!(
        ui.find("Footprint U1").is_ok(),
        "the selected footprint's identity header must render"
    );
    // The pad table lists the footprint's pads with nets.
    let pads = app
        .active_pcb()
        .and_then(|b| b.footprints.first().map(|f| f.pads.len()))
        .unwrap_or(0);
    assert!(pads > 0, "fixture footprint carries pads");
    assert!(
        ui.find("Type").is_ok() && ui.find("Net").is_ok(),
        "the pad table header must render"
    );
    // Inline actions — no dialog in the flow.
    assert!(
        ui.find("Rotate 90°").is_ok() && ui.find("Delete").is_ok(),
        "the object-properties branch offers inline Rotate/Delete"
    );
    // Unselected → board properties (the counts summary), not the
    // object branch. The previous simulator borrows `app`, so it must
    // die first.
    drop(ui);
    {
        let engine = app.active_pcb_engine_mut().expect("pcb engine");
        engine.selected_items_mut().clear();
    }
    app.refresh_panel_ctx();
    let mut ui = iced_test::Simulator::with_size(
        iced::Settings::default(),
        iced::Size::new(1920.0, 1400.0),
        oxide_app::panels::view_panel(
            oxide_app::panels::PanelKind::Properties,
            &app.document_state.panel_ctx,
        ),
    );
    assert!(
        ui.find("PCB Properties").is_ok(),
        "unselected → the board-properties summary renders"
    );
}

#[test]
fn messages_panel_lists_drc_violations_and_click_centers_the_camera() {
    let (mut app, _) = Oxide::new();
    // Open the PCB — the camera exists to re-centre on.
    let pcb = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .join("fixtures/verifiable/real_analog_synth_2layer.snxpcb");
    let content = std::fs::read_to_string(&pcb).expect("read PCB fixture");
    let snx = oxide_types::format::SnxPcb::parse(&content).expect("parse PCB fixture");
    drop(
        app.update(Message::File(oxide_app::app::FileMsg::PcbOpenFinished {
            path: pcb,
            title: "real_analog_synth_2layer".to_string(),
            result: Ok(Box::new(snx.board)),
        })),
    );
    // Altium's Messages panel lists DRC violations too; clicking a row
    // cross-probes the canvas to the violation (the existing
    // FocusDrcViolation path — Altium's double-click).
    app.document_state
        .panel_ctx
        .drc_violations
        .push(oxide_rules::RuleViolation {
            violation_type: oxide_rules::RuleViolationType::ClearanceViolation,
            message: "Clearance: GND ↔ SIG 0.12mm < 0.20mm".to_string(),
            scope: oxide_rules::RuleScope::Global,
            required_value: "0.20mm".to_string(),
            actual_value: "0.12mm".to_string(),
            location: Some((12.0, 34.0)),
            object_ids: vec![],
        });
    app.refresh_panel_ctx();
    let mut ui = iced_test::Simulator::with_size(
        iced::Settings::default(),
        iced::Size::new(1920.0, 1400.0),
        oxide_app::panels::view_panel(
            oxide_app::panels::PanelKind::Messages,
            &app.document_state.panel_ctx,
        ),
    );
    assert!(
        // section_title uppercases its label.
        ui.find("DESIGN RULE CHECK (1 VIOLATION)").is_ok(),
        "the Messages panel must carry the DRC violations section"
    );
    assert!(
        ui.find("Clearance: GND ↔ SIG 0.12mm < 0.20mm").is_ok(),
        "the violation row must render its message"
    );
    let before = app.interaction_state.pcb_canvas.live_camera();
    ui.click("Clearance: GND ↔ SIG 0.12mm < 0.20mm").ok();
    let messages: Vec<_> = ui.into_messages().collect();
    for msg in messages {
        drop(app.update(Message::Dock(oxide_app::dock::DockMessage::Panel(msg))));
    }
    let after = app.interaction_state.pcb_canvas.live_camera();
    assert_ne!(
        before, after,
        "clicking the violation row must re-centre the PCB camera on it"
    );
}

#[test]
fn messages_panel_renders_status_glyphs_per_level() {
    let (mut app, _) = Oxide::new();
    // Diagnostic rows carry the Altium status glyph beside the level
    // label: the level text renders for every level the glyphs cover.
    app.document_state
        .panel_ctx
        .diagnostics
        .push(oxide_app::diagnostics::DiagnosticEntry {
            id: 1,
            level: oxide_app::diagnostics::DiagnosticLevel::Error,
            code: "E1".to_string(),
            message: "broken thing".to_string(),
        });
    app.document_state
        .panel_ctx
        .diagnostics
        .push(oxide_app::diagnostics::DiagnosticEntry {
            id: 2,
            level: oxide_app::diagnostics::DiagnosticLevel::Warning,
            code: "W1".to_string(),
            message: "doubtful thing".to_string(),
        });
    let mut ui = iced_test::Simulator::with_size(
        iced::Settings::default(),
        iced::Size::new(1920.0, 1400.0),
        oxide_app::panels::view_panel(
            oxide_app::panels::PanelKind::Messages,
            &app.document_state.panel_ctx,
        ),
    );
    assert!(
        ui.find("ERROR").is_ok() && ui.find("WARN").is_ok(),
        "each diagnostic row renders its level label beside the glyph"
    );
}

#[test]
fn panels_submenu_uses_altium_names() {
    // The two labels the docs pin: Design » Layer Stack Manager opens
    // the Layer Stack Manager panel, and the OutJob panel carries
    // Altium's document name.
    assert_eq!(PanelKind::LayerStack.label(), "Layer Stack Manager");
    assert_eq!(PanelKind::OutputJobs.label(), "OutJob");
    // Altium-named panels that already matched stay put.
    assert_eq!(PanelKind::Projects.label(), "Projects");
    assert_eq!(PanelKind::Messages.label(), "Messages");
    assert_eq!(PanelKind::Variants.label(), "Variants");
}
