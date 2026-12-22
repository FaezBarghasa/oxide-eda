use super::super::*;

impl Oxide {
    /// Break the wire under the cursor (Altium E key): split the segment
    /// at the cursor position into two, leaving a small gap. No-op when
    /// no PCB is active or no segment is under the cursor.
    pub(crate) fn handle_break_wire_requested(&mut self) {
        if !self.has_active_pcb() {
            return;
        }
        // Convert the screen-space cursor to world (mm) using the active
        // canvas camera. `live_camera()` returns (offset_x, offset_y, scale);
        // world = (screen - offset) / scale.
        let (off_x, off_y, scale) = self.interaction_state.active_canvas().live_camera();
        let world_x = (self.ui_state.cursor_x - f64::from(off_x)) / f64::from(scale);
        let world_y = (self.ui_state.cursor_y - f64::from(off_y)) / f64::from(scale);
        // Find the copper element under the cursor; only segments (tracks)
        // are breakable.
        let hit = self
            .active_pcb_engine()
            .and_then(|e| e.hit_test(world_x, world_y));
        let Some(hit) = hit else {
            return;
        };
        if !matches!(hit.kind, oxide_engine::SelectedPcbKind::Segment) {
            return;
        }
        let seg_uuid = hit.uuid;
        // Locate the segment in the board and clone its geometry so we can
        // release the immutable borrow before mutating via apply_pcb_command.
        let Some(board) = self.active_pcb() else {
            return;
        };
        let Some(seg) = board.segments.iter().find(|s| s.uuid == seg_uuid) else {
            return;
        };
        let start = seg.start;
        let end = seg.end;
        let width = seg.width;
        let layer = seg.layer.clone();
        let net = seg.net;
        // Project the cursor onto the segment's line and split there, leaving
        // a small gap on each side of the split point.
        let dx = end.x - start.x;
        let dy = end.y - start.y;
        let len_sq = dx * dx + dy * dy;
        if len_sq < 1e-9 {
            return;
        }
        // Parameter t in [0,1] of the cursor along the segment.
        let t = ((world_x - start.x) * dx + (world_y - start.y) * dy) / len_sq;
        let t = t.clamp(0.0, 1.0);
        // Unit direction from start to end.
        let len = len_sq.sqrt();
        let ux = dx / len;
        let uy = dy / len;
        const GAP_MM: f64 = 0.25;
        // Split point and the two gap-offset endpoints.
        let split_x = start.x + dx * t;
        let split_y = start.y + dy * t;
        let end1_x = split_x - ux * GAP_MM;
        let end1_y = split_y - uy * GAP_MM;
        let start2_x = split_x + ux * GAP_MM;
        let start2_y = split_y + uy * GAP_MM;
        // Commit: delete the original, add the two halves.
        self.apply_pcb_command(oxide_engine::PcbCommand::DeleteSegment { uuid: seg_uuid });
        self.apply_pcb_command(oxide_engine::PcbCommand::AddSegment {
            segment: oxide_types::pcb::Segment {
                uuid: uuid::Uuid::new_v4(),
                start,
                end: oxide_types::pcb::Point::new(end1_x, end1_y),
                width,
                layer: layer.clone(),
                net,
            },
        });
        self.apply_pcb_command(oxide_engine::PcbCommand::AddSegment {
            segment: oxide_types::pcb::Segment {
                uuid: uuid::Uuid::new_v4(),
                start: oxide_types::pcb::Point::new(start2_x, start2_y),
                end,
                width,
                layer,
                net,
            },
        });
    }

    pub(crate) fn handle_selection_delete_requested(&mut self) {
        // Phase 4.3 — PCB objects delete through their own commands
        // (Altium's Delete removes the right-clicked primitive):
        // segment / via / footprint / zone each have a PcbCommand.
        if self.has_active_pcb() {
            let items: Vec<(uuid::Uuid, oxide_engine::SelectedPcbKind)> = self
                .active_pcb_engine()
                .map(|e| {
                    e.selected_items()
                        .iter()
                        .map(|s| (s.uuid, s.kind))
                        .collect()
                })
                .unwrap_or_default();
            for (uuid, kind) in items {
                use oxide_engine::{PcbCommand, SelectedPcbKind};
                let cmd = match kind {
                    SelectedPcbKind::Footprint | SelectedPcbKind::Pad => {
                        PcbCommand::DeleteFootprint { uuid }
                    }
                    SelectedPcbKind::Segment => PcbCommand::DeleteSegment { uuid },
                    SelectedPcbKind::Via => PcbCommand::DeleteVia { uuid },
                    SelectedPcbKind::Zone => PcbCommand::DeleteZone { uuid },
                    SelectedPcbKind::Graphic => continue,
                };
                self.apply_pcb_command(cmd);
            }
            return;
        }
        if let Some(engine) = self.document_state.active_engine()
            && engine.has_selected_items(&self.interaction_state.active_canvas().selected)
            && self.apply_engine_command(
                oxide_engine::Command::DeleteSelection {
                    items: self.interaction_state.active_canvas().selected.clone(),
                },
                true,
                true,
            )
        {
            self.interaction_state.active_canvas_mut().selected.clear();
        }
    }

