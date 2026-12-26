//! P1/P2 parity-batch surfaces (2026-12-24): back-drill geometry
//! commit, pad testpoint attribute + cavity toggle, rooms / xSignals
//! / unions / pad-via templates / board-insight, split-plane +
//! panelize-preview creation, net refactoring, room replication,
//! barcode + printed-electronics layer, EAGLE XML import.
//!
//! Each test drives the real Elm cycle: open a synthetic board via
//! `FileMsg::PcbOpenFinished`, dispatch the menu `MenuMessage`, then
//! assert on the live board state.

use std::path::PathBuf;

use oxide_app::app::{FileMsg, MenuMessage, Message, Oxide};
use oxide_app::dock::DockMessage;
use oxide_app::panels::PanelMsg;
use oxide_types::pcb::{
    Footprint, NetDef, Pad, PadNet, PadShape, PadType, PcbBoard, Point, Segment, Via, ViaType,
};

fn open_board(board: PcbBoard) -> Oxide {
    let (mut app, _boot) = Oxide::new();
    drop(app.update(Message::File(FileMsg::PcbOpenFinished {
        path: PathBuf::from("/tmp/p1p2_test.snxpcb"),
        title: "p1p2_test".to_string(),
        result: Ok(Box::new(board)),
    })));
    app
}

fn synthetic_board() -> PcbBoard {
    let mk_pad = |n: &str, x: f64, net: u32, name: &str| Pad {
        uuid: uuid::Uuid::new_v4(),
        number: n.to_string(),
        pad_type: PadType::Smd,
        shape: PadShape::Rect,
        position: Point::new(x, 0.0),
        size: Point::new(0.8, 0.8),
        drill: None,
        layers: vec!["TopCopper".to_string()],
        net: Some(PadNet {
            number: net,
            name: name.to_string(),
        }),
        roundrect_ratio: 0.0,
        testpoint: Default::default(),
    };
    PcbBoard {
        outline: vec![
            Point::new(0.0, 0.0),
            Point::new(100.0, 0.0),
            Point::new(100.0, 80.0),
            Point::new(0.0, 80.0),
        ],
        layers: vec![
            oxide_types::pcb::LayerDef {
                id: 0,
                name: "TopCopper".to_string(),
                layer_type: "signal".to_string(),
            },
            oxide_types::pcb::LayerDef {
                id: 1,
                name: "BottomCopper".to_string(),
                layer_type: "signal".to_string(),
            },
        ],
        nets: vec![
            NetDef {
                number: 1,
                name: "DDR_DQ0".to_string(),
            },
            NetDef {
                number: 2,
                name: "GND".to_string(),
            },
        ],
        footprints: vec![
            Footprint {
                uuid: uuid::Uuid::new_v4(),
                reference: "U1".to_string(),
                value: "MCU".to_string(),
                footprint_id: "SOIC-8".to_string(),
                position: Point::new(20.0, 20.0),
                rotation: 0.0,
                layer: "TopCopper".to_string(),
                locked: false,
                pads: vec![mk_pad("1", -2.0, 1, "DDR_DQ0"), mk_pad("2", 2.0, 2, "GND")],
                graphics: Vec::new(),
                properties: Vec::new(),
                bodies: Vec::new(),
                cavity: None,
            },
            Footprint {
                uuid: uuid::Uuid::new_v4(),
                reference: "U2".to_string(),
                value: "MEM".to_string(),
                footprint_id: "SOIC-8".to_string(),
                position: Point::new(60.0, 20.0),
                rotation: 0.0,
                layer: "TopCopper".to_string(),
                locked: false,
                pads: vec![mk_pad("1", -2.0, 1, "DDR_DQ0")],
                graphics: Vec::new(),
                properties: Vec::new(),
                bodies: Vec::new(),
                cavity: None,
            },
        ],
        segments: vec![
            Segment {
                uuid: uuid::Uuid::new_v4(),
                start: Point::new(20.0, 20.0),
                end: Point::new(60.0, 20.0),
                width: 0.15,
                layer: "TopCopper".to_string(),
                net: 1,
            },
            Segment {
                uuid: uuid::Uuid::new_v4(),
                start: Point::new(60.0, 20.0),
                end: Point::new(80.0, 40.0),
                width: 0.15,
                layer: "TopCopper".to_string(),
                net: 1,
            },
        ],
        vias: vec![Via {
            uuid: uuid::Uuid::new_v4(),
            position: Point::new(40.0, 20.0),
            diameter: 0.6,
            drill: 0.3,
            layers: vec!["TopCopper".to_string(), "BottomCopper".to_string()],
            net: 1,
            via_type: ViaType::Through,
            via_span: None,
            back_drill_depth_um: None,
        }],
        ..Default::default()
    }
}

