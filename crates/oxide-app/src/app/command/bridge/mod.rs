//! The app's single id→[`Message`] bridge.
//!
//! [`core_to_message`] turns a stable `AppCommandId` (the id a profile
//! TOML binds a key to) into the app's namespaced [`Message`] tree
//! (ADR-0001 D3). It is not keymap-specific — menus, the command
//! palette, and a future CLI all route a command id through here on
//! their way to `update`.

use crate::keymap::AppCommandId;

use super::super::*;

/// Resolve a command for DISPATCH, reporting when it cannot be resolved.
///
/// Maps a stable command id onto the app's namespaced [`Message`] tree.
/// Commands without a live dispatch arm return `None`, and
/// [`log_unmapped`] says so — naming the id and which of the two
/// failure modes it hit — so an invocation can no longer vanish without
/// a trace. 51 catalog ids are in that state, every one of them bound to
/// a trigger in a shipped profile; the set is pinned by
/// `tests::UNMAPPED_CATALOG_IDS` and may only shrink.
///
/// Use [`is_dispatchable`] instead when you are merely *asking* whether a
/// command resolves. #619: the palette filtered its rows through this
/// function, so building the palette view emitted one warning per
/// unmapped id — 2432 records in a single session, against a 200-entry
/// ring buffer, which evicted every real diagnostic before anyone could
/// read it. The message was also false on that path: nothing had been
/// invoked.
pub(crate) fn core_to_message(command: &AppCommandId) -> Option<Message> {
    let resolved = resolve(command);
    if resolved.is_none() {
        log_unmapped(command);
    }
    resolved
}

/// Does this command resolve to a message? Silent — no diagnostics.
///
/// The counterpart to [`core_to_message`] for callers that are asking a
/// question rather than dispatching. A query must not narrate.
pub(crate) fn is_dispatchable(command: &AppCommandId) -> bool {
    resolve(command).is_some()
}

