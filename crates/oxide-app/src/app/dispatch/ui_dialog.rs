//! Selection filter, grid properties, canvas window events, and measure helpers.
//! Extracted verbatim from `app/dispatch/ui.rs` (ADR-0001).

use super::super::*;

impl Oxide {
    /// Custom Selection Filter modal handler (namespaced family,
    /// ADR-0001 D3). Drives the footprint editor's selection-filter
    /// customization modal.
    pub(crate) fn dispatch_selection_filter_message(
        &mut self,
        msg: SelectionFilterMsg,
    ) -> Task<Message> {
        match msg {
            SelectionFilterMsg::OpenCustom => {
                if let Some(editor) = self.active_footprint_editor() {
                    let f = editor.state.selection_filter;
                    self.ui_state.selection_filter_custom =
                        Some(crate::app::SelectionFilterCustomState {
                            pads: f.pads,
                            tracks: f.tracks,
                            arcs: f.arcs,
                            pours: f.pours,
                            bodies_3d: f.bodies_3d,
                            keepouts: f.keepouts,
                            cutouts: f.cutouts,
                            texts: f.texts,
                            vias: f.vias,
                            regions: f.regions,
                            fills: f.fills,
                            other: f.other,
                        });
                }
                self.finish_update()
            }
            SelectionFilterMsg::CloseCustom => {
                self.ui_state.selection_filter_custom = None;
                self.finish_update()
            }
            SelectionFilterMsg::ToggleCustomKind(kind) => {
                use crate::library::editor::footprint::state::SelectionFilterKind as K;
                if let Some(state) = self.ui_state.selection_filter_custom.as_mut() {
                    match kind {
                        K::Pads => state.pads = !state.pads,
                        K::Tracks => state.tracks = !state.tracks,
                        K::Arcs => state.arcs = !state.arcs,
                        K::Pours => state.pours = !state.pours,
                        K::Bodies3d => state.bodies_3d = !state.bodies_3d,
                        K::Keepouts => state.keepouts = !state.keepouts,
                        K::Cutouts => state.cutouts = !state.cutouts,
                        K::Texts => state.texts = !state.texts,
                        K::Vias => state.vias = !state.vias,
                        K::Regions => state.regions = !state.regions,
                        K::Fills => state.fills = !state.fills,
                        K::Other => state.other = !state.other,
                    }
                }
                self.finish_update()
            }
            SelectionFilterMsg::ApplyCustom => {
                let draft = self.ui_state.selection_filter_custom.take();
                if let (Some(d), Some(editor)) = (draft, self.active_footprint_editor_mut()) {
                    editor.state.selection_filter =
                        crate::library::editor::footprint::state::SelectionFilter {
                            pads: d.pads,
                            tracks: d.tracks,
                            arcs: d.arcs,
                            pours: d.pours,
                            bodies_3d: d.bodies_3d,
                            keepouts: d.keepouts,
                            cutouts: d.cutouts,
                            texts: d.texts,
                            vias: d.vias,
                            regions: d.regions,
                            fills: d.fills,
                            other: d.other,
                        };
                    editor.canvas_cache.clear();
                }
                self.refresh_panel_ctx();
                self.finish_update()
            }
        }
    }

