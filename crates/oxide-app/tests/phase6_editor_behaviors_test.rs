//! Phase 6 — Editor behaviours: Find Similar dialog, selection-filter
//! gating, cursor-snap system, measure HUD, cross-probe focus.
//!
//! 6.1 — Shift+F / context menu / Edit menu open the Find Similar
//!       Objects dialog seeded from the pivot; OK applies the
//!       criteria board-wide (Altium matches every object, not just
//!       the current selection); Cancel/Esc dismiss without acting.
//! 6.2 — routing clicks snap to pad centres (rotated, footprint-
//!       relative); the status strip shows the hotspot-snap mode and
//!       Shift+E cycles Off → Current Layer → All Layers.
//! 6.3 — the status strip carries the live measurement HUD.
//! 6.4 — QuickNav rows and the Properties header cross-probe the
//!       camera onto the object.

use oxide_app::active_bar::SelectionFilter;
use oxide_app::app::{
    FileMsg, FindSimilarFacet, FindSimilarMsg, MenuMessage, Message, Oxide, SelectionRequest, Tool,
};
use oxide_app::canvas::CanvasEvent;
use oxide_app::dock::DockMessage;
use oxide_app::menu_bar::alt_menu_entries;
use oxide_app::panels::PanelMsg;
use oxide_types::measure::{MeasureMode, RetainedMeasurement};
use oxide_types::schematic::{Point, SchematicSheet, SelectedItem, SelectedKind, Symbol, Wire};
use oxide_types::snap::{HotspotSnapMode, SnapTargets};
use std::collections::HashMap;
use uuid::Uuid;

fn win_id(app: &Oxide) -> iced::window::Id {
    app.ui_state
        .main_window_id
        .unwrap_or_else(iced::window::Id::unique)
}

fn pcb_fixture_path() -> std::path::PathBuf {
    std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .join("fixtures/verifiable/real_analog_synth_2layer.snxpcb")
}

fn open_pcb() -> Oxide {
    let (mut app, _) = Oxide::new();
    let path = pcb_fixture_path();
    let content = std::fs::read_to_string(&path).expect("read PCB fixture");
    let snx = oxide_types::format::SnxPcb::parse(&content).expect("parse PCB fixture");
    drop(app.update(Message::File(FileMsg::PcbOpenFinished {
        path,
        title: "real_analog_synth_2layer".to_string(),
        result: Ok(Box::new(snx.board)),
    })));
    app
}

fn open_schematic_with_symbols(wire: Option<Wire>) -> Oxide {
    let (mut app, _) = Oxide::new();
    let symbol = Symbol {
        uuid: Uuid::new_v4(),
        lib_id: "Device:R".to_string(),
        reference: "U9".to_string(),
        value: "10k".to_string(),
        footprint: String::new(),
        datasheet: String::new(),
        position: Point::new(10.0, 10.0),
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
        fields: HashMap::new(),
        custom_properties: Vec::new(),
        pin_uuids: HashMap::new(),
        instances: Vec::new(),
        library_id: None,
        row_id: None,
        library_version: String::new(),
    };
    let sheet = SchematicSheet {
        symbols: vec![symbol],
        wires: wire.into_iter().collect(),
        ..SchematicSheet::empty()
    };
    drop(app.update(Message::File(FileMsg::SchematicOpenFinished {
        path: std::path::PathBuf::from("phase6.snxsch"),
        title: "phase6.snxsch".to_string(),
        result: Ok(Box::new(sheet)),
    })));
    app
}

fn select_first_footprint(app: &mut Oxide) -> Uuid {
    let fp_uuid = {
        let board = app.active_pcb().expect("active PCB");
        let fp = board
            .footprints
            .first()
            .expect("fixture carries footprints");
        fp.uuid
    };
    let engine = app.active_pcb_engine_mut().expect("pcb engine");
    engine
        .selected_items_mut()
        .push(oxide_engine::SelectedPcbItem {
            uuid: fp_uuid,
            kind: oxide_engine::SelectedPcbKind::Footprint,
            name: Some("U1".to_string()),
        });
    fp_uuid
}

