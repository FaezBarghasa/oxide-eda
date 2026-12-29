use iced::Task;

use super::super::*;

impl Oxide {
    pub(super) fn dispatch_overlay_message(&mut self, message: OverlayMsg) -> Task<Message> {
        match message {
            OverlayMsg::TogglePanelList => {
                self.ui_state.panel_list_open = !self.ui_state.panel_list_open;
                Task::none()
            }
            OverlayMsg::OpenPanel(kind) => {
                // The generic panel-list entry point. It used to send
                // *every* kind to the right column, so picking a panel
                // whose home is elsewhere — Projects, Signal, ERC —
                // grew a second copy on the right (#641).
                self.ui_state.panel_list_open = false;
                self.show_panel(kind)
            }
            OverlayMsg::OpenFind => self.handle_find_replace_open_requested(false),
            OverlayMsg::OpenReplace => self.handle_find_replace_open_requested(true),
            // Phase 3.1 — in-app file picker (rfd fallback).
            OverlayMsg::OpenFilePicker => {
                self.handle_detach_modal(super::super::state::ModalId::FilePicker)
            }
            OverlayMsg::CloseKeyboardShortcuts => {
                self.ui_state.keyboard_shortcuts_open = false;
                Task::none()
            }
            OverlayMsg::CloseRulesModal => {
                self.ui_state.rules_modal_open = false;
                Task::none()
            }
            OverlayMsg::RulesModalSelectCategory(cat) => {
                self.ui_state.rules_modal_category = cat;
                Task::none()
            }
            OverlayMsg::RulesModalToggleEnabled(index) => {
                if let Some(rule) = self.ui_state.design_rules.get_mut(index) {
                    rule.enabled = !rule.enabled;
                }
                Task::none()
            }
            OverlayMsg::RulesModalStepValue { index, delta_mm } => {
                if let Some(rule) = self.ui_state.design_rules.get_mut(index) {
                    rule.min_value_mm = (rule.min_value_mm + delta_mm).clamp(0.0, 25.0);
                }
                Task::none()
            }
            // Tools > Passive Network Calculator. Deliberately an in-app
            // modal and not an OS window: Oxide runs borderless
            // (`bootstrap/new.rs` - `decorations: false`), so a default
            // `iced::window::open` would arrive with a native title bar
            // that appears nowhere else in the app. Setting the flag while
            // it is already open is a no-op, matching every other modal
            // here.
            OverlayMsg::OpenPassiveCalculator => {
                self.ui_state.passive_calculator_open = true;
                Task::none()
            }
            OverlayMsg::ClosePassiveCalculator => {
                self.ui_state.passive_calculator_open = false;
                Task::none()
            }
            OverlayMsg::DismissErrorNotice => {
                // Inlined rather than a handler in `menu/export`, which
                // is where it used to live: the card is not export-only
                // (#532), so neither is clearing it.
                self.document_state.error_notice = None;
                Task::none()
            }
            OverlayMsg::DismissFirstRunTour => {
                self.ui_state.first_run_tour_open = false;
                crate::fonts::write_first_run_tour_dismissed(true);
                Task::none()
            }
            OverlayMsg::ModalDragStart { modal, x, y } => self.handle_modal_drag_start(modal, x, y),
            OverlayMsg::ModalDragEnd => self.handle_modal_drag_end(),
            OverlayMsg::FocusAt {
                world_x,
                world_y,
                select,
            } => self.handle_focus_at(world_x, world_y, select),
            OverlayMsg::ToggleAutoFocus => self.handle_toggle_auto_focus(),
            OverlayMsg::OpenAltiumCatalog => {
                self.ui_state.altium_catalog_modal.open = true;
                Task::none()
            }
            OverlayMsg::CloseAltiumCatalog => {
                self.ui_state.altium_catalog_modal.open = false;
                Task::none()
            }
            OverlayMsg::AltiumCatalogQuery(q) => {
                self.ui_state.altium_catalog_modal.query = q;
                Task::none()
            }
            OverlayMsg::AltiumCatalogNamespace(ns) => {
                self.ui_state.altium_catalog_modal.namespace_filter = ns;
                Task::none()
            }
            OverlayMsg::DispatchAltiumCommand(cmd) => {
                let res = self.ui_state.command_registry.dispatch(&cmd, "");
                self.ui_state.altium_catalog_modal.last_status = Some(format!("{cmd} -> {res:?}"));
                Task::none()
            }
        }
    }

