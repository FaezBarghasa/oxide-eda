use iced::Task;

use super::super::*;
use super::ui_dialog::{accumulate_bbox, axis_targets, margin_rect};

impl Oxide {
    pub(super) fn dispatch_ui_message(&mut self, message: UiMsg) -> Task<Message> {
        match message {
            UiMsg::ThemeChanged(id) => {
                self.ui_state.theme_id = id;
                self.update_canvas_theme();
                crate::fonts::write_theme_pref(id);
                self.finish_update()
            }
            UiMsg::SetActivePcbLayer(layer) => {
                *self
                    .interaction_state
                    .pcb_canvas
                    .active_layer_mirror
                    .borrow_mut() = Some(layer.clone());
                *self
                    .interaction_state
                    .pcb_canvas
                    .pending_active_layer
                    .borrow_mut() = Some(layer);
                self.interaction_state.pcb_canvas.clear_content_cache();
                self.interaction_state.pcb_canvas.clear_bg_cache();
                self.finish_update()
            }
            UiMsg::ToggleLayerStackPanel => self.dispatch_overlay_message(OverlayMsg::OpenPanel(
                crate::panels::PanelKind::LayerStack,
            )),
            UiMsg::UnitCycled | UiMsg::StatusBar(StatusBarRequest::CycleUnit) => {
                self.handle_unit_cycle_request();
                self.finish_update()
            }
            UiMsg::GridToggle | UiMsg::StatusBar(StatusBarRequest::ToggleGrid) => {
                self.ui_state.grid_visible = !self.ui_state.grid_visible;
                self.interaction_state.active_canvas_mut().clear_bg_cache();
                self.interaction_state.pcb_canvas.clear_bg_cache();
                crate::fonts::write_grid_visible_pref(self.ui_state.grid_visible);
                self.finish_update()
            }
            UiMsg::ToggleFlythrough => {
                self.ui_state.flythrough = !self.ui_state.flythrough;
                if self.ui_state.flythrough {
                    // Arm the first tick (16 ms ≈ 60 fps orbit) —
                    // iced 0.14's delayed-task pattern is
                    // `Task::perform` over `iced::executor::sleep`.
                    Task::perform(
                        async {
                            tokio::time::sleep(std::time::Duration::from_millis(16)).await;
                        },
                        |_| Message::Ui(UiMsg::FlythroughTick),
                    )
                } else {
                    self.finish_update()
                }
            }
            UiMsg::SetPcbViewMode3d(enabled) => {
                self.interaction_state.pcb_canvas.start_in_3d.set(enabled);
                self.interaction_state
                    .pcb_canvas
                    .view_mode_3d_mirror
                    .set(enabled);
                self.interaction_state.pcb_canvas.clear_content_cache();
                self.finish_update()
            }
            UiMsg::SetCamera3dPreset(preset) => {
                {
                    let mut cam = self
                        .interaction_state
                        .pcb_canvas
                        .camera_3d_state_mirror
                        .borrow_mut();
                    let (yaw, pitch) =
                        crate::app::view::view_cube::preset_angles(preset, cam.0, cam.1);
                    cam.0 = yaw;
                    cam.1 = pitch;
                    if cam.2 <= 0.0 {
                        cam.2 = 1.0;
                    }
                }
                self.ui_state.flythrough = false;
                self.finish_update()
            }
            UiMsg::SetFlythrough(want) => {
                // Phase 2.3 — Altium Ctrl+Alt+2/3: idempotent set. Only
                // arms/re-arms the orbit ticker on an actual change.
                if self.ui_state.flythrough != want {
                    self.ui_state.flythrough = want;
                    if want {
                        return Task::perform(
                            async {
                                tokio::time::sleep(std::time::Duration::from_millis(16)).await;
                            },
                            |_| Message::Ui(UiMsg::FlythroughTick),
                        );
                    }
                }
                self.finish_update()
            }
            UiMsg::AltMenuClose => {
                // Phase 4.4 — backdrop click dismisses the Alt+letter
                // menu overlay.
                self.ui_state.alt_menu_open = None;
                self.finish_update()
            }
            UiMsg::FlythroughTick => {
                if !self.ui_state.flythrough {
                    return self.finish_update();
                }
                // One orbit frame: 0.03 rad ≈ 1.7°/frame — a full
                // revolution in ~3.5 s at 60 fps.
                self.ui_state.flythrough_yaw += 0.03;
                Task::perform(
                    async {
                        tokio::time::sleep(std::time::Duration::from_millis(16)).await;
                    },
                    |_| Message::Ui(UiMsg::FlythroughTick),
                )
            }
            UiMsg::CycleLayerForward => {
                self.cycle_active_layer(1);
                self.finish_update()
            }
            UiMsg::CycleLayerBackward => {
                self.cycle_active_layer(-1);
                self.finish_update()
            }
            UiMsg::RecallLastLayerVisibility => {
                self.recall_last_layer_visibility();
                self.finish_update()
            }
            UiMsg::ToggleMeasure => {
                self.cycle_measure_mode();
                self.finish_update()
            }
            UiMsg::FinishMeasure => {
                self.finish_measure();
                self.finish_update()
            }
            UiMsg::ClearMeasurements => {
                self.ui_state.retained_measurements.clear();
                self.ui_state.measure_points.clear();
                self.sync_measure_mirror();
                self.finish_update()
            }
            UiMsg::DragStart(target) => {
                self.handle_layout_drag_started(target);
                self.finish_update()
            }
            UiMsg::DragMove(x, y) => {
                self.handle_layout_drag_moved(x, y);
                // Altium parity: cursor leaving the main window during a
                // modal, floating-panel, or tab drag hands the content
                // off to the OS by spawning a detached window.
                let modal_detach = self.check_modal_auto_detach(x, y);
                let panel_detach = self.check_floating_panel_auto_detach(x, y);
                let tab_detach = self.check_tab_auto_detach(x, y);
                let finish = self.finish_update();
                if let Some(modal) = modal_detach {
                    Task::batch([
                        finish,
                        Task::done(Message::Window(WindowMsg::DetachModal(modal))),
                    ])
                } else if let Some(idx) = panel_detach {
                    Task::batch([
                        finish,
                        Task::done(Message::Window(WindowMsg::DetachFloatingPanel(idx))),
                    ])
                } else if let Some(idx) = tab_detach {
                    Task::batch([
                        finish,
                        Task::done(Message::Window(WindowMsg::UndockTab(idx))),
                    ])
                } else {
                    finish
                }
            }
            UiMsg::WindowResized(w, h) => {
                self.ui_state.window_size = (w, h);
                self.finish_update()
            }
            UiMsg::DragEnd => {
                self.handle_layout_drag_finished();
                self.finish_update()
            }
            UiMsg::GridCycle => {
                self.interaction_state.active_canvas_mut().clear_bg_cache();
                self.finish_update()
            }
            UiMsg::GridPickerOpen => {
                // v0.18.10 — only mount the picker when the active
                // tab is a Footprint editor; the schematic / PCB
                // grid systems aren't wired through this picker yet.
                let active_tab_kind = self
                    .document_state
                    .tabs
                    .get(self.document_state.active_tab)
                    .map(|t| t.kind.clone());
                let footprint_active = matches!(
                    active_tab_kind,
                    Some(crate::app::TabKind::FootprintEditor(_))
                );
                tracing::info!(
                    target: "oxide::ui",
                    footprint_active = footprint_active,
                    last_mouse_pos = ?self.interaction_state.last_mouse_pos,
                    "GridPickerOpen received",
                );
                if footprint_active {
                    let (x, y) = self.interaction_state.last_mouse_pos;
                    self.interaction_state.grid_picker = Some(crate::app::GridPickerState { x, y });
                }
                self.finish_update()
            }
            UiMsg::GridPickerClose => {
                self.interaction_state.grid_picker = None;
                self.finish_update()
            }
            UiMsg::GridPickerSelect(step_mm) => {
                self.interaction_state.grid_picker = None;
                if let Some(editor) = self.active_footprint_editor_mut()
                    && step_mm > 0.0
                    && step_mm.is_finite()
                {
                    editor.state.snap_options.grid_step_mm = step_mm;
                    // v0.18.21 — mirror onto active grid row.
                    let idx = editor.state.active_grid_idx;
                    if let Some(row) = editor.state.grids.get_mut(idx) {
                        row.step_mm = step_mm;
                    }
                    editor.canvas_cache.clear();
                }
                self.refresh_panel_ctx();
                self.finish_update()
            }
            UiMsg::StatusBar(StatusBarRequest::ToggleSnap) => {
                self.ui_state.snap_enabled = !self.ui_state.snap_enabled;
                crate::fonts::write_snap_enabled_pref(self.ui_state.snap_enabled);
                // v0.18.25.1 — mirror the global toggle into every open
                // footprint editor so the .snxfpt snap chain (guides /
                // grid / point-hit / angle) short-circuits in lockstep
                // with the schematic + PCB canvases.
                let disabled = !self.ui_state.snap_enabled;
                for editor in self.document_state.footprint_editors.values_mut() {
                    editor.state.global_snap_disabled = disabled;
                    editor.canvas_cache.clear();
                }
                self.finish_update()
            }
            UiMsg::StatusBar(StatusBarRequest::TogglePanelList) => {
                self.dispatch_overlay_message(OverlayMsg::TogglePanelList)
            }
            UiMsg::StatusBar(StatusBarRequest::OpenPropertiesForSelection) => {
                self.handle_menu_message(MenuMessage::OpenPropertiesPanel)
            }
            UiMsg::ToggleSnapHotspots => {
                self.ui_state.hotspot_snap = self.ui_state.hotspot_snap.toggled();
                self.document_state.panel_ctx.hotspot_snap = self.ui_state.hotspot_snap;
                self.finish_update()
            }
            UiMsg::CycleHotspotSnap => {
                self.cycle_hotspot_snap();
                self.finish_update()
            }
            // ── S1 (seamless-UX plan) — Altium display/placement chords ──
            UiMsg::Nudge(dir) => {
                self.handle_selection_nudge(dir);
                self.finish_update()
            }
            UiMsg::OpenAlignDialog => {
                // Phase 2 — the `align_components` bridge arm lands
                // here. Re-opening while open resets the chip picks,
                // matching every other modal's idempotent-open rule.
                self.ui_state.align_dialog = Some(Default::default());
                self.finish_update()
            }
            UiMsg::AlignSetHorizontal(op) => {
                if let Some(dialog) = self.ui_state.align_dialog.as_mut() {
                    dialog.horizontal = op;
                }
                self.finish_update()
            }
            UiMsg::AlignSetVertical(op) => {
                if let Some(dialog) = self.ui_state.align_dialog.as_mut() {
                    dialog.vertical = op;
                }
                self.finish_update()
            }
            UiMsg::AlignConfirm => {
                self.handle_align_dialog_confirm();
                self.finish_update()
            }
            UiMsg::AlignCancel => {
                self.ui_state.align_dialog = None;
                self.finish_update()
            }
            UiMsg::ToggleNegativeView => {
                self.ui_state.negative_view = !self.ui_state.negative_view;
                self.sync_canvas_display_flags();
                self.finish_update()
            }
            UiMsg::ToggleTranslucent => {
                self.ui_state.translucent = !self.ui_state.translucent;
                self.sync_canvas_display_flags();
                self.finish_update()
            }
            UiMsg::ViewBack => {
                self.restore_previous_view();
                self.finish_update()
            }
            UiMsg::SnapOffToggle => {
                self.toggle_snap_off();
                self.finish_update()
            }
            UiMsg::ClearSelectionFilter => {
                self.clear_selection_filter();
                self.finish_update()
            }
            UiMsg::ConvertToPolygon => {
                self.convert_selection_to_zone("pour");
                self.finish_update()
            }
            UiMsg::ConvertToCutout => {
                self.convert_selection_to_zone("cutout");
                self.finish_update()
            }
            UiMsg::ZoomPercent(percent) => {
                self.set_zoom_percent(percent);
                self.finish_update()
            }
            UiMsg::ZoomToSelection => {
                self.zoom_to_selection();
                self.finish_update()
            }
            UiMsg::Redraw => {
                self.redraw_all_canvases();
                self.finish_update()
            }
            UiMsg::GoRelativeOrigin => {
                self.goto_relative_origin();
                self.finish_update()
            }
            UiMsg::GlossRoutes => {
                self.gloss_selected_routes();
                self.finish_update()
            }
            UiMsg::PasteOntoLayer => {
                self.handle_paste_onto_layer();
                self.finish_update()
            }
            UiMsg::ToggleMergeParallel => {
                self.ui_state.merge_parallel = !self.ui_state.merge_parallel;
                self.finish_update()
            }
            UiMsg::CycleConflictResolution => {
                self.ui_state.conflict_resolution_mode =
                    (self.ui_state.conflict_resolution_mode + 1) % 3;
                self.finish_update()
            }
            UiMsg::CycleDiffpairGap => {
                self.ui_state.diffpair_gap_index += 1;
                self.finish_update()
            }
            UiMsg::ToggleMaximizeEditor => {
                self.ui_state.maximize_editor = !self.ui_state.maximize_editor;
                self.finish_update()
            }
            UiMsg::ChordTimeout => {
                let task = self.fire_pending_chord();
                iced::Task::batch([task, self.finish_update()])
            }
            // ── S1.2 — placement/routing-state chords ──
            UiMsg::CycleViaSizeSource => {
                self.ui_state.via_size_source_index = (self.ui_state.via_size_source_index + 1) % 3;
                self.finish_update()
            }
            UiMsg::CycleDiffpairTrace => {
                self.ui_state.diffpair_trace_index = (self.ui_state.diffpair_trace_index + 1) % 2;
                self.finish_update()
            }
            UiMsg::CycleRoutingConnection => {
                self.ui_state.routing_connection_index =
                    (self.ui_state.routing_connection_index + 1) % 4;
                self.finish_update()
            }
            UiMsg::SwitchCursorPadTrack => {
                self.ui_state.cursor_prefers_track = !self.ui_state.cursor_prefers_track;
                self.finish_update()
            }
            UiMsg::AdjustArcRadius(delta) => {
                self.ui_state.arc_radius_mm = (self.ui_state.arc_radius_mm + delta).max(0.0);
                self.interaction_state.pcb_canvas.clear_content_cache();
                self.finish_update()
            }
            UiMsg::ToggleSheetEntryIoType => {
                self.ui_state.sheet_entry_io_type = !self.ui_state.sheet_entry_io_type;
                self.finish_update()
            }
            UiMsg::ReverseSheetEntryOrder => {
                self.ui_state.sheet_entry_order_reversed =
                    !self.ui_state.sheet_entry_order_reversed;
                self.finish_update()
            }
            UiMsg::KeymapStroke { window, stroke } => self.resolve_keymap_stroke(window, stroke),
        }
    }

