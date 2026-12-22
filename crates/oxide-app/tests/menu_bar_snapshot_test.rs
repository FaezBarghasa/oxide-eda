//! Phase 4.1 — menu-bar audit vs Altium's Main Menus
//! (`design-environment-elements.md`).
//!
//! Altium: "The main menus allow access to commands and functions for
//! the active document… each editor has its own set of menus." These
//! tests pin (a) the root set — every root renders in every document
//! state, with greyed stub items until the matching editor is active
//! (Phase 6 re-decision, reverting Phase 4.1's hide), (b) the
//! documented menu paths of every root (File » Save/Export/Exit,
//! Route » Interactive Routing, Design » Layer Stack Manager/Rules,
//! …), and (c) the Altium label parity of the polygon-pour entry.

use iced_test::simulator;
use oxide_app::app::{FileMsg, Message, Oxide, TabInfo, TabKind};
use oxide_types::format::SnxPcb;

const PCB_FIXTURE: &str = "fixtures/verifiable/real_analog_synth_2layer.snxpcb";

fn workspace_root() -> std::path::PathBuf {
    std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .to_path_buf()
}

fn win_id(app: &Oxide) -> iced::window::Id {
    app.ui_state
        .main_window_id
        .unwrap_or_else(iced::window::Id::unique)
}

/// Open the real PCB fixture so the app's MenuContext reports
/// `has_pcb: true` (engine-backed, like the live app).
fn with_pcb(app: &mut Oxide) {
    let path = workspace_root().join(PCB_FIXTURE);
    let content = std::fs::read_to_string(&path).expect("read PCB fixture");
    let snx = SnxPcb::parse(&content).expect("parse PCB fixture");
    drop(app.update(Message::File(FileMsg::PcbOpenFinished {
        path,
        title: "real_analog_synth_2layer".to_string(),
        result: Ok(Box::new(snx.board)),
    })));
    assert!(
        app.has_active_pcb(),
        "fixture open must yield an active PCB"
    );
}

/// Open a schematic tab with an engine so `has_schematic: true`.
/// `active_path` — not the tab index — keys `active_engine()`, so the
/// helper sets it explicitly (the live app does this on tab open).
fn with_schematic(app: &mut Oxide) {
    let path = workspace_root().join("fixtures/verifiable/analog_synth.snxsch");
    let engine = oxide_engine::Engine::new(oxide_types::schematic::SchematicSheet::empty())
        .expect("create schematic engine");
    app.document_state.engines.insert(path.clone(), engine);
    app.document_state.active_path = Some(path.clone());
    app.document_state.tabs.push(TabInfo {
        title: "analog_synth.snxsch".to_string(),
        path,
        cached_document: None,
        dirty: false,
        project_id: None,
        kind: TabKind::Schematic,
    });
    assert!(app.has_active_schematic());
}

#[test]
fn no_editor_tab_renders_all_roots_with_stubbed_document_items() {
    let (app, _) = Oxide::new();
    let mut ui = simulator(app.view(win_id(&app)));
    // Phase 6 re-decision: every root renders in every document
    // state (Altium's bar never reflows); the document-specific
    // items inside Place/Route render greyed-out stubs until a
    // matching document is loaded.
    for root in [
        "File", "Edit", "View", "Place", "Route", "Design", "Tools", "Window", "Help",
    ] {
        assert!(
            ui.find(root).is_ok(),
            "root '{root}' must render in every document state"
        );
    }
    // The Route dropdown still lists its Altium entries (as stubs),
    // so the recorded menus_route.ice journey replays from boot.
    ui.click("Route").ok();
    assert!(
        ui.find("Interactive Routing").is_ok(),
        "Route » Interactive Routing must render (greyed) with no PCB open"
    );
}

#[test]
fn pcb_tab_adds_place_and_route_roots_with_altium_entries() {
    let (mut app, _) = Oxide::new();
    with_pcb(&mut app);
    let mut ui = simulator(app.view(win_id(&app)));
    assert!(ui.find("Place").is_ok(), "PCB editor owns a Place menu");
    assert!(ui.find("Route").is_ok(), "PCB editor owns a Route menu");

    // Route menu — Altium's Route » Interactive Routing + PCB place
    // entries (pcb.md: "Select the Route » Interactive Routing command").
    ui.click("Route").ok();
    for entry in [
        "Interactive Routing",
        "Place Via",
        "Place Footprint / Pad",
        "Polygon Pour",
    ] {
        assert!(
            ui.find(entry).is_ok(),
            "Route menu must offer '{entry}' (Altium menu path)"
        );
    }
}

#[test]
fn schematic_tab_owns_place_menu_and_route_stays_stubbed() {
    let (mut app, _) = Oxide::new();
    with_schematic(&mut app);
    let mut ui = simulator(app.view(win_id(&app)));
    assert!(ui.find("Place").is_ok(), "SCH editor owns a Place menu");
    // Roots render unconditionally (Phase 6 re-decision): the Route
    // root exists too, but with no PCB open its items are greyed
    // stubs that do not fire.
    assert!(
        ui.find("Route").is_ok(),
        "the Route root renders in every document state"
    );
    // Place menu — the schematic object set.
    ui.click("Place").ok();
    for entry in ["Text", "No Connect", "Sheet Entry"] {
        assert!(ui.find(entry).is_ok(), "Place menu must offer '{entry}'");
    }
}

#[test]
fn design_menu_carries_layer_stack_manager_and_rules() {
    let (mut app, _) = Oxide::new();
    with_pcb(&mut app);
    let mut ui = simulator(app.view(win_id(&app)));
    ui.click("Design").ok();
    // design-environment-elements.md: Design » Layer Stack Manager,
    // Design » Rules.
    assert!(
        ui.find("Layer Stack Manager").is_ok(),
        "Design » Layer Stack Manager must exist"
    );
    assert!(ui.find("Rules…").is_ok(), "Design » Rules must exist");
}

#[test]
fn file_menu_matches_altium_document_paths() {
    let (app, _) = Oxide::new();
    let mut ui = simulator(app.view(win_id(&app)));
    ui.click("File").ok();
    for entry in ["New Project", "Open...", "Exit"] {
        assert!(ui.find(entry).is_ok(), "File menu must offer '{entry}'");
    }
    // Export submenu — Altium's File » Export family.
    assert!(
        ui.find("Export").is_ok(),
        "File menu must have an Export submenu"
    );
}