    /// Grid Properties dialog handler (namespaced family, ADR-0001 D3).
    pub(crate) fn dispatch_grid_properties_message(
        &mut self,
        msg: GridPropertiesMsg,
    ) -> Task<Message> {
        match msg {
            GridPropertiesMsg::Open => {
                // Pre-populate from the active footprint editor's
                // current step. No-op for non-footprint tabs (the
                // modal would have nothing to drive).
                let editor_snap = self.active_footprint_editor().map(|e| e.state.snap_options);
                tracing::info!(
                    target: "oxide::ui",
                    has_snap = editor_snap.is_some(),
                    "GridPropertiesOpen received",
                );
                if let Some(opts) = editor_snap {
                    let step = opts.grid_step_mm;
                    let s = format!("{step:.4}");
                    self.ui_state.grid_properties = Some(crate::app::GridPropertiesState {
                        step_x_mm: s.clone(),
                        step_y_mm: s,
                        link_xy: true,
                        fine_display: opts.fine_grid_display,
                        coarse_display: opts.coarse_grid_display,
                        multiplier: opts.coarse_multiplier,
                    });
                }
                self.finish_update()
            }
            GridPropertiesMsg::SetFineDisplay(d) => {
                if let Some(state) = self.ui_state.grid_properties.as_mut() {
                    state.fine_display = d;
                }
                self.finish_update()
            }
            GridPropertiesMsg::SetCoarseDisplay(d) => {
                if let Some(state) = self.ui_state.grid_properties.as_mut() {
                    state.coarse_display = d;
                }
                self.finish_update()
            }
            GridPropertiesMsg::SetMultiplier(m) => {
                if let Some(state) = self.ui_state.grid_properties.as_mut() {
                    state.multiplier = m.max(1);
                }
                self.finish_update()
            }
            GridPropertiesMsg::Close => {
                self.ui_state.grid_properties = None;
                self.finish_update()
            }
            GridPropertiesMsg::SetStepX(value) => {
                if let Some(state) = self.ui_state.grid_properties.as_mut() {
                    state.step_x_mm = value;
                    if state.link_xy {
                        state.step_y_mm = state.step_x_mm.clone();
                    }
                }
                self.finish_update()
            }
            GridPropertiesMsg::SetStepY(value) => {
                if let Some(state) = self.ui_state.grid_properties.as_mut() {
                    state.step_y_mm = value;
                    if state.link_xy {
                        state.step_x_mm = state.step_y_mm.clone();
                    }
                }
                self.finish_update()
            }
            GridPropertiesMsg::ToggleLink => {
                if let Some(state) = self.ui_state.grid_properties.as_mut() {
                    state.link_xy = !state.link_xy;
                    if state.link_xy {
                        // Re-link mirrors X into Y so re-enabling
                        // doesn't keep a desynced pair.
                        state.step_y_mm = state.step_x_mm.clone();
                    }
                }
                self.finish_update()
            }
            GridPropertiesMsg::Apply => {
                // Validate the X step (Y is taken from X for now —
                // single-axis steps in `SnapOptions`; the Y field
                // exists in the dialog for forward compatibility).
                let draft = self.ui_state.grid_properties.clone();
                let parsed_x = draft
                    .as_ref()
                    .and_then(|s| s.step_x_mm.trim().parse::<f64>().ok());
                if let (Some(d), Some(editor)) = (draft, self.active_footprint_editor_mut()) {
                    let opts = &mut editor.state.snap_options;
                    if let Some(step) = parsed_x
                        && step > 0.0
                        && step.is_finite()
                    {
                        opts.grid_step_mm = step;
                    }
                    opts.fine_grid_display = d.fine_display;
                    opts.coarse_grid_display = d.coarse_display;
                    opts.coarse_multiplier = d.multiplier.max(1);
                    // v0.18.21 — mirror onto the active grid row so
                    // multi-grid CRUD stays consistent. The Manager
                    // displays per-row values from `grids[idx]`, so a
                    // commit through the legacy modal must update the
                    // matching row too.
                    let active_idx = editor.state.active_grid_idx;
                    if let Some(row) = editor.state.grids.get_mut(active_idx) {
                        row.step_mm = opts.grid_step_mm;
                        row.fine_display = opts.fine_grid_display;
                        row.coarse_display = opts.coarse_grid_display;
                        row.coarse_multiplier = opts.coarse_multiplier;
                    }
                    editor.canvas_cache.clear();
                }
                self.ui_state.grid_properties = None;
                self.refresh_panel_ctx();
                self.finish_update()
            }
        }
    }