// ─── 6.1 Find Similar Objects dialog ──────────────────────────

#[test]
fn find_similar_dialog_opens_seeded_from_pcb_pivot() {
    let mut app = open_pcb();
    let pivot = select_first_footprint(&mut app);
    drop(app.update(Message::Selection(SelectionRequest::FindSimilar)));
    let dialog = app
        .ui_state
        .find_similar
        .as_ref()
        .expect("Shift+F / FindSimilar must open the dialog");
    assert_eq!(dialog.pivot_uuid, pivot);
    assert_eq!(dialog.pivot_kind, "Footprint");
    assert_eq!(dialog.pivot_summary, "U1");
    // Altium's defaults: every property facet = Same, Select Matching
    // on, Zoom Matching off.
    assert!(
        dialog.match_kind
            && dialog.match_value
            && dialog.match_footprint
            && dialog.match_text
            && dialog.select_matching
            && !dialog.zoom_matching
    );
}

#[test]
fn find_similar_ok_selects_board_matches_not_just_selection() {
    let mut app = open_pcb();
    select_first_footprint(&mut app);
    drop(app.update(Message::Selection(SelectionRequest::FindSimilar)));
    // All facets on: U1 shares value + footprint library with U2 only.
    drop(app.update(Message::FindSimilar(FindSimilarMsg::Apply)));
    assert!(app.ui_state.find_similar.is_none(), "OK closes the dialog");
    let mut uuids: Vec<Uuid> = app
        .active_pcb_engine()
        .expect("pcb engine")
        .selected_items()
        .iter()
        .map(|i| i.uuid)
        .collect();
    uuids.sort();
    let u1 = app
        .active_pcb()
        .and_then(|b| b.footprints.iter().find(|f| f.reference == "U1"))
        .map(|f| f.uuid);
    let u2 = app
        .active_pcb()
        .and_then(|b| b.footprints.iter().find(|f| f.reference == "U2"))
        .map(|f| f.uuid);
    let mut expected = vec![u1.unwrap(), u2.unwrap()];
    expected.sort();
    assert_eq!(
        uuids, expected,
        "OK with all facets selects the same-value+footprint matches board-wide (U1 + U2)"
    );

    // Now loosen the criteria: Value + Footprint facets off → every
    // footprint on the board matches.
    select_first_footprint(&mut app);
    drop(app.update(Message::Selection(SelectionRequest::FindSimilar)));
    drop(app.update(Message::FindSimilar(FindSimilarMsg::ToggleFacet(
        FindSimilarFacet::Value,
    ))));
    drop(app.update(Message::FindSimilar(FindSimilarMsg::ToggleFacet(
        FindSimilarFacet::Footprint,
    ))));
    drop(app.update(Message::FindSimilar(FindSimilarMsg::Apply)));
    let count = app
        .active_pcb_engine()
        .expect("pcb engine")
        .selected_items()
        .len();
    let total = app.active_pcb().map(|b| b.footprints.len()).unwrap_or(0);
    assert_eq!(
        count, total,
        "with Value+Footprint facets off, every footprint matches"
    );
}

#[test]
fn find_similar_cancel_and_esc_close_without_selecting() {
    let mut app = open_pcb();
    let pivot = select_first_footprint(&mut app);
    drop(app.update(Message::Selection(SelectionRequest::FindSimilar)));
    // Cancel = Close.
    drop(app.update(Message::FindSimilar(FindSimilarMsg::Close)));
    assert!(app.ui_state.find_similar.is_none());
    assert_eq!(
        app.active_pcb_engine()
            .expect("pcb engine")
            .selected_items()
            .len(),
        1,
        "Cancel must not touch the selection"
    );

    // Esc takes the same rung as Cancel (OpenOverlays ladder).
    drop(app.update(Message::Selection(SelectionRequest::FindSimilar)));
    assert!(app.ui_state.find_similar.is_some());
    let win = win_id(&app);
    let esc = iced::keyboard::Event::KeyPressed {
        key: iced::keyboard::Key::Named(iced::keyboard::key::Named::Escape),
        modified_key: iced::keyboard::Key::Named(iced::keyboard::key::Named::Escape),
        physical_key: iced::keyboard::key::Physical::Code(iced::keyboard::key::Code::Escape),
        location: iced::keyboard::Location::Standard,
        modifiers: iced::keyboard::Modifiers::NONE,
        text: None,
        repeat: false,
    };
    if let Some(msg) = app.route_key(win, &esc) {
        drop(app.update(msg));
    }
    assert!(
        app.ui_state.find_similar.is_none(),
        "Escape must dismiss the Find Similar dialog"
    );
    assert_eq!(
        app.active_pcb_engine()
            .expect("pcb engine")
            .selected_items()
            .len(),
        1
    );
    let _ = pivot;
}

