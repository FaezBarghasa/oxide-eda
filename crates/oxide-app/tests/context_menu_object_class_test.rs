//! Phase 4.3 — per-object-class canvas context menus (Altium mirrors
//! its context menu per object class: track / via / footprint / net).
//!
//! Tests: the right-click hit-test classifies the object under the
//! cursor, the menu leads with that class's actions, empty space keeps
//! the generic menu, and the PCB delete path removes the selected
//! primitive through its own `PcbCommand`.

use iced_test::simulator;
use oxide_app::app::{ContextMenuMsg, FileMsg, Message, Oxide};
use oxide_types::format::SnxPcb;

fn win_id(app: &Oxide) -> iced::window::Id {
    app.ui_state
        .main_window_id
        .unwrap_or_else(iced::window::Id::unique)
}

fn pcb_app() -> Oxide {
    let (mut app, _) = Oxide::new();
    let path = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .join("fixtures/verifiable/real_analog_synth_2layer.snxpcb");
    let content = std::fs::read_to_string(&path).expect("read PCB fixture");
    let snx = SnxPcb::parse(&content).expect("parse PCB fixture");
    drop(app.update(Message::File(FileMsg::PcbOpenFinished {
        path,
        title: "real_analog_synth_2layer".to_string(),
        result: Ok(Box::new(snx.board)),
    })));
    app
}

/// Right-click at world `(wx, wy)` through the real dispatch path.
fn right_click(app: &mut Oxide, wx: f64, wy: f64) {
    drop(app.update(Message::ContextMenu(ContextMenuMsg::Show(
        100.0, 100.0, wx, wy,
    ))));
}

#[test]
fn right_click_on_a_via_classifies_the_via_and_offers_delete() {
    let mut app = pcb_app();
    let (vx, vy) = {
        let board = app.active_pcb().expect("active PCB");
        let via = board.vias.first().expect("fixture carries a via");
        (via.position.x, via.position.y)
    };
    right_click(&mut app, vx, vy);
    assert_eq!(
        app.interaction_state
            .context_menu
            .as_ref()
            .and_then(|m| m.object_class),
        Some(oxide_engine::SelectedPcbKind::Via),
        "right-click on a via must classify the Via object class"
    );
    let mut ui = simulator(app.view(win_id(&app)));
    assert!(
        ui.find("Delete").is_ok(),
        "the via context menu must offer Delete"
    );
}

#[test]
fn right_click_on_a_footprint_classifies_it_and_offers_rotate() {
    let mut app = pcb_app();
    let (fx, fy) = {
        let board = app.active_pcb().expect("active PCB");
        let fp = board
            .footprints
            .first()
            .expect("fixture carries a footprint");
        (fp.position.x, fp.position.y)
    };
    right_click(&mut app, fx, fy);
    let kind = app
        .interaction_state
        .context_menu
        .as_ref()
        .and_then(|m| m.object_class);
    assert!(
        matches!(kind, Some(oxide_engine::SelectedPcbKind::Footprint)),
        "right-click on a footprint must classify the Footprint class, got {kind:?}"
    );
    let mut ui = simulator(app.view(win_id(&app)));
    assert!(
        ui.find("Rotate 90°").is_ok(),
        "the footprint context menu must offer Rotate 90°"
    );
}

#[test]
fn right_click_on_empty_space_keeps_the_generic_menu() {
    let mut app = pcb_app();
    // A world point far from every primitive.
    right_click(&mut app, -500.0, -500.0);
    assert_eq!(
        app.interaction_state
            .context_menu
            .as_ref()
            .and_then(|m| m.object_class),
        None,
        "empty space must not classify an object class"
    );
    let mut ui = simulator(app.view(win_id(&app)));
    assert!(
        ui.find("Rotate 90°").is_err(),
        "the generic (empty-space) menu carries no object actions"
    );
    // The generic entries still render.
    assert!(
        ui.find("Find Similar Objects...").is_ok(),
        "the generic menu keeps its Find Similar entry"
    );
}

#[test]
fn delete_action_removes_the_selected_pcb_primitive() {
    let mut app = pcb_app();
    // Select the first footprint through the engine, then delete it
    // through the context-menu Delete action path.
    let fp_uuid = {
        let engine = app.active_pcb_engine().expect("pcb engine");
        let fp = engine.board().footprints.first().expect("footprint");
        fp.uuid
    };
    let before = app.active_pcb().map(|b| b.footprints.len()).unwrap_or(0);
    // Populate the engine selection with the footprint.
    {
        let engine = app.active_pcb_engine_mut().expect("pcb engine");
        engine
            .selected_items_mut()
            .push(oxide_engine::SelectedPcbItem {
                uuid: fp_uuid,
                kind: oxide_engine::SelectedPcbKind::Footprint,
                name: Some("U1".to_string()),
            });
    }
    drop(app.update(Message::ContextMenu(ContextMenuMsg::Action(
        oxide_app::app::ContextAction::Delete,
    ))));
    let after = app.active_pcb().map(|b| b.footprints.len()).unwrap_or(0);
    assert_eq!(
        after,
        before.saturating_sub(1),
        "Delete must remove the selected footprint from the board"
    );
}