    pub(crate) fn handle_undo_requested(&mut self) {
        // If the active tab is a symbol editor, delegate undo to it.
        if let Some(active_tab) = self.document_state.tabs.get(self.document_state.active_tab)
            && let Some(path) = active_tab.kind.as_symbol_editor().cloned()
        {
            if let Some(editor) = self.document_state.symbol_editors.get_mut(&path)
                && let Some(snapshot) = editor.undo_snapshots.pop()
            {
                let current = editor.primitive().clone();
                editor.redo_snapshots.push(current);
                *editor.primitive_mut() = snapshot;
                editor.mid_drag = false;
                editor.selected = None;
                editor.dirty = true;
                editor.canvas_cache.clear();
                self.refresh_panel_ctx();
            }
            return;
        }

        // v0.24 Phase 1 (Track B) — footprint editor undo. When the
        // active tab is a footprint editor, route through that
        // editor's per-instance history stack instead of the
        // schematic engine. Schematic + PCB tabs continue to use
        // the engine path below.
        if let Some(path) = self.active_footprint_editor_path()
            && let Some(editor) = self.document_state.footprint_editors.get_mut(&path)
        {
            if editor.undo() {
                self.refresh_panel_ctx();
            }
            return;
        }

        if self.has_active_pcb() {
            if self.undo_pcb() {
                self.refresh_panel_ctx();
            }
            return;
        }

        // Net-colour floods aren't persisted to the Standard document so
        // they don't enter the engine's history. Check the app-level
        // net_color_undo stack first; only fall through to the engine
        // when no net-colour action is pending.
        if let Some(prev) = self.ui_state.net_color_undo.pop() {
            self.ui_state.wire_color_overrides = prev.clone();
            self.interaction_state
                .active_canvas_mut()
                .clear_content_cache();
            return;
        }
        let undone = self.apply_engine_undo(true);

        if undone {
            self.interaction_state.active_canvas_mut().selected.clear();
        }
    }

    pub(crate) fn handle_redo_requested(&mut self) {
        // If the active tab is a symbol editor, delegate redo to it.
        if let Some(active_tab) = self.document_state.tabs.get(self.document_state.active_tab)
            && let Some(path) = active_tab.kind.as_symbol_editor().cloned()
        {
            if let Some(editor) = self.document_state.symbol_editors.get_mut(&path)
                && let Some(snapshot) = editor.redo_snapshots.pop()
            {
                let current = editor.primitive().clone();
                editor.undo_snapshots.push(current);
                *editor.primitive_mut() = snapshot;
                editor.mid_drag = false;
                editor.selected = None;
                editor.dirty = true;
                editor.canvas_cache.clear();
                self.refresh_panel_ctx();
            }
            return;
        }

        // v0.24 Phase 1 (Track B) — same fork as undo.
        if let Some(path) = self.active_footprint_editor_path()
            && let Some(editor) = self.document_state.footprint_editors.get_mut(&path)
        {
            if editor.redo() {
                self.refresh_panel_ctx();
            }
            return;
        }

        if self.has_active_pcb() {
            if self.redo_pcb() {
                self.refresh_panel_ctx();
            }
            return;
        }
        let redone = self.apply_engine_redo(true);

        if redone {
            self.interaction_state.active_canvas_mut().selected.clear();
        }
    }

    pub(crate) fn handle_selection_rotate_requested(&mut self) {
        if self.has_active_pcb() {
            let uuids: Vec<uuid::Uuid> = self
                .active_pcb_engine()
                .map(|e| {
                    e.selected_items()
                        .iter()
                        .filter(|s| s.kind == oxide_engine::SelectedPcbKind::Footprint)
                        .map(|s| s.uuid)
                        .collect()
                })
                .unwrap_or_default();
            for uuid in uuids {
                self.apply_pcb_command(oxide_engine::PcbCommand::RotateFootprint {
                    uuid,
                    delta_deg: 90.0,
                });
            }
            return;
        }
        if let Some(engine) = self.document_state.active_engine()
            && engine.selection_is_single_symbol(&self.interaction_state.active_canvas().selected)
        {
            self.apply_engine_command(
                oxide_engine::Command::RotateSelection {
                    items: self.interaction_state.active_canvas().selected.clone(),
                    angle_degrees: 90.0,
                },
                true,
                true,
            );
        }
    }