/// The resolution itself. Pure: no logging, no side effects, so both
/// entry points above are built from one table and cannot drift.
pub(crate) fn resolve(command: &AppCommandId) -> Option<Message> {
    use crate::library::editor::footprint::state::EditorMode;

    let message = match command.as_str() {
        "annotate_schematic" => Message::Annotate(AnnotateMsg::OpenDialog),
        "annotate_schematic_quietly" => {
            Message::Annotate(AnnotateMsg::Run(oxide_engine::AnnotateMode::Incremental))
        }
        // No originating window: this Esc was invoked as a command, not
        // typed. `None` resolves as a main-window Esc (#547).
        "cancel_current_tool" => Message::EscapePressed { window: None },
        "center_view_at_cursor"
        | "center_on_cursor"
        | "show_all_design_objects"
        | "zoom_to_all_objects"
        | "zoom_to_fit" => Message::CanvasEvent(CanvasEvent::FitAll),
        "copy" => Message::Edit(EditMsg::Copy),
        "cycle_selection_mode" => Message::CycleSelectionMode,
        "cycle_snap_grid_forward" | "open_grid_picker" => Message::Ui(UiMsg::GridPickerOpen),
        "cycle_unit" => Message::Ui(UiMsg::UnitCycled),
        "cycle_wire_bus_graphic_mode" => Message::Tool(ToolMessage::CycleDrawMode),
        "cut" => Message::Edit(EditMsg::Cut),
        "delete_selection" | "remove_last_vertex" => Message::Edit(EditMsg::DeleteSelected),
        // Break the wire under the cursor (Altium E key). No-op when no
        // PCB is active or no segment is under the cursor.
        "break_wire" => Message::Edit(EditMsg::BreakWire),
        "draw_graphic_line" => Message::Tool(ToolMessage::SelectTool(Tool::Line)),
        "duplicate" => Message::Edit(EditMsg::Duplicate),
        // Docking the Properties panel IS how this app shows the
        // selection's properties: the status bar's
        // `OpenPropertiesForSelection` and the canvas context menu's
        // "Properties..." row both send this same message.
        "edit_selected_object_properties" => Message::Menu(MenuMessage::OpenPropertiesPanel),
        "find" | "find_text" => Message::Overlay(OverlayMsg::OpenFind),
        "find_and_replace" => Message::Overlay(OverlayMsg::OpenReplace),
        "footprint_mode_pads" => Message::FootprintModeShortcut(EditorMode::Normal),
        "footprint_mode_sketch" => Message::FootprintModeShortcut(EditorMode::Sketch),
        "footprint_mode_view_3d" => Message::FootprintModeShortcut(EditorMode::View3d),
        "force_annotate_all_schematics" => Message::Annotate(AnnotateMsg::Run(
            oxide_engine::AnnotateMode::ResetAndRenumber,
        )),
        // Visual-flip semantics (preserved from the pre-keymap hardcoded map):
        // the `X` key = a horizontal (left-right) flip = internal MirrorSelectedY,
        // and `Y` = vertical (top-bottom) flip = MirrorSelectedX. The presets
        // bind physical `X`->mirror_x / `Y`->mirror_y, so the command id names
        // the KEY, and the arm names the AXIS it flips — hence the cross.
        "mirror_x" => Message::Edit(EditMsg::MirrorSelectedY),
        "mirror_y" => Message::Edit(EditMsg::MirrorSelectedX),
        "open_components_panel" | "place_symbol" => {
            Message::Tool(ToolMessage::SelectTool(Tool::Component))
        }
        "new_document" => Message::Menu(MenuMessage::NewProject),
        "open_command_palette" => Message::CommandPalette(CommandPaletteMsg::Open),
        "open_document" => Message::Menu(MenuMessage::OpenProject),
        "open_grid_properties" => Message::GridProperties(GridPropertiesMsg::Open),
        "open_net_color_palette" => Message::NetColor(NetColorMsg::Open),
        // One dialog, two ids. `PrefNav` has no schematic page —
        // Appearance / Keyboard / Erc / LibraryDistributors /
        // ComponentClasses — and the open handler picks no page, so
        // both ids land on whichever page was last visited. The label
        // "Open schematic preferences" therefore over-promises; the
        // dialog it opens is the only preferences dialog there is.
        "open_preferences" | "open_schematic_preferences" => {
            Message::Preferences(PreferencesMsg::Open)
        }
        "paste" => Message::Edit(EditMsg::Paste),
        "paste_special" | "smart_paste" => Message::Edit(EditMsg::SmartPaste),
        "place_bus" => Message::Tool(ToolMessage::SelectTool(Tool::Bus)),
        "place_local_net_label" | "place_net_label" => {
            Message::Tool(ToolMessage::SelectTool(Tool::Label))
        }
        "place_no_connect" => Message::Tool(ToolMessage::SelectTool(Tool::NoConnect)),
        "place_text" => Message::Tool(ToolMessage::SelectTool(Tool::Text)),
        "place_text_string" => Message::Tool(ToolMessage::SelectTool(Tool::Text)),
        // Phase 2.3 — Altium `P V` Place Via: arms the canvas via tool
        // through the existing menu handler.
        "place_via" => Message::Menu(MenuMessage::PlacePcbVia),
        // Phase 2A — Altium `D R` Design Rules & Constraints: opens the
        // wide centered 1040×680 Rules Matrix modal (`rules_modal.rs`).
        "open_rules_wizard" => Message::Menu(MenuMessage::OpenRulesPanel),
        // Phase 2A — Altium `Ctrl+Alt+2` / `Ctrl+Alt+3` switch the PCB
        // design space explicitly between 2D and 3D Layout Mode (never
        // flythrough auto-orbit).
        "view_layout_2d" => Message::Ui(UiMsg::SetPcbViewMode3d(false)),
        "view_layout_3d" => Message::Ui(UiMsg::SetPcbViewMode3d(true)),
        "place_wire" => Message::Tool(ToolMessage::SelectTool(Tool::Wire)),
        "place_wire_to_bus_entry" => Message::Tool(ToolMessage::SelectTool(Tool::BusEntry)),
        "placement_accept" => Message::LassoCommit,
        "placement_properties" => Message::Tool(ToolMessage::PrePlacementTab),
        "print" => Message::PrintPreview(PrintPreviewMsg::Requested),
        "redo" => Message::Edit(EditMsg::Redo),
        // Phase 2 — Altium `PCB:Zoom » Refresh/Redraw` (End). The arm
        // invalidates every render cache on both canvases, so the next
        // frame repaints all visible layers from scratch.
        "refresh_view" => Message::Ui(UiMsg::Redraw),
        // `ExportBom`, NOT `GenerateBom`. The latter is the stub behind
        // the greyed-out "Generate BOM" menu row — it logs "Generate BOM
        // is v0.8 scope" and returns `Task::none()`. `ExportBom` reaches
        // `handle_bom_preview_open`, which is the BOM this app actually
        // has.
        "report_manager_bom" => Message::Menu(MenuMessage::ExportBom),
        "reset_schematic_designators" => Message::Annotate(AnnotateMsg::OpenResetConfirm),
        "rotate_clockwise" | "rotate_counterclockwise" => Message::Edit(EditMsg::RotateSelected),
        "run_erc" => Message::Erc(ErcMsg::Run),
        "run_drc" => Message::Menu(MenuMessage::RunDrc),
        "run_simulation" => Message::Menu(MenuMessage::RunSimulation),
        // P19 — interactive length tuning + differential-pair routing
        // (catalog ids reach the existing menu handlers).
        "start_length_tuning" => Message::Menu(MenuMessage::RouteLengthTuning),
        "route_diff_pair" => Message::Menu(MenuMessage::RouteDiffPair),
        // P20 — teardrop generation + via-type picker.
        "route_teardrops" => Message::Menu(MenuMessage::RouteTeardrops),
        "cycle_via_type" => Message::Menu(MenuMessage::CycleViaType),
        "update_pcb_from_schematic" => Message::Menu(MenuMessage::UpdatePcbFromSchematic),
        "save_document" => Message::File(FileMsg::Save),
        "save_document_as" => Message::Menu(MenuMessage::SaveAs),
        "select_all" => Message::Selection(selection_request::SelectionRequest::SelectAll),
        // Phase 2 — Altium `PCB:SelectNext » Select overlapped`
        // (Shift+Tab): cycle the overlap stack at the last click's
        // world position. See the SelectionRequest variant's docs.
        "select_overlapped" => {
            Message::Selection(selection_request::SelectionRequest::SelectOverlapped)
        }
        // J4 — Altium Shift+F Find Similar Objects over the active sheet.
        "find_similar_objects" => {
            Message::Selection(selection_request::SelectionRequest::FindSimilar)
        }
        // J4 — cycle through stored selection-memory slots (Ctrl+1..8 /
        // Alt+1..8 remain the direct per-slot store/recall chords).
        "selection_memory" => {
            Message::Selection(selection_request::SelectionRequest::CycleSelectionMemory)
        }
        // J5 — Altium net highlight (backtick), related-object highlight,
        // clear highlight, stepping through the highlighted net, and
        // Tools » Cross Select Mode (Ctrl+Shift+X). All six are catalog
        // ids with real `SelectionRequest` handlers.
        "highlight_net_under_cursor" => {
            Message::Selection(selection_request::SelectionRequest::HighlightNetUnderCursor)
        }
        "highlight_related_net_objects" => {
            Message::Selection(selection_request::SelectionRequest::HighlightRelatedNetObjects)
        }
        "clear_net_highlighting" => {
            Message::Selection(selection_request::SelectionRequest::ClearNetHighlight)
        }
        "next_highlighted_net_item" => {
            Message::Selection(selection_request::SelectionRequest::NextHighlightedNetItem)
        }
        "previous_highlighted_net_item" => {
            Message::Selection(selection_request::SelectionRequest::PreviousHighlightedNetItem)
        }
        "toggle_cross_select_mode" => {
            Message::Selection(selection_request::SelectionRequest::ToggleCrossSelectMode)
        }
        // H2H-PLAN Phase A2 — Altium `PCB:SelectionFilter`. The Active
        // Bar's Filter dropdown (canvas/input/pointer.rs arms the same
        // message) is this app's selection-filter surface.
        "selection_filter" => Message::ActiveBar(crate::active_bar::ActiveBarMsg::ToggleMenu(
            crate::active_bar::ActiveBarMenu::Filter,
        )),
        // M key (Altium): start a move-drag on the current selection. ArmDrag
        // arms the drag so the next click commits the move regardless of whether
        // it lands on an already-selected item — the Active Bar "Drag" path.
        "move_object" => Message::Selection(selection_request::SelectionRequest::ArmDrag),
        "show_current_command_hotkeys" | "show_current_command_shortcuts" => {
            Message::Menu(MenuMessage::OpenKeyboardShortcuts)
        }
        "toggle_visible_grid" => Message::Ui(UiMsg::GridToggle),
        // OrCAD X 26.1 P2P measurement (H2H-PLAN C11): cycles
        // off -> P2PSS -> P2PMS -> off; Ctrl+M bound in both profiles.
        "measure_distance" => Message::Ui(UiMsg::ToggleMeasure),
        // OrCAD X 26.1 layer cycling + last-visibility recall (C6).
        "cycle_layer_forward" => Message::Ui(UiMsg::CycleLayerForward),
        "cycle_layer_backward" => Message::Ui(UiMsg::CycleLayerBackward),
        "recall_last_layer_visibility" => Message::Ui(UiMsg::RecallLastLayerVisibility),
        "toggle_auto_focus" => Message::Overlay(OverlayMsg::ToggleAutoFocus),
        "toggle_electrical_grid" => Message::Ui(UiMsg::CycleHotspotSnap),
        // ── S1 (seamless-UX plan) — Altium display/placement chords ──
        // Each id is bound in `altium.toml`; the coverage ratchet
        // (docs/keymap-gap-table.md §1) tracks them. Arms dispatch the
        // UiMsg variants declared in `contracts/messages.rs`.
        "toggle_negative_view" => Message::Ui(UiMsg::ToggleNegativeView),
        "toggle_translucent" => Message::Ui(UiMsg::ToggleTranslucent),
        "view_back" => Message::Ui(UiMsg::ViewBack),
        "zoom_400" => Message::Ui(UiMsg::ZoomPercent(4.0)),
        "go_relative_origin" => Message::Ui(UiMsg::GoRelativeOrigin),
        "toggle_maximize_editor" => Message::Ui(UiMsg::ToggleMaximizeEditor),
        "snap_off_toggle" => Message::Ui(UiMsg::SnapOffToggle),
        "clear_selection_filter" => Message::Ui(UiMsg::ClearSelectionFilter),
        "nudge_selection_up" => Message::Ui(UiMsg::Nudge(NudgeDirection::Up)),
        "nudge_selection_down" => Message::Ui(UiMsg::Nudge(NudgeDirection::Down)),
        "nudge_selection_left" => Message::Ui(UiMsg::Nudge(NudgeDirection::Left)),
        "nudge_selection_right" => Message::Ui(UiMsg::Nudge(NudgeDirection::Right)),
        "convert_to_polygon" => Message::Ui(UiMsg::ConvertToPolygon),
        "convert_to_cutout" => Message::Ui(UiMsg::ConvertToCutout),
        "gloss_routes" => Message::Ui(UiMsg::GlossRoutes),
        "paste_onto_layer" => Message::Ui(UiMsg::PasteOntoLayer),
        "toggle_merge_parallel" => Message::Ui(UiMsg::ToggleMergeParallel),
        // Phase 2 — Altium `PCB:AlignComponents` ("Align…"). The
        // app-level dialog: pick one horizontal + one vertical op,
        // Confirm applies both under a single undo snapshot (the
        // footprint editor's modal contract, honoured app-wide).
        "align_components" => Message::Ui(UiMsg::OpenAlignDialog),
        "cycle_conflict_resolution" => Message::Ui(UiMsg::CycleConflictResolution),
        // `Shift+W` cycles the routing Width chip — the same cycle the
        // Active Bar's chip button drives (Phase 4.2).
        "cycle_favorite_width" => {
            Message::ActiveBar(crate::active_bar::ActiveBarMsg::CycleRoutingWidth)
        }
        "cycle_diffpair_gap" => Message::Ui(UiMsg::CycleDiffpairGap),
        // `K` — Set Layers OFF: the View Configuration panel hosts the
        // layer visibility/colour surface (AD24–26 Design-DNA parity).
        "layers_off_dialog" => {
            Message::Overlay(OverlayMsg::OpenPanel(crate::panels::PanelKind::ViewConfig))
        }
        // S4.5 — OrCAD/Altium `Manage Bends`: the Layer Stack panel
        // lists the board's flex substacks with their IPC-2223 bend
        // parameters (H2H-PLAN B3); `oxide_renderer::rigid_flex`
        // carries the fold-mesh engine the 3D viewport will consume.
        "manage_bends" => {
            Message::Overlay(OverlayMsg::OpenPanel(crate::panels::PanelKind::LayerStack))
        }
        // ── S1.2 — placement/routing-state chords ──
        "cycle_via_size_source" => Message::Ui(UiMsg::CycleViaSizeSource),
        "cycle_diffpair_trace" => Message::Ui(UiMsg::CycleDiffpairTrace),
        "cycle_routing_connection" => Message::Ui(UiMsg::CycleRoutingConnection),
        "switch_cursor_pad_track" => Message::Ui(UiMsg::SwitchCursorPadTrack),
        // 1 mil = 0.025 mm fine, 10 mil = 0.254 mm coarse (AD's
        // `,`/`.`/`Shift+,`/`Shift+.` arc-radius increments).
        "arc_radius_decrease" => Message::Ui(UiMsg::AdjustArcRadius(-0.025)),
        "arc_radius_increase" => Message::Ui(UiMsg::AdjustArcRadius(0.025)),
        "arc_radius_decrease_coarse" => Message::Ui(UiMsg::AdjustArcRadius(-0.254)),
        "arc_radius_increase_coarse" => Message::Ui(UiMsg::AdjustArcRadius(0.254)),
        "toggle_sheet_entry_io_type" => Message::Ui(UiMsg::ToggleSheetEntryIoType),
        "reverse_sheet_entry_order" => Message::Ui(UiMsg::ReverseSheetEntryOrder),
        // `/` — fanout via at the cursor: the existing BGA-fanout
        // handler already walks candidate offsets around the cursor's
        // footprint and commits fanout segments + vias.
        "place_fanout_via" => Message::Menu(MenuMessage::RouteFanoutBga),
        "undo" => Message::Edit(EditMsg::Undo),
        // ── Phase 2 — Altium `PCB:Zoom` family ──────────────────────
        // `Zoom In`/`Zoom Out` (PgUp/PgDn) ride the View-menu handler,
        // which arms the active canvas through `Camera::zoom_at` — the
        // cursor-centred zoom contract holds on both paths.
        "zoom_in_at_cursor" => Message::Menu(MenuMessage::ZoomIn),
        "zoom_out_at_cursor" => Message::Menu(MenuMessage::ZoomOut),
        // `Fit Selected` — fit the camera to the selection's bounding
        // box (the Find Similar dialog's Zoom Matching contract,
        // promoted to a command).
        "zoom_to_selection_area" => Message::Ui(UiMsg::ZoomToSelection),
        // BRIDGE_ARMS_END — `tests::match_block` scans for command-id
        // literals up to this marker and no further. Everything below is
        // fallthrough machinery whose own string literals must not be
        // mistaken for bridge arms. Move the marker, not the anchor.
        //
        // The schematic Active Bar's 59 actions are a table, not 59 arms
        // here — see `super::active_bar`. Consulted before giving up, so
        // adding an Active Bar command means adding one table row.
        id => Message::ActiveBar(crate::active_bar::ActiveBarMsg::Action(
            super::active_bar::action_for_id(id)?,
        )),
    };
    Some(message)
}