#[test]
fn find_similar_zoom_matching_sets_pending_fit() {
    let mut app = open_pcb();
    select_first_footprint(&mut app);
    drop(app.update(Message::Selection(SelectionRequest::FindSimilar)));
    drop(app.update(Message::FindSimilar(FindSimilarMsg::ToggleZoomMatching)));
    drop(app.update(Message::FindSimilar(FindSimilarMsg::Apply)));
    assert!(
        app.interaction_state.pcb_canvas.pending_fit.get().is_some(),
        "Zoom Matching must queue a camera fit over the matches"
    );
}

#[test]
fn edit_menu_and_alt_menu_list_find_similar_objects() {
    // The Alt+letter overlay's Edit root carries the entry with the
    // keymap's Shift+F hint (the fallback label when no profile is
    // committed).
    let ctx = oxide_app::menu_bar::MenuContext::default();
    let entries = alt_menu_entries("Edit", &ctx);
    let row = entries.iter().find_map(|entry| match entry {
        oxide_widgets::active_bar_dropdown::DropdownEntry::Item(item)
            if item.label == "Find Similar Objects..." =>
        {
            Some(item)
        }
        _ => None,
    });
    let item = row.expect("Edit ▸ Find Similar Objects... must exist");
    assert_eq!(
        item.shortcut.as_deref(),
        Some("Shift+F"),
        "the row must show the Shift+F shortcut"
    );
    // The dispatched message is the one the dispatcher handles.
    let _ = MenuMessage::FindSimilarObjects;
}

// ─── 6.1b Selection-filter gating ─────────────────────────────

#[test]
fn selection_filter_gates_canvas_hit_testing() {
    let wire = Wire {
        uuid: Uuid::new_v4(),
        start: Point::new(20.0, 20.0),
        end: Point::new(30.0, 20.0),
        stroke_width: 0.0,
    };
    let wire_uuid = wire.uuid;
    let mut app = open_schematic_with_symbols(Some(wire));
    let symbol_uuid = app
        .interaction_state
        .active_canvas()
        .active_snapshot()
        .and_then(|s| s.symbols.first().map(|s| s.uuid));

    // Drop the Wires filter: clicking the wire must select nothing.
    app.interaction_state.selection_filters = SelectionFilter::ALL
        .iter()
        .copied()
        .filter(|f| *f != SelectionFilter::Wires)
        .collect();
    drop(app.update(Message::CanvasEvent(CanvasEvent::Clicked {
        world_x: 25.0,
        world_y: 20.0,
    })));
    assert!(
        app.interaction_state.active_canvas().selected.is_empty(),
        "a wire hit must be gated out while the Wires filter is off"
    );

    // Restore the filter: the same click selects the wire.
    app.interaction_state.selection_filters = SelectionFilter::ALL.iter().copied().collect();
    drop(app.update(Message::CanvasEvent(CanvasEvent::Clicked {
        world_x: 25.0,
        world_y: 20.0,
    })));
    let selected = app.interaction_state.active_canvas().selected.clone();
    assert!(
        selected.iter().any(|s| s.uuid == wire_uuid),
        "the wire hit must pass once the Wires filter is on"
    );

    // The symbol hit passes through the Components filter.
    let sym_uuid = symbol_uuid.expect("symbol in snapshot");
    drop(app.update(Message::CanvasEvent(CanvasEvent::Clicked {
        world_x: 10.0,
        world_y: 10.0,
    })));
    let selected = app.interaction_state.active_canvas().selected.clone();
    assert!(
        selected.iter().any(|s| s.uuid == sym_uuid),
        "clicking the symbol selects it under the Components filter"
    );
    let _ = SelectedItem::new(sym_uuid, SelectedKind::Symbol);
}

