//! Phase J3 — QuickNav per-object-class navigation widget-tree gates.
//!
//! Altium QuickNav parity: the panel mounts one section per object
//! class of the active document (schematic wins when both are open),
//! each instance a clickable row. These tests prove:
//! - the panel mounts and renders the class headers + instance rows
//!   (real widget tree, real fonts),
//! - clicking an instance row selects the object (schematic symbol →
//!   canvas selection; the dispatch path also covers the PCB engine),
//! - the empty state renders when no document is open.

use oxide_app::app::{FileMsg, Message, Oxide};
use oxide_app::dock::DockMessage;
use oxide_app::panels::{self, PanelKind, PanelMsg};
use oxide_types::schematic::{
    HAlign, Label, LabelType, Point, SchematicSheet, Symbol, VAlign, Wire,
};
use std::collections::HashMap;
use uuid::Uuid;

fn win_id(app: &Oxide) -> iced::window::Id {
    app.ui_state
        .main_window_id
        .unwrap_or_else(iced::window::Id::unique)
}

fn dispatch(app: &mut Oxide, msg: PanelMsg) {
    drop(app.update(Message::Dock(DockMessage::Panel(msg))));
}

fn sym(reference: &str) -> Symbol {
    Symbol {
        uuid: Uuid::new_v4(),
        lib_id: "Device:R".to_string(),
        reference: reference.to_string(),
        value: "10k".to_string(),
        footprint: "0603".to_string(),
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

fn open_schematic_with_symbols(references: &[&str]) -> (Oxide, Vec<(String, Uuid)>) {
    let (mut app, _) = Oxide::new();
    let symbols: Vec<Symbol> = references.iter().map(|r| sym(r)).collect();
    let ids: Vec<(String, Uuid)> = symbols
        .iter()
        .map(|s| (s.reference.clone(), s.uuid))
        .collect();
    let sheet = SchematicSheet {
        uuid: Uuid::new_v4(),
        version: 1,
        generator: "oxide".to_string(),
        generator_version: "1".to_string(),
        paper_size: "A4".to_string(),
        root_sheet_page: "1".to_string(),
        symbols,
        wires: vec![Wire {
            uuid: Uuid::new_v4(),
            start: Point::new(0.0, 0.0),
            end: Point::new(10.0, 0.0),
            stroke_width: 0.15,
        }],
        junctions: Vec::new(),
        labels: vec![Label {
            uuid: Uuid::new_v4(),
            text: "N1".to_string(),
            position: Point::new(0.0, 0.0),
            rotation: 0.0,
            label_type: LabelType::Net,
            shape: String::new(),
            font_size: 1.27,
            justify: HAlign::Left,
            justify_v: VAlign::Bottom,
        }],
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
        path: std::path::PathBuf::from("quicknav.snxsch"),
        title: "quicknav.snxsch".to_string(),
        result: Ok(Box::new(sheet)),
    })));
    (app, ids)
}

fn open_pcb() -> Oxide {
    let (mut app, _) = Oxide::new();
    let fp = oxide_types::pcb::Footprint {
        uuid: Uuid::new_v4(),
        reference: "U1".to_string(),
        value: "MCU".to_string(),
        ..oxide_types::pcb::Footprint::default()
    };
    drop(app.update(Message::File(FileMsg::PcbOpenFinished {
        path: std::path::PathBuf::from("quicknav.snxpcb"),
        title: "quicknav.snxpcb".to_string(),
        result: Ok(Box::new(oxide_types::pcb::PcbBoard {
            footprints: vec![fp],
            ..oxide_types::pcb::PcbBoard::default()
        })),
    })));
    app
}

fn panel_view(app: &Oxide) -> iced::Element<'_, PanelMsg, iced::Theme, iced::Renderer> {
    panels::view_panel(PanelKind::QuickNav, &app.document_state.panel_ctx)
}

