//! Simulation Dashboard + persona selection (H2H-PLAN Phase E4/E5).
//!
//! Gates:
//! 1. The dashboard mounts the persona selector, every analysis run
//!    row (Transient / Monte Carlo / Smoke / Co-Sim / deck export),
//!    and both E2 canvas-overlay toggles (widget-tree).
//! 2. Persona selection updates state AND persists to prefs (the
//!    E5 config-file persona model's live half).
//! 3. The overlay toggles mirror onto the PCB canvas.
//! 4. Empty schematic states are honest — the run rows report what is
//!    missing instead of inventing results.

use oxide_app::app::{Message, Oxide};
use oxide_app::dock::DockMessage;
use oxide_app::panels::{self, PanelKind, PanelMsg};

fn win_id(app: &Oxide) -> iced::window::Id {
    app.ui_state
        .main_window_id
        .unwrap_or_else(iced::window::Id::unique)
}

fn dispatch(app: &mut Oxide, msg: PanelMsg) {
    drop(app.update(Message::Dock(DockMessage::Panel(msg))));
}

fn dashboard(app: &Oxide) -> iced::Element<'_, PanelMsg> {
    panels::view_panel(
        PanelKind::SimulationDashboard,
        &app.document_state.panel_ctx,
    )
}

#[test]
fn test_dashboard_mounts_persona_and_all_run_rows() {
    let (app, _) = Oxide::new();
    let mut sim = iced_test::simulator(dashboard(&app));
    let theme = app.theme(win_id(&app)).unwrap_or(iced::Theme::Dark);
    let _snap = sim.snapshot(&theme); // warm: build the widget tree

    // Persona selector row (E5).
    assert!(
        sim.find("Simulation Persona").is_ok(),
        "the dashboard must mount the persona selector row"
    );

    // Every analysis launch row (E4/E6).
    for label in [
        "Transient (F9)",
        "Monte Carlo",
        "Smoke Test",
        "Co-Sim + MCU",
        "Export PSpice Deck",
    ] {
        assert!(
            sim.find(label).is_ok(),
            "the dashboard must mount the '{label}' run row"
        );
    }

    // E2 canvas overlay toggles.
    assert!(
        sim.find("PDN Heatmap").is_ok(),
        "the dashboard must mount the PDN heatmap toggle"
    );
    assert!(
        sim.find("Impedance").is_ok(),
        "the dashboard must mount the impedance overlay toggle"
    );
}

#[test]
fn test_persona_selection_updates_state_and_persists() {
    let (mut app, _) = Oxide::new();
    dispatch(
        &mut app,
        PanelMsg::SelectSimPersona("High-precision".to_string()),
    );

    assert_eq!(
        app.document_state
            .panel_ctx
            .sim_dashboard_state
            .selected_persona,
        "High-precision",
        "persona selection must update the dashboard state"
    );
    assert_eq!(
        oxide_app::fonts::read_sim_persona_pref(),
        "High-precision",
        "persona selection must persist to prefs.json (E5)"
    );
}

#[test]
fn test_overlay_toggles_mirror_onto_pcb_canvas() {
    let (mut app, _) = Oxide::new();
    assert!(!app.interaction_state.pcb_canvas.show_pdn_heatmap);
    assert!(!app.interaction_state.pcb_canvas.show_impedance_overlay);

    dispatch(&mut app, PanelMsg::TogglePdnHeatmap);
    assert!(
        app.interaction_state.pcb_canvas.show_pdn_heatmap,
        "the PDN toggle must mirror onto the PCB canvas"
    );
    dispatch(&mut app, PanelMsg::ToggleImpedanceOverlay);
    assert!(
        app.interaction_state.pcb_canvas.show_impedance_overlay,
        "the impedance toggle must mirror onto the PCB canvas"
    );

    // Toggling again reverts.
    dispatch(&mut app, PanelMsg::TogglePdnHeatmap);
    dispatch(&mut app, PanelMsg::ToggleImpedanceOverlay);
    assert!(!app.interaction_state.pcb_canvas.show_pdn_heatmap);
    assert!(!app.interaction_state.pcb_canvas.show_impedance_overlay);
}