    /// Handle a `CanvasEvent` that originated in a non-main window.
    ///
    /// The canvas event handlers assume `self.interaction_state.canvas`
    /// is the live target. To avoid rewriting hundreds of call sites,
    /// we temporarily swap the per-window canvas into the main slot
    /// (and point `document_state.active_path` at the window's tab
    /// path so engine lookups resolve correctly), run the handler, and
    /// swap back. Writes to other sub-fields of `interaction_state` /
    /// `document_state` still occur — the user experience is that the
    /// non-main window behaves like "the active window" for the
    /// duration of its event.
    ///
    /// **Invariant:** any `Task<Message>` returned by the handler runs
    /// AFTER the swap unwinds. If a handler ever chains
    /// `Task::done(Message::CanvasEvent(..))` expecting to land back
    /// in the window that produced the original event, it must use
    /// `Message::CanvasEventInWindow { window_id, .. }` instead — the
    /// plain `CanvasEvent` form always targets the main window.
    ///
    /// **Panic safety:** the swap is guarded with `catch_unwind` +
    /// `resume_unwind` so a panicking handler still restores both the
    /// canvas slot and `active_path` before the panic propagates.
    pub(super) fn handle_canvas_event_in_window(
        &mut self,
        window_id: iced::window::Id,
        event: crate::canvas::CanvasEvent,
    ) -> iced::Task<Message> {
        use crate::app::state::WindowKind;
        use std::panic::{AssertUnwindSafe, catch_unwind, resume_unwind};

        // Main window → run the handler directly on the legacy canvas.
        if self.ui_state.main_window_id == Some(window_id) {
            return self.handle_canvas_interaction_event(event);
        }

        // Unknown window (closed mid-queue, or never had a canvas) —
        // drop the event. Previously fell through to the main canvas,
        // which could apply a stale undocked click to the main window
        // during the race between `SecondaryWindowClosed` and a queued
        // CanvasEvent.
        if !self.interaction_state.canvases.contains_key(&window_id) {
            return iced::Task::none();
        }

        // Resolve the target tab path. Non-tab windows (detached
        // modals, detached panels) can't host a canvas today, so an
        // event from one is nonsensical — drop it.
        let target_path = match self.ui_state.windows.get(&window_id) {
            Some(WindowKind::UndockedTab { path, .. }) => path.clone(),
            _ => {
                debug_assert!(
                    false,
                    "CanvasEventInWindow for a non-UndockedTab window: {window_id:?}"
                );
                return iced::Task::none();
            }
        };

        // Swap the per-window canvas into the main slot and retarget
        // `active_path` so the handler's engine + canvas accesses hit
        // the window's tab.
        let mut swapped_canvas = self
            .interaction_state
            .canvases
            .remove(&window_id)
            .expect("canvases entry checked above");
        std::mem::swap(&mut self.interaction_state.canvas, &mut swapped_canvas);
        let saved_active_path = self.document_state.active_path.take();
        self.document_state.active_path = Some(target_path);

        // Run the handler. `AssertUnwindSafe` is needed because
        // `&mut self` isn't `UnwindSafe` by default — we're accepting
        // that a panicking handler may leave `self` in a partially
        // mutated state, which is fine as long as the swap itself
        // unwinds deterministically below.
        let task_result = catch_unwind(AssertUnwindSafe(|| {
            self.handle_canvas_interaction_event(event)
        }));

        // Always-run cleanup (runs on success, error return, or panic
        // via resume_unwind below): swap the canvases back and restore
        // the saved active_path. The per-window canvas (now in the
        // main slot) returns to the HashMap; the main canvas (held in
        // `swapped_canvas`) returns to the main slot.
        std::mem::swap(&mut self.interaction_state.canvas, &mut swapped_canvas);
        self.interaction_state
            .canvases
            .insert(window_id, swapped_canvas);
        self.document_state.active_path = saved_active_path;

        match task_result {
            Ok(task) => task,
            Err(payload) => resume_unwind(payload),
        }
    }
}