#[test]
fn quicknav_panel_mounts_schematic_classes_and_instances() {
    let (app, _ids) = open_schematic_with_symbols(&["R1", "R2"]);
    let mut sim = iced_test::simulator(panel_view(&app));
    let theme = app.theme(win_id(&app)).unwrap_or(iced::Theme::Dark);
    let _snap = sim.snapshot(&theme); // warm: build the widget tree

    // The section header renders uppercased by `section_title`.
    assert!(
        sim.find("QUICKNAV").is_ok(),
        "the panel must mount its QuickNav header"
    );
    // Class headers carry the live count.
    assert!(
        sim.find("Components (2)").is_ok(),
        "the Components class header must show the symbol count"
    );
    assert!(
        sim.find("Wires (1)").is_ok(),
        "the Wires class header must show the wire count"
    );
    assert!(
        sim.find("Net Labels (1)").is_ok(),
        "the Net Labels class header must show the label count"
    );
    // Instance rows are live buttons named by their object.
    assert!(
        sim.find("R1").is_ok() && sim.find("R2").is_ok(),
        "both symbol instance rows must render"
    );
    assert!(
        sim.find("N1").is_ok(),
        "the net-label instance row must render its text"
    );
}

#[test]
fn quicknav_instance_click_selects_the_symbol() {
    let (mut app, ids) = open_schematic_with_symbols(&["R1"]);
    let r1_uuid = ids[0].1;

    let mut sim = iced_test::simulator(panel_view(&app));
    let theme = app.theme(win_id(&app)).unwrap_or(iced::Theme::Dark);
    let _snap = sim.snapshot(&theme);

    // Click the R1 instance row — the button fires QuickNavSelect.
    sim.click("R1").expect("the R1 instance row must render");
    let messages: Vec<PanelMsg> = sim.into_messages().collect();
    for msg in messages {
        drop(app.update(Message::Dock(DockMessage::Panel(msg))));
    }

    let selected = app.interaction_state.active_canvas().selected.clone();
    assert!(
        selected.iter().any(|item| item.uuid == r1_uuid
            && item.kind == oxide_types::schematic::SelectedKind::Symbol),
        "clicking the R1 row must select R1 on the canvas: {selected:?}"
    );
}

#[test]
fn quicknav_dispatch_selects_pcb_footprint() {
    let mut app = open_pcb();
    let fp_uuid = app
        .active_pcb()
        .and_then(|b| b.footprints.first().map(|f| f.uuid))
        .expect("footprint registered");

    dispatch(
        &mut app,
        PanelMsg::QuickNavSelect {
            class_key: "footprint".to_string(),
            uuid: fp_uuid,
        },
    );

    let engine = app.active_pcb_engine().expect("PCB engine live");
    let selected: Vec<Uuid> = engine.selected_items().iter().map(|i| i.uuid).collect();
    assert_eq!(
        selected,
        vec![fp_uuid],
        "the footprint class must select the footprint on the PCB engine"
    );
}

#[test]
fn quicknav_panel_mounts_pcb_classes_when_only_pcb_is_open() {
    let app = open_pcb();
    let mut sim = iced_test::simulator(panel_view(&app));
    let theme = app.theme(win_id(&app)).unwrap_or(iced::Theme::Dark);
    let _snap = sim.snapshot(&theme);

    assert!(
        sim.find("Components (1)").is_ok(),
        "the PCB Components class must render"
    );
    assert!(
        sim.find("Tracks (0)").is_ok(),
        "an empty PCB class must render with its (0) count"
    );
    assert!(
        sim.find("Polygon Pours (0)").is_ok(),
        "the Polygon Pours class must render (empty)"
    );
}

#[test]
fn quicknav_empty_state_renders_without_a_document() {
    let (app, _) = Oxide::new();
    let mut sim = iced_test::simulator(panel_view(&app));
    let theme = app.theme(win_id(&app)).unwrap_or(iced::Theme::Dark);
    let _snap = sim.snapshot(&theme);

    assert!(
        sim.find("No schematic or PCB open").is_ok(),
        "the empty state must render when no document is open"
    );
}