    /// Phase 6.2 — Altium's Shift+E object-hotspot snap cycle:
    /// Off → Current Layer → All Layers → Off (`cursor-snap-system.md`:
    /// "Use the Shift+E keyboard shortcut to cycle through the modes").
    /// The Preferences checkbox keeps the legacy bool meaning through
    /// [`HotspotSnapMode::toggled`] (Off ↔ Current Layer).
    pub fn cycle_hotspot_snap(&mut self) {
        self.ui_state.hotspot_snap = self.ui_state.hotspot_snap.cycle();
        self.document_state.panel_ctx.hotspot_snap = self.ui_state.hotspot_snap;
    }

    // ── S1 (seamless-UX plan) — Altium display/placement helpers ─────

    /// Arrow-key nudge: move the selection one snap-grid step in
    /// `dir` (AD `Up/Down/Left/RightArrow`). PCB side fans out to
    /// `MoveFootprint` / `MoveSegment` / `MoveVia`; schematic side uses
    /// the engine's `MoveSelection`.
    pub fn handle_selection_nudge(&mut self, dir: crate::app::NudgeDirection) {
        let step = self.ui_state.grid_size_mm as f64;
        let (dx, dy) = match dir {
            crate::app::NudgeDirection::Up => (0.0, -step),
            crate::app::NudgeDirection::Down => (0.0, step),
            crate::app::NudgeDirection::Left => (-step, 0.0),
            crate::app::NudgeDirection::Right => (step, 0.0),
        };
        if self.has_active_pcb() {
            // Read phase — collect the commands while `&Engine` is
            // borrowed, then execute in the write phase.
            let commands: Vec<oxide_engine::PcbCommand> = {
                let Some(engine) = self.active_pcb_engine() else {
                    return;
                };
                let board = engine.board();
                let mut cmds = Vec::new();
                for item in engine.selected_items() {
                    match item.kind {
                        oxide_engine::SelectedPcbKind::Footprint => {
                            cmds.push(oxide_engine::PcbCommand::MoveFootprint {
                                uuid: item.uuid,
                                dx,
                                dy,
                            })
                        }
                        oxide_engine::SelectedPcbKind::Segment => {
                            if let Some(seg) = board.segments.iter().find(|s| s.uuid == item.uuid) {
                                cmds.push(oxide_engine::PcbCommand::MoveSegment {
                                    uuid: item.uuid,
                                    new_start: oxide_types::pcb::Point::new(
                                        seg.start.x + dx,
                                        seg.start.y + dy,
                                    ),
                                    new_end: oxide_types::pcb::Point::new(
                                        seg.end.x + dx,
                                        seg.end.y + dy,
                                    ),
                                });
                            }
                        }
                        oxide_engine::SelectedPcbKind::Via => {
                            if let Some(via) = board.vias.iter().find(|v| v.uuid == item.uuid) {
                                cmds.push(oxide_engine::PcbCommand::MoveVia {
                                    uuid: item.uuid,
                                    new_position: oxide_types::pcb::Point::new(
                                        via.position.x + dx,
                                        via.position.y + dy,
                                    ),
                                });
                            }
                        }
                        _ => {}
                    }
                }
                cmds
            };
            if let Some(engine) = self.active_pcb_engine_mut() {
                for cmd in commands {
                    drop(engine.execute(cmd));
                }
                self.interaction_state.pcb_canvas.clear_content_cache();
                self.refresh_panel_ctx();
            }
            return;
        }
        if let Some(engine) = self.document_state.active_engine_mut() {
            let selected = self.interaction_state.active_canvas().selected.clone();
            if !selected.is_empty() {
                drop(engine.execute(oxide_engine::Command::MoveSelection {
                    items: selected,
                    dx,
                    dy,
                }));
                self.refresh_panel_ctx();
            }
        }
    }