impl Oxide {
    /// OrCAD X 26.1 layer cycling (H2H-PLAN C6): step the active layer
    /// through the board's VISIBLE layers (wrapping). The pre-cycle
    /// layer + hidden-layer set is saved for
    /// [`Self::recall_last_layer_visibility`]. Applies through the same
    /// mirror + pending-layer contract as `UiMsg::SetActivePcbLayer`.
    pub(super) fn cycle_active_layer(&mut self, direction: i32) {
        let Some(board) = self.active_pcb() else {
            return;
        };
        let layers: Vec<String> = board
            .layers
            .iter()
            .map(|l| l.name.clone())
            .filter(|name| {
                !self
                    .interaction_state
                    .pcb_canvas
                    .hidden_layers
                    .contains(name)
            })
            .collect();
        if layers.is_empty() {
            return;
        }
        let current = self
            .interaction_state
            .pcb_canvas
            .active_layer_mirror
            .borrow()
            .clone();
        // Save the recall state before moving.
        self.ui_state.last_layer_state = Some((
            current.clone(),
            self.interaction_state.pcb_canvas.hidden_layers.clone(),
        ));
        let next = match current
            .as_deref()
            .and_then(|name| layers.iter().position(|l| l == name))
        {
            Some(i) => {
                let n = layers.len() as i32;
                ((i as i32 + direction).rem_euclid(n)) as usize
            }
            // No active layer yet: enter at the first (forward) or last
            // (backward) visible layer.
            None => {
                if direction > 0 {
                    0
                } else {
                    layers.len() - 1
                }
            }
        };
        self.apply_active_layer(&layers[next]);
    }

    /// OrCAD X 26.1 last-visibility recall (H2H-PLAN C6): restore the
    /// layer + hidden-layer set saved before the last cycle. Consumes
    /// the saved state (recall is one-shot).
    pub(super) fn recall_last_layer_visibility(&mut self) {
        if let Some((layer, hidden)) = self.ui_state.last_layer_state.take() {
            self.interaction_state.pcb_canvas.hidden_layers = hidden;
            if let Some(name) = layer {
                self.apply_active_layer(&name);
            }
        }
    }

    /// OrCAD X 26.1 measurement cycling (H2H-PLAN C11):
    /// off → P2PSS → P2PMS → off. Arming starts a fresh point chain;
    /// completed measurements stay retained either way.
    pub(crate) fn cycle_measure_mode(&mut self) {
        use oxide_types::measure::MeasureMode;
        self.ui_state.measure_mode = match self.ui_state.measure_mode {
            None => Some(MeasureMode::P2pss),
            Some(MeasureMode::P2pss) => Some(MeasureMode::P2pms),
            Some(MeasureMode::P2pms) => None,
        };
        self.ui_state.measure_points.clear();
        self.sync_measure_mirror();
    }

    /// Record one clicked (already-snapped) point into the armed
    /// measurement. P2PSS completes + retains at the 2nd point and
    /// keeps the tool armed for the next measurement; P2PMS waits
    /// for [`Self::finish_measure`].
    pub(crate) fn measure_click(&mut self, x: f64, y: f64) {
        let Some(mode) = self.ui_state.measure_mode else {
            return;
        };
        self.ui_state
            .measure_points
            .push(oxide_types::schematic::Point::new(x, y));
        if mode.completes_at(self.ui_state.measure_points.len()) {
            self.finish_measure();
        } else {
            self.sync_measure_mirror();
        }
    }

    /// Complete the in-progress measurement (if it has enough
    /// points) and retain it on the canvas.
    pub(crate) fn finish_measure(&mut self) {
        let Some(mode) = self.ui_state.measure_mode else {
            return;
        };
        let points = std::mem::take(&mut self.ui_state.measure_points);
        let id = self.ui_state.measure_next_id;
        if let Some(done) = oxide_types::measure::complete_measurement(id, mode, points) {
            self.ui_state.measure_next_id += 1;
            crate::diagnostics::log_info(format!(
                "{} measurement: {:.3} mm",
                done.mode.label(),
                done.length_mm
            ));
            self.ui_state.retained_measurements.push(done);
        }
        self.sync_measure_mirror();
    }

    /// Mirror retained + in-progress measurements into the PCB
    /// canvas draw path (the canvas Program cannot read UiState).
    pub(crate) fn sync_measure_mirror(&mut self) {
        *self
            .interaction_state
            .pcb_canvas
            .measure_mirror
            .borrow_mut() = (
            self.ui_state.retained_measurements.clone(),
            self.ui_state.measure_points.clone(),
            self.ui_state.measure_mode,
        );
        self.interaction_state.pcb_canvas.clear_content_cache();
    }

