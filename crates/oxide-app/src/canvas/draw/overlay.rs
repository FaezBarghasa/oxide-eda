use super::super::*;

impl SchematicCanvas<'_> {
    /// Layer 4 — every-frame overlay: cursor HUD, in-progress previews,
    /// placement ghosts, and drag guides, composed in the original order.
    pub(in crate::canvas) fn draw_overlay(
        &self,
        state: &CanvasState,
        renderer: &Renderer,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> canvas::Geometry {
        let cam = self.camera();
        let mut frame = canvas::Frame::new(renderer, bounds.size());

        if let Some(cursor_pos) = cursor.position_in(bounds) {
            // Snap cursor visuals to the grid so they match where the click
            // will commit.
            let cursor_pos = if self.prefs.snap_enabled && self.prefs.snap_grid_mm > 0.0 {
                let w = cam.screen_to_world(cursor_pos, bounds);
                let g = self.prefs.snap_grid_mm as f32;
                let snapped_w = iced::Point::new((w.x / g).round() * g, (w.y / g).round() * g);
                cam.world_to_screen(snapped_w, bounds)
            } else {
                cursor_pos
            };

            self.draw_placement_x(&mut frame, cursor_pos, bounds);
            self.draw_net_color_pen(&mut frame, cursor_pos);
            self.draw_shape_preview(&mut frame, bounds, cursor_pos);
            self.draw_polyline_preview(&mut frame, bounds, cursor_pos);
            self.draw_arc_preview(&mut frame, bounds, cursor_pos);
            self.draw_lasso_preview(&mut frame, bounds, cursor_pos);
            self.draw_wire_preview(&mut frame, bounds, cursor_pos);
            self.draw_ghost_symbol(&mut frame, bounds, cursor_pos);
            self.draw_ghost_text(&mut frame, bounds, cursor_pos);
            self.draw_ghost_label(&mut frame, bounds, cursor_pos);
            self.draw_tool_chip(&mut frame, bounds, cursor_pos);
        }

        self.draw_move_guides(&mut frame, state, bounds);
        self.draw_select_rect(&mut frame, state, bounds);

        frame.into_geometry()
    }

    /// Unified gray placement crosshair shown for every tool/placement mode.
    pub(in crate::canvas) fn draw_placement_x(
        &self,
        frame: &mut canvas::Frame,
        cursor_pos: iced::Point,
        bounds: Rectangle,
    ) {
        // Altium-style placement crosshair: the unified cursor glyph
        // shown for every tool/placement mode. Since H2H-PLAN C5 the
        // glyph shape/colour/angle come from the OrCAD X 26.1 cursor
        // customization (Preferences > Appearance > Canvas Cursor);
        // the default (Cross / Gray / 0°) reproduces the pre-C5 gray
        // diagonal X exactly.
        let placement_active = self.pending_net_color.is_some()
            || self.lasso_polygon.is_some()
            || self.drawing_mode
            || self.tool_preview.is_some()
            || self.ghost_label.is_some()
            || self.ghost_symbol.is_some()
            || self.ghost_text.is_some()
            || !self.arc_points.is_empty()
            || !self.polyline_points.is_empty()
            || self.reorder_picker_armed
            || self.shape_anchor.is_some();
        if placement_active {
            use crate::render_config::{CursorStyle, cursor_half_arms};
            // Cross endpoints were (±14, ±14) — unit diagonals at
            // 14*sqrt(2). InfiniteCross arms span the whole canvas.
            let arm_len = match self.prefs.cursor_style {
                CursorStyle::Cross => 14.0 * std::f32::consts::SQRT_2,
                CursorStyle::Octal => 14.0,
                CursorStyle::InfiniteCross => bounds.width.max(bounds.height) * 0.5,
            };
            let stroke = canvas::Stroke::default()
                .with_color({
                    let c = self.prefs.cursor_color.to_iced();
                    Color::from_rgba(c.r, c.g, c.b, 0.9)
                })
                .with_width(1.5);
            for [dx, dy] in cursor_half_arms(self.prefs.cursor_style, self.prefs.cursor_angle_deg) {
                let end =
                    iced::Point::new(cursor_pos.x + dx * arm_len, cursor_pos.y + dy * arm_len);
                let arm = canvas::Path::line(cursor_pos, end);
                frame.stroke(&arm, stroke);
            }
        }
    }

    /// Net-color "pencil" affordance drawn while a net color is armed.
    pub(in crate::canvas) fn draw_net_color_pen(
        &self,
        frame: &mut canvas::Frame,
        cursor_pos: iced::Point,
    ) {
        // Net-color pen affordance — a diagonal "pencil" mark
        // anchored to the cursor, filled with the armed color.
        // iced's mouse cursor set only exposes Crosshair, so we
        // paint our own pencil glyph on the canvas to make the
        // mode visually obvious.
        if let Some(c) = self.pending_net_color {
            let body = if c.a == 0 {
                // Clear-mode sentinel — render a grey pencil so
                // the user still sees the armed state.
                Color::from_rgb(0.75, 0.75, 0.75)
            } else {
                Color::from_rgb8(c.r, c.g, c.b)
            };
            let tip = iced::Point::new(cursor_pos.x + 4.0, cursor_pos.y + 4.0);
            let butt = iced::Point::new(cursor_pos.x + 22.0, cursor_pos.y + 22.0);
            // Shaft (fat colored line)
            let shaft = canvas::Path::line(tip, butt);
            frame.stroke(
                &shaft,
                canvas::Stroke::default().with_color(body).with_width(6.0),
            );
            // Dark outline for contrast on light backgrounds
            frame.stroke(
                &shaft,
                canvas::Stroke::default()
                    .with_color(Color::from_rgba(0.0, 0.0, 0.0, 0.45))
                    .with_width(1.0),
            );
            // Small triangle at tip to look like a pencil nib
            let nib = canvas::Path::new(|b| {
                b.move_to(tip);
                b.line_to(iced::Point::new(tip.x + 3.0, tip.y - 2.0));
                b.line_to(iced::Point::new(tip.x - 2.0, tip.y + 3.0));
                b.close();
            });
            frame.fill(&nib, Color::from_rgb(0.15, 0.15, 0.15));
        }
    }

    /// Tool-name chip beside the snapped placement point for line tools.
    pub(in crate::canvas) fn draw_tool_chip(
        &self,
        frame: &mut canvas::Frame,
        bounds: Rectangle,
        cursor_pos: iced::Point,
    ) {
        let cam = self.camera();
        // Tool-specific cursor marker: a bright X that locks onto
        // the grid dot the next click will commit to (when snap is
        // enabled), so the user can see exactly where the wire/bus
        // endpoint will land. Altium's placement tag follows the
        // snapped point, not the raw cursor.
        //
        // Only show the X for "line-drawing" tools (wire/bus/etc.)
        // that DON'T already have a ghost preview of what's being
        // placed — the ghost shows the click target for those,
        // and doubling up with an X clutters the cursor.
        let has_ghost =
            self.ghost_label.is_some() || self.ghost_symbol.is_some() || self.ghost_text.is_some();
        if let Some(ref label) = self.tool_preview
            && !has_ghost
        {
            let snapped_screen = if self.prefs.snap_enabled && self.prefs.snap_grid_mm > 0.0 {
                let world = cam.screen_to_world(cursor_pos, bounds);
                let g = self.prefs.snap_grid_mm as f32;
                let sx = (world.x / g).round() * g;
                let sy = (world.y / g).round() * g;
                cam.world_to_screen(iced::Point::new(sx, sy), bounds)
            } else {
                cursor_pos
            };
            // No cyan X here — the unified gray placement X
            // painted earlier already sits at the cursor for
            // every tool. Keep only the tool-name chip.
            // Tool-name tag beside the marker. Dark text on a
            // semi-opaque light chip so it reads on any canvas bg.
            let tag_x = snapped_screen.x + 14.0;
            let tag_y = snapped_screen.y - 16.0;
            let tag_w = (label.chars().count() as f32) * 7.0 + 10.0;
            let tag_h = 16.0;
            let chip = canvas::Path::rectangle(
                iced::Point::new(tag_x - 2.0, tag_y - 2.0),
                iced::Size::new(tag_w, tag_h),
            );
            frame.fill(&chip, Color::from_rgba(0.0, 0.0, 0.0, 0.65));
            frame.fill_text(canvas::Text {
                content: label.clone(),
                position: iced::Point::new(tag_x + 3.0, tag_y + 1.0),
                color: Color::from_rgba(1.0, 1.0, 1.0, 0.95),
                size: iced::Pixels(11.0),
                font: crate::render_config::IOSEVKA,
                ..canvas::Text::default()
            });
        }
    }
}