// ─── 6.2 Cursor-snap system ───────────────────────────────────

#[test]
fn wire_click_snaps_to_rotated_pad_centre() {
    let mut app = open_pcb();
    // Altium routing conditions: Wire tool, snap on, all targets,
    // hotspot snapping on the current layer (the default mode).
    app.interaction_state.current_tool = Tool::Wire;
    app.ui_state.snap_enabled = true;
    app.ui_state.snap_targets = SnapTargets::ALL_TARGETS;
    assert_eq!(app.ui_state.hotspot_snap, HotspotSnapMode::CurrentLayer);

    // U1 pad 1 sits at footprint-relative (-2.7, -3.81) mm; the
    // footprint is unrotated at (40, 40) mm, so the pad's world
    // centre is (37.3, 36.19) mm.
    let u1 = app
        .active_pcb()
        .and_then(|b| b.footprints.iter().find(|f| f.reference == "U1"))
        .expect("U1 in fixture");
    let pad = u1.pads.first().expect("U1 carries pads");
    let centre_x = u1.position.x + pad.position.x;
    let centre_y = u1.position.y + pad.position.y;

    // Click 0.5 mm off the pad centre — inside the 0.635 mm snap
    // distance (half the 1.27 mm grid) — and the routing anchor must
    // land ON the pad centre, not the raw click.
    drop(app.update(Message::CanvasEvent(CanvasEvent::Clicked {
        world_x: centre_x + 0.5,
        world_y: centre_y,
    })));
    let anchor = app
        .interaction_state
        .shape_anchor
        .expect("the first Wire click anchors the route");
    assert!(
        (anchor.x - centre_x).abs() < 1e-6 && (anchor.y - centre_y).abs() < 1e-6,
        "the routing anchor must snap to the pad centre, got ({}, {}) vs ({}, {})",
        anchor.x,
        anchor.y,
        centre_x,
        centre_y
    );
}

#[test]
fn shift_e_cycles_the_hotspot_snap_modes() {
    let mut app = open_pcb();
    assert_eq!(app.ui_state.hotspot_snap, HotspotSnapMode::CurrentLayer);
    // Off → Current Layer → All Layers → Off.
    app.cycle_hotspot_snap();
    assert_eq!(app.ui_state.hotspot_snap, HotspotSnapMode::AllLayers);
    app.cycle_hotspot_snap();
    assert_eq!(app.ui_state.hotspot_snap, HotspotSnapMode::Off);
    app.cycle_hotspot_snap();
    assert_eq!(app.ui_state.hotspot_snap, HotspotSnapMode::CurrentLayer);
    // The Preferences mirror stays in sync.
    assert_eq!(
        app.document_state.panel_ctx.hotspot_snap,
        app.ui_state.hotspot_snap
    );
}

#[test]
fn off_mode_snaps_grid_only() {
    let mut app = open_pcb();
    app.ui_state.snap_enabled = true;
    app.ui_state.snap_targets = SnapTargets::ALL_TARGETS;
    app.ui_state.hotspot_snap = HotspotSnapMode::Off;
    // A point 0.4 mm from the pad centre, off-grid: with hotspot
    // snapping off the object must NOT pull the click — only the
    // grid does.
    let u1 = app
        .active_pcb()
        .and_then(|b| b.footprints.iter().find(|f| f.reference == "U1"))
        .expect("U1 in fixture");
    let pad = u1.pads.first().expect("U1 carries pads");
    let cx = u1.position.x + pad.position.x + 0.4;
    let cy = u1.position.y + pad.position.y;
    let (sx, sy) = app.snap_click_point(cx, cy);
    let grid = app.ui_state.grid_size_mm as f64;
    let on_grid = |v: f64| (v / grid).round() * grid;
    assert!(
        (on_grid(sx) - sx).abs() < 1e-6 && (on_grid(sy) - sy).abs() < 1e-6,
        "Off mode snaps to the grid only, never towards the pad centre (got ({sx}, {sy}))"
    );
}

