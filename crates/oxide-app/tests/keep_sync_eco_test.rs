//! Phase J5 — keep-synchronized (Altium `Design » Update PCB/Schematic`).
//!
//! Oxide's equivalent of Altium's comparator/ECO sync is the forward ECO:
//! `Design » Update PCB Document from Schematic (ECO)` →
//! `EcoEngine::diff_schematic_to_pcb` (Add/Remove/UpdateFootprint +
//! AddNet + AssignPadNet) → `EcoEngine::apply_eco`. The e2e suite
//! (`real_user_e2e_gui_workflow_test.rs`) dispatches the same menu
//! message but only asserts the canvas snapshot has pads — which the
//! board fixture already had — so it proves canvas sync, not the ECO.
//! These tests assert the ECO itself lands real Add/Remove/Update
//! changes on the PCB engine's board.
//!
//! Honest gap (documented, not rebuilt): Altium's sync is bi-directional
//! with a "Show Differences" comparator dialog; Oxide ships the forward
//! direction only — `oxide_net::eco` has no `diff_pcb_to_schematic` and
//! the Design menu has no reverse item.

use oxide_app::app::{FileMsg, MenuMessage, Message, Oxide};
use oxide_types::pcb::{Footprint, PcbBoard, Point};
use oxide_types::schematic::{Point as SchPoint, SchematicSheet, Symbol};
use std::collections::HashMap;
use std::path::PathBuf;
use uuid::Uuid;