    /// Align dialog Confirm (Phase 2 — Altium `PCB:AlignComponents`).
    ///
    /// Applies the chosen horizontal AND vertical ops to the selection
    /// under a SINGLE undo snapshot: the PCB path goes through one
    /// `PcbCommand::ReplaceBoard` (its inverse restores the old board
    /// as one history entry), the schematic path through one
    /// `execute_batch` of `MoveSelection` commands. Mirrors the
    /// footprint editor's align-modal contract — both axes, one undo
    /// step — at the app level.
    pub fn handle_align_dialog_confirm(&mut self) {
        let Some(dialog) = self.ui_state.align_dialog.take() else {
            return;
        };
        if dialog.horizontal.is_none() && dialog.vertical.is_none() {
            return;
        }

        if self.has_active_pcb() {
            self.align_pcb_selection(&dialog);
            return;
        }
        self.align_schematic_selection(&dialog);
    }

    /// PCB path: anchors are the selected footprints' / vias' /
    /// segments' positions; every move folds into one ReplaceBoard.
    fn align_pcb_selection(&mut self, dialog: &AlignDialogState) {
        let Some(engine) = self.active_pcb_engine() else {
            return;
        };
        let mut board = engine.board().clone();
        let selected = engine.selected_items().to_vec();

        // Anchor = (uuid, current x, current y) for every selected
        // primitive we can move.
        let mut anchors: Vec<(uuid::Uuid, f64, f64)> = Vec::new();
        for item in &selected {
            let pos = match item.kind {
                oxide_engine::SelectedPcbKind::Footprint => board
                    .footprints
                    .iter()
                    .find(|f| f.uuid == item.uuid)
                    .map(|f| (f.position.x, f.position.y)),
                oxide_engine::SelectedPcbKind::Via => board
                    .vias
                    .iter()
                    .find(|v| v.uuid == item.uuid)
                    .map(|v| (v.position.x, v.position.y)),
                oxide_engine::SelectedPcbKind::Segment => board
                    .segments
                    .iter()
                    .find(|s| s.uuid == item.uuid)
                    .map(|s| ((s.start.x + s.end.x) / 2.0, (s.start.y + s.end.y) / 2.0)),
                _ => None,
            };
            if let Some((x, y)) = pos {
                anchors.push((item.uuid, x, y));
            }
        }
        if anchors.is_empty() {
            return;
        }

        let h_targets = axis_targets(
            &anchors.iter().map(|(u, x, _)| (*u, *x)).collect::<Vec<_>>(),
            dialog.horizontal,
        );
        let v_targets = axis_targets(
            &anchors.iter().map(|(u, _, y)| (*u, *y)).collect::<Vec<_>>(),
            dialog.vertical,
        );

        let mut moved = false;
        for (uuid, x, y) in &anchors {
            let tx = h_targets.as_ref().and_then(|m| m.get(uuid).copied());
            let ty = v_targets.as_ref().and_then(|m| m.get(uuid).copied());
            let dx = tx.map_or(0.0, |t| t - x);
            let dy = ty.map_or(0.0, |t| t - y);
            if dx.abs() < 1e-9 && dy.abs() < 1e-9 {
                continue;
            }
            moved = true;
            if let Some(fp) = board.footprints.iter_mut().find(|f| f.uuid == *uuid) {
                fp.position.x += dx;
                fp.position.y += dy;
                for pad in &mut fp.pads {
                    pad.position.x += dx;
                    pad.position.y += dy;
                }
            } else if let Some(via) = board.vias.iter_mut().find(|v| v.uuid == *uuid) {
                via.position.x += dx;
                via.position.y += dy;
            } else if let Some(seg) = board.segments.iter_mut().find(|s| s.uuid == *uuid) {
                seg.start.x += dx;
                seg.start.y += dy;
                seg.end.x += dx;
                seg.end.y += dy;
            }
        }
        if moved {
            self.apply_pcb_command(oxide_engine::PcbCommand::ReplaceBoard {
                board: Box::new(board),
            });
            self.interaction_state.pcb_canvas.clear_content_cache();
            self.refresh_panel_ctx();
        }
    }