fn board_of(app: &Oxide) -> PcbBoard {
    app.active_pcb().expect("board live").clone()
}

#[test]
fn backdrill_commit_writes_depth_onto_high_speed_via() {
    let mut app = open_board(synthetic_board());
    drop(app.update(Message::Menu(MenuMessage::RouteBackdrill)));
    let via = &board_of(&app).vias[0];
    assert!(
        via.back_drill_depth_um.is_some_and(|d| d > 0.0),
        "back-drill geometry commit must stamp back_drill_depth_um, got {:?}",
        via.back_drill_depth_um
    );
}

#[test]
fn create_room_xsignal_union_and_template() {
    let mut app = open_board(synthetic_board());
    drop(app.update(Message::Menu(MenuMessage::DesignCreateRoom)));
    assert_eq!(board_of(&app).rooms.len(), 1, "room created");
    assert_eq!(board_of(&app).rooms[0].outline.len(), 4);

    drop(app.update(Message::Menu(MenuMessage::DesignCreateChannelRoom)));
    assert!(
        board_of(&app).rooms[1].channel_id.is_some(),
        "channel room carries a channel id"
    );

    drop(app.update(Message::Menu(MenuMessage::DesignCreateXSignal)));
    let b = board_of(&app);
    assert_eq!(b.xsignals.len(), 1, "xSignal created");
    assert!(!b.xsignals[0].nets.is_empty());

    drop(app.update(Message::Menu(MenuMessage::DesignCreateUnion)));
    // Nothing selected → union handler refuses; select via engine first.
    if let Some(engine) = app.active_pcb_engine_mut() {
        let fp_uuid = engine.board().footprints[0].uuid;
        engine.set_selection(vec![oxide_engine::SelectedPcbItem {
            uuid: fp_uuid,
            kind: oxide_engine::SelectedPcbKind::Footprint,
            name: None,
        }]);
    }
    drop(app.update(Message::Menu(MenuMessage::DesignCreateUnion)));
    assert_eq!(
        board_of(&app).unions.len(),
        1,
        "union created from selection"
    );

    drop(app.update(Message::Menu(MenuMessage::RouteSaveViaTemplate)));
    let b = board_of(&app);
    assert_eq!(b.pad_via_templates.len(), 1, "via template saved");
    assert_eq!(b.pad_via_templates[0].kind, "via");
}

#[test]
fn split_plane_panelize_preview_and_board_insight() {
    let mut app = open_board(synthetic_board());
    drop(app.update(Message::Menu(MenuMessage::DesignCreateSplitPlane)));
    let b = board_of(&app);
    assert!(
        b.zones.iter().any(|z| z.fill_type == "split"),
        "split plane zone created"
    );

    drop(app.update(Message::Menu(MenuMessage::DesignPanelizePreview)));
    let b = board_of(&app);
    assert!(
        b.graphics.iter().any(|g| g.graphic_type == "vscore"),
        "V-score preview graphics drawn"
    );

    drop(app.update(Message::Menu(MenuMessage::DesignToggleBoardInsight)));
    assert!(
        board_of(&app).board_insight.enabled,
        "Board Insight enabled"
    );
}

#[test]
fn barcode_and_printed_layer() {
    let mut app = open_board(synthetic_board());
    drop(app.update(Message::Menu(MenuMessage::DesignInsertBarcode)));
    let b = board_of(&app);
    assert!(
        b.graphics.iter().any(|g| g.graphic_type == "barcode"),
        "barcode bars drawn"
    );
    assert!(!b.texts.is_empty(), "barcode label text placed");

    drop(app.update(Message::Menu(MenuMessage::DesignAddPrintedLayer)));
    assert!(
        board_of(&app)
            .layers
            .iter()
            .any(|l| l.layer_type == "printed_electronics"),
        "printed-electronics layer added"
    );
}

