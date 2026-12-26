//! Phase 2 — the Altium `PCB:Zoom` command family (task 3 of the
//! multi-year plan).
//!
//! The `.rcs` catalog carries 41 `PCB:Zoom` entries; they collapse to
//! ~17 distinct operations. Four of them shipped as catalog ids bound
//! to a trigger in a shipped profile but with no bridge arm: the user
//! pressed the key, the stroke was consumed, and nothing happened.
//! This slice drains them — one test stroke per command, each driven
//! through the real dispatch path (keymap resolve → bridge → handler)
//! and observed through canvas state:
//!
//! 1. `zoom_in_at_cursor` (PageUp) — the PCB camera scale grows by
//!    exactly `Camera::ZOOM_FACTOR` about the zoom anchor, and the
//!    world point under that anchor is unchanged (the cursor-centred
//!    zoom contract).
//! 2. `zoom_out_at_cursor` (PageDown) — the mirror image.
//! 3. `zoom_to_selection_area` (Ctrl+F5, classic profile) — the
//!    camera fit target becomes the selection's bounding box grown by
//!    a 2 mm margin.
//! 4. `refresh_view` (End) — every render cache is invalidated,
//!    observed through the PCB scene-generation bump.
//!
//! The handler's schematic branch gets its own test (the selection
//! position becomes the fit target).
//!
//! Ops WITHOUT a live handler target are features, not arms — see the
//! commit message / report: Fit Area/Window, Around Point, Fit
//! Filtered, Micro In/Out, Pan, Redraw Current, Specify Zoom Level,
//! Fit Substrate, zoom-to-net, zoom-to-pin.

use oxide_app::app::command::CommandArgs;
use oxide_app::app::contracts::Message;
use oxide_app::app::{FileMsg, Oxide};
use oxide_app::canvas::Camera;
use oxide_app::keymap::AppCommandId;
use oxide_engine::{SelectedPcbItem, SelectedPcbKind};
use oxide_types::pcb::{Footprint, PcbBoard, Point};
use oxide_types::schematic::{SchematicSheet, SelectedItem, SelectedKind, Symbol};

fn win_id(app: &Oxide) -> iced::window::Id {
    app.ui_state
        .main_window_id
        .unwrap_or_else(iced::window::Id::unique)
}

fn key_event(
    named: iced::keyboard::key::Named,
    modifiers: iced::keyboard::Modifiers,
) -> iced::keyboard::Event {
    iced::keyboard::Event::KeyPressed {
        key: iced::keyboard::Key::Named(named),
        modified_key: iced::keyboard::Key::Named(named),
        physical_key: iced::keyboard::key::Physical::Unidentified(
            iced::keyboard::key::NativeCode::Unidentified,
        ),
        location: iced::keyboard::Location::Standard,
        modifiers,
        text: None,
        repeat: false,
    }
}

/// The full stroke path: `route_key` resolves the stroke against the
/// active keymap, `update` dispatches the resolved message through the
/// bridge into the handler.
fn route_and_update(app: &mut Oxide, event: &iced::keyboard::Event) {
    if let Some(msg) = app.route_key(win_id(app), event) {
        drop(app.update(msg));
    }
}

/// The world point under a screen position, read off a
/// `(offset_x, offset_y, scale)` camera snapshot.
fn world_at_screen(camera: &(f32, f32, f32), sx: f32, sy: f32) -> (f32, f32) {
    ((sx - camera.0) / camera.2, (sy - camera.1) / camera.2)
}

/// Two footprints at known positions — the zoom-to-selection bbox is
/// (20,20)–(60,50) before the margin.
fn small_board() -> PcbBoard {
    let mk_footprint = |reference: &str, x: f64, y: f64| Footprint {
        uuid: uuid::Uuid::new_v4(),
        reference: reference.to_string(),
        value: "X".to_string(),
        footprint_id: "SOIC-8".to_string(),
        position: Point::new(x, y),
        rotation: 0.0,
        layer: "TopCopper".to_string(),
        locked: false,
        pads: Vec::new(),
        graphics: Vec::new(),
        properties: Vec::new(),
        bodies: Vec::new(),
        cavity: None,
    };
    PcbBoard {
        footprints: vec![
            mk_footprint("U1", 20.0, 20.0),
            mk_footprint("U2", 60.0, 50.0),
        ],
        ..Default::default()
    }
}

