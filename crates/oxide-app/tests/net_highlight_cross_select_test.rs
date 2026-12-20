//! Phase J5 — Altium net highlight + Cross Select Mode.
//!
//! Widget-tree / real-dispatch gates for the J5 selection surfaces:
//! - `highlight_net_under_cursor` (classic profile backtick) floods the
//!   net under the schematic cursor (or the selected wire) and paints its
//!   wires + junctions with `colors.selection` — the membership comes from
//!   `oxide_net::flood_net_elements`, the same merged connectivity the
//!   netlist reads, so a same-name-label-joined wire is highlighted too.
//! - `clear_net_highlighting` (classic `~`) drops the temporary highlight.
//! - `next/previous_highlighted_net_item` (classic Tab / Shift+Tab) step
//!   through the highlighted items in sheet order, wrapping at the ends.
//! - `toggle_cross_select_mode` (Altium profile Ctrl+Shift+X) mirrors
//!   selections between the schematic and every open PCB engine, by
//!   matching footprint reference designators (case-insensitive).
//! - `Alt+Click` (altium.toml) publishes `CanvasEvent::AltClicked`, which
//!   highlights + selects the flooded net under the click.

use oxide_app::app::{CanvasEvent, FileMsg, Message, Oxide, SelectionRequest};
use oxide_types::schematic::{
    HAlign, Junction, Label, LabelType, Point, SchematicSheet, SelectedItem, SelectedKind, Symbol,
    VAlign, Wire,
};
use std::collections::HashMap;
use uuid::Uuid;

fn win_id(app: &Oxide) -> iced::window::Id {
    app.ui_state
        .main_window_id
        .unwrap_or_else(iced::window::Id::unique)
}

fn keypress(
    ch: char,
    code: iced::keyboard::key::Code,
    modifiers: iced::keyboard::Modifiers,
) -> iced::keyboard::Event {
    iced::keyboard::Event::KeyPressed {
        key: iced::keyboard::Key::Character(ch.to_string().into()),
        modified_key: iced::keyboard::Key::Character(ch.to_string().into()),
        physical_key: iced::keyboard::key::Physical::Code(code),
        location: iced::keyboard::Location::Standard,
        modifiers,
        text: Some(ch.to_string().into()),
        repeat: false,
    }
}

fn named_keypress(
    named: iced::keyboard::key::Named,
    modifiers: iced::keyboard::Modifiers,
) -> iced::keyboard::Event {
    iced::keyboard::Event::KeyPressed {
        key: iced::keyboard::Key::Named(named),
        modified_key: iced::keyboard::Key::Named(named),
        physical_key: iced::keyboard::key::Physical::Code(iced::keyboard::key::Code::Tab),
        location: iced::keyboard::Location::Standard,
        modifiers,
        text: None,
        repeat: false,
    }
}

fn sym(reference: &str, x: f64, y: f64) -> Symbol {
    Symbol {
        uuid: Uuid::new_v4(),
        lib_id: "Device:R".to_string(),
        reference: reference.to_string(),
        value: "10k".to_string(),
        footprint: "0603".to_string(),
        datasheet: String::new(),
        position: Point::new(x, y),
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
    }
}

fn net_label(text: &str, x: f64, y: f64) -> Label {
    Label {
        uuid: Uuid::new_v4(),
        text: text.to_string(),
        position: Point::new(x, y),
        rotation: 0.0,
        label_type: LabelType::Net,
        shape: String::new(),
        font_size: 1.27,
        justify: HAlign::Left,
        justify_v: VAlign::Bottom,
    }
}

fn wire(uuid: Uuid, x1: f64, y1: f64, x2: f64, y2: f64) -> Wire {
    Wire {
        uuid,
        start: Point::new(x1, y1),
        end: Point::new(x2, y2),
        stroke_width: 0.15,
    }
}

fn junction(uuid: Uuid, x: f64, y: f64) -> Junction {
    Junction {
        uuid,
        position: Point::new(x, y),
        diameter: 0.0,
        minted: false,
    }
}