    /// Apply an active layer through the canvas mirror + pending-layer
    /// contract (same path as `UiMsg::SetActivePcbLayer`).
    fn apply_active_layer(&mut self, name: &str) {
        *self
            .interaction_state
            .pcb_canvas
            .active_layer_mirror
            .borrow_mut() = Some(name.to_string());
        *self
            .interaction_state
            .pcb_canvas
            .pending_active_layer
            .borrow_mut() = Some(name.to_string());
        self.interaction_state.pcb_canvas.clear_content_cache();
        self.interaction_state.pcb_canvas.clear_bg_cache();
    }
}

/// Resolve one axis op into a uuid → target-coordinate map.
///
/// Shared arithmetic for both align paths (PCB + schematic), mirroring
/// the per-axis maths of `Oxide::align_selected`: extremes for
/// Left/Right/Top/Bottom, the mean for the centring ops, and equal
/// gaps between the fixed extremes for the Distribute ops (which need
/// ≥3 anchors — with fewer, distribute degrades to no move, the same
/// guard `align_selected` applies).
pub(super) fn axis_targets(
    pairs: &[(uuid::Uuid, f64)],
    op: Option<AlignAxisOp>,
) -> Option<std::collections::HashMap<uuid::Uuid, f64>> {
    let op = op?;
    if pairs.is_empty() {
        return None;
    }
    let coords: Vec<f64> = pairs.iter().map(|(_, c)| *c).collect();
    let min = coords.iter().cloned().fold(f64::INFINITY, f64::min);
    let max = coords.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
    let mean = coords.iter().sum::<f64>() / coords.len() as f64;

    let mut targets = std::collections::HashMap::new();
    match op {
        AlignAxisOp::Left | AlignAxisOp::Top => {
            for (uuid, _) in pairs {
                targets.insert(*uuid, min);
            }
        }
        AlignAxisOp::Right | AlignAxisOp::Bottom => {
            for (uuid, _) in pairs {
                targets.insert(*uuid, max);
            }
        }
        AlignAxisOp::CenterH | AlignAxisOp::CenterV => {
            for (uuid, _) in pairs {
                targets.insert(*uuid, mean);
            }
        }
        AlignAxisOp::DistributeH | AlignAxisOp::DistributeV => {
            if pairs.len() < 3 {
                return None;
            }
            // Keep the extreme anchors fixed; space the in-between
            // anchors at equal centre-to-centre gaps (Altium
            // "Distribute Horizontally/Vertically").
            let mut sorted: Vec<usize> = (0..pairs.len()).collect();
            sorted.sort_by(|&a, &b| coords[a].total_cmp(&coords[b]));
            let n = sorted.len();
            let step = (max - min) / (n - 1) as f64;
            for (index, &idx) in sorted.iter().enumerate() {
                targets.insert(pairs[idx].0, min + step * index as f64);
            }
        }
    }
    Some(targets)
}

/// Grow a selection bounding box to include one world point (Phase 2
/// `zoom_to_selection`). `None` seeds the box at the point itself.
pub(super) fn accumulate_bbox(x: f64, y: f64, bbox: &mut Option<(f64, f64, f64, f64)>) {
    *bbox = Some(match *bbox {
        Some((min_x, min_y, max_x, max_y)) => {
            (min_x.min(x), min_y.min(y), max_x.max(x), max_y.max(y))
        }
        None => (x, y, x, y),
    });
}

/// Turn a world bounding box into the `pending_fit` rectangle: the box
/// grown by `margin` on every side, with a 1 mm minimum extent so a
/// single-point selection still yields a usable fit target. Same
/// construction as the Find Similar dialog's Zoom Matching path.
pub(super) fn margin_rect(
    bbox: Option<(f64, f64, f64, f64)>,
    margin: f64,
) -> Option<iced::Rectangle> {
    let (min_x, min_y, max_x, max_y) = bbox?;
    Some(iced::Rectangle::new(
        iced::Point::new((min_x - margin) as f32, (min_y - margin) as f32),
        iced::Size::new(
            ((max_x - min_x) + margin * 2.0).max(1.0) as f32,
            ((max_y - min_y) + margin * 2.0).max(1.0) as f32,
        ),
    ))
}
