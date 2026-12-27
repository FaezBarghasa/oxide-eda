#[derive(Debug, Clone)]
pub enum SelectionRequest {
    SelectAll,
    StoreSlot {
        slot: usize,
    },
    RecallSlot {
        slot: usize,
    },
    HitAt {
        world_x: f64,
        world_y: f64,
    },
    BoxSelect {
        x1: f64,
        y1: f64,
        x2: f64,
        y2: f64,
    },
    /// Click-hit a wire/bus; expand to every wire/bus/junction/label that is
    /// connected to it by shared endpoints (transitive). Labels attached to a
    /// wire anchor are included; symbols are not — only the net geometry.
    SelectConnected {
        world_x: f64,
        world_y: f64,
    },
    /// Start a move-drag on the next click regardless of whether the click
    /// lands on an already-selected item — used for the Active Bar "Drag"
    /// action. Cleared on Escape or after the next click commits.
    ArmDrag,
    /// J4 — Altium `Shift+F` Find Similar Objects: expand the current
    /// selection to every object matching the pivot's properties
    /// (`oxide_types::find_similar`, default criteria).
    FindSimilar,
    /// J4 — `selection_memory` catalog command: cycle the current
    /// selection through the non-empty selection-memory slots (wrapping).
    /// When no slot has been stored yet, stores the current selection
    /// into slot 1. The per-slot Ctrl+1..8 / Alt+1..8 chords remain the
    /// direct store/recall path.
    CycleSelectionMemory,
    /// Phase 2 — Altium `PCB:SelectNext » Select overlapped`
    /// (Shift+Tab): cycle the primary selection to the next item in
    /// the overlap stack at the last click's world position, wrapping
    /// around. The footprint editor carries the same contract
    /// (`last_click_world_mm`); on the PCB canvas the anchor is
    /// `PcbCanvas::last_click_world`. No anchor (or an empty stack)
    /// is a silent no-op — never a panic, never a clear.
    SelectOverlapped,
    /// J5 — Altium net highlight under the cursor (`highlight_net_under_cursor`,
    /// backtick): flood the net under the cursor (or the selected wire) and
    /// paint its wires + junctions in `colors.selection`.
    HighlightNetUnderCursor,
    /// J5 — highlight + select every wire/junction on the same net as the
    /// selected wire (or the wire under the cursor).
    HighlightRelatedNetObjects,
    /// J5 — `clear_net_highlighting`: drop the temporary net highlight.
    ClearNetHighlight,
    /// J5 — `next_highlighted_net_item`: move the selection to the next
    /// wire/junction on the highlighted net, in sheet order (wraps).
    NextHighlightedNetItem,
    /// J5 — `previous_highlighted_net_item`: same, walking backwards.
    PreviousHighlightedNetItem,
    /// J5 — `toggle_cross_select_mode` (Ctrl+Shift+X): flip the
    /// schematic↔PCB selection mirroring flag.
    ToggleCrossSelectMode,
}