    /// Project lifecycle family handler (namespaced, ADR-0001 D3).
    /// Covers the project-close / app-quit confirm modals, the Project
    /// Options dismiss, the Add-Existing / Add-New-Schematic file-picker
    /// completions, and the async git-commit completion.
    pub(crate) fn dispatch_project_message(&mut self, msg: ProjectMsg) -> Task<Message> {
        match msg {
            ProjectMsg::CloseConfirm(choice) => self.handle_project_close_confirm(choice),
            ProjectMsg::AppQuitConfirm(choice) => self.handle_app_quit_confirm(choice),
            ProjectMsg::CloseOptions => {
                self.ui_state.project_options = None;
                Task::none()
            }
            ProjectMsg::AddExistingFilePicked { project_idx, paths } => {
                self.handle_add_existing_file_picked(project_idx, paths);
                Task::none()
            }
            ProjectMsg::AddNewSchematicPicked { project_idx, path } => {
                self.handle_add_new_schematic_picked(project_idx, path);
                Task::none()
            }
            ProjectMsg::GitCommitDone {
                project_root,
                rel_path,
                result,
            } => {
                self.handle_project_git_commit_done(project_root, rel_path, result);
                Task::none()
            }
        }
    }

    /// Move Selection dialog family handler (namespaced, ADR-0001 D3).
    /// Altium numeric ΔX / ΔY move on the current selection.
    pub(crate) fn dispatch_move_selection_message(
        &mut self,
        msg: MoveSelectionMsg,
    ) -> Task<Message> {
        match msg {
            MoveSelectionMsg::Open => self.handle_open_move_selection_dialog(),
            MoveSelectionMsg::Close => Task::batch([
                self.handle_close_move_selection_dialog(),
                self.close_detached_modal(super::state::ModalId::MoveSelection),
            ]),
            MoveSelectionMsg::DxChanged(s) => {
                self.ui_state.move_selection.dx = s;
                Task::none()
            }
            MoveSelectionMsg::DyChanged(s) => {
                self.ui_state.move_selection.dy = s;
                Task::none()
            }
            MoveSelectionMsg::Apply => self.handle_move_selection_apply(),
        }
    }

