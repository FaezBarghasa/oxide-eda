//! Routing muscle-memory widget tests (H2H-PLAN Phase C1 + C2).
//!
//! C1 — Length tuning UI: the Route menu's Length Tuning entry must
//! arm the interactive tuning session with a target derived from the
//! board (longest net length, tolerance ±0.50 mm), exactly like
//! Altium's interactive length-tuning key.
//!
//! C2 — Diff-pair phase control: the Route menu's Differential Pair
//! entry must arm the interactive router's DifferentialPair mode
//! (the dynamic-during-routing phase surface); the static phase
//! report itself is engine-tested in
//! `oxide-router::optimization::length_tuning`.

use oxide_app::app::{FileMsg, MenuMessage, Message, Oxide};
use oxide_types::pcb::{
    Footprint, NetDef, Pad, PadNet, PadShape, PadType, PcbBoard, Point, Segment,
};
use uuid::Uuid;

/// A board with one 15 mm track on net 1 (the tuning target source).
fn board_with_track() -> PcbBoard {
    let mut board = PcbBoard {
        outline: vec![
            Point::new(0.0, 0.0),
            Point::new(40.0, 0.0),
            Point::new(40.0, 30.0),
            Point::new(0.0, 30.0),
        ],
        ..PcbBoard::default()
    };
    board.nets = vec![NetDef {
        number: 1,
        name: "CLK_P".to_string(),
    }];
    board.footprints = vec![Footprint {
        uuid: Uuid::new_v4(),
        reference: "U1".to_string(),
        value: "PLL".to_string(),
        footprint_id: "Package_QFP:LQFP-32".to_string(),
        position: Point::new(20.0, 15.0),
        rotation: 0.0,
        layer: "TopCopper".to_string(),
        locked: false,
        properties: Vec::new(),
        pads: vec![Pad {
            uuid: Uuid::new_v4(),
            number: "1".to_string(),
            pad_type: PadType::Smd,
            shape: PadShape::Rect,
            position: Point::new(0.0, 0.0),
            size: Point::new(1.0, 1.0),
            drill: None,
            layers: vec!["TopCopper".to_string()],
            net: Some(PadNet {
                number: 1,
                name: "CLK_P".to_string(),
            }),
            roundrect_ratio: 0.0,
            testpoint: Default::default(),
        }],
        graphics: Vec::new(),
        bodies: Vec::new(),
        cavity: None,
    }];
    board.segments = vec![Segment {
        uuid: Uuid::new_v4(),
        start: Point::new(5.0, 15.0),
        end: Point::new(20.0, 15.0),
        width: 0.2,
        layer: "TopCopper".to_string(),
        net: 1,
    }];
    board
}

fn open_board() -> Oxide {
    let (mut app, _) = Oxide::new();
    drop(app.update(Message::File(FileMsg::PcbOpenFinished {
        path: std::path::PathBuf::from("tuning.snxpcb"),
        title: "tuning.snxpcb".to_string(),
        result: Ok(Box::new(board_with_track())),
    })));
    assert!(app.has_active_pcb());
    app
}

#[test]
fn test_length_tuning_menu_arms_interactive_session() {
    let mut app = open_board();
    drop(app.update(Message::Menu(MenuMessage::RouteLengthTuning)));
    let armed = app.interaction_state.pcb_canvas.pending_length_tuning.get();
    assert_eq!(
        armed,
        Some((15_000, 500)),
        "Length Tuning must arm (target = longest net 15 mm in µm, tol ±500 µm)"
    );
    assert_eq!(
        app.interaction_state.current_tool,
        oxide_app::app::Tool::Wire,
        "Length Tuning must select the Wire tool for live routing"
    );
}

#[test]
fn test_diff_pair_menu_arms_differential_pair_mode() {
    let mut app = open_board();
    drop(app.update(Message::Menu(MenuMessage::RouteDiffPair)));
    assert_eq!(
        app.interaction_state.pcb_canvas.pending_routing_mode.get(),
        Some(oxide_router::interactive::RoutingMode::DifferentialPair),
        "Differential Pair menu entry must arm the diff-pair routing mode"
    );
    assert_eq!(
        app.interaction_state.current_tool,
        oxide_app::app::Tool::Wire,
        "Diff-pair routing must select the Wire tool"
    );
}
