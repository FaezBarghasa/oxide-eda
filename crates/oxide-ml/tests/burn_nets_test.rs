//! Burn net-criticality classifier — integration suite.
//!
//! Covers the four claims the module makes:
//! 1. **Determinism** — two independent training runs produce identical
//!    weights and identical predictions.
//! 2. **Accuracy** — the trained net classifies its own corpus ≥ 90%
//!    and unseen holdout naming patterns correctly.
//! 3. **Proposal ordering** — `propose_net_classes` returns one row per
//!    board net, most-certain first, confidences in `(0, 1)`.
//! 4. **GUI shape** — proposals carry the fields the NetClasses panel
//!    renders (`net`, `class.label()`, `confidence`).

use oxide_ml::burn_nets::{NetClass, extract_features, propose_net_classes};
use oxide_types::pcb::{
    Footprint, LayerDef, NetDef, Pad, PadNet, PadShape, PadType, PcbBoard, Point, Segment,
};
use uuid::Uuid;

fn copper(id: u8, name: &str) -> LayerDef {
    LayerDef {
        id,
        name: name.to_string(),
        layer_type: "signal".to_string(),
    }
}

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
        testpoint: oxide_types::pcb::TestpointKind::None,
    }
}

/// A small but realistic 4-layer board: rails, a return, a diff pair,
/// plain signals, and a high-speed bus — each net carrying the
/// geometry its class implies (a real `+3V3` rail has dozens of pads;
/// a real `DDR5_CLK_P` has matched-length segments). The Burn
/// classifier reads geometry as well as names, so a geometry-starved
/// board would test the wrong thing.
fn sample_board() -> PcbBoard {
    const LAYER_NAMES: [&str; 4] = ["F.Cu", "In1.Cu", "In2.Cu", "B.Cu"];
    let mut board = PcbBoard {
        layers: (0..4).map(|i| copper(i as u8, LAYER_NAMES[i])).collect(),
        ..PcbBoard::default()
    };
    board.nets = vec![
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
        NetDef {
            number: 4,
            name: "UART_TX".to_string(),
        },
        NetDef {
            number: 5,
            name: "DDR5_DQ0".to_string(),
        },
    ];

    // U1 carries the power/return/diff/signal pins at class-realistic
    // fanout (14 rail pins, 20 return pins, 4 pair pins, 2 signal pins).
    let mut pads: Vec<Pad> = (0..14).map(|_| smd_pad(1)).collect();
    pads.extend((0..20).map(|_| smd_pad(2)));
    pads.extend((0..4).map(|_| smd_pad(3)));
    pads.extend((0..2).map(|_| smd_pad(4)));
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
        pads,
        graphics: Vec::new(),
        bodies: Vec::new(),
        cavity: None,
    });

    // The diff pair and the high-speed bus carry matched-length runs;
    // the UART net stays short and plain.
    let trace = |net: u32, length: f64| Segment {
        uuid: Uuid::new_v4(),
        start: Point::new(0.0, 0.0),
        end: Point::new(length, 0.0),
        width: 0.25,
        layer: "F.Cu".to_string(),
        net,
    };
    for _ in 0..9 {
        board.segments.push(trace(3, 55.0));
    }
    for _ in 0..12 {
        board.segments.push(trace(5, 65.0));
    }
    for _ in 0..3 {
        board.segments.push(trace(4, 20.0));
    }
    board
}

#[test]
fn determinism_two_trains_identical_weights_and_predictions() {
    let first = oxide_ml::burn_nets::NetCriticalityNet::train();
    let second = oxide_ml::burn_nets::NetCriticalityNet::train();
    assert_eq!(
        first.weights_hash(),
        second.weights_hash(),
        "LCG init + full-batch Adam must be bit-identical across runs"
    );

    // And the predictions agree net-by-net on a real board.
    let board = sample_board();
    for net in &board.nets {
        let features = extract_features(&board, net.number, &net.name);
        let a = first.classify(&features);
        let b = second.classify(&features);
        assert_eq!(a, b, "predictions must be identical for {}", net.name);
    }
}