    /// Schematic path: one `execute_batch` = one undo entry.
    fn align_schematic_selection(&mut self, dialog: &AlignDialogState) {
        let Some(engine) = self.document_state.active_engine() else {
            return;
        };
        let selected = self.interaction_state.active_canvas().selected.clone();
        let anchors = engine.selection_anchors(&selected);
        if anchors.is_empty() {
            return;
        }
        let h_targets = axis_targets(
            &anchors.iter().map(|a| (a.uuid, a.x)).collect::<Vec<_>>(),
            dialog.horizontal,
        );
        let v_targets = axis_targets(
            &anchors.iter().map(|a| (a.uuid, a.y)).collect::<Vec<_>>(),
            dialog.vertical,
        );

        let mut commands = Vec::new();
        for anchor in &anchors {
            let tx = h_targets
                .as_ref()
                .and_then(|m| m.get(&anchor.uuid).copied());
            let ty = v_targets
                .as_ref()
                .and_then(|m| m.get(&anchor.uuid).copied());
            let dx = tx.map_or(0.0, |t| t - anchor.x);
            let dy = ty.map_or(0.0, |t| t - anchor.y);
            if dx.abs() < 1e-9 && dy.abs() < 1e-9 {
                continue;
            }
            commands.push(oxide_engine::Command::MoveSelection {
                items: vec![oxide_types::schematic::SelectedItem::new(
                    anchor.uuid,
                    anchor.kind,
                )],
                dx,
                dy,
            });
        }
        if !commands.is_empty() {
            self.apply_engine_commands(commands, true, false);
        }
    }

