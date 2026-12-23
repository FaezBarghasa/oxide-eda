//! Burn local-inference GUI wiring test (iced-ai-tools pillar 2).
//!
//! The NetClasses panel must render the proposals produced by the
//! in-process Burn MLP — proof the local inference stack has a real
//! user-visible surface, not just an engine behind a library boundary:
//!
//! 1. No PCB tab → the panel shows the muted "open a PCB tab" hint.
//! 2. PCB tab with known nets → `panel_ctx.burn_net_proposals` carries
//!    one proposal per net with the obviously-correct classes, and the
//!    rendered widget tree shows the section title + net labels.
//!
//! The model itself is covered by `oxide-ml/tests/burn_nets_test.rs`
//! (determinism, corpus accuracy, holdout patterns).

use iced_test::simulator;
use oxide_app::app::{FileMsg, Message, Oxide};
use oxide_app::panels::{self, PanelKind};
use oxide_types::pcb::{Footprint, NetDef, Pad, PadNet, PadShape, PadType, PcbBoard, Point};
use uuid::Uuid;

fn smd_pad(net: u32) -> Pad {
    Pad {
        uuid: Uuid::new_v4(),
        number: "1".to_string(),
        pad_type: PadType::Smd,
        shape: PadShape::Rect,
        position: Point::new(0.0, 0.0),
        size: Point::new(1.0, 1.0),
        drill: None,
        layers: vec!["F.Cu".to_string()],
        net: Some(PadNet {
            number: net,
            name: format!("NET{net}"),
        }),
        roundrect_ratio: 0.0,
        testpoint: Default::default(),
    }
}

fn board_with_known_nets() -> PcbBoard {
    let mut board = PcbBoard {
        nets: vec![
            NetDef {
                number: 1,
                name: "+3V3".to_string(),
            },
            NetDef {
                number: 2,
                name: "GND".to_string(),
            },
            NetDef {
                number: 3,
                name: "DDR5_CLK_P".to_string(),
            },
        ],
        ..PcbBoard::default()
    };
    // Class-realistic geometry: the Burn classifier reads geometry as
    // well as names, so a geometry-starved board would test the wrong
    // thing (a 1-pad, 0-segment, 0-layer "+3V3" is not a real rail).
    board.layers = (0..4)
        .map(|i| oxide_types::pcb::LayerDef {
            id: i as u8,
            name: format!("L{i}"),
            layer_type: "signal".to_string(),
        })
        .collect();
    board.footprints.push(Footprint {
        uuid: Uuid::new_v4(),
        reference: "U1".to_string(),
        value: "MCU".to_string(),
        footprint_id: "Package_QFP:LQFP-32".to_string(),
        position: Point::new(20.0, 20.0),
        rotation: 0.0,
        layer: "F.Cu".to_string(),
        locked: false,
        properties: Vec::new(),
        pads: vec![smd_pad(1), smd_pad(2), smd_pad(3)],
        graphics: Vec::new(),
        bodies: Vec::new(),
        cavity: None,
    });
    // Rails and returns carry many pins; the diff pair carries matched
    //-length runs — the geometry each class implies on a real board.
    for net in [1, 2] {
        for _ in 0..14 {
            board.footprints.push(Footprint {
                uuid: Uuid::new_v4(),
                reference: format!("C{net}"),
                value: "CAP".to_string(),
                footprint_id: "Capacitor_SMD:C_0402".to_string(),
                position: Point::new(5.0, 5.0),
                rotation: 0.0,
                layer: "F.Cu".to_string(),
                locked: false,
                properties: Vec::new(),
                pads: vec![smd_pad(net as u32), smd_pad(net as u32)],
                graphics: Vec::new(),
                bodies: Vec::new(),
                cavity: None,
            });
        }
    }
    for _ in 0..5 {
        board.segments.push(oxide_types::pcb::Segment {
            uuid: Uuid::new_v4(),
            start: Point::new(0.0, 0.0),
            end: Point::new(40.0, 0.0),
            width: 0.4,
            layer: "F.Cu".to_string(),
            net: 1,
        });
    }
    for _ in 0..9 {
        board.segments.push(oxide_types::pcb::Segment {
            uuid: Uuid::new_v4(),
            start: Point::new(0.0, 0.0),
            end: Point::new(55.0, 0.0),
            width: 0.2,
            layer: "F.Cu".to_string(),
            net: 3,
        });
    }
    board
}

#[test]
fn net_classes_panel_without_pcb_shows_the_burn_hint() {
    let (app, _) = Oxide::new();
    assert!(
        app.document_state.panel_ctx.burn_net_proposals.is_empty(),
        "fresh app must carry no Burn proposals"
    );
    let mut ui = simulator(panels::view_panel(
        PanelKind::NetClasses,
        &app.document_state.panel_ctx,
    ));
    assert!(
        ui.find("BURN AI NET-CLASS PROPOSALS").is_ok(),
        "the Burn section title must always render"
    );
    assert!(
        ui.find("Open a PCB tab and the Burn classifier proposes a criticality class for every net — locally, no cloud, no GPU.")
            .is_ok(),
        "the empty-state hint must render when no PCB tab is active"
    );
}

#[test]
fn net_classes_panel_renders_burn_proposals_for_active_pcb() {
    let (mut app, _) = Oxide::new();
    drop(app.update(Message::File(FileMsg::PcbOpenFinished {
        path: std::path::PathBuf::from("burn_wiring.snxpcb"),
        title: "burn_wiring.snxpcb".to_string(),
        result: Ok(Box::new(board_with_known_nets())),
    })));

    // 1. The synced panel context carries one proposal per board net…
    let proposals = &app.document_state.panel_ctx.burn_net_proposals;
    assert_eq!(
        proposals.len(),
        3,
        "one Burn proposal per board net: {:?}",
        proposals
    );
    let class_of = |name: &str| {
        proposals
            .iter()
            .find(|p| p.net == name)
            .unwrap_or_else(|| panic!("proposal for {name}"))
            .class
            .label()
            .to_string()
    };
    assert_eq!(class_of("+3V3"), "Power rail");
    assert_eq!(class_of("GND"), "Ground");
    assert_eq!(class_of("DDR5_CLK_P"), "Differential pair");
    for proposal in proposals {
        assert!(
            (0.0..1.0).contains(&proposal.confidence),
            "confidence must stay in (0, 1): {:?}",
            proposal
        );
    }

    // 2. …and the rendered widget tree shows the section + net labels.
    let mut ui = simulator(panels::view_panel(
        PanelKind::NetClasses,
        &app.document_state.panel_ctx,
    ));
    assert!(
        ui.find("BURN AI NET-CLASS PROPOSALS").is_ok(),
        "Burn section title must render"
    );
    for name in ["+3V3", "GND", "DDR5_CLK_P"] {
        assert!(
            ui.find(name).is_ok(),
            "net label {name} must render in the Burn proposals section"
        );
    }
    assert!(
        ui.find("Open a PCB tab and the Burn classifier proposes a criticality class for every net — locally, no cloud, no GPU.")
            .is_err(),
        "the empty-state hint must disappear once proposals exist"
    );
}