    /// Context-menu subsystem handler (canvas / project-tree / tab menus +
    /// submenu hover state machine), namespaced (ADR-0001 D3).
    pub(crate) fn dispatch_context_menu_message(&mut self, msg: ContextMenuMsg) -> Task<Message> {
        match msg {
            ContextMenuMsg::Show(x, y, wx, wy) => {
                // Altium convention: right-click during placement terminates
                // the placement flow (tool-stuck OR ghost-armed OR pending
                // power/port OR paused preview OR net-colour pen armed)
                // instead of opening the context menu.
                let canvas = self.interaction_state.active_canvas();
                let placement_active = self.interaction_state.current_tool != Tool::Select
                    || canvas.ghost_label.is_some()
                    || canvas.ghost_symbol.is_some()
                    || canvas.ghost_text.is_some()
                    || canvas.placement_paused
                    || self.interaction_state.pending_power.is_some()
                    || self.interaction_state.pending_port.is_some()
                    || self.ui_state.pending_net_color.is_some()
                    || self.ui_state.reorder_picker.is_some()
                    || self.ui_state.lasso_polygon.is_some();
                if placement_active {
                    self.clear_transient_schematic_tool_state();
                    self.interaction_state.current_tool = Tool::Select;
                    // Drop any app-level armed mode too.
                    self.ui_state.pending_net_color = None;
                    self.interaction_state.active_canvas_mut().pending_net_color = None;
                    self.ui_state.reorder_picker = None;
                    self.interaction_state
                        .active_canvas_mut()
                        .clear_overlay_cache();
                    return Task::none();
                }
                if self.interaction_state.active_bar_menu.is_none() {
                    // Phase 4.3 — Altium's per-object context menus:
                    // hit-test the object under the cursor so the menu
                    // leads with that class's actions. Empty space (or
                    // a non-PCB canvas) keeps the generic menu.
                    let object_class = self
                        .active_pcb_engine()
                        .and_then(|e| e.hit_test(wx, wy))
                        .map(|item| item.kind);
                    self.interaction_state.context_menu =
                        Some(ContextMenuState { x, y, object_class });
                }
                Task::none()
            }
            ContextMenuMsg::Close => {
                self.interaction_state.context_menu = None;
                self.interaction_state.context_submenu = None;
                self.interaction_state.pending_submenu = None;
                self.interaction_state.submenu_launcher_hovered = None;
                self.interaction_state.submenu_panel_hovered = false;
                self.interaction_state.submenu_unhovered_since = None;
                Task::none()
            }
            ContextMenuMsg::ShowProjectTree(path) => {
                // Close any canvas context menu so the two menus never
                // overlap, then anchor the new menu to `last_mouse_pos`
                // (iced 0.14 mouse_area does not forward cursor coords
                // with on_right_press, so we use the last tracked pos
                // from the global mouse-move subscription). Also clear
                // any submenu state from a *previous* right-click —
                // otherwise opening the project root, hovering "Add
                // New to Project ›", dismissing the menu, then right-
                // clicking a leaf row would still render the stale
                // submenu next to the new (leaf) menu.
                self.interaction_state.context_menu = None;
                self.interaction_state.context_submenu = None;
                self.interaction_state.pending_submenu = None;
                self.interaction_state.submenu_launcher_hovered = None;
                self.interaction_state.submenu_panel_hovered = false;
                self.interaction_state.submenu_unhovered_since = None;
                let (x, y) = self.interaction_state.last_mouse_pos;
                self.interaction_state.project_tree_context_menu =
                    Some(crate::app::ProjectTreeContextMenuState { x, y, path });
                Task::none()
            }
            ContextMenuMsg::CloseProjectTree => {
                self.interaction_state.project_tree_context_menu = None;
                self.interaction_state.context_submenu = None;
                self.interaction_state.pending_submenu = None;
                self.interaction_state.submenu_launcher_hovered = None;
                self.interaction_state.submenu_panel_hovered = false;
                self.interaction_state.submenu_unhovered_since = None;
                Task::none()
            }
            ContextMenuMsg::ProjectTreeAction(action) => self.handle_project_tree_action(action),
            ContextMenuMsg::ShowTab(idx) => {
                // Mutually exclusive with the canvas + project-tree
                // menus — close them and any submenu state from a
                // previous right-click before anchoring the tab menu
                // at `last_mouse_pos`.
                self.interaction_state.context_menu = None;
                self.interaction_state.project_tree_context_menu = None;
                self.interaction_state.context_submenu = None;
                self.interaction_state.pending_submenu = None;
                self.interaction_state.submenu_launcher_hovered = None;
                self.interaction_state.submenu_panel_hovered = false;
                self.interaction_state.submenu_unhovered_since = None;
                let (x, y) = self.interaction_state.last_mouse_pos;
                self.interaction_state.tab_context_menu =
                    Some(crate::app::TabContextMenuState { x, y, tab_idx: idx });
                Task::none()
            }
            ContextMenuMsg::CloseTab => {
                self.interaction_state.tab_context_menu = None;
                self.interaction_state.context_submenu = None;
                self.interaction_state.pending_submenu = None;
                self.interaction_state.submenu_launcher_hovered = None;
                self.interaction_state.submenu_panel_hovered = false;
                self.interaction_state.submenu_unhovered_since = None;
                Task::none()
            }
            ContextMenuMsg::TabAction(action) => self.handle_tab_context_action(action),
            ContextMenuMsg::SubmenuOpen(kind) => {
                // Click-to-open. Toggles off if the same kind is fired
                // again so the header row works as a collapse handle.
                if self.interaction_state.context_submenu == Some(kind) {
                    self.interaction_state.context_submenu = None;
                } else {
                    self.interaction_state.context_submenu = Some(kind);
                }
                self.interaction_state.pending_submenu = None;
                self.interaction_state.submenu_unhovered_since = None;
                Task::none()
            }
            ContextMenuMsg::SubmenuHover(kind) => {
                // Cursor entered a launcher row — arm the hover-open
                // timer and mark the launcher zone as hovered. The
                // close timer (if any) gets cancelled by the zone
                // refresh below.
                self.interaction_state.pending_submenu = Some((kind, std::time::Instant::now()));
                self.interaction_state.submenu_launcher_hovered = Some(kind);
                self.refresh_submenu_hover_state();
                Task::none()
            }
            ContextMenuMsg::SubmenuLeave => {
                // Cursor left a launcher row. Cancel the pending open
                // only if we're leaving the same launcher that armed
                // it (avoids a stale launcher cancelling a fresh open).
                self.interaction_state.submenu_launcher_hovered = None;
                self.interaction_state.pending_submenu = None;
                self.refresh_submenu_hover_state();
                Task::none()
            }
            ContextMenuMsg::SubmenuEnterPanel => {
                self.interaction_state.submenu_panel_hovered = true;
                self.refresh_submenu_hover_state();
                Task::none()
            }
            ContextMenuMsg::SubmenuLeavePanel => {
                self.interaction_state.submenu_panel_hovered = false;
                self.refresh_submenu_hover_state();
                Task::none()
            }
            ContextMenuMsg::SubmenuTickHover => {
                if let Some((kind, started)) = self.interaction_state.pending_submenu
                    && started.elapsed() >= std::time::Duration::from_millis(200)
                {
                    self.interaction_state.context_submenu = Some(kind);
                    self.interaction_state.pending_submenu = None;
                    self.interaction_state.submenu_unhovered_since = None;
                }
                if let Some(since) = self.interaction_state.submenu_unhovered_since
                    && since.elapsed() >= std::time::Duration::from_millis(150)
                {
                    self.interaction_state.context_submenu = None;
                    self.interaction_state.submenu_unhovered_since = None;
                }
                Task::none()
            }
            ContextMenuMsg::Action(action) => {
                self.interaction_state.context_menu = None;
                self.interaction_state.context_submenu = None;
                self.interaction_state.pending_submenu = None;
                self.interaction_state.submenu_launcher_hovered = None;
                self.interaction_state.submenu_panel_hovered = false;
                self.interaction_state.submenu_unhovered_since = None;
                match action {
                    ContextAction::Copy => self.dispatch_edit_message(EditMsg::Copy),
                    ContextAction::Cut => self.dispatch_edit_message(EditMsg::Cut),
                    ContextAction::Paste => self.dispatch_edit_message(EditMsg::Paste),
                    ContextAction::SmartPaste => self.dispatch_edit_message(EditMsg::SmartPaste),
                    ContextAction::OpenChildSheet => {
                        self.open_selected_child_sheet();
                        Task::none()
                    }
                    ContextAction::Delete => self.dispatch_edit_message(EditMsg::DeleteSelected),
                    ContextAction::SelectAll => self
                        .handle_selection_request(selection_request::SelectionRequest::SelectAll),
                    ContextAction::ZoomFit => {
                        self.handle_canvas_interaction_event(CanvasEvent::FitAll)
                    }
                    ContextAction::RotateSelected => {
                        self.dispatch_edit_message(EditMsg::RotateSelected)
                    }
                    ContextAction::MirrorX => self.dispatch_edit_message(EditMsg::MirrorSelectedY),
                    ContextAction::MirrorY => self.dispatch_edit_message(EditMsg::MirrorSelectedX),
                    ContextAction::CrossProbe => self.handle_cross_probe(),
                    ContextAction::ActiveBar(active_bar_action) => {
                        self.handle_active_bar_action(active_bar_action)
                    }
                }
            }
        }
    }