/// P7 judge (GUI path, headless): a schematic loaded into the app, driven
/// through the real `RunSimulation` handler, produces a waveform dataset
/// the dashboard can render.
#[test]
fn test_run_simulation_with_active_schematic_produces_waveform() {
    let (mut app, _) = Oxide::new();

    // Load a schematic with an RC network into the active engine, the same
    // way the file-open path does.
    let mut sheet = oxide_types::schematic::SchematicSheet {
        uuid: uuid::Uuid::new_v4(),
        version: 1,
        generator: "test".into(),
        generator_version: String::new(),
        paper_size: "A4".into(),
        root_sheet_page: "1".into(),
        symbols: Vec::new(),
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
        title_block: Default::default(),
        lib_symbols: Default::default(),
    };
    let mut src = oxide_types::schematic::Symbol::empty();
    src.lib_id = "V_DC".into();
    src.reference = "V1".into();
    src.value = "3.3".into();
    src.position = oxide_types::schematic::Point::new(10.0, 10.0);
    sheet.symbols.push(src);
    let mut res = oxide_types::schematic::Symbol::empty();
    res.lib_id = "R".into();
    res.reference = "R1".into();
    res.value = "10k".into();
    res.position = oxide_types::schematic::Point::new(20.0, 10.0);
    sheet.symbols.push(res);
    let mut cap = oxide_types::schematic::Symbol::empty();
    cap.lib_id = "C".into();
    cap.reference = "C1".into();
    cap.value = "100n".into();
    cap.position = oxide_types::schematic::Point::new(30.0, 10.0);
    sheet.symbols.push(cap);

    // Drive the engine the same way the app's open path does: insert a
    // live engine keyed by path and mark it active.
    let engine = oxide_engine::Engine::new(sheet).expect("engine");
    let path = std::path::PathBuf::from("/tmp/p7-waveform-test.snxsch");
    app.document_state.engines.insert(path.clone(), engine);
    app.document_state.active_path = Some(path);

    dispatch(&mut app, PanelMsg::RunSimulation);
    let ws = &app.document_state.panel_ctx.waveform_state;
    assert!(
        ws.simulation_running || ws.dataset.is_some(),
        "RunSimulation with an active schematic must start or finish a solve, got: {}",
        ws.status_message
    );

    // P7 strict judge: resolve the async Task boundary so the solve
    // completes to a waveform dataset. `Task::perform` is a stream, not
    // a Future — drain it directly on a real tokio runtime, exactly
    // like the iced runtime does.
    let rt = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .build()
        .expect("tokio runtime");
    for _ in 0..8 {
        let task = app.update(Message::Dock(DockMessage::Panel(PanelMsg::RunSimulation)));
        rt.block_on(async {
            if let Some(mut stream) = iced_winit::runtime::task::into_stream(task) {
                while let Some(action) = stream.next().await {
                    if let iced_winit::runtime::Action::Output(msg) = action {
                        drop(app.update(msg));
                    }
                }
            }
        });
        if app
            .document_state
            .panel_ctx
            .waveform_state
            .dataset
            .is_some()
        {
            break;
        }
    }
    use iced_winit::runtime::task::into_stream;
    let _ = into_stream::<Message>(iced::Task::none());
    use iced::futures::StreamExt;
    let ws = &app.document_state.panel_ctx.waveform_state;
    assert!(
        ws.dataset.is_some(),
        "transient solve must complete to a waveform dataset, got: {}",
        ws.status_message
    );
}

#[test]
fn test_run_rows_report_honest_empty_states() {
    let (mut app, _) = Oxide::new();

    // No active schematic: every engine-backed row says so.
    dispatch(&mut app, PanelMsg::RunSimulation);
    assert!(
        app.document_state
            .panel_ctx
            .waveform_state
            .status_message
            .contains("No active schematic"),
        "RunSimulation without a schematic must report it, got: {}",
        app.document_state.panel_ctx.waveform_state.status_message
    );

    dispatch(&mut app, PanelMsg::RunMonteCarlo);
    assert!(
        app.document_state
            .panel_ctx
            .sim_dashboard_state
            .status_message
            .contains("No active schematic"),
        "Monte Carlo without a schematic must report it"
    );

    dispatch(&mut app, PanelMsg::RunSmoke);
    assert!(
        app.document_state
            .panel_ctx
            .sim_dashboard_state
            .status_message
            .contains("run Transient"),
        "Smoke without a waveform dataset must ask for one first, got: {}",
        app.document_state
            .panel_ctx
            .sim_dashboard_state
            .status_message
    );
    assert!(
        app.document_state
            .panel_ctx
            .sim_dashboard_state
            .smoke_summary
            .is_none(),
        "Smoke must not invent a summary without data"
    );

    dispatch(&mut app, PanelMsg::ExportSimDeck);
    assert!(
        app.document_state
            .panel_ctx
            .sim_dashboard_state
            .status_message
            .contains("No active schematic"),
        "Deck export without a schematic must report it"
    );
}