    /// Mirror the display flags the canvas draw path reads (the canvas
    /// widget only borrows `PcbCanvas`, never `Oxide` — same pattern as
    /// `active_layer_mirror`).
    pub fn sync_canvas_display_flags(&mut self) {
        self.interaction_state.pcb_canvas.negative_view = self.ui_state.negative_view;
        self.interaction_state.pcb_canvas.translucent = self.ui_state.translucent;
        // Both toggles change what the caches painted — invalidate.
        self.interaction_state.pcb_canvas.clear_bg_cache();
        self.interaction_state.pcb_canvas.clear_content_cache();
    }

    /// `Shift+V` — return the display to the previous view. Pops the
    /// view-back stack (pushed by every camera change that reaches the
    /// dispatcher: fit-all, relative origin, explicit zoom) and
    /// restores the camera.
    pub fn push_view_back(&mut self) {
        let (ox, oy, scale) = {
            let cam = self.interaction_state.pcb_canvas.camera.borrow();
            (cam.offset.x, cam.offset.y, cam.scale)
        };
        let stack = &mut self.ui_state.view_back_stack;
        stack.push((ox, oy, scale));
        if stack.len() > 32 {
            stack.remove(0);
        }
    }

    pub fn restore_previous_view(&mut self) {
        let Some((ox, oy, scale)) = self.ui_state.view_back_stack.pop() else {
            return;
        };
        let mut cam = self.interaction_state.pcb_canvas.camera.borrow_mut();
        cam.offset.x = ox;
        cam.offset.y = oy;
        cam.scale = scale;
        drop(cam);
        self.interaction_state.pcb_canvas.clear_content_cache();
        self.interaction_state.pcb_canvas.clear_bg_cache();
    }

    /// `Shift+S` — toggle between Off and the previously selected snap
    /// mode (the mode saved before the last off-toggle).
    pub fn toggle_snap_off(&mut self) {
        let prev = self.ui_state.snap_off_toggle_prev;
        let off = matches!(
            self.ui_state.hotspot_snap,
            oxide_types::snap::HotspotSnapMode::Off
        );
        match prev {
            // Coming back FROM off: restore the saved mode.
            Some(mode) if off => {
                self.ui_state.hotspot_snap = mode;
                self.ui_state.snap_off_toggle_prev = None;
            }
            // Going off: save the live mode, switch off.
            _ => {
                if off {
                    return;
                }
                self.ui_state.snap_off_toggle_prev = Some(self.ui_state.hotspot_snap);
                self.ui_state.hotspot_snap = oxide_types::snap::HotspotSnapMode::Off;
            }
        }
        self.document_state.panel_ctx.hotspot_snap = self.ui_state.hotspot_snap;
    }