    /// Annotate dialog family handler (namespaced, ADR-0001 D3).
    pub(crate) fn dispatch_annotate_message(&mut self, msg: AnnotateMsg) -> Task<Message> {
        match msg {
            AnnotateMsg::Run(mode) => self.handle_annotate(mode),
            AnnotateMsg::OpenDialog => self.handle_open_annotate_dialog(),
            AnnotateMsg::CloseDialog => self.handle_close_annotate_dialog(),
            AnnotateMsg::OrderChanged(order) => self.handle_annotate_order_changed(order),
            AnnotateMsg::OpenResetConfirm => self.handle_open_annotate_reset_confirm(),
            AnnotateMsg::CloseResetConfirm => self.handle_close_annotate_reset_confirm(),
            AnnotateMsg::ToggleLock(uuid) => {
                if self.ui_state.annotate_locked.contains(&uuid) {
                    self.ui_state.annotate_locked.remove(&uuid);
                } else {
                    self.ui_state.annotate_locked.insert(uuid);
                }
                Task::none()
            }
        }
    }

    /// ERC dialog family handler (namespaced, ADR-0001 D3).
    pub(crate) fn dispatch_erc_message(&mut self, msg: ErcMsg) -> Task<Message> {
        match msg {
            ErcMsg::Run => {
                let close_task = if self.ui_state.erc_dialog_open {
                    self.handle_close_erc_dialog()
                } else {
                    Task::none()
                };
                let task = self.handle_run_erc();
                let finish = self.finish_update();
                Task::batch([close_task, finish, task])
            }
            ErcMsg::OpenDialog => self.handle_open_erc_dialog(),
            ErcMsg::CloseDialog => self.handle_close_erc_dialog(),
            ErcMsg::SeverityChanged(rule, sev) => self.handle_erc_severity_changed(rule, sev),
            ErcMsg::PinMatrixCellCycled { row, col } => {
                use oxide_erc::Severity;
                // Baseline defaults must match the `MATRIX` constant in
                // `pin_matrix_view` so "clearing" an override drops back
                // to the same severity the user sees in the UI.
                const BASELINE: [[Severity; 6]; 6] = [
                    [
                        Severity::Off,
                        Severity::Off,
                        Severity::Off,
                        Severity::Off,
                        Severity::Off,
                        Severity::Off,
                    ],
                    [
                        Severity::Off,
                        Severity::Error,
                        Severity::Off,
                        Severity::Off,
                        Severity::Error,
                        Severity::Error,
                    ],
                    [
                        Severity::Off,
                        Severity::Off,
                        Severity::Off,
                        Severity::Off,
                        Severity::Off,
                        Severity::Warning,
                    ],
                    [
                        Severity::Off,
                        Severity::Off,
                        Severity::Off,
                        Severity::Off,
                        Severity::Off,
                        Severity::Error,
                    ],
                    [
                        Severity::Off,
                        Severity::Error,
                        Severity::Off,
                        Severity::Off,
                        Severity::Error,
                        Severity::Error,
                    ],
                    [
                        Severity::Off,
                        Severity::Error,
                        Severity::Warning,
                        Severity::Error,
                        Severity::Error,
                        Severity::Off,
                    ],
                ];
                let key = (row, col);
                let baseline = BASELINE
                    .get(row as usize)
                    .and_then(|r| r.get(col as usize))
                    .copied()
                    .unwrap_or(Severity::Off);
                let current = self
                    .ui_state
                    .pin_matrix_overrides
                    .get(&key)
                    .copied()
                    .unwrap_or(baseline);
                let next = match current {
                    Severity::Error => Severity::Warning,
                    Severity::Warning => Severity::Info,
                    Severity::Info => Severity::Off,
                    Severity::Off => Severity::Error,
                };
                if next == baseline {
                    self.ui_state.pin_matrix_overrides.remove(&key);
                } else {
                    self.ui_state.pin_matrix_overrides.insert(key, next);
                }
                crate::fonts::write_pin_matrix_overrides(&self.ui_state.pin_matrix_overrides);
                Task::none()
            }
        }
    }

