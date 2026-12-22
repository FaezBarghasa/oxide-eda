//! Routing menu widget tests (H2H-PLAN Phase C9 teardrops + C12 fanout).
//!
//! C9: Route ▸ Teardrops runs the copper-pour teardrop generator over
//! the board (segment ends at vias/pads gain fillet segments).
//! C12: Route ▸ Fanout BGA escapes every pad of ≥8-pad footprints
//! with a DRC-checked via + stub segment.

use oxide_app::app::{FileMsg, MenuMessage, Message, Oxide};
use oxide_types::pcb::{
    Footprint, NetDef, Pad, PadNet, PadShape, PadType, PcbBoard, Point, Segment, Via, ViaType,
};
use uuid::Uuid;

fn open_board() -> Oxide {
    let (mut app, _) = Oxide::new();
    let mut board = PcbBoard {
        outline: vec![
            Point::new(0.0, 0.0),
            Point::new(60.0, 0.0),
            Point::new(60.0, 45.0),
            Point::new(0.0, 45.0),
        ],
        ..PcbBoard::default()
    };
    board.nets = vec![NetDef {
        number: 1,
        name: "DQ0".to_string(),
    }];
    // 8-pad footprint (BGA fanout threshold) at (30, 22).
    let pads: Vec<Pad> = (0..8)
        .map(|i| Pad {
            uuid: Uuid::new_v4(),
            number: (i + 1).to_string(),
            pad_type: PadType::Smd,
            shape: PadShape::Rect,
            position: Point::new(-3.0 + (i % 4) as f64 * 2.0, -1.0 + (i / 4) as f64 * 2.0),
            size: Point::new(0.8, 0.8),
            drill: None,
            layers: vec!["TopCopper".to_string()],
            net: Some(PadNet {
                number: 1,
                name: "DQ0".to_string(),
            }),
            roundrect_ratio: 0.0,
        })
        .collect();
    board.footprints = vec![Footprint {
        uuid: Uuid::new_v4(),
        reference: "U1".to_string(),
        value: "BGA".to_string(),
            uuid: Uuid::new_v4(),
            number: (i + 1).to_string(),
            pad_type: PadType::Smd,
            shape: PadShape::Rect,
            position: Point::new(-3.0 + (i % 4) as f64 * 2.0, -1.0 + (i / 4) as f64 * 2.0),
            size: Point::new(0.8, 0.8),
            drill: None,
            layers: vec!["TopCopper".to_string()],
            net: Some(PadNet {
                number: 1,
                name: "DQ0".to_string(),
            }),
            roundrect_ratio: 0.0,
        })
        .collect();
    board.footprints = vec![Footprint {
        uuid: Uuid::new_v4(),
        reference: "U1".to_string(),
        value: "BGA".to_string(),
        footprint_id: "Package_BGA:BGA-8".to_string(),
        position: Point::new(30.0, 22.0),
        rotation: 0.0,
        layer: "TopCopper".to_string(),
        locked: false,
        properties: Vec::new(),
        pads,
        graphics: Vec::new(),
        bodies: Vec::new(),
    }];
    // One via + a segment ending at it (teardrop target).
    board.vias = vec![Via {
        uuid: Uuid::new_v4(),
        position: Point::new(10.0, 10.0),
        diameter: 0.6,
        drill: 0.3,
        layers: vec!["TopCopper".to_string(), "BottomCopper".to_string()],
        net: 1,
        via_type: ViaType::Through,
        back_drill_depth_um: None,
        via_type: ViaType::Through,
        via_span: None,
    }];
    board.segments = vec![Segment {
        uuid: Uuid::new_v4(),
        start: Point::new(10.0, 20.0),
        end: Point::new(10.0, 10.0),
        width: 0.25,
        layer: "TopCopper".to_string(),
        net: 1,
    }];
    drop(app.update(Message::File(FileMsg::PcbOpenFinished {
        path: std::path::PathBuf::from("fanout.snxpcb"),
        title: "fanout.snxpcb".to_string(),
        result: Ok(Box::new(board)),
    })));
    assert!(app.has_active_pcb());
    app
}

fn counts(app: &Oxide) -> (usize, usize) {
    let b = app.active_pcb().expect("board");
    (b.segments.len(), b.vias.len())
}

#[test]
fn test_teardrops_menu_adds_fillet_segments() {
    let mut app = open_board();
    let (segs_before, _) = counts(&app);
    drop(app.update(Message::Menu(MenuMessage::RouteTeardrops)));
    let (segs_after, _) = counts(&app);
    assert!(
        segs_after > segs_before,
        "teardrops must add fillet segments ({segs_before} -> {segs_after})"
    );
}

#[test]
fn test_bga_fanout_menu_escapes_pads_with_vias() {
    let mut app = open_board();
    let (segs_before, vias_before) = counts(&app);
    drop(app.update(Message::Menu(MenuMessage::RouteFanoutBga)));
    let (segs_after, vias_after) = counts(&app);
    assert!(
        vias_after > vias_before,
        "fanout must add escape vias ({vias_before} -> {vias_after})"
    );
    assert_eq!(
        segs_after - segs_before,
        vias_after - vias_before,
        "each escape via carries exactly one stub segment"
    );
}