    /// `Shift+C` — clear the filter applied to the active document
    /// (selection filter back to all kinds, both mirrors).
    pub fn clear_selection_filter(&mut self) {
        let all: std::collections::HashSet<crate::active_bar::SelectionFilter> =
            crate::active_bar::SelectionFilter::ALL
                .iter()
                .copied()
                .collect();
        self.interaction_state.selection_filters = all.clone();
        self.document_state.panel_ctx.selection_filters = all;
        self.refresh_panel_ctx();
    }

    /// `Shift+X` / `Shift+Z` — convert the selected closed polyline
    /// (its segments' endpoints) into a polygon pour / cutout zone.
    pub fn convert_selection_to_zone(&mut self, fill_type: &'static str) {
        let Some(engine) = self.active_pcb_engine() else {
            return;
        };
        let board = engine.board();
        let mut points: Vec<oxide_types::pcb::Point> = Vec::new();
        for item in engine.selected_items() {
            if item.kind == oxide_engine::SelectedPcbKind::Segment
                && let Some(seg) = board.segments.iter().find(|s| s.uuid == item.uuid)
            {
                for p in [seg.start, seg.end] {
                    if !points.contains(&p) {
                        points.push(p);
                    }
                }
            }
        }
        // Drop the first point so a closed loop isn't duplicated.
        if points.len() > 1 && points.first() == points.last() {
            points.pop();
        }
        if points.len() < 3 {
            return; // not a closed polyline — nothing to convert
        }
        let layer = engine
            .selected_items()
            .first()
            .and_then(|i| {
                board
                    .segments
                    .iter()
                    .find(|s| s.uuid == i.uuid)
                    .map(|s| s.layer.clone())
            })
            .unwrap_or_default();
        let zone = oxide_types::pcb::Zone {
            uuid: uuid::Uuid::new_v4(),
            net: 0,
            net_name: String::new(),
            layer,
            outline: points,
            priority: 0,
            fill_type: fill_type.to_string(),
            thermal_relief: false,
            thermal_gap: 0.0,
            thermal_width: 0.0,
            clearance: 0.0,
            min_thickness: 0.0,
        };
        let uuids: Vec<uuid::Uuid> = engine
            .selected_items()
            .iter()
            .filter(|i| i.kind == oxide_engine::SelectedPcbKind::Segment)
            .map(|i| i.uuid)
            .collect();
        if let Some(engine) = self.active_pcb_engine_mut() {
            for uuid in &uuids {
                drop(engine.execute(oxide_engine::PcbCommand::DeleteSegment { uuid: *uuid }));
            }
            drop(engine.execute(oxide_engine::PcbCommand::AddZone { zone }));
            self.interaction_state.pcb_canvas.clear_content_cache();
            self.refresh_panel_ctx();
        }
    }

    /// `Ctrl+PageUp` — set magnification to a fixed percent at the
    /// cursor (400% for the Altium chord).
    pub fn set_zoom_percent(&mut self, percent: f64) {
        self.push_view_back();
        let scale = (percent / 100.0) * oxide_types::schematic::SCHEMATIC_ZOOM_100_SCALE as f64;
        let mut cam = self.interaction_state.pcb_canvas.camera.borrow_mut();
        cam.scale = (scale as f32).clamp(
            oxide_types::schematic::SCHEMATIC_ZOOM_100_SCALE * 0.25,
            oxide_types::schematic::SCHEMATIC_ZOOM_100_SCALE * 16.0,
        );
        drop(cam);
        self.interaction_state.pcb_canvas.clear_content_cache();
        self.interaction_state.pcb_canvas.clear_bg_cache();
    }