fn app_with_board() -> Oxide {
    let (mut app, _boot) = Oxide::new();
    drop(app.update(Message::File(FileMsg::PcbOpenFinished {
        path: std::path::PathBuf::from("zoom_command_family_test.snxpcb"),
        title: "zoom_command_family_test".to_string(),
        result: Ok(Box::new(small_board())),
    })));
    assert!(app.has_active_pcb(), "the PCB tab must be active");
    app
}

/// Select every footprint on the active PCB board — the handler's PCB
/// path reads `PcbEngine::selected_items()`, so the test must populate
/// it the way a canvas click would.
fn select_all_footprints(app: &mut Oxide) {
    let Some(engine) = app.active_pcb_engine_mut() else {
        return;
    };
    let items: Vec<SelectedPcbItem> = engine
        .board()
        .footprints
        .iter()
        .map(|f| SelectedPcbItem {
            uuid: f.uuid,
            kind: SelectedPcbKind::Footprint,
            name: Some(f.reference.clone()),
        })
        .collect();
    engine.set_selection(items);
}

/// Switch the running app to the classic keymap profile — the one that
/// binds Ctrl+F5 to `zoom_to_selection_area` — and recompile
/// `active_keymap` the same way the Preferences Save path does.
fn use_classic_profile(app: &mut Oxide) {
    let mut profiles = app.ui_state.keymap_profiles.clone();
    profiles
        .set_active_profile("classic")
        .expect("classic is a built-in profile");
    app.ui_state.active_keymap = profiles.compile_active();
    app.ui_state.keymap_profiles = profiles;
}

// ─── 1. Zoom In (PageUp) ────────────────────────────────────────

#[test]
fn page_up_stroke_zooms_the_pcb_camera_in_about_the_zoom_anchor() {
    let mut app = app_with_board();
    let before = app.interaction_state.pcb_canvas.live_camera();

    route_and_update(
        &mut app,
        &key_event(
            iced::keyboard::key::Named::PageUp,
            iced::keyboard::Modifiers::NONE,
        ),
    );

    let after = app.interaction_state.pcb_canvas.live_camera();
    assert!(
        (after.2 - before.2 * Camera::ZOOM_FACTOR).abs() < 1e-3,
        "PageUp must scale the camera by exactly ZOOM_FACTOR: {} → {} (want {})",
        before.2,
        after.2,
        before.2 * Camera::ZOOM_FACTOR
    );

    // The cursor-centred zoom invariant: the world point under the
    // zoom anchor (the offset-relative viewport centre the canvas
    // zooms about) stays fixed across the zoom.
    let anchor = (before.0 + 400.0, before.1 + 300.0);
    let world_before = world_at_screen(&before, anchor.0, anchor.1);
    let world_after = world_at_screen(&after, anchor.0, anchor.1);
    assert!(
        (world_before.0 - world_after.0).abs() < 1e-3
            && (world_before.1 - world_after.1).abs() < 1e-3,
        "the zoom must keep the world point under its anchor fixed: \
         {world_before:?} → {world_after:?}"
    );
}

// ─── 2. Zoom Out (PageDown) ─────────────────────────────────────