/// The J5 fixture sheet:
///
/// ```text
/// (0,0)──w1──(10,0)──w2──(20,0)      j1 at (10,0)
///   │N1                      N1 label on w4's far end
/// (0,10)──w3──(10,10)  N2 label      j2 at (5,10)
/// (40,0)──w4──(50,0)  label-joined to N1 only (disjoint geometry)
/// ```
///
/// Net N1 = {w1, w2, w4, j1} — w4 joins purely through the same-name
/// label merge, which is the #404 defect class `flood_net_elements`
/// must not repeat. Net N2 = {w3, j2}.
struct Fixtures {
    sheet: SchematicSheet,
    w1: Uuid,
    w2: Uuid,
    w3: Uuid,
    w4: Uuid,
    j1: Uuid,
    j2: Uuid,
    r1: Uuid,
    r2: Uuid,
}

fn fixtures() -> Fixtures {
    let (w1, w2, w3, w4) = (
        Uuid::new_v4(),
        Uuid::new_v4(),
        Uuid::new_v4(),
        Uuid::new_v4(),
    );
    let (j1, j2) = (Uuid::new_v4(), Uuid::new_v4());
    let r1 = sym("R1", 10.0, 20.0);
    let r2 = sym("R2", 20.0, 20.0);
    let (r1_uuid, r2_uuid) = (r1.uuid, r2.uuid);
    let sheet = SchematicSheet {
        uuid: Uuid::new_v4(),
        version: 1,
        generator: "oxide".to_string(),
        generator_version: "1".to_string(),
        paper_size: "A4".to_string(),
        root_sheet_page: "1".to_string(),
        symbols: vec![r1, r2],
        wires: vec![
            wire(w1, 0.0, 0.0, 10.0, 0.0),
            wire(w2, 10.0, 0.0, 20.0, 0.0),
            wire(w3, 0.0, 10.0, 10.0, 10.0),
            wire(w4, 40.0, 0.0, 50.0, 0.0),
        ],
        junctions: vec![junction(j1, 10.0, 0.0), junction(j2, 5.0, 10.0)],
        labels: vec![
            net_label("N1", 0.0, 0.0),
            net_label("N2", 0.0, 10.0),
            net_label("N1", 50.0, 0.0),
        ],
        child_sheets: Vec::new(),
        no_connects: Vec::new(),
        text_notes: Vec::new(),
        buses: Vec::new(),
        bus_entries: Vec::new(),
        drawings: Vec::new(),
        no_erc_directives: Vec::new(),
        title_block: HashMap::new(),
        lib_symbols: HashMap::new(),
    };
    Fixtures {
        sheet,
        w1,
        w2,
        w3,
        w4,
        j1,
        j2,
        r1: r1_uuid,
        r2: r2_uuid,
    }
}

fn open_schematic_with(sheet: SchematicSheet) -> Oxide {
    let (mut app, _) = Oxide::new();
    drop(app.update(Message::File(FileMsg::SchematicOpenFinished {
        path: std::path::PathBuf::from("j5_net_highlight.snxsch"),
        title: "j5_net_highlight.snxsch".to_string(),
        result: Ok(Box::new(sheet)),
    })));
    assert!(
        app.interaction_state
            .active_canvas()
            .active_snapshot()
            .is_some(),
        "the schematic must have a live render snapshot"
    );
    app
}

fn open_schematic(fx: &Fixtures) -> Oxide {
    open_schematic_with(fx.sheet.clone())
}

/// Switch the running app to the classic keymap profile (the one that
/// binds backtick / `~` / Tab / Shift+Tab for the J5 commands) and
/// recompile `active_keymap` the same way the Preferences Save path
/// does — the keymap consumer resolves strokes against it.
fn use_classic_profile(app: &mut Oxide) {
    let mut profiles = app.ui_state.keymap_profiles.clone();
    profiles
        .set_active_profile("classic")
        .expect("classic is a built-in profile");
    app.ui_state.active_keymap = profiles.compile_active();
    app.ui_state.keymap_profiles = profiles;
}

fn route_and_update(app: &mut Oxide, event: &iced::keyboard::Event) {
    let win = win_id(app);
    if let Some(msg) = app.route_key(win, event) {
        drop(app.update(msg));
    }
}

fn highlight_set(app: &Oxide) -> std::collections::HashSet<Uuid> {
    app.ui_state.net_highlight.clone()
}

fn selected_uuids(app: &Oxide) -> Vec<Uuid> {
    app.interaction_state
        .active_canvas()
        .selected
        .iter()
        .map(|item| item.uuid)
        .collect()
}

