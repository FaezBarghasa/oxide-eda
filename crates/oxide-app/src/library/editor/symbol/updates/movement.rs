//! Symbol editor — move / drag update logic (coalesced undo per gesture).

use super::{SymEditor, begin_drag_if_needed, graphic_handle_msg_to_state, mark_dirty};
use crate::library::messages::SymbolEditorMsg;

pub(super) fn apply_symbol_move(editor: &mut SymEditor, msg: SymbolEditorMsg) {
    use crate::library::editor::symbol::state::SymbolSelection;
    begin_drag_if_needed(editor);
    match msg {
        SymbolEditorMsg::MoveSelected { x, y } => {
            let selected = editor.selected.clone();
            // v0.16 — object snap (Altium "Snap To Object" parity): when
            // any snap target is enabled, the move anchor snaps to the
            // nearest enabled feature within the snap radius.
            let (x, y) = crate::library::editor::symbol::state::snap_anchor_to_targets(
                editor.primitive(),
                editor.snap_targets,
                x,
                y,
            );
            crate::library::editor::symbol::state::move_selected(
                editor.primitive_mut(),
                selected,
                x,
                y,
            );
        }
        SymbolEditorMsg::MoveAll { dx, dy } => match &editor.selected {
            Some(SymbolSelection::Multiple {
                pin_indices,
                graphic_indices,
            }) => {
                let pins = pin_indices.clone();
                let graphics = graphic_indices.clone();
                crate::library::editor::symbol::state::move_multiple(
                    editor.primitive_mut(),
                    &pins,
                    &graphics,
                    dx,
                    dy,
                );
            }
            _ => {
                crate::library::editor::symbol::state::move_all(editor.primitive_mut(), dx, dy);
            }
        },
        SymbolEditorMsg::MoveGraphicHandle { idx, handle, x, y } => {
            let h = graphic_handle_msg_to_state(handle);
            crate::library::editor::symbol::state::move_graphic_handle(
                editor.primitive_mut(),
                idx,
                h,
                x,
                y,
            );
        }
        _ => {}
    }
    mark_dirty(editor);
}