fn sym(reference: &str, value: &str, footprint: &str) -> Symbol {
    Symbol {
        uuid: Uuid::new_v4(),
        lib_id: "Device:R".to_string(),
        reference: reference.to_string(),
        value: value.to_string(),
        footprint: footprint.to_string(),
        datasheet: String::new(),
        position: SchPoint::new(10.0, 10.0),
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

fn fp(reference: &str, value: &str, footprint: &str) -> Footprint {
    Footprint {
        uuid: Uuid::new_v4(),
        reference: reference.to_string(),
        value: value.to_string(),
        footprint_id: footprint.to_string(),
        position: Point::new(20.0, 20.0),
        rotation: 0.0,
        layer: "TopCopper".to_string(),
        locked: false,
        pads: Vec::new(),
        graphics: Vec::new(),
        properties: Vec::new(),
        bodies: Vec::new(),
        cavity: None,
    }
}

/// Open the PCB first, then the schematic — in that order, because
/// `open_pcb_tab` clears `active_path` (the PCB tab becomes active) and
/// the ECO's export scope needs the schematic's `active_path`. Ending
/// on the schematic tab mirrors real usage: the designer runs the ECO
/// with the schematic focused while the PCB sits open in the background
/// (the handler's target resolution then finds the PCB engine via
/// `pcb_engines.keys().next()`).
fn run_forward_eco(symbols: Vec<Symbol>, footprints: Vec<Footprint>) -> Oxide {
    let (mut app, _) = Oxide::new();

    let board = PcbBoard {
        footprints,
        ..PcbBoard::default()
    };
    drop(app.update(Message::File(FileMsg::PcbOpenFinished {
        path: PathBuf::from("keep_sync.snxpcb"),
        title: "keep_sync.snxpcb".to_string(),
        result: Ok(Box::new(board)),
    })));

    let sheet = SchematicSheet {
        uuid: Uuid::new_v4(),
        version: 1,
        generator: "oxide".to_string(),
        generator_version: "1".to_string(),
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
        title_block: HashMap::new(),
        lib_symbols: HashMap::new(),
    };
    drop(app.update(Message::File(FileMsg::SchematicOpenFinished {
        path: PathBuf::from("keep_sync.snxsch"),
        title: "keep_sync.snxsch".to_string(),
        result: Ok(Box::new(sheet)),
    })));
    assert!(
        app.interaction_state
            .active_canvas()
            .active_snapshot()
            .is_some(),
        "the schematic must have a live render snapshot"
    );

    drop(app.update(Message::Menu(MenuMessage::UpdatePcbFromSchematic)));
    app
}

fn pcb_refs(app: &Oxide) -> Vec<(String, String)> {
    app.document_state
        .pcb_engines
        .get(&PathBuf::from("keep_sync.snxpcb"))
        .expect("PCB engine registered")
        .board()
        .footprints
        .iter()
        .map(|f| (f.reference.clone(), f.value.clone()))
        .collect()
}

#[test]
fn forward_eco_adds_missing_footprints() {
    let app = run_forward_eco(
        vec![sym("R1", "10k", "0603"), sym("R2", "10k", "0603")],
        vec![fp("R1", "10k", "0603")],
    );
    let refs = pcb_refs(&app);
    assert!(
        refs.iter().any(|(r, _)| r == "R2"),
        "the ECO must add the schematic-only footprint R2: {refs:?}"
    );
}

#[test]
fn forward_eco_removes_obsolete_footprints() {
    let app = run_forward_eco(
        vec![sym("R1", "10k", "0603")],
        vec![fp("R1", "10k", "0603"), fp("R9", "100k", "0603")],
    );
    let refs = pcb_refs(&app);
    assert!(
        !refs.iter().any(|(r, _)| r == "R9"),
        "the ECO must remove the PCB-only footprint R9: {refs:?}"
    );
}

#[test]
fn forward_eco_updates_changed_values() {
    let app = run_forward_eco(
        vec![sym("R1", "22k", "0603")],
        vec![fp("R1", "10k", "0603")],
    );
    let refs = pcb_refs(&app);
    let r1 = refs
        .iter()
        .find(|(r, _)| r == "R1")
        .unwrap_or_else(|| panic!("R1 must survive the ECO: {refs:?}"));
    assert_eq!(
        r1.1, "22k",
        "the ECO must sync R1's value from the schematic"
    );
}

#[test]
fn forward_eco_is_a_no_op_without_an_active_schematic() {
    let (mut app, _) = Oxide::new();
    // No schematic, no PCB — the handler must log and return, never panic.
    drop(app.update(Message::Menu(MenuMessage::UpdatePcbFromSchematic)));
    assert!(
        app.document_state.pcb_engines.is_empty(),
        "ECO without a schematic creates nothing"
    );
}

#[test]
fn design_menu_offers_the_forward_eco_item() {
    // Widget-tree gate: the Design menu carries the ECO leaf. Open a
    // schematic first — the leaf is `leaf_if(_, _, _, has_schematic)`,
    // so without one it renders as an inert stub.
    let (mut app, _) = Oxide::new();
    let sheet = SchematicSheet {
        uuid: Uuid::new_v4(),
        version: 1,
        generator: "oxide".to_string(),
        generator_version: "1".to_string(),
        paper_size: "A4".to_string(),
        root_sheet_page: "1".to_string(),
        symbols: vec![sym("R1", "10k", "0603")],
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
        title_block: HashMap::new(),
        lib_symbols: HashMap::new(),
    };
    drop(app.update(Message::File(FileMsg::SchematicOpenFinished {
        path: PathBuf::from("menu_eco.snxsch"),
        title: "menu_eco.snxsch".to_string(),
        result: Ok(Box::new(sheet)),
    })));

    let win = app
        .ui_state
        .main_window_id
        .unwrap_or_else(iced::window::Id::unique);
    let mut sim = iced_test::simulator(app.view(win));
    // Two-click pattern (same as `keyboard_mouse_test.rs`): iced_aw's
    // menu-open state lives in the iced runtime, so the root click and
    // the item click must happen in the SAME simulator instance.
    sim.click("Design").expect("Design menu renders");
    sim.click("Update PCB Document from Schematic (ECO)")
        .expect("the Design menu must offer the forward ECO item");
    // Honest gap pin: no reverse "Update Schematic from PCB" item exists —
    // Altium's bi-directional comparator is a documented gap, not a stub.
    assert!(
        sim.find("Update Schematic Document from PCB").is_err(),
        "the reverse ECO is a documented gap — if it ever ships, update \
         this test and H2H-REVIEW.md together"
    );
}