    /// Preferences modal family handler (namespaced, ADR-0001 D3).
    pub(crate) fn dispatch_preferences_message(&mut self, msg: PreferencesMsg) -> Task<Message> {
        let task = match msg {
            PreferencesMsg::Open => self.handle_preferences_open_requested(),
            PreferencesMsg::Close => self.handle_preferences_close_requested(),
            PreferencesMsg::Nav(nav) => self.handle_preferences_navigation_requested(nav),
            PreferencesMsg::Inner(msg) => self.handle_preferences_message(msg),
        };
        // Preferences handlers report real failures — a refused write, a
        // recovery action that could not move the broken file aside — and
        // this dispatcher does not run `finish_update`, so without this
        // those records sit in the ring buffer until some unrelated later
        // message republishes them. A log window that shows a failure
        // several actions after it happened is worse than useless: it
        // attaches the message to the wrong action.
        self.sync_diagnostics_panel_ctx();
        task
    }

    /// Enable Version Control modal family handler (namespaced, ADR-0001 D3).
    pub(crate) fn dispatch_enable_version_control_message(
        &mut self,
        msg: EnableVersionControlMsg,
    ) -> Task<Message> {
        match msg {
            EnableVersionControlMsg::ToggleLfs => {
                if let Some(s) = self.ui_state.enable_version_control.as_mut() {
                    s.use_lfs = !s.use_lfs;
                }
                Task::none()
            }
            EnableVersionControlMsg::ToggleItem(idx) => {
                if let Some(s) = self.ui_state.enable_version_control.as_mut()
                    && let Some(item) = s.items.get_mut(idx)
                {
                    item.tracked = !item.tracked;
                }
                Task::none()
            }
            EnableVersionControlMsg::Confirm => {
                self.handle_enable_version_control_confirm();
                Task::none()
            }
            EnableVersionControlMsg::Close => {
                self.ui_state.enable_version_control = None;
                Task::none()
            }
        }
    }

    /// Rename modal family handler (namespaced, ADR-0001 D3).
    pub(crate) fn dispatch_rename_message(&mut self, msg: RenameMsg) -> Task<Message> {
        match msg {
            RenameMsg::BufferChanged(s) => {
                if let Some(d) = self.ui_state.rename_dialog.as_mut() {
                    d.buffer = s;
                    d.error = None;
                }
                Task::none()
            }
            RenameMsg::Submit => self.handle_rename_submit(),
            RenameMsg::Close => {
                self.ui_state.rename_dialog = None;
                Task::none()
            }
        }
    }