    pub(crate) fn handle_selection_mirror_x_requested(&mut self) {
        if let Some(engine) = self.document_state.active_engine()
            && engine.selection_is_single_symbol(&self.interaction_state.active_canvas().selected)
        {
            self.apply_engine_command(
                oxide_engine::Command::MirrorSelection {
                    items: self.interaction_state.active_canvas().selected.clone(),
                    axis: oxide_engine::MirrorAxis::Vertical,
                },
                true,
                true,
            );
        }
    }

    pub(crate) fn handle_selection_mirror_y_requested(&mut self) {
        if let Some(engine) = self.document_state.active_engine()
            && engine.selection_is_single_symbol(&self.interaction_state.active_canvas().selected)
        {
            self.apply_engine_command(
                oxide_engine::Command::MirrorSelection {
                    items: self.interaction_state.active_canvas().selected.clone(),
                    axis: oxide_engine::MirrorAxis::Horizontal,
                },
                true,
                true,
            );
        }
    }

    pub(crate) fn handle_update_drawing_field(
        &mut self,
        target_uuid: uuid::Uuid,
        edit: crate::app::contracts::DrawingFieldEdit,
    ) -> iced::Task<crate::app::Message> {
        use oxide_types::schematic::SchDrawing;
        let Some(engine) = self.document_state.active_engine() else {
            return iced::Task::none();
        };
        let doc = engine.document();
        let Some(current) = doc
            .drawings
            .iter()
            .find(|d| {
                let u = match d {
                    SchDrawing::Line { uuid, .. }
                    | SchDrawing::Rect { uuid, .. }
                    | SchDrawing::Circle { uuid, .. }
                    | SchDrawing::Arc { uuid, .. }
                    | SchDrawing::Polyline { uuid, .. } => *uuid,
                };
                u == target_uuid
            })
            .cloned()
        else {
            return iced::Task::none();
        };
        let next = apply_drawing_edit(current, edit);
        if let Some(next) = next {
            self.apply_engine_command(
                oxide_engine::Command::UpdateSchDrawing { drawing: next },
                true,
                true,
            );
        }
        iced::Task::none()
    }