    /// Phase 2 — Altium `PCB:Zoom » Fit Selected Objects`: fit the
    /// camera to the current selection's bounding box. Same contract
    /// as the Find Similar dialog's Zoom Matching: a 2 mm margin so
    /// the selection never sits on the viewport edge. The PCB selection
    /// is read from the engine, the schematic selection from the
    /// active canvas; the fit itself lands in `pending_fit` and the
    /// canvas program applies it through `Camera::fit_rect` on the
    /// next frame (the same hop `FitAll` takes).
    pub fn zoom_to_selection(&mut self) {
        // 2 mm margin — the Find Similar Zoom Matching value.
        const MARGIN: f64 = 2.0;

        if self.has_active_pcb() {
            let Some(engine) = self.active_pcb_engine() else {
                return;
            };
            let board = engine.board();
            let mut bbox: Option<(f64, f64, f64, f64)> = None;
            for item in engine.selected_items() {
                match item.kind {
                    oxide_engine::SelectedPcbKind::Footprint => {
                        if let Some(footprint) =
                            board.footprints.iter().find(|f| f.uuid == item.uuid)
                        {
                            accumulate_bbox(footprint.position.x, footprint.position.y, &mut bbox);
                        }
                    }
                    oxide_engine::SelectedPcbKind::Pad => {
                        if let Some(footprint) = board
                            .footprints
                            .iter()
                            .find(|f| f.pads.iter().any(|p| p.uuid == item.uuid))
                            && let Some(pad) = footprint.pads.iter().find(|p| p.uuid == item.uuid)
                        {
                            // Pad positions are footprint-relative.
                            accumulate_bbox(
                                footprint.position.x + pad.position.x,
                                footprint.position.y + pad.position.y,
                                &mut bbox,
                            );
                        }
                    }
                    oxide_engine::SelectedPcbKind::Segment => {
                        if let Some(segment) = board.segments.iter().find(|s| s.uuid == item.uuid) {
                            accumulate_bbox(segment.start.x, segment.start.y, &mut bbox);
                            accumulate_bbox(segment.end.x, segment.end.y, &mut bbox);
                        }
                    }
                    oxide_engine::SelectedPcbKind::Via => {
                        if let Some(via) = board.vias.iter().find(|v| v.uuid == item.uuid) {
                            accumulate_bbox(via.position.x, via.position.y, &mut bbox);
                        }
                    }
                    oxide_engine::SelectedPcbKind::Zone => {
                        if let Some(zone) = board.zones.iter().find(|z| z.uuid == item.uuid) {
                            for point in &zone.outline {
                                accumulate_bbox(point.x, point.y, &mut bbox);
                            }
                        }
                    }
                    oxide_engine::SelectedPcbKind::Graphic => {}
                }
            }
            if let Some(rect) = margin_rect(bbox, MARGIN) {
                self.interaction_state
                    .pcb_canvas
                    .pending_fit
                    .set(Some(rect));
                self.interaction_state.pcb_canvas.clear_content_cache();
            }
            return;
        }

        if self.has_active_schematic() {
            let canvas = self.interaction_state.active_canvas_mut();
            let mut bbox: Option<(f64, f64, f64, f64)> = None;
            if let Some(snapshot) = canvas.active_snapshot() {
                for item in &canvas.selected {
                    use oxide_types::schematic::SelectedKind;
                    match item.kind {
                        SelectedKind::Symbol => {
                            if let Some(sym) = snapshot.symbols.iter().find(|s| s.uuid == item.uuid)
                            {
                                accumulate_bbox(sym.position.x, sym.position.y, &mut bbox);
                            }
                        }
                        SelectedKind::Wire => {
                            if let Some(wire) = snapshot.wires.iter().find(|w| w.uuid == item.uuid)
                            {
                                accumulate_bbox(wire.start.x, wire.start.y, &mut bbox);
                                accumulate_bbox(wire.end.x, wire.end.y, &mut bbox);
                            }
                        }
                        SelectedKind::Bus => {
                            if let Some(bus) = snapshot.buses.iter().find(|b| b.uuid == item.uuid) {
                                accumulate_bbox(bus.start.x, bus.start.y, &mut bbox);
                                accumulate_bbox(bus.end.x, bus.end.y, &mut bbox);
                            }
                        }
                        SelectedKind::Junction => {
                            if let Some(junction) =
                                snapshot.junctions.iter().find(|j| j.uuid == item.uuid)
                            {
                                accumulate_bbox(
                                    junction.position.x,
                                    junction.position.y,
                                    &mut bbox,
                                );
                            }
                        }
                        SelectedKind::Label => {
                            if let Some(label) =
                                snapshot.labels.iter().find(|l| l.uuid == item.uuid)
                            {
                                accumulate_bbox(label.position.x, label.position.y, &mut bbox);
                            }
                        }
                        SelectedKind::NoConnect => {
                            if let Some(no_connect) =
                                snapshot.no_connects.iter().find(|n| n.uuid == item.uuid)
                            {
                                accumulate_bbox(
                                    no_connect.position.x,
                                    no_connect.position.y,
                                    &mut bbox,
                                );
                            }
                        }
                        SelectedKind::TextNote => {
                            if let Some(note) =
                                snapshot.text_notes.iter().find(|t| t.uuid == item.uuid)
                            {
                                accumulate_bbox(note.position.x, note.position.y, &mut bbox);
                            }
                        }
                        SelectedKind::ChildSheet => {
                            if let Some(child) =
                                snapshot.child_sheets.iter().find(|c| c.uuid == item.uuid)
                            {
                                accumulate_bbox(child.position.x, child.position.y, &mut bbox);
                            }
                        }
                        SelectedKind::BusEntry => {
                            if let Some(entry) =
                                snapshot.bus_entries.iter().find(|e| e.uuid == item.uuid)
                            {
                                accumulate_bbox(entry.position.x, entry.position.y, &mut bbox);
                            }
                        }
                        // Field-level selections have no independent
                        // position of their own — the parent item carries
                        // the geometry.
                        SelectedKind::SheetPin
                        | SelectedKind::SymbolRefField
                        | SelectedKind::SymbolValField
                        | SelectedKind::Drawing => {}
                    }
                }
            }
            if let Some(rect) = margin_rect(bbox, MARGIN) {
                canvas.pending_fit.set(Some(rect));
                canvas.clear_overlay_cache();
            }
        }
    }

    /// Phase 2 — Altium `PCB:Zoom » Refresh/Redraw` (End): invalidate
    /// every render cache on both canvases — background grid, content,
    /// overlays — so the next frame repaints all visible layers from
    /// scratch. The same cache-invalidation contract every geometry
    /// mutation reaches through `clear_content_cache`; Altium surfaces
    /// it as a command so a stale frame can always be forced away.
    pub fn redraw_all_canvases(&mut self) {
        let canvas = self.interaction_state.active_canvas_mut();
        canvas.clear_bg_cache();
        canvas.clear_content_cache();
        canvas.clear_overlay_cache();
        self.interaction_state.pcb_canvas.clear_bg_cache();
        self.interaction_state.pcb_canvas.clear_content_cache();
    }