// ── Net highlight ─────────────────────────────────────────────────────

#[test]
fn classic_backtick_highlights_net_under_cursor_and_tilde_clears_it() {
    let fx = fixtures();
    let mut app = open_schematic(&fx);
    use_classic_profile(&mut app);

    // Cursor on w1 → backtick floods net N1 (w1 + w2 + label-joined w4 + j1).
    app.ui_state.cursor_x = 5.0;
    app.ui_state.cursor_y = 0.0;
    route_and_update(
        &mut app,
        &keypress(
            '`',
            iced::keyboard::key::Code::Backquote,
            iced::keyboard::Modifiers::empty(),
        ),
    );
    let expected: std::collections::HashSet<Uuid> =
        [fx.w1, fx.w2, fx.w4, fx.j1].into_iter().collect();
    assert_eq!(
        highlight_set(&app),
        expected,
        "backtick must flood the whole N1 net, including the wire joined \
         only by the same-name label (the #404 defect class)"
    );

    // `~` clears the temporary highlight. classic.toml binds the bare
    // "~" character (no modifier prefix), so the stroke carries no
    // modifiers either — matching it is what the keymap resolver checks.
    route_and_update(
        &mut app,
        &keypress(
            '~',
            iced::keyboard::key::Code::Digit9,
            iced::keyboard::Modifiers::empty(),
        ),
    );
    assert!(
        highlight_set(&app).is_empty(),
        "~ must clear the net highlight"
    );
}

#[test]
fn selected_wire_seed_beats_the_cursor() {
    let fx = fixtures();
    let mut app = open_schematic(&fx);

    // Cursor sits on w1 (net N1) but w3 (net N2) is selected — the
    // selected wire wins, exactly like Altium's selected-object highlight.
    app.ui_state.cursor_x = 5.0;
    app.ui_state.cursor_y = 0.0;
    app.interaction_state.active_canvas_mut().selected =
        vec![SelectedItem::new(fx.w3, SelectedKind::Wire)];
    drop(app.update(Message::Selection(
        SelectionRequest::HighlightNetUnderCursor,
    )));

    assert_eq!(
        highlight_set(&app),
        [fx.w3, fx.j2].into_iter().collect(),
        "a selected wire seeds the highlight, overriding the cursor"
    );
}

#[test]
fn highlight_related_net_objects_selects_the_flooded_items_too() {
    let fx = fixtures();
    let mut app = open_schematic(&fx);

    // Cursor on w3; Alt+Click semantics: highlight AND select.
    app.ui_state.cursor_x = 5.0;
    app.ui_state.cursor_y = 10.0;
    drop(app.update(Message::Selection(
        SelectionRequest::HighlightRelatedNetObjects,
    )));

    assert_eq!(highlight_set(&app), [fx.w3, fx.j2].into_iter().collect());
    assert_eq!(
        selected_uuids(&app),
        vec![fx.w3, fx.j2],
        "related-object highlight must also select the flooded wires + junctions"
    );
}

#[test]
fn alt_click_event_highlights_and_selects_the_net_under_the_click() {
    let fx = fixtures();
    let mut app = open_schematic(&fx);

    // The canvas pointer publishes this event for Alt+Click (altium.toml);
    // the handler points the cursor at the click, then floods.
    drop(app.update(Message::CanvasEvent(CanvasEvent::AltClicked {
        world_x: 15.0,
        world_y: 0.0, // on w2 → net N1
    })));

    assert_eq!(
        highlight_set(&app),
        [fx.w1, fx.w2, fx.w4, fx.j1].into_iter().collect(),
        "Alt+Click must flood the net under the click (N1 here)"
    );
    assert_eq!(
        selected_uuids(&app),
        vec![fx.w1, fx.w2, fx.w4, fx.j1],
        "Alt+Click selects the flooded items (wires in sheet order, then junctions)"
    );
}

#[test]
fn highlight_without_cursor_or_selection_is_an_honest_no_op() {
    let fx = fixtures();
    let mut app = open_schematic(&fx);
    // Default cursor (0,0) sits exactly on w1's start — move it off every
    // wire so the handler must report "select a wire" instead of guessing.
    app.ui_state.cursor_x = 99.0;
    app.ui_state.cursor_y = 99.0;
    drop(app.update(Message::Selection(
        SelectionRequest::HighlightNetUnderCursor,
    )));
    assert!(
        highlight_set(&app).is_empty(),
        "no wire under the cursor and nothing selected → nothing highlighted"
    );
}

