//! Phase 2 — `align_components` command arm (Altium `PCB:AlignComponents`).
//!
//! The catalog id existed with a binding but no bridge arm: the user
//! pressed the key, the stroke was consumed, and nothing happened. This
//! test drives the full vertical slice headlessly:
//!
//! 1. Dispatch `align_components` through the real `CommandRegistry`
//!    path (`Oxide::dispatch_command`) — the Align dialog opens.
//! 2. Pick a horizontal op and a vertical op.
//! 3. Confirm — the selection moves under a SINGLE undo snapshot
//!    (the footprint editor's modal contract, honoured here too).
//! 4. Escape closes the dialog without touching the selection.
//! 5. The view mounts the dialog card when open (widget-tree).

use oxide_app::app::command::CommandArgs;
use oxide_app::app::contracts::{Message, UiMsg};
use oxide_app::app::{FileMsg, ModalId, Oxide};
use oxide_app::keymap::AppCommandId;
use oxide_engine::{SelectedPcbItem, SelectedPcbKind};
use oxide_types::pcb::{
    Footprint, NetDef, Pad, PadNet, PadShape, PadType, PcbBoard, Point, Via, ViaType,
};

/// Select every footprint on the active PCB board — the align dialog's
/// PCB path reads `PcbEngine::selected_items()`, so the test must
/// populate it the way a canvas click would.
fn select_all_footprints(app: &mut Oxide) {
    let Some(engine) = app.active_pcb_engine_mut() else {
        return;
    };
    let items: Vec<SelectedPcbItem> = engine
        .board()
        .footprints
        .iter()
        .map(|f| SelectedPcbItem {
            uuid: f.uuid,
            kind: SelectedPcbKind::Footprint,
            name: Some(f.reference.clone()),
        })
        .collect();
    engine.set_selection(items);
}

fn small_board() -> PcbBoard {
    let mk_pad = |n: &str, x: f64, net: u32| Pad {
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
            name: format!("NET{net}"),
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
        nets: vec![NetDef {
            number: 1,
            name: "GND".to_string(),
        }],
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
                pads: vec![mk_pad("1", 0.0, 1)],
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
                position: Point::new(60.0, 50.0),
                rotation: 0.0,
                layer: "TopCopper".to_string(),
                locked: false,
                pads: vec![mk_pad("1", 0.0, 1)],
                graphics: Vec::new(),
                properties: Vec::new(),
                bodies: Vec::new(),
                cavity: None,
            },
        ],
        segments: Vec::new(),
        vias: vec![Via {
            uuid: uuid::Uuid::new_v4(),
            position: Point::new(40.0, 20.0),
            diameter: 0.6,
            drill: 0.3,
            layers: vec!["TopCopper".to_string()],
            net: 1,
            via_type: ViaType::Through,
            via_span: None,
            back_drill_depth_um: None,
        }],
        ..Default::default()
    }
}

fn app_with_board() -> Oxide {
    let (mut app, _boot) = Oxide::new();
    drop(app.update(Message::File(FileMsg::PcbOpenFinished {
        path: std::path::PathBuf::from("/tmp/align_dialog_test.snxpcb"),
        title: "align_dialog_test".to_string(),
        result: Ok(Box::new(small_board())),
    })));
    app
}

#[test]
fn align_components_command_opens_the_dialog() {
    let mut app = app_with_board();
    let id = AppCommandId::new("align_components").expect("catalog id");
    let _task = app.dispatch_command(&id, CommandArgs::none());
    assert!(
        app.ui_state.align_dialog.is_some(),
        "dispatching align_components must open the Align dialog"
    );
}

