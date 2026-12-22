//! Phase J4 — Find Similar Objects + selection memory.
//!
//! Widget-tree / real-dispatch gates for the two Altium selection
//! shortcuts:
//! - `Shift+F` (`find_similar_objects`) expands the selection to every
//!   object matching the pivot's properties via the pure
//!   `oxide_types::find_similar` engine, and the canvas context menu's
//!   "Find Similar Objects..." row is live (not a disabled stub).
//! - `Ctrl+1..8` stores the current selection into a slot and
//!   `Alt+1..8` recalls it; the `selection_memory` catalog command
//!   cycles through the non-empty slots.

use oxide_app::app::{FileMsg, Message, Oxide, SelectionRequest};
use oxide_types::schematic::{
    HAlign, Label, LabelType, Point, SchematicSheet, SelectedItem, SelectedKind, Symbol, VAlign,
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

fn sym(reference: &str, value: &str, footprint: &str) -> Symbol {
    Symbol {
        uuid: Uuid::new_v4(),
        lib_id: "Device:R".to_string(),
        reference: reference.to_string(),
        value: value.to_string(),
        footprint: footprint.to_string(),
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
    }
}

fn label(text: &str, pos: f64) -> Label {
    Label {
        uuid: Uuid::new_v4(),
        text: text.to_string(),
        position: Point::new(pos, pos),
        rotation: 0.0,
        label_type: LabelType::Net,
        shape: String::new(),
        font_size: 1.27,
        justify: HAlign::Left,
        justify_v: VAlign::Bottom,
    }
}

fn sheet_from(symbols: Vec<Symbol>, labels: Vec<Label>) -> SchematicSheet {
    SchematicSheet {
        uuid: Uuid::new_v4(),
        version: 1,
        generator: "oxide".to_string(),
        generator_version: "1".to_string(),
        paper_size: "A4".to_string(),
        root_sheet_page: "1".to_string(),
        symbols,
        wires: Vec::new(),
        junctions: Vec::new(),
        labels,
        child_sheets: Vec::new(),
        no_connects: Vec::new(),
        text_notes: Vec::new(),
        buses: Vec::new(),
        bus_entries: Vec::new(),
        drawings: Vec::new(),
        no_erc_directives: Vec::new(),
        title_block: HashMap::new(),
        lib_symbols: HashMap::new(),
    }
}

fn open_schematic_with(symbols: Vec<Symbol>, labels: Vec<Label>) -> Oxide {
    let (mut app, _) = Oxide::new();
    let sheet = sheet_from(symbols, labels);
    drop(app.update(Message::File(FileMsg::SchematicOpenFinished {
        path: std::path::PathBuf::from("find_similar.snxsch"),
        title: "find_similar.snxsch".to_string(),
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

fn route_and_update(app: &mut Oxide, event: &iced::keyboard::Event) {
    let win = win_id(app);
    if let Some(msg) = app.route_key(win, event) {
        drop(app.update(msg));
    }
}

#[test]
fn shift_f_finds_similar_objects_and_selects_them() {
    let r1 = sym("R1", "10k", "0603");
    let r2 = sym("R2", "10k", "0603");
    let r3 = sym("R3", "22k", "0603");
    let (r1_uuid, r2_uuid) = (r1.uuid, r2.uuid);
    let mut app = open_schematic_with(vec![r1, r2, r3], vec![]);

    app.interaction_state.active_canvas_mut().selected =
        vec![SelectedItem::new(r1_uuid, SelectedKind::Symbol)];

    // Shift+F — the user-visible shortcut path through the keymap.
    // Phase 6.1: the direct-apply moved behind Altium's dialog —
    // Shift+F opens the Find Similar Objects dialog seeded from the
    // pivot, and OK applies the criteria.
    route_and_update(
        &mut app,
        &keypress(
            'F',
            iced::keyboard::key::Code::KeyF,
            iced::keyboard::Modifiers::SHIFT,
        ),
    );
    let dialog = app
        .ui_state
        .find_similar
        .as_ref()
        .expect("Shift+F opens the Find Similar dialog");
    assert_eq!(dialog.pivot_uuid, r1_uuid);
    drop(app.update(Message::FindSimilar(oxide_app::app::FindSimilarMsg::Apply)));

    let selected = app.interaction_state.active_canvas().selected.clone();
    let mut uuids: Vec<Uuid> = selected.iter().map(|s| s.uuid).collect();
    uuids.sort();
    let mut expected = vec![r1_uuid, r2_uuid];
    expected.sort();
    assert_eq!(
        uuids, expected,
        "OK must select R1 + R2 (same value + footprint), not R3"
    );
}

#[test]
fn find_similar_labels_matches_same_text() {
    let a = label("GND", 5.0);
    let b = label("GND", 15.0);
    let c = label("VCC", 25.0);
    let (a_uuid, b_uuid) = (a.uuid, b.uuid);
    let mut app = open_schematic_with(vec![], vec![a, b, c]);

    app.interaction_state.active_canvas_mut().selected =
        vec![SelectedItem::new(a_uuid, SelectedKind::Label)];
    route_and_update(
        &mut app,
        &keypress(
            'F',
            iced::keyboard::key::Code::KeyF,
            iced::keyboard::Modifiers::SHIFT,
        ),
    );
    drop(app.update(Message::FindSimilar(oxide_app::app::FindSimilarMsg::Apply)));

    let mut uuids: Vec<Uuid> = app
        .interaction_state
        .active_canvas()
        .selected
        .iter()
        .map(|s| s.uuid)
        .collect();
    uuids.sort();
    let mut expected = vec![a_uuid, b_uuid];
    expected.sort();
    assert_eq!(uuids, expected);
}

#[test]
fn ctrl_number_stores_and_alt_number_recalls_selection() {
    let r1 = sym("R1", "10k", "0603");
    let r2 = sym("R2", "22k", "0603");
    let (r1_uuid, r2_uuid) = (r1.uuid, r2.uuid);
    let mut app = open_schematic_with(vec![r1, r2], vec![]);

    // Store {R1} into slot 1 with Ctrl+1.
    app.interaction_state.active_canvas_mut().selected =
        vec![SelectedItem::new(r1_uuid, SelectedKind::Symbol)];
    route_and_update(
        &mut app,
        &keypress(
            '1',
            iced::keyboard::key::Code::Digit1,
            iced::keyboard::Modifiers::CTRL,
        ),
    );
    assert_eq!(
        app.interaction_state.selection_slots[0],
        vec![SelectedItem::new(r1_uuid, SelectedKind::Symbol)],
        "Ctrl+1 must store the current selection in slot 1"
    );

    // Change the selection, then recall slot 1 with Alt+1.
    app.interaction_state.active_canvas_mut().selected =
        vec![SelectedItem::new(r2_uuid, SelectedKind::Symbol)];
    route_and_update(
        &mut app,
        &keypress(
            '1',
            iced::keyboard::key::Code::Digit1,
            iced::keyboard::Modifiers::ALT,
        ),
    );
    assert_eq!(
        app.interaction_state.active_canvas().selected,
        vec![SelectedItem::new(r1_uuid, SelectedKind::Symbol)],
        "Alt+1 must recall slot 1 into the live selection"
    );

    // The `selection_memory` catalog command cycles non-empty slots.
    drop(app.update(Message::Selection(SelectionRequest::CycleSelectionMemory)));
    assert_eq!(
        app.interaction_state.active_canvas().selected,
        vec![SelectedItem::new(r1_uuid, SelectedKind::Symbol)],
        "cycling with one stored slot recalls that slot"
    );
}

#[test]
fn find_similar_without_selection_is_an_honest_no_op() {
    let r1 = sym("R1", "10k", "0603");
    let mut app = open_schematic_with(vec![r1], vec![]);
    assert!(app.interaction_state.active_canvas().selected.is_empty());
    drop(app.update(Message::Selection(SelectionRequest::FindSimilar)));
    assert!(
        app.interaction_state.active_canvas().selected.is_empty(),
        "no pivot selection means nothing is selected, never a panic"
    );
}