    /// `Ctrl+End` — move the view to the document's relative origin
    /// (0, 0).
    pub fn goto_relative_origin(&mut self) {
        self.push_view_back();
        let mut cam = self.interaction_state.pcb_canvas.camera.borrow_mut();
        cam.center_on_world(0.0, 0.0);
        drop(cam);
        self.interaction_state.pcb_canvas.clear_content_cache();
        self.interaction_state.pcb_canvas.clear_bg_cache();
    }

    /// `Ctrl+Alt+G` — glossing: merge collinear runs of the selected
    /// route segments into single spans (fewer corners, cleaner
    /// current paths). Undoable per delete/add pair.
    pub fn gloss_selected_routes(&mut self) {
        let Some(engine) = self.active_pcb_engine() else {
            return;
        };
        let board = engine.board();
        let mut chains: Vec<Vec<oxide_types::pcb::Segment>> = Vec::new();
        for item in engine.selected_items() {
            if item.kind == oxide_engine::SelectedPcbKind::Segment
                && let Some(seg) = board.segments.iter().find(|s| s.uuid == item.uuid)
            {
                chains.push(vec![seg.clone()]);
            }
        }
        // Merge each chain's collinear, end-to-end-connected segments.
        let mut replacements: Vec<oxide_types::pcb::Segment> = Vec::new();
        let mut consumed: Vec<uuid::Uuid> = Vec::new();
        for chain in &mut chains {
            let mut merged: Option<oxide_types::pcb::Segment> = None;
            for seg in chain.drain(..) {
                match merged.take() {
                    None => merged = Some(seg),
                    Some(mut acc) => {
                        let collinear = (acc.end.x - acc.start.x).abs() * (seg.end.y - seg.start.y)
                            - (acc.end.y - acc.start.y) * (seg.end.x - seg.start.x);
                        let connected = (acc.end.x - seg.start.x).abs() < 1e-9
                            && (acc.end.y - seg.start.y).abs() < 1e-9;
                        if collinear.abs() < 1e-9 && connected && acc.layer == seg.layer {
                            acc.end = seg.end;
                            merged = Some(acc);
                        } else {
                            // Not mergeable — keep both as-is.
                            replacements.push(acc);
                            replacements.push(seg);
                        }
                    }
                }
            }
            if let Some(acc) = merged {
                consumed.extend(chain.iter().map(|s| s.uuid).collect::<Vec<_>>());
                // The merged span replaces the chain: consume all
                // originals, add one span.
                replacements.push(acc);
            }
        }
        if replacements.is_empty() {
            return;
        }
        if let Some(engine) = self.active_pcb_engine_mut() {
            // Delete every selected segment, then add the merged spans.
            let sel: Vec<uuid::Uuid> = engine
                .selected_items()
                .iter()
                .filter(|i| i.kind == oxide_engine::SelectedPcbKind::Segment)
                .map(|i| i.uuid)
                .collect();
            for uuid in &sel {
                drop(engine.execute(oxide_engine::PcbCommand::DeleteSegment { uuid: *uuid }));
            }
            let _ = consumed; // (kept for clarity — deletions cover them)
            for seg in &replacements {
                drop(engine.execute(oxide_engine::PcbCommand::AddSegment {
                    segment: seg.clone(),
                }));
            }
            self.interaction_state.pcb_canvas.clear_content_cache();
            self.refresh_panel_ctx();
        }
    }

    /// `Alt+Insert` — paste onto the current layer regardless of the
    /// clipboard objects' original layer. Pastes through the normal
    /// clipboard path, then re-layers the newly added PCB primitives.
    pub fn handle_paste_onto_layer(&mut self) {
        let before_segments = self
            .active_pcb_engine()
            .map(|e| e.board().segments.len())
            .unwrap_or(0);
        self.handle_paste_with_offset(5.08, 5.08);
        let Some(engine) = self.active_pcb_engine() else {
            return;
        };
        let new_count = engine.board().segments.len();
        if new_count > before_segments {
            let active_layer = engine
                .board()
                .segments
                .last()
                .map(|s| s.layer.clone())
                .unwrap_or_default();
            // The current routing layer (bottom layer-tabs strip) wins
            // when one is set.
            let layer = self
                .interaction_state
                .pcb_canvas
                .active_layer_mirror
                .borrow()
                .clone()
                .filter(|l| !l.is_empty())
                .unwrap_or(active_layer);
            if let Some(engine) = self.active_pcb_engine_mut() {
                for seg in engine.board_mut().segments.iter_mut().skip(before_segments) {
                    if !layer.is_empty() {
                        seg.layer = layer.clone();
                    }
                }
                self.interaction_state.pcb_canvas.clear_content_cache();
            }
        }
    }

    /// Resolve a pending bare single-key binding after the chord
    /// timeout: the key was held pending because a longer bound chord
    /// shares its first stroke (e.g. bare `R` vs `R I`). Fire it now.
    /// Returns the fired command's task so its effects reach the runtime.
    pub fn fire_pending_chord(&mut self) -> iced::Task<Message> {
        if let Some((window, stroke)) = self.ui_state.chord_pending_single.take() {
            // The held stroke is still in the pending sequence — clear
            // it so the fresh resolve starts from a clean buffer.
            self.ui_state.keymap_pending_sequence.clear();
            self.resolve_keymap_stroke(window, stroke)
        } else {
            iced::Task::none()
        }
    }
}