    pub(crate) fn handle_cross_probe(&mut self) -> iced::Task<Message> {
        let active_tab_idx = self.document_state.active_tab;
        let Some(active_tab) = self.document_state.tabs.get(active_tab_idx) else {
            return iced::Task::none();
        };

        match &active_tab.kind {
            TabKind::Schematic => {
                let ref_opt = if let Some(engine) = self.document_state.active_engine() {
                    let selected_uuids: Vec<uuid::Uuid> = self
                        .interaction_state
                        .active_canvas()
                        .selected
                        .iter()
                        .filter(|item| item.kind == oxide_types::schematic::SelectedKind::Symbol)
                        .map(|item| item.uuid)
                        .collect();
                    engine
                        .document()
                        .symbols
                        .iter()
                        .find(|s| selected_uuids.contains(&s.uuid))
                        .map(|s| s.reference.clone())
                } else {
                    None
                };

                if let Some(target_ref) = ref_opt
                    && let Some((pcb_idx, pcb_tab)) = self
                        .document_state
                        .tabs
                        .iter()
                        .enumerate()
                        .find(|(_, t)| matches!(t.kind, TabKind::Pcb))
                {
                    let pcb_path = pcb_tab.path.clone();
                    self.document_state.active_tab = pcb_idx;
                    self.document_state.active_path = Some(pcb_path);

                    // Locate footprint on PCB, select it, and center camera
                    let mut fp_target = None;
                    if let Some(engine) = self.active_pcb_engine_mut() {
                        if let Some(fp) = engine
                            .board()
                            .footprints
                            .iter()
                            .find(|f| f.reference.eq_ignore_ascii_case(&target_ref))
                        {
                            fp_target = Some((fp.uuid, fp.position.x as f32, fp.position.y as f32));
                        }
                        if let Some((fp_uuid, _, _)) = fp_target {
                            engine.set_selection(vec![oxide_engine::pcb::SelectedPcbItem {
                                uuid: fp_uuid,
                                kind: oxide_engine::pcb::SelectedPcbKind::Footprint,
                                name: Some(target_ref.clone()),
                            }]);
                        }
                    }

                    if let Some((_, x, y)) = fp_target {
                        self.interaction_state.pcb_canvas.center_on_world(x, y);
                        self.interaction_state.pcb_canvas.clear_bg_cache();
                        self.interaction_state.pcb_canvas.clear_content_cache();
                    }
                    self.sync_pcb_canvas_from_visible_board();
                }
            }
            TabKind::Pcb => {
                let target_ref = self.active_pcb_engine().and_then(|e| {
                    let selected_uuids: Vec<uuid::Uuid> =
                        e.selected_items().iter().map(|s| s.uuid).collect();
                    e.board()
                        .footprints
                        .iter()
                        .find(|f| selected_uuids.contains(&f.uuid))
                        .map(|f| f.reference.clone())
                        .or_else(|| e.board().footprints.first().map(|f| f.reference.clone()))
                });

                if let Some(target_ref) = target_ref
                    && let Some((sch_idx, sch_tab)) = self
                        .document_state
                        .tabs
                        .iter()
                        .enumerate()
                        .find(|(_, t)| matches!(t.kind, TabKind::Schematic))
                {
                    let sch_path = sch_tab.path.clone();
                    self.document_state.active_tab = sch_idx;
                    self.document_state.active_path = Some(sch_path.clone());

                    // Locate matching symbol in schematic, select it, and center camera
                    let mut sym_target = None;
                    if let Some(engine) = self.document_state.engines.get_mut(&sch_path)
                        && let Some(sym) = engine
                            .document()
                            .symbols
                            .iter()
                            .find(|s| s.reference.eq_ignore_ascii_case(&target_ref))
                    {
                        sym_target = Some((sym.uuid, sym.position.x as f32, sym.position.y as f32));
                    }

                    if let Some((sym_uuid, x, y)) = sym_target {
                        let canvas = self.interaction_state.active_canvas_mut();
                        canvas.selected.clear();
                        canvas
                            .selected
                            .push(oxide_types::schematic::SelectedItem::new(
                                sym_uuid,
                                oxide_types::schematic::SelectedKind::Symbol,
                            ));
                        canvas.center_on_world(x, y);
                    }
                }
            }
            _ => {}
        }
        iced::Task::none()
    }
}