#[test]
fn page_down_stroke_zooms_the_pcb_camera_out_about_the_zoom_anchor() {
    let mut app = app_with_board();
    let before = app.interaction_state.pcb_canvas.live_camera();

    route_and_update(
        &mut app,
        &key_event(
            iced::keyboard::key::Named::PageDown,
            iced::keyboard::Modifiers::NONE,
        ),
    );

    let after = app.interaction_state.pcb_canvas.live_camera();
    assert!(
        (after.2 - before.2 / Camera::ZOOM_FACTOR).abs() < 1e-3,
        "PageDown must divide the camera scale by ZOOM_FACTOR: {} → {} (want {})",
        before.2,
        after.2,
        before.2 / Camera::ZOOM_FACTOR
    );

    let anchor = (before.0 + 400.0, before.1 + 300.0);
    let world_before = world_at_screen(&before, anchor.0, anchor.1);
    let world_after = world_at_screen(&after, anchor.0, anchor.1);
    assert!(
        (world_before.0 - world_after.0).abs() < 1e-3
            && (world_before.1 - world_after.1).abs() < 1e-3,
        "the zoom must keep the world point under its anchor fixed: \
         {world_before:?} → {world_after:?}"
    );
}

// ─── 3. Fit Selected (Ctrl+F5, classic profile) ─────────────────

#[test]
fn ctrl_f5_stroke_fits_the_camera_to_the_selection() {
    let mut app = app_with_board();
    use_classic_profile(&mut app);
    select_all_footprints(&mut app);
    assert!(
        app.interaction_state.pcb_canvas.pending_fit.get().is_none(),
        "no fit may be pending before the stroke"
    );

    route_and_update(
        &mut app,
        &key_event(
            iced::keyboard::key::Named::F5,
            iced::keyboard::Modifiers::CTRL,
        ),
    );

    // U1 (20,20) + U2 (60,50) → bbox (20,20)–(60,50); the 2 mm margin
    // grows it to (18,18)–(62,52) = 44×34 mm.
    let expected = iced::Rectangle::new(iced::Point::new(18.0, 18.0), iced::Size::new(44.0, 34.0));
    assert_eq!(
        app.interaction_state.pcb_canvas.pending_fit.get(),
        Some(expected),
        "Ctrl+F5 must fit the camera to the selection bbox + 2 mm margin"
    );
}

#[test]
fn zoom_to_selection_area_command_fits_the_schematic_camera_to_the_selection() {
    // The handler's schematic branch: one selected symbol's position
    // becomes the fit target (1 mm box grown by the 2 mm margin).
    let mut symbol = Symbol::empty();
    symbol.position = Point::new(30.0, 40.0);
    let symbol_uuid = symbol.uuid;
    let mut sheet = SchematicSheet::empty();
    sheet.symbols.push(symbol);
    let (mut app, _boot) = Oxide::new();
    drop(app.update(Message::File(FileMsg::SchematicOpenFinished {
        path: std::path::PathBuf::from("zoom_schematic.snxsch"),
        title: "zoom_schematic".to_string(),
        result: Ok(Box::new(sheet)),
    })));
    app.interaction_state
        .active_canvas_mut()
        .selected
        .push(SelectedItem::new(symbol_uuid, SelectedKind::Symbol));

    let id = AppCommandId::new("zoom_to_selection_area").expect("catalog id");
    let _task = app.dispatch_command(&id, CommandArgs::none());

    let expected = iced::Rectangle::new(iced::Point::new(28.0, 38.0), iced::Size::new(4.0, 4.0));
    assert_eq!(
        app.interaction_state.active_canvas().pending_fit.get(),
        Some(expected),
        "the schematic branch must fit the camera to the selection bbox + 2 mm margin"
    );
}

// ─── 4. Refresh/Redraw (End) ────────────────────────────────────

#[test]
fn end_stroke_invalidates_every_render_cache() {
    let mut app = app_with_board();
    let generation_before = app.interaction_state.pcb_canvas.scene_generation();

    route_and_update(
        &mut app,
        &key_event(
            iced::keyboard::key::Named::End,
            iced::keyboard::Modifiers::NONE,
        ),
    );

    assert!(
        app.interaction_state.pcb_canvas.scene_generation() > generation_before,
        "End must invalidate the PCB content cache (the scene generation \
         bumps on every clear_content_cache)"
    );
}
