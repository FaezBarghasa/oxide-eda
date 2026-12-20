//! OrCAD X 26.1 P2P measurement (H2H-PLAN Phase C11).
//!
//! Gates: Ctrl+M (`measure_distance` → `UiMsg::ToggleMeasure`) cycles
//! off → P2PSS → P2PMS; P2PSS completes + retains at the second click
//! (straight-line distance); P2PMS chains points and completes on
//! double-click; retained measurements mirror into the PCB canvas
//! and clear on demand.

use oxide_app::app::contracts::UiMsg;
use oxide_app::app::{FileMsg, Message, Oxide};
use oxide_app::canvas::CanvasEvent;
use oxide_types::measure::MeasureMode;
use oxide_types::pcb::{PcbBoard, Point};

fn open_board() -> Oxide {
    let (mut app, _) = Oxide::new();
    let board = PcbBoard {
        outline: vec![
            Point::new(0.0, 0.0),
            Point::new(40.0, 0.0),
            Point::new(40.0, 30.0),
            Point::new(0.0, 30.0),
        ],
        ..PcbBoard::default()
    };
    drop(app.update(Message::File(FileMsg::PcbOpenFinished {
        path: std::path::PathBuf::from("measure.snxpcb"),
        title: "measure.snxpcb".to_string(),
        result: Ok(Box::new(board)),
    })));
    assert!(app.has_active_pcb());
    // Exact click coordinates (no grid snap rounding in the asserts).
    app.ui_state.snap_enabled = false;
    app
}

fn click(app: &mut Oxide, x: f64, y: f64) {
    drop(app.update(Message::CanvasEvent(CanvasEvent::Clicked {
        world_x: x,
        world_y: y,
    })));
}

#[test]
fn test_p2pss_completes_at_second_click_and_retains() {
    let mut app = open_board();

    drop(app.update(Message::Ui(UiMsg::ToggleMeasure)));
    assert_eq!(app.ui_state.measure_mode, Some(MeasureMode::P2pss));

    click(&mut app, 0.0, 0.0);
    assert!(
        app.ui_state.retained_measurements.is_empty(),
        "one click cannot complete"
    );
    click(&mut app, 3.0, 4.0);

    assert_eq!(app.ui_state.retained_measurements.len(), 1);
    let m = &app.ui_state.retained_measurements[0];
    assert_eq!(m.mode, MeasureMode::P2pss);
    assert!(
        (m.length_mm - 5.0).abs() < 1e-9,
        "3-4-5 straight line, got {}",
        m.length_mm
    );

    // Retained on the canvas mirror + tool stays armed for the next.
    let (mirrored, _pts, mode) = app
        .interaction_state
        .pcb_canvas
        .measure_mirror
        .borrow()
        .clone();
    assert_eq!(
        mirrored.len(),
        1,
        "the retained measurement must mirror to the canvas"
    );
    assert_eq!(mirrored[0].id, m.id);
    assert_eq!(mode, Some(MeasureMode::P2pss));
}

#[test]
fn test_p2pms_chains_and_finishes_on_double_click() {
    let mut app = open_board();

    // Cycle: off -> P2PSS -> P2PMS.
    drop(app.update(Message::Ui(UiMsg::ToggleMeasure)));
    drop(app.update(Message::Ui(UiMsg::ToggleMeasure)));
    assert_eq!(app.ui_state.measure_mode, Some(MeasureMode::P2pms));

    click(&mut app, 0.0, 0.0);
    click(&mut app, 3.0, 0.0);
    click(&mut app, 3.0, 4.0);
    assert!(
        app.ui_state.retained_measurements.is_empty(),
        "P2PMS must not auto-complete"
    );

    drop(app.update(Message::CanvasEvent(CanvasEvent::DoubleClicked {
        world_x: 3.0,
        world_y: 4.0,
        screen_x: 0.0,
        screen_y: 0.0,
    })));
    assert_eq!(app.ui_state.retained_measurements.len(), 1);
    let m = &app.ui_state.retained_measurements[0];
    assert_eq!(m.mode, MeasureMode::P2pms);
    assert!(
        (m.length_mm - 7.0).abs() < 1e-9,
        "chained 3 + 4, got {}",
        m.length_mm
    );

    // Clear empties the canvas.
    drop(app.update(Message::Ui(UiMsg::ClearMeasurements)));
    assert!(app.ui_state.retained_measurements.is_empty());
    assert!(
        app.interaction_state
            .pcb_canvas
            .measure_mirror
            .borrow()
            .0
            .is_empty()
    );
}

#[test]
fn test_measure_cycles_back_off() {
    let mut app = open_board();
    drop(app.update(Message::Ui(UiMsg::ToggleMeasure)));
    drop(app.update(Message::Ui(UiMsg::ToggleMeasure)));
    drop(app.update(Message::Ui(UiMsg::ToggleMeasure)));
    assert_eq!(app.ui_state.measure_mode, None, "third toggle disarms");
    // Clicks while disarmed edit normally (no measurement recorded).
    click(&mut app, 1.0, 1.0);
    assert!(app.ui_state.measure_points.is_empty());
    assert!(app.ui_state.retained_measurements.is_empty());
}