#[test]
fn testpoint_cycle_and_cavity_toggle() {
    let mut app = open_board(synthetic_board());
    let fp_uuid = board_of(&app).footprints[0].uuid;
    drop(app.update(Message::Dock(DockMessage::Panel(
        PanelMsg::CycleFootprintTestpoint(fp_uuid),
    ))));
    let b = board_of(&app);
    assert!(
        b.footprints[0]
            .pads
            .iter()
            .all(|p| p.testpoint == oxide_types::pcb::TestpointKind::Connect),
        "testpoint cycled to Connect"
    );

    drop(app.update(Message::Dock(DockMessage::Panel(
        PanelMsg::ToggleFootprintCavity(fp_uuid),
    ))));
    let b = board_of(&app);
    let cavity = b.footprints[0].cavity.as_ref().expect("cavity toggled on");
    assert!(cavity.size.x > 0.0 && cavity.depth_mm > 0.0);

    drop(app.update(Message::Dock(DockMessage::Panel(
        PanelMsg::ToggleFootprintCavity(fp_uuid),
    ))));
    assert!(
        board_of(&app).footprints[0].cavity.is_none(),
        "cavity toggled off"
    );
}

#[test]
fn refactor_net_and_replicate_room() {
    let mut app = open_board(synthetic_board());
    drop(app.update(Message::Menu(MenuMessage::DesignCreateRoom)));
    // Replication copies the first room + its footprints.
    let before = board_of(&app).footprints.len();
    drop(app.update(Message::Menu(MenuMessage::DesignReplicateRoom)));
    let b = board_of(&app);
    assert_eq!(b.rooms.len(), 2, "room replicated");
    assert!(b.footprints.len() > before, "footprints replicated");

    // Refactor: select the segment, rename its net.
    if let Some(engine) = app.active_pcb_engine_mut() {
        let seg_uuid = engine.board().segments[0].uuid;
        engine.set_selection(vec![oxide_engine::SelectedPcbItem {
            uuid: seg_uuid,
            kind: oxide_engine::SelectedPcbKind::Segment,
            name: None,
        }]);
    }
    drop(app.update(Message::Menu(MenuMessage::DesignRefactorNet)));
    let b = board_of(&app);
    assert!(
        b.nets.iter().any(|n| n.name == "DDR_DQ0_R"),
        "net refactored to DDR_DQ0_R"
    );
    assert!(
        b.footprints[0].pads[0]
            .net
            .as_ref()
            .is_some_and(|n| n.name == "DDR_DQ0_R"),
        "pad net names follow the refactor"
    );
}

#[test]
fn eagle_xml_import_parses_elements_and_wires() {
    let xml = r#"<?xml version="1.0"?><eagle><drawing><board>
<elements><element name="U1" library="x" package="SOIC8" value="MCU" x="10.5" y="20.25" rot="90"/></elements>
<signals><signal name="GND"><wire x1="0" y1="0" x2="10" y2="0" width="0.25" layer="1"/></signal>
<signal name="VCC"><wire x1="1" y1="1" x2="2" y2="2" width="0.2" layer="16"/></signal></signals>
</board></drawing></eagle>"#;
    let board = oxide_legacy_import::import_eagle_xml(xml).expect("EAGLE XML imports");
    assert_eq!(board.footprints.len(), 1);
    assert_eq!(board.footprints[0].reference, "U1");
    assert_eq!(board.footprints[0].footprint_id, "SOIC8");
    assert_eq!(board.segments.len(), 2);
    assert_eq!(board.nets.len(), 2);
    assert_eq!(board.segments[1].layer, "BottomCopper");

    // Binary (non-XML) .brd → honest-unsupported, never a fake parse.
    let err = oxide_legacy_import::import_eagle_xml("not xml at all")
        .expect_err("binary .brd must be honest-unsupported");
    assert!(err.to_string().contains("no public spec"), "got: {err}");
}