    /// Remove-from-project modal family handler (namespaced, ADR-0001 D3).
    pub(crate) fn dispatch_remove_message(&mut self, msg: RemoveMsg) -> Task<Message> {
        match msg {
            RemoveMsg::Confirm(choice) => self.handle_remove_confirm(choice),
            RemoveMsg::Close => {
                self.ui_state.remove_dialog = None;
                Task::none()
            }
        }
    }

    /// Recompute the submenu close timer from the current hover zone
    /// booleans. If either the launcher row or the submenu panel is
    /// hovered the close timer is cancelled; once *both* are clear and
    /// a submenu is actually open, we arm the 150 ms delay. Called
    /// after every hover-zone change so the close timer state never
    /// contradicts the live hover flags.
    fn refresh_submenu_hover_state(&mut self) {
        let any_hovered = self.interaction_state.submenu_launcher_hovered.is_some()
            || self.interaction_state.submenu_panel_hovered;
        if any_hovered {
            self.interaction_state.submenu_unhovered_since = None;
        } else if self.interaction_state.context_submenu.is_some()
            && self.interaction_state.submenu_unhovered_since.is_none()
        {
            self.interaction_state.submenu_unhovered_since = Some(std::time::Instant::now());
        }
    }

    /// Phase 3.1 — in-app file picker dispatch (rfd fallback).
    pub(super) fn dispatch_file_picker_message(&mut self, message: FilePickerMsg) -> Task<Message> {
        match message {
            FilePickerMsg::EnterDir(path) => {
                self.ui_state.file_picker.dir = Some(path);
                Task::none()
            }
            FilePickerMsg::ChooseFile(path) => {
                // Remember where the user opened from (Altium's Open
                // dialog resumes in the last directory), then close the
                // picker and route the pick through the normal open path.
                self.ui_state.file_picker.dir = path.parent().map(|p| p.to_path_buf());
                let close = self.close_detached_modal(super::super::state::ModalId::FilePicker);
                Task::batch([
                    close,
                    Task::done(Message::File(FileMsg::Opened(Some(path)))),
                ])
            }
            FilePickerMsg::Cancel => {
                self.close_detached_modal(super::super::state::ModalId::FilePicker)
            }
        }
    }

    /// Phase 6.1 — the Find Similar Objects dialog's message
    /// dispatch. OK applies the checked property facets: the PCB
    /// engine's selection is authoritative when the pivot is a PCB
    /// object (kinds include Pad/Track/Via), otherwise the pure
    /// `oxide_types::find_similar` engine runs over the active sheet.
    pub(super) fn dispatch_find_similar_message(
        &mut self,
        message: FindSimilarMsg,
    ) -> Task<Message> {
        match message {
            FindSimilarMsg::ToggleFacet(facet) => {
                if let Some(d) = self.ui_state.find_similar.as_mut() {
                    match facet {
                        FindSimilarFacet::Kind => d.match_kind = !d.match_kind,
                        FindSimilarFacet::Value => d.match_value = !d.match_value,
                        FindSimilarFacet::Footprint => d.match_footprint = !d.match_footprint,
                        FindSimilarFacet::Text => d.match_text = !d.match_text,
                    }
                }
                Task::none()
            }
            FindSimilarMsg::ToggleSelectMatching => {
                if let Some(d) = self.ui_state.find_similar.as_mut() {
                    d.select_matching = !d.select_matching;
                }
                Task::none()
            }
            FindSimilarMsg::ToggleZoomMatching => {
                if let Some(d) = self.ui_state.find_similar.as_mut() {
                    d.zoom_matching = !d.zoom_matching;
                }
                Task::none()
            }
            FindSimilarMsg::Close => {
                self.ui_state.find_similar = None;
                Task::none()
            }
            FindSimilarMsg::Apply => {
                let Some(dialog) = self.ui_state.find_similar.take() else {
                    return Task::none();
                };
                let criteria = oxide_types::find_similar::SimilarityCriteria {
                    match_kind: dialog.match_kind,
                    match_value: dialog.match_value,
                    match_footprint: dialog.match_footprint,
                    match_text: dialog.match_text,
                };
                // PCB domain first — the engine's selection carries the
                // authoritative kinds (Pad/Track/Via/Zone have no SCH
                // counterpart).
                let pivot_is_pcb = self.active_pcb_engine().is_some_and(|e| {
                    e.selected_items()
                        .iter()
                        .any(|i| i.uuid == dialog.pivot_uuid)
                });
                if pivot_is_pcb {
                    self.apply_find_similar_pcb(&dialog, criteria);
                    return Task::none();
                }
                // SCH domain — the pure engine over the active sheet.
                let sch_pivot = self
                    .active_render_snapshot()
                    .zip(
                        self.interaction_state
                            .active_canvas()
                            .selected
                            .iter()
                            .find(|s| s.uuid == dialog.pivot_uuid),
                    )
                    .map(|(_, pivot)| *pivot);
                if let Some(sheet) = self.active_render_snapshot() {
                    let Some(pivot) = sch_pivot else {
                        crate::diagnostics::log_info(
                            "Find Similar Objects: the pivot is no longer selected",
                        );
                        return Task::none();
                    };
                    match oxide_types::find_similar::find_similar(sheet, pivot, criteria) {
                        Some(result) => {
                            let count = result.matches.len();
                            self.interaction_state.active_canvas_mut().selected = result.matches;
                            self.interaction_state
                                .active_canvas_mut()
                                .clear_overlay_cache();
                            if dialog.zoom_matching {
                                self.fit_sch_canvas_to_selection();
                            }
                            self.update_selection_info();
                            self.mirror_cross_selection_from_schematic();
                            crate::diagnostics::log_info(format!(
                                "Find Similar Objects: selected {count} matching object(s)"
                            ));
                        }
                        None => {
                            crate::diagnostics::log_info(
                                "Find Similar Objects: the pivot is no longer on the active sheet",
                            );
                        }
                    }
                    return Task::none();
                }
                crate::diagnostics::log_info(
                    "Find Similar Objects: the pivot is gone (deleted while the dialog was open)",
                );
                Task::none()
            }
        }
    }

