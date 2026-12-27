//! Phase 2 — Select family, first slice: `select_overlapped`
//! (Shift+Tab, Altium `PCB:SelectNext`).
//!
//! The catalog id was bound to a trigger in the shipped Altium profile
//! but had NO bridge arm — the stroke was consumed and nothing
//! happened. The footprint editor already carries the contract
//! (`library/editor/footprint/updates/selection.rs`: cycle the stack
//! of pads under `last_click_world_mm`; no anchor → silent no-op).
//! This pins the PCB-canvas equivalent:
//!
//! 1. A canvas click records the cycle anchor (world position).
//! 2. `select_overlapped` through the real `dispatch_command` path
//!    selects the next item in the overlap stack, wrapping around.
//! 3. No anchor → silent no-op (never panics, never clears).
//! 4. A single-item stack does not move the selection.

use oxide_app::app::command::CommandArgs;
use oxide_app::app::contracts::Message;
use oxide_app::app::{FileMsg, Oxide};
use oxide_app::canvas::CanvasEvent;
use oxide_app::keymap::AppCommandId;
use oxide_types::pcb::{
    Footprint, NetDef, Pad, PadNet, PadShape, PadType, PcbBoard, Point,
};

/// U1 and U2 each carry one pad at the SAME world point (20, 20) —
/// the overlap stack a click there records for Shift+Tab cycling.
/// U3 sits away from the click: its single-item stack must not cycle.
fn overlapping_board() -> PcbBoard {
    let mk_pad = |n: &str, x: f64| Pad {
        uuid: uuid::Uuid::new_v4(),
        number: n.to_string(),
        pad_type: PadType::Smd,
        shape: PadShape::Rect,
        position: Point::new(x, 20.0),
        size: Point::new(0.8, 0.8),
        drill: None,
        layers: vec!["TopCopper".to_string()],
        net: Some(PadNet {
            number: 1,
            name: "GND".to_string(),
        }),
        roundrect_ratio: 0.0,
        testpoint: Default::default(),
    };
    let mk_fp = |reference: &str, pad_x: f64, fp_x: f64| Footprint {
        uuid: uuid::Uuid::new_v4(),
        reference: reference.to_string(),
        value: "DEV".to_string(),
        footprint_id: "SOIC-8".to_string(),
        position: Point::new(fp_x, 20.0),
        rotation: 0.0,
        layer: "TopCopper".to_string(),
        locked: false,
        pads: vec![mk_pad("1", pad_x)],
        graphics: Vec::new(),
        properties: Vec::new(),
        bodies: Vec::new(),
        cavity: None,
    };
    PcbBoard {
        outline: vec![
            Point::new(0.0, 0.0),
            Point::new(100.0, 0.0),
            Point::new(100.0, 80.0),
            Point::new(0.0, 80.0),
        ],
        nets: vec![NetDef {
            number: 1,
            name: "GND".to_string(),
        }],
        footprints: vec![
            mk_fp("U1", 20.0, 20.0),
            mk_fp("U2", 20.0, 20.0),
            mk_fp("U3", 60.0, 60.0),
        ],
        segments: Vec::new(),
        vias: Vec::new(),
        ..Default::default()
    }
}

fn app_with_board() -> Oxide {
    let (mut app, _boot) = Oxide::new();
    drop(app.update(Message::File(FileMsg::PcbOpenFinished {
        path: std::path::PathBuf::from("/tmp/select_overlapped_test.snxpcb"),
        title: "select_overlapped_test".to_string(),
        result: Ok(Box::new(overlapping_board())),
    })));
    app
}

fn click(app: &mut Oxide, x: f64, y: f64) {
    drop(app.update(Message::CanvasEvent(CanvasEvent::Clicked {
        world_x: x,
        world_y: y,
    })));
}

/// Shift+Tab through the real dispatch path: keymap resolve → bridge
/// arm → `SelectionRequest::SelectOverlapped` → handler.
fn shift_tab(app: &mut Oxide) {
    let id = AppCommandId::new("select_overlapped").expect("catalog id");
    drop(app.dispatch_command(&id, CommandArgs::none()));
}

/// The selected item's display name ("U1:1" style) or None.
fn selected_name(app: &Oxide) -> Option<String> {
    let engine = app.active_pcb_engine()?;
    engine
        .selected_items()
        .first()
        .and_then(|item| item.name.clone())
}

#[test]
fn click_records_the_cycle_anchor() {
    let mut app = app_with_board();
    click(&mut app, 20.0, 20.0);
    assert_eq!(
        app.interaction_state.pcb_canvas.last_click_world.get(),
        Some((20.0, 20.0)),
        "a canvas click must record the world position Shift+Tab \
         cycles from (the footprint editor's last_click_world_mm \
         contract)"
    );
}

#[test]
fn select_overlapped_cycles_the_overlap_stack() {
    let mut app = app_with_board();
    click(&mut app, 20.0, 20.0);
    assert_eq!(
        selected_name(&app).as_deref(),
        Some("U1:1"),
        "the click selects the topmost overlapping item"
    );

    // First Shift+Tab → the item underneath (U2).
    shift_tab(&mut app);
    assert_eq!(
        selected_name(&app).as_deref(),
        Some("U2:1"),
        "Shift+Tab must move to the next item in the overlap stack"
    );

    // Second Shift+Tab → wraps around to the top (U1).
    shift_tab(&mut app);
    assert_eq!(
        selected_name(&app).as_deref(),
        Some("U1:1"),
        "the cycle must wrap around the stack"
    );
}

#[test]
fn select_overlapped_without_a_click_is_a_silent_noop() {
    let mut app = app_with_board();
    // No click yet → no anchor → nothing to cycle. Must not panic and
    // must not touch the (empty) selection.
    shift_tab(&mut app);
    assert_eq!(selected_name(&app), None, "no anchor → no selection");
}

#[test]
fn single_item_stack_does_not_move_the_selection() {
    let mut app = app_with_board();
    click(&mut app, 60.0, 20.0);
    assert_eq!(selected_name(&app).as_deref(), Some("U3:1"));

    // U3's pad is alone under the click: cycling wraps onto itself.
    shift_tab(&mut app);
    assert_eq!(
        selected_name(&app).as_deref(),
        Some("U3:1"),
        "a one-item stack cycles onto itself — the selection must not \
         change"
    );
}