/// Report an id that reached the bridge and found no arm.
///
/// Lives here, not at a call site, so every consumer of the registry
/// inherits it — the keyboard today, and the menu bar, command palette
/// and CLI as they are rewired onto `dispatch_command` (#367, #366).
///
/// The two failure modes want different words because they need
/// different fixes:
/// - a real catalog id with no arm — the binding is advertised in the
///   Keyboard Shortcuts pane and does nothing. 52 ids are in this state;
///   see `tests::UNMAPPED_CATALOG_IDS`.
/// - an id that is in no catalog at all — almost always a typo in a
///   user-edited keymap TOML, which `keymap::profile` accepts without
///   ever validating against the catalog.
///
/// Deliberately `log_warning`, not `log_error`: neither case loses data
/// or leaves the app wrong, and neither is actionable mid-edit.
fn log_unmapped(command: &AppCommandId) {
    let id = command.as_str();
    if crate::keymap::metadata_for(command).is_some() {
        crate::diagnostics::log_warning(format!(
            "command '{id}' is a catalog command with no dispatch arm yet — \
             invoking it did nothing"
        ));
    } else {
        crate::diagnostics::log_warning(format!(
            "command '{id}' is not in the command catalog — check the id in \
             your keyboard-shortcuts profile"
        ));
    }
}

#[cfg(test)]
mod tests;