/// Patch a `SchDrawing` with a single field edit. Mutates a cloned
/// copy in place to avoid rebuilding every SchDrawing variant — and
/// to preserve every future field (stroke_color et al) automatically.
/// Returns `None` when the edit is incompatible with the drawing
/// variant (e.g. `ArcRadius` on a Rect). Arc edits convert the
/// Altium-style (center, radius, start/end angle) fields back to
/// Standard's stored (start, mid, end) triple.
fn apply_drawing_edit(
    current: oxide_types::schematic::SchDrawing,
    edit: crate::app::contracts::DrawingFieldEdit,
) -> Option<oxide_types::schematic::SchDrawing> {
    use crate::app::contracts::DrawingFieldEdit as E;
    use oxide_types::schematic::{Point, SchDrawing, circumcircle};
    let mut next = current;
    match (&mut next, edit) {
        // Stroke width applies to every variant.
        (
            SchDrawing::Line { width, .. }
            | SchDrawing::Rect { width, .. }
            | SchDrawing::Circle { width, .. }
            | SchDrawing::Arc { width, .. }
            | SchDrawing::Polyline { width, .. },
            E::Width(w),
        ) => {
            *width = w.max(0.0);
        }
        // Fill applies to filled variants only.
        (
            SchDrawing::Rect { fill, .. }
            | SchDrawing::Circle { fill, .. }
            | SchDrawing::Polyline { fill, .. },
            E::Fill(f),
        ) => {
            *fill = f;
        }
        // Stroke colour: every variant carries an Option<StrokeColor>.
        (
            SchDrawing::Line { stroke_color, .. }
            | SchDrawing::Rect { stroke_color, .. }
            | SchDrawing::Circle { stroke_color, .. }
            | SchDrawing::Arc { stroke_color, .. }
            | SchDrawing::Polyline { stroke_color, .. },
            E::StrokeColor(c),
        ) => {
            *stroke_color = c;
        }
        // Line endpoints
        (SchDrawing::Line { start, .. }, E::LineStartX(v)) => start.x = v,
        (SchDrawing::Line { start, .. }, E::LineStartY(v)) => start.y = v,
        (SchDrawing::Line { end, .. }, E::LineEndX(v)) => end.x = v,
        (SchDrawing::Line { end, .. }, E::LineEndY(v)) => end.y = v,
        // Rect position / size — preserved by repositioning start/end.
        (SchDrawing::Rect { start, end, .. }, E::RectStartX(v)) => {
            let w_mm = (start.x.max(end.x)) - (start.x.min(end.x));
            *start = Point::new(v, start.y.min(end.y));
            *end = Point::new(v + w_mm, start.y.max(end.y));
        }
        (SchDrawing::Rect { start, end, .. }, E::RectStartY(v)) => {
            let h_mm = (end.y - start.y).abs();
            let x0 = start.x.min(end.x);
            let x1 = start.x.max(end.x);
            *start = Point::new(x0, v);
            *end = Point::new(x1, v + h_mm);
        }
        (SchDrawing::Rect { start, end, .. }, E::RectWidthMm(v)) => {
            let x0 = start.x.min(end.x);
            let y0 = start.y.min(end.y);
            let y1 = start.y.max(end.y);
            *start = Point::new(x0, y0);
            *end = Point::new(x0 + v.max(0.01), y1);
        }
        (SchDrawing::Rect { start, end, .. }, E::RectHeightMm(v)) => {
            let x0 = start.x.min(end.x);
            let x1 = start.x.max(end.x);
            let y0 = start.y.min(end.y);
            *start = Point::new(x0, y0);
            *end = Point::new(x1, y0 + v.max(0.01));
        }
        // Circle
        (SchDrawing::Circle { center, .. }, E::CircleCenterX(v)) => center.x = v,
        (SchDrawing::Circle { center, .. }, E::CircleCenterY(v)) => center.y = v,
        (SchDrawing::Circle { radius, .. }, E::CircleRadius(v)) => *radius = v.max(0.01),
        // Arc — needs full (start,mid,end) reconstruction so it's
        // handled separately (original values live inside `next`).
        (
            SchDrawing::Arc { .. },
            edit @ (E::ArcCenterX(_)
            | E::ArcCenterY(_)
            | E::ArcRadius(_)
            | E::ArcStartAngle(_)
            | E::ArcEndAngle(_)),
        ) => {
            if let SchDrawing::Arc {
                start, mid, end, ..
            } = &mut next
            {
                let (cx, cy, r) =
                    circumcircle(*start, *mid, *end).unwrap_or((start.x, start.y, 1.0));
                let mut ncx = cx;
                let mut ncy = cy;
                let mut nr = r;
                let mut nsa = (start.y - cy).atan2(start.x - cx);
                let mut nea = (end.y - cy).atan2(end.x - cx);
                match edit {
                    E::ArcCenterX(v) => ncx = v,
                    E::ArcCenterY(v) => ncy = v,
                    E::ArcRadius(v) => nr = v.max(0.01),
                    E::ArcStartAngle(deg) => nsa = deg.to_radians(),
                    E::ArcEndAngle(deg) => nea = deg.to_radians(),
                    _ => {}
                }
                // Preserve original sweep proportion for mid.
                let orig_sweep = {
                    let s = normalize_rad((start.y - cy).atan2(start.x - cx));
                    let m = normalize_rad((mid.y - cy).atan2(mid.x - cx));
                    let e = normalize_rad((end.y - cy).atan2(end.x - cx));
                    let s_to_m = norm_ccw(s, m);
                    let s_to_e = norm_ccw(s, e);
                    if s_to_e.abs() < 1e-9 {
                        0.5
                    } else {
                        s_to_m / s_to_e
                    }
                };
                let ccw = norm_ccw(normalize_rad(nsa), normalize_rad(nea));
                let mid_angle = nsa + ccw * orig_sweep;
                *start = Point::new(ncx + nr * nsa.cos(), ncy + nr * nsa.sin());
                *mid = Point::new(ncx + nr * mid_angle.cos(), ncy + nr * mid_angle.sin());
                *end = Point::new(ncx + nr * nea.cos(), ncy + nr * nea.sin());
            }
        }
        _ => return None,
    }
    Some(next)
}

fn normalize_rad(a: f64) -> f64 {
    use std::f64::consts::TAU;
    let mut t = a % TAU;
    if t < 0.0 {
        t += TAU;
    }
    t
}

fn norm_ccw(a: f64, b: f64) -> f64 {
    use std::f64::consts::TAU;
    let d = b - a;
    if d < 0.0 { d + TAU } else { d }
}