    /// Phase 6.1 — OK on a PCB pivot: collect every board object whose
    /// kind matches the pivot (plus the Value / Footprint facets on
    /// footprints — the PCB has no free-text objects, so `match_text`
    /// is inert here), commit the new selection, and optionally fit
    /// the camera to the matches' bounding box.
    fn apply_find_similar_pcb(
        &mut self,
        dialog: &FindSimilarDialog,
        criteria: oxide_types::find_similar::SimilarityCriteria,
    ) {
        let Some(engine) = self.active_pcb_engine() else {
            return;
        };
        let Some(pivot) = engine
            .selected_items()
            .iter()
            .find(|i| i.uuid == dialog.pivot_uuid)
        else {
            return;
        };
        let board = engine.board();
        let pivot_footprint = if criteria.match_value || criteria.match_footprint {
            board
                .footprints
                .iter()
                .find(|f| f.uuid == dialog.pivot_uuid)
        } else {
            None
        };

        let mut matched: Vec<oxide_engine::SelectedPcbItem> = Vec::new();
        let mut bbox: Option<(f64, f64, f64, f64)> = None;
        let accumulate = |x: f64, y: f64, bbox: &mut Option<(f64, f64, f64, f64)>| {
            *bbox = Some(match *bbox {
                Some((min_x, min_y, max_x, max_y)) => {
                    (min_x.min(x), min_y.min(y), max_x.max(x), max_y.max(y))
                }
                None => (x, y, x, y),
            });
        };
        // Altium matches against EVERY object of the pivot's kind on
        // the board, not just the current selection — the pivot's own
        // selection only seeds the criteria. Board-scoped candidates:
        use oxide_engine::SelectedPcbKind;
        let candidates: Vec<oxide_engine::SelectedPcbItem> = match pivot.kind {
            SelectedPcbKind::Footprint => board
                .footprints
                .iter()
                .map(|f| oxide_engine::SelectedPcbItem {
                    uuid: f.uuid,
                    kind: SelectedPcbKind::Footprint,
                    name: Some(f.reference.clone()),
                })
                .collect(),
            SelectedPcbKind::Pad => board
                .footprints
                .iter()
                .flat_map(|f| {
                    f.pads.iter().map(|p| oxide_engine::SelectedPcbItem {
                        uuid: p.uuid,
                        kind: SelectedPcbKind::Pad,
                        name: Some(p.number.clone()),
                    })
                })
                .collect(),
            SelectedPcbKind::Segment => board
                .segments
                .iter()
                .map(|s| oxide_engine::SelectedPcbItem {
                    uuid: s.uuid,
                    kind: SelectedPcbKind::Segment,
                    name: None,
                })
                .collect(),
            SelectedPcbKind::Via => board
                .vias
                .iter()
                .map(|v| oxide_engine::SelectedPcbItem {
                    uuid: v.uuid,
                    kind: SelectedPcbKind::Via,
                    name: None,
                })
                .collect(),
            SelectedPcbKind::Zone => board
                .zones
                .iter()
                .map(|z| oxide_engine::SelectedPcbItem {
                    uuid: z.uuid,
                    kind: SelectedPcbKind::Zone,
                    name: None,
                })
                .collect(),
            SelectedPcbKind::Graphic => {
                // BoardGraphic carries no uuid and the engine's
                // hit-test never selects one — no candidates.
                Vec::new()
            }
        };
        for item in candidates {
            if criteria.match_kind && item.kind != pivot.kind {
                continue;
            }
            if item.kind == pivot.kind
                && let (Some(pivot_fp), Some(board)) = (pivot_footprint, Some(board))
                && let Some(fp) = board.footprints.iter().find(|f| f.uuid == item.uuid)
            {
                if criteria.match_value && fp.value != pivot_fp.value {
                    continue;
                }
                if criteria.match_footprint && fp.footprint_id != pivot_fp.footprint_id {
                    continue;
                }
            }
            matched.push(item.clone());
            match item.kind {
                oxide_engine::SelectedPcbKind::Footprint => {
                    if let Some(fp) = board.footprints.iter().find(|f| f.uuid == item.uuid) {
                        accumulate(fp.position.x, fp.position.y, &mut bbox);
                    }
                }
                oxide_engine::SelectedPcbKind::Segment => {
                    if let Some(seg) = board.segments.iter().find(|s| s.uuid == item.uuid) {
                        accumulate(seg.start.x, seg.start.y, &mut bbox);
                        accumulate(seg.end.x, seg.end.y, &mut bbox);
                    }
                }
                oxide_engine::SelectedPcbKind::Via => {
                    if let Some(via) = board.vias.iter().find(|v| v.uuid == item.uuid) {
                        accumulate(via.position.x, via.position.y, &mut bbox);
                    }
                }
                _ => {}
            }
        }

        if dialog.select_matching {
            let engine = self.active_pcb_engine_mut().expect("pcb engine above");
            engine.selected_items_mut().clear();
            engine.selected_items_mut().extend(matched.iter().cloned());
            self.interaction_state.pcb_canvas.clear_content_cache();
            self.update_selection_info();
            self.mirror_cross_selection_from_pcb();
        }
        if dialog.zoom_matching
            && let Some((min_x, min_y, max_x, max_y)) = bbox
        {
            // 2 mm margin so the matches never sit on the viewport edge.
            let margin = 2.0;
            self.interaction_state
                .pcb_canvas
                .pending_fit
                .set(Some(iced::Rectangle::new(
                    iced::Point::new((min_x - margin) as f32, (min_y - margin) as f32),
                    iced::Size::new(
                        ((max_x - min_x) + margin * 2.0).max(1.0) as f32,
                        ((max_y - min_y) + margin * 2.0).max(1.0) as f32,
                    ),
                )));
            self.interaction_state.pcb_canvas.clear_content_cache();
        }
        crate::diagnostics::log_info(format!(
            "Find Similar Objects: {} matching PCB object(s)",
            matched.len()
        ));
    }