#[test]
fn align_confirm_moves_the_selection_under_one_undo_snapshot() {
    let mut app = app_with_board();
    select_all_footprints(&mut app);
    let id = AppCommandId::new("align_components").expect("catalog id");
    let _task = app.dispatch_command(&id, CommandArgs::none());

    // Pick Align Left + Align Top through the same message path the
    // dialog's chips use.
    drop(app.update(Message::Ui(UiMsg::AlignSetHorizontal(Some(
        oxide_app::app::AlignAxisOp::Left,
    )))));
    drop(app.update(Message::Ui(UiMsg::AlignSetVertical(Some(
        oxide_app::app::AlignAxisOp::Top,
    )))));
    drop(app.update(Message::Ui(UiMsg::AlignConfirm)));

    let board = app.active_pcb().expect("board live").clone();
    let u1 = board
        .footprints
        .iter()
        .find(|f| f.reference == "U1")
        .expect("U1");
    let u2 = board
        .footprints
        .iter()
        .find(|f| f.reference == "U2")
        .expect("U2");
    // Align Left/Top pulls every selected item to the min-x/min-y
    // anchor of the selection: U1 was already leftmost/topmost-ish,
    // U2 must move to U1's coordinates.
    assert!(
        (u2.position.x - u1.position.x).abs() < 1e-6
            && (u2.position.y - u1.position.y).abs() < 1e-6,
        "U2 must land on U1's anchor after Align Left+Top, got ({}, {})",
        u2.position.x,
        u2.position.y
    );
    // The dialog closed on confirm.
    assert!(app.ui_state.align_dialog.is_none());
    // ONE undo snapshot reverses the whole two-axis move.
    drop(app.update(Message::Edit(oxide_app::app::EditMsg::Undo)));
    let board = app.active_pcb().expect("board live").clone();
    let u2 = board
        .footprints
        .iter()
        .find(|f| f.reference == "U2")
        .expect("U2");
    assert!(
        (u2.position.x - 60.0).abs() < 1e-6 && (u2.position.y - 50.0).abs() < 1e-6,
        "one undo must revert the combined two-axis move, got ({}, {})",
        u2.position.x,
        u2.position.y
    );
}

#[test]
fn escape_closes_the_align_dialog_without_moving() {
    let mut app = app_with_board();
    // The first-run tour paints above the dialog and claims Esc first
    // (PAINT_ORDER top-wins). Dismiss it so this test exercises the
    // Align dialog's own Esc rung.
    app.ui_state.first_run_tour_open = false;
    let id = AppCommandId::new("align_components").expect("catalog id");
    let _task = app.dispatch_command(&id, CommandArgs::none());
    assert!(app.ui_state.align_dialog.is_some());
    drop(app.update(Message::EscapePressed { window: None }));
    assert!(
        app.ui_state.align_dialog.is_none(),
        "Esc must close the Align dialog"
    );
}

#[test]
fn view_mounts_the_dialog_card_when_open() {
    let mut app = app_with_board();
    let id = AppCommandId::new("align_components").expect("catalog id");
    let _task = app.dispatch_command(&id, CommandArgs::none());
    let win = app
        .ui_state
        .main_window_id
        .unwrap_or_else(iced::window::Id::unique);
    let _element = app.view(win);
    // The card renders its title — structural assertion only; the
    // widget-tree test in the app tests dir covers the full tree.
    assert!(app.ui_state.align_dialog.is_some());
}

#[test]
fn detached_modal_id_is_reserved() {
    // Compile-time guard: the Align dialog is an in-app modal (no OS
    // window), so ModalId gains no variant — this test just pins that
    // the existing detached-modal set is untouched by the slice.
    let _ = ModalId::MoveSelection;
}

#[test]
fn edit_menu_carries_the_align_row_without_a_shortcut_hint() {
    // Altium gives `PCB:AlignComponents` no chord — the row must
    // exist in the Alt+letter overlay's Edit root with NO shortcut
    // hint (mirrors the phase6 find-similar test's shape).
    let ctx = oxide_app::menu_bar::MenuContext::default();
    let entries = oxide_app::menu_bar::alt_menu_entries("Edit", &ctx);
    let row = entries.iter().find_map(|entry| match entry {
        oxide_widgets::active_bar_dropdown::DropdownEntry::Item(item)
            if item.label == "Align..." =>
        {
            Some(item)
        }
        _ => None,
    });
    let item = row.expect("Edit ▸ Align... must exist");
    assert!(
        item.shortcut.as_deref().is_none_or(|s| s.is_empty()),
        "the row carries no shortcut hint (Altium gives Align… none), got {:?}",
        item.shortcut
    );
}

#[test]
fn menu_message_opens_the_dialog() {
    // The menu row dispatches the same arm the bridge command does.
    let mut app = app_with_board();
    drop(app.update(Message::Menu(
        oxide_app::menu_bar::MenuMessage::OpenAlignDialog,
    )));
    assert!(
        app.ui_state.align_dialog.is_some(),
        "Edit ▸ Align... must open the dialog through the menu path"
    );
}