// ─── 6.3 Status strip: snap indicator + measure HUD ───────────

#[test]
fn status_strip_renders_snap_indicator_and_measure_hud() {
    let mut app = open_pcb();
    app.ui_state.first_run_tour_open = false;
    // Snap indicator: the default CurrentLayer mode labels itself.
    let mut ui = iced_test::Simulator::with_size(
        iced::Settings::default(),
        iced::Size::new(1920.0, 1400.0),
        app.view(win_id(&app)),
    );
    assert!(
        ui.find("(Hotspot Snap)").is_ok(),
        "the status strip must show the hotspot-snap indicator"
    );
    drop(ui);

    // Measure HUD: one clicked point → live Δx/Δy to the cursor.
    app.ui_state.measure_mode = Some(MeasureMode::P2pss);
    app.ui_state.measure_points = vec![Point::new(0.0, 0.0)];
    app.ui_state.cursor_x = 1.5;
    app.ui_state.cursor_y = 2.5;
    let mut ui = iced_test::Simulator::with_size(
        iced::Settings::default(),
        iced::Size::new(1920.0, 1400.0),
        app.view(win_id(&app)),
    );
    assert!(
        ui.find("Δx +1.500 mm  Δy +2.500 mm").is_ok(),
        "the measure HUD must render the live Δx/Δy leg"
    );
    drop(ui);

    // Retained count + Clear.
    app.ui_state
        .retained_measurements
        .push(RetainedMeasurement {
            id: 1,
            mode: MeasureMode::P2pss,
            points: vec![Point::new(0.0, 0.0), Point::new(3.0, 4.0)],
            length_mm: 5.0,
        });
    let mut ui = iced_test::Simulator::with_size(
        iced::Settings::default(),
        iced::Size::new(1920.0, 1400.0),
        app.view(win_id(&app)),
    );
    assert!(
        ui.find("1 retained").is_ok() && ui.find("Clear").is_ok(),
        "retained measurements render with a Clear action"
    );
}

// ─── 6.4 Cross-probe focus ────────────────────────────────────

#[test]
fn quicknav_and_properties_header_focus_the_camera() {
    let mut app = open_pcb();
    app.refresh_panel_ctx();
    let u1 = app
        .active_pcb()
        .and_then(|b| b.footprints.iter().find(|f| f.reference == "U1"))
        .expect("U1 in fixture");
    let u1_uuid = u1.uuid;
    let (ux, uy) = (u1.position.x as f32, u1.position.y as f32);

    // QuickNav row → select + centre the camera on the footprint.
    app.interaction_state.pcb_canvas.center_on_world(0.0, 0.0);
    drop(app.update(Message::Dock(DockMessage::Panel(
        PanelMsg::QuickNavSelect {
            class_key: "footprint".to_string(),
            uuid: u1_uuid,
        },
    ))));
    // `center_on_world` writes screen-space offsets:
    // offset = (nominal_w/2 - world_x*scale, nominal_h/2 - world_y*scale).
    let (cx, cy, scale) = app.interaction_state.pcb_canvas.live_camera();
    let (ex, ey) = (500.0 - ux * scale, 400.0 - uy * scale);
    assert!(
        (cx - ex).abs() < 0.5 && (cy - ey).abs() < 0.5,
        "QuickNav select must centre the camera on the footprint, got ({cx}, {cy}) want ({ex}, {ey})"
    );

    // Properties header → same cross-probe.
    app.interaction_state.pcb_canvas.center_on_world(0.0, 0.0);
    drop(app.update(Message::Dock(DockMessage::Panel(
        PanelMsg::FocusSelectedFootprint(u1_uuid),
    ))));
    let (cx, cy, scale) = app.interaction_state.pcb_canvas.live_camera();
    let (ex, ey) = (500.0 - ux * scale, 400.0 - uy * scale);
    assert!(
        (cx - ex).abs() < 0.5 && (cy - ey).abs() < 0.5,
        "the Properties header click must centre the camera on the footprint"
    );
}