// ── Stepping through the highlighted net ─────────────────────────────

#[test]
fn classic_tab_and_shift_tab_step_through_highlighted_items_with_wrap() {
    let fx = fixtures();
    let mut app = open_schematic(&fx);
    use_classic_profile(&mut app);

    // Highlight net N1 first (cursor on w1).
    app.ui_state.cursor_x = 5.0;
    app.ui_state.cursor_y = 0.0;
    route_and_update(
        &mut app,
        &keypress(
            '`',
            iced::keyboard::key::Code::Backquote,
            iced::keyboard::Modifiers::empty(),
        ),
    );
    assert_eq!(highlight_set(&app).len(), 4, "precondition: N1 highlighted");

    // Sheet order: wires first (w1, w2, w4), then junctions (j1).
    let order = [fx.w1, fx.w2, fx.w4, fx.j1];
    for (step, expected) in order.iter().enumerate() {
        route_and_update(
            &mut app,
            &named_keypress(
                iced::keyboard::key::Named::Tab,
                iced::keyboard::Modifiers::empty(),
            ),
        );
        assert_eq!(
            selected_uuids(&app),
            vec![*expected],
            "Tab step {step} must select {:?}",
            expected
        );
    }
    // Wrap: one more Tab lands back on the first item.
    route_and_update(
        &mut app,
        &named_keypress(
            iced::keyboard::key::Named::Tab,
            iced::keyboard::Modifiers::empty(),
        ),
    );
    assert_eq!(
        selected_uuids(&app),
        vec![fx.w1],
        "Tab must wrap to the first item"
    );

    // Shift+Tab from w1 wraps backwards to the LAST item (j1).
    route_and_update(
        &mut app,
        &named_keypress(
            iced::keyboard::key::Named::Tab,
            iced::keyboard::Modifiers::SHIFT,
        ),
    );
    assert_eq!(
        selected_uuids(&app),
        vec![fx.j1],
        "Shift+Tab must wrap backwards to the last item"
    );
}

#[test]
fn stepping_with_no_highlight_is_an_honest_no_op() {
    let fx = fixtures();
    let mut app = open_schematic(&fx);
    drop(app.update(Message::Selection(SelectionRequest::NextHighlightedNetItem)));
    assert!(
        app.interaction_state.active_canvas().selected.is_empty(),
        "no highlighted net → Tab selects nothing"
    );
}

// ── Cross Select Mode ─────────────────────────────────────────────────

#[test]
fn ctrl_shift_x_toggles_cross_select_mode() {
    let fx = fixtures();
    let mut app = open_schematic(&fx);
    assert!(
        !app.ui_state.cross_select_mode,
        "Cross Select Mode starts off so existing selection tests are unaffected"
    );

    route_and_update(
        &mut app,
        &keypress(
            'x',
            iced::keyboard::key::Code::KeyX,
            iced::keyboard::Modifiers::CTRL | iced::keyboard::Modifiers::SHIFT,
        ),
    );
    assert!(
        app.ui_state.cross_select_mode,
        "Ctrl+Shift+X must enable Cross Select Mode"
    );

    route_and_update(
        &mut app,
        &keypress(
            'x',
            iced::keyboard::key::Code::KeyX,
            iced::keyboard::Modifiers::CTRL | iced::keyboard::Modifiers::SHIFT,
        ),
    );
    assert!(
        !app.ui_state.cross_select_mode,
        "Ctrl+Shift+X must toggle it back off"
    );
}