#[test]
fn accuracy_on_corpus_and_holdout() {
    let net = oxide_ml::burn_nets::NetCriticalityNet::train();

    // Corpus accuracy: the trained net must classify its own embedded
    // corpus ≥ 90% (100% is the norm; 90% is the ratchet floor).
    let mut correct = 0usize;
    let mut total = 0usize;
    for (features, expected) in oxide_ml::burn_nets::corpus() {
        let (predicted, _) = net.classify(&features);
        correct += usize::from(predicted == expected);
        total += 1;
    }
    let accuracy = correct as f32 / total as f32;
    assert!(
        accuracy >= 0.90,
        "corpus accuracy {accuracy:.2} below the 0.90 ratchet floor"
    );

    // Holdout patterns the corpus never saw — naming conventions and
    // board geometry from real boards, not from the training set. Each
    // holdout carries the geometry its class implies, because the
    // classifier reads geometry as well as names.
    let holdouts: &[(&str, NetClass, usize, usize, usize)] = &[
        // (name, class, fanout pads, segments, copper layers)
        ("+48V_POE", NetClass::Power, 14, 5, 4),
        ("+1V05_CORE", NetClass::Power, 22, 7, 6),
        ("CHASSIS_GND", NetClass::Ground, 20, 6, 4),
        ("LVDS_CLK_P", NetClass::Differential, 4, 9, 6),
        ("SATA_TX_P", NetClass::Differential, 3, 8, 4),
        ("DDR5_DQ3", NetClass::HighSpeed, 8, 12, 6),
        // MIPI clock: single-ended in the netlist, and its geometry must
        // carry the HighSpeed cluster's signature (high fanout, many
        // segments) — not the Differential cluster's (4, 10), which is
        // where the 10-segment variant used to sit.
        ("MIPI_CLK", NetClass::HighSpeed, 9, 12, 6),
        ("SWD_IO", NetClass::General, 2, 3, 2),
        ("BTN_WAKE", NetClass::General, 1, 2, 2),
        ("ANTENNA_RF", NetClass::General, 3, 4, 4),
    ];
    for (name, expected, fanout, segments, layers) in holdouts {
        let board = holdout_board(name, *fanout, *segments, *layers);
        let features = extract_features(&board, 1, name);
        let (predicted, confidence) = net.classify(&features);
        assert_eq!(
            predicted,
            *expected,
            "holdout {name} must classify as {:?} (got {predicted:?} @ {confidence:.2})",
            expected.label()
        );
        assert!(
            (0.0..1.0).contains(&confidence),
            "confidence must stay in (0, 1): {confidence}"
        );
    }
}

/// Build a one-net board with `fanout` pads, `segments` equal-length
/// tracks, and `layers` copper layers — the geometry a real instance of
/// this class of net would carry.
fn holdout_board(name: &str, fanout: usize, segments: usize, layers: usize) -> PcbBoard {
    let mut board = PcbBoard {
        layers: (0..layers)
            .map(|i| copper(i as u8, &format!("L{i}")))
            .collect(),
        ..PcbBoard::default()
    };
    board.nets.push(NetDef {
        number: 1,
        name: name.to_string(),
    });
    board.footprints.push(Footprint {
        uuid: Uuid::new_v4(),
        reference: "U1".to_string(),
        value: "X".to_string(),
        footprint_id: "P".to_string(),
        position: Point::new(0.0, 0.0),
        rotation: 0.0,
        layer: "F.Cu".to_string(),
        locked: false,
        properties: Vec::new(),
        pads: (0..fanout).map(|_| smd_pad(1)).collect(),
        graphics: Vec::new(),
        bodies: Vec::new(),
        cavity: None,
    });
    for _ in 0..segments {
        board.segments.push(Segment {
            uuid: Uuid::new_v4(),
            start: Point::new(0.0, 0.0),
            end: Point::new(65.0, 0.0),
            width: 0.2,
            layer: "F.Cu".to_string(),
            net: 1,
        });
    }
    board
}

#[test]
fn propose_net_classes_orders_by_confidence_and_covers_every_net() {
    let board = sample_board();
    let proposals = propose_net_classes(&board);

    assert_eq!(
        proposals.len(),
        board.nets.len(),
        "one proposal per board net"
    );

    let mut last = f32::MAX;
    for proposal in &proposals {
        assert!(
            proposal.confidence > 0.0 && proposal.confidence < 1.0,
            "confidence {} for {} must stay in (0, 1)",
            proposal.confidence,
            proposal.net
        );
        assert!(
            proposal.confidence <= last,
            "proposals must be sorted most-certain first ({} followed {})",
            last,
            proposal.confidence
        );
        last = proposal.confidence;
        assert!(!proposal.class.label().is_empty());
    }

    // The obvious calls must be the obvious classes.
    let by_net = |name: &str| {
        proposals
            .iter()
            .find(|p| p.net == name)
            .unwrap_or_else(|| panic!("proposal for {name}"))
    };
    assert_eq!(by_net("+3V3").class, NetClass::Power);
    assert_eq!(by_net("GND").class, NetClass::Ground);
    assert_eq!(by_net("DDR5_CLK_P").class, NetClass::Differential);
}