    /// Phase 6.1 — "Zoom Matching" on the SCH canvas: fit the camera
    /// to the selected symbols' bounding box (positions + a 2 mm
    /// margin; symbol bodies are not in the snapshot's bounds data).
    fn fit_sch_canvas_to_selection(&mut self) {
        let canvas = self.interaction_state.active_canvas_mut();
        let selected = &canvas.selected;
        let mut bbox: Option<(f64, f64, f64, f64)> = None;
        if let Some(snapshot) = canvas.active_snapshot() {
            for item in selected {
                if let Some(sym) = snapshot.symbols.iter().find(|s| s.uuid == item.uuid) {
                    bbox = Some(match bbox {
                        Some((min_x, min_y, max_x, max_y)) => (
                            min_x.min(sym.position.x),
                            min_y.min(sym.position.y),
                            max_x.max(sym.position.x),
                            max_y.max(sym.position.y),
                        ),
                        None => (
                            sym.position.x,
                            sym.position.y,
                            sym.position.x,
                            sym.position.y,
                        ),
                    });
                }
            }
        }
        if let Some((min_x, min_y, max_x, max_y)) = bbox {
            let margin = 2.0;
            canvas.pending_fit.set(Some(iced::Rectangle::new(
                iced::Point::new((min_x - margin) as f32, (min_y - margin) as f32),
                iced::Size::new(
                    ((max_x - min_x) + margin * 2.0).max(1.0) as f32,
                    ((max_y - min_y) + margin * 2.0).max(1.0) as f32,
                ),
            )));
            canvas.clear_overlay_cache();
        }
    }
}
