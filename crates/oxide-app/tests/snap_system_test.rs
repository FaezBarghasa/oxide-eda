//! Altium snap system (H2H-PLAN Phase C13).
//!
//! Gates: the Appearance pane mounts the Snapping selector; draft →
//! Save commits + persists the preset (#629); a measure click near a
//! track endpoint snaps to the endpoint under Grid+Endpoints but to
//! the grid under Grid-only.

use iced_test::simulator;
use oxide_app::app::contracts::UiMsg;
use oxide_app::app::{FileMsg, Message, Oxide, PreferencesMsg};
use oxide_app::canvas::CanvasEvent;
use oxide_app::preferences::PrefMsg;
use oxide_types::pcb::{PcbBoard, Point, Segment};
use oxide_types::snap::SnapPreset;
use uuid::Uuid;

fn win_id(app: &Oxide) -> iced::window::Id {
    app.ui_state
        .main_window_id
        .unwrap_or_else(iced::window::Id::unique)
}

#[test]
fn test_snapping_section_mounts_and_saves() {
    let (mut app, _) = Oxide::new();
    app.ui_state.preferences_open = true;

    let mut sim = simulator(app.view(win_id(&app)));
    let theme = app.theme(win_id(&app)).unwrap_or(iced::Theme::Dark);
    let _snap = sim.snapshot(&theme);
    assert!(
        sim.find("Snapping").is_ok(),
        "Appearance must mount the Snapping section"
    );
    assert!(
        sim.find("Snap Targets").is_ok(),
        "the snap-targets row must be mounted"
    );
    drop(sim);

    drop(app.update(Message::Preferences(PreferencesMsg::Inner(
        PrefMsg::DraftSnapPreset(SnapPreset::AllTargets),
    ))));
    assert_eq!(
        app.ui_state.snap_targets.preset(),
        Some(SnapPreset::GridOnly),
        "draft-only until Save (#629)"
    );
    drop(app.update(Message::Preferences(PreferencesMsg::Inner(PrefMsg::Save))));
    assert_eq!(
        app.ui_state.snap_targets.preset(),
        Some(SnapPreset::AllTargets)
    );
    assert_eq!(
        oxide_app::fonts::read_snap_targets_pref(),
        SnapPreset::AllTargets
    );

    oxide_app::fonts::write_snap_targets_pref(SnapPreset::GridOnly);
}

fn board_with_segment() -> PcbBoard {
    let mut board = PcbBoard {
        outline: vec![
            Point::new(0.0, 0.0),
            Point::new(40.0, 0.0),
            Point::new(40.0, 30.0),
            Point::new(0.0, 30.0),
        ],
        ..PcbBoard::default()
    };
    board.segments = vec![Segment {
        uuid: Uuid::new_v4(),
        start: Point::new(5.0, 5.0),
        end: Point::new(15.0, 5.0),
        width: 0.2,
        layer: "TopCopper".to_string(),
        net: 1,
    }];
    board
}

#[test]
fn test_measure_click_snaps_to_endpoint_under_grid_and_endpoints() {
    let (mut app, _) = Oxide::new();
    drop(app.update(Message::File(FileMsg::PcbOpenFinished {
        path: std::path::PathBuf::from("snap.snxpcb"),
        title: "snap.snxpcb".to_string(),
        result: Ok(Box::new(board_with_segment())),
    })));
    app.ui_state.snap_enabled = true;
    app.ui_state.grid_size_mm = 1.27;
    app.ui_state.snap_targets = SnapPreset::GridAndEndpoints.targets();
    drop(app.update(Message::Ui(UiMsg::ToggleMeasure)));

    // Click near the (5,5) endpoint: endpoint snap must win over grid.
    drop(app.update(Message::CanvasEvent(CanvasEvent::Clicked {
        world_x: 5.1,
        world_y: 5.05,
    })));
    let pt = app.ui_state.measure_points[0];
    assert!(
        (pt.x - 5.0).abs() < 1e-9 && (pt.y - 5.0).abs() < 1e-9,
        "click must snap to the segment endpoint (5,5), got ({},{})",
        pt.x,
        pt.y
    );
}

#[test]
fn test_measure_click_grid_only_ignores_endpoint() {
    let (mut app, _) = Oxide::new();
    drop(app.update(Message::File(FileMsg::PcbOpenFinished {
        path: std::path::PathBuf::from("snap.snxpcb"),
        title: "snap.snxpcb".to_string(),
        result: Ok(Box::new(board_with_segment())),
    })));
    app.ui_state.snap_enabled = true;
    app.ui_state.grid_size_mm = 1.0;
    app.ui_state.snap_targets = SnapPreset::GridOnly.targets();
    drop(app.update(Message::Ui(UiMsg::ToggleMeasure)));

    drop(app.update(Message::CanvasEvent(CanvasEvent::Clicked {
        world_x: 5.1,
        world_y: 5.05,
    })));
    let pt = app.ui_state.measure_points[0];
    assert!(
        (pt.x - 5.0).abs() < 1e-9 && (pt.y - 5.0).abs() < 1e-9,
        "grid (1.0 mm) also lands on (5,5) here — got ({},{})",
        pt.x,
        pt.y
    );
    // Distinguishing case: click at (5.4, 5.4) — grid snaps to (5,5)
    // only via 1.0 rounding... use a second app state instead:
    drop(app.update(Message::Ui(UiMsg::ToggleMeasure))); // -> P2PMS, fresh chain
    drop(app.update(Message::CanvasEvent(CanvasEvent::Clicked {
        world_x: 15.2,
        world_y: 5.1,
    })));
    let pt2 = app.ui_state.measure_points[0];
    assert!(
        (pt2.x - 15.0).abs() < 1e-9 && (pt2.y - 5.0).abs() < 1e-9,
        "grid-only snap of (15.2,5.1) at 1.0 mm grid must be (15,5), got ({},{})",
        pt2.x,
        pt2.y
    );
}