#[test]
fn cross_select_mirrors_schematic_selection_into_every_pcb_engine() {
    let fx = fixtures();
    let mut app = open_schematic(&fx);

    // A PCB engine with matching footprints — registered without a tab,
    // because the mirror scans `pcb_engines` by reference designator.
    let f1 = Uuid::new_v4();
    let f2 = Uuid::new_v4();
    let board = oxide_types::pcb::PcbBoard {
        footprints: vec![
            oxide_types::pcb::Footprint {
                uuid: f1,
                reference: "R1".to_string(),
                ..oxide_types::pcb::Footprint::default()
            },
            oxide_types::pcb::Footprint {
                uuid: f2,
                reference: "R2".to_string(),
                ..oxide_types::pcb::Footprint::default()
            },
        ],
        ..oxide_types::pcb::PcbBoard::default()
    };
    app.document_state.pcb_engines.insert(
        std::path::PathBuf::from("j5.snxpcb"),
        oxide_engine::PcbEngine::new(board),
    );

    // Select R1 in the schematic, then turn Cross Select Mode on — the
    // toggle's own enable path must mirror the selection immediately.
    app.interaction_state.active_canvas_mut().selected =
        vec![SelectedItem::new(fx.r1, SelectedKind::Symbol)];
    drop(app.update(Message::Selection(SelectionRequest::ToggleCrossSelectMode)));
    assert!(app.ui_state.cross_select_mode);

    let engine = app
        .document_state
        .pcb_engines
        .get(&std::path::PathBuf::from("j5.snxpcb"))
        .expect("PCB engine registered");
    let selected: Vec<Uuid> = engine.selected_items().iter().map(|i| i.uuid).collect();
    assert_eq!(
        selected,
        vec![f1],
        "Cross Select Mode must mirror the selected symbol's reference \
         into the PCB engine's footprint selection"
    );
}

#[test]
fn cross_select_mirrors_pcb_selection_into_the_schematic() {
    let fx = fixtures();
    let mut app = open_schematic(&fx);

    let f1 = Uuid::new_v4();
    let f2 = Uuid::new_v4();
    let board = oxide_types::pcb::PcbBoard {
        footprints: vec![
            oxide_types::pcb::Footprint {
                uuid: f1,
                reference: "R1".to_string(),
                ..oxide_types::pcb::Footprint::default()
            },
            oxide_types::pcb::Footprint {
                uuid: f2,
                reference: "R2".to_string(),
                ..oxide_types::pcb::Footprint::default()
            },
        ],
        ..oxide_types::pcb::PcbBoard::default()
    };
    // Opening the PCB makes it the active tab — the mirror must then run
    // PCB → schematic (the schematic engine stays resident while parked).
    drop(app.update(Message::File(FileMsg::PcbOpenFinished {
        path: std::path::PathBuf::from("j5.snxpcb"),
        title: "j5.snxpcb".to_string(),
        result: Ok(Box::new(board)),
    })));
    assert!(
        app.document_state
            .engines
            .contains_key(&std::path::PathBuf::from("j5_net_highlight.snxsch")),
        "the schematic engine must stay resident while a PCB tab is active"
    );

    // Select R2's footprint on the PCB, then enable Cross Select Mode.
    app.active_pcb_engine_mut()
        .expect("PCB engine live")
        .set_selection(vec![oxide_engine::pcb::SelectedPcbItem {
            uuid: f2,
            kind: oxide_engine::pcb::SelectedPcbKind::Footprint,
            name: Some("R2".to_string()),
        }]);
    drop(app.update(Message::Selection(SelectionRequest::ToggleCrossSelectMode)));

    assert_eq!(
        selected_uuids(&app),
        vec![fx.r2],
        "Cross Select Mode with the PCB active must mirror the selected \
         footprint's reference back into the schematic selection"
    );
}

#[test]
fn mirror_is_a_no_op_while_cross_select_is_off() {
    let fx = fixtures();
    let mut app = open_schematic(&fx);

    let f1 = Uuid::new_v4();
    let board = oxide_types::pcb::PcbBoard {
        footprints: vec![oxide_types::pcb::Footprint {
            uuid: f1,
            reference: "R1".to_string(),
            ..oxide_types::pcb::Footprint::default()
        }],
        ..oxide_types::pcb::PcbBoard::default()
    };
    app.document_state.pcb_engines.insert(
        std::path::PathBuf::from("j5.snxpcb"),
        oxide_engine::PcbEngine::new(board),
    );

    app.interaction_state.active_canvas_mut().selected =
        vec![SelectedItem::new(fx.r1, SelectedKind::Symbol)];
    // No toggle — a plain selection must NOT touch the PCB selection.
    drop(app.update(Message::Selection(SelectionRequest::SelectAll)));
    let engine = app
        .document_state
        .pcb_engines
        .get(&std::path::PathBuf::from("j5.snxpcb"))
        .expect("PCB engine registered");
    assert!(
        engine.selected_items().is_empty(),
        "mirroring only happens with Cross Select Mode on"
    );
}
