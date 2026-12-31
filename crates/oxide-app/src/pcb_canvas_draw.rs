//! Pure 2D scene drawing and camera-bounds helpers for `PcbCanvas`.
//! Extracted verbatim from `pcb_canvas.rs` (ADR-0001).

use iced::widget::canvas;
use iced::{Color, Rectangle};
use oxide_gfx::primitive::circle::Circle as GfxCircle;
use oxide_gfx::primitive::line::LineSegment;
use oxide_gfx::primitive::polygon::GpuPolygon;
use oxide_gfx::scene::{CPU_PCB_DRAW_ORDER, Scene, SceneBucket};
use oxide_renderer::pcb::PcbSnapshot;

use crate::canvas::Camera;

pub(super) fn color_from_rgba(rgba: [f32; 4]) -> Color {
    Color::from_rgba(rgba[0], rgba[1], rgba[2], rgba[3])
}

pub(super) fn world_to_screen(camera: &Camera, bounds: Rectangle, point: [f32; 2]) -> iced::Point {
    camera.world_to_screen(iced::Point::new(point[0], point[1]), bounds)
}

pub(super) fn include_world_point(bounds: &mut Option<(f32, f32, f32, f32)>, x: f32, y: f32) {
    if let Some((min_x, min_y, max_x, max_y)) = bounds.as_mut() {
        *min_x = (*min_x).min(x);
        *min_y = (*min_y).min(y);
        *max_x = (*max_x).max(x);
        *max_y = (*max_y).max(y);
    } else {
        *bounds = Some((x, y, x, y));
    }
}

pub(super) fn include_world_span(
    bounds: &mut Option<(f32, f32, f32, f32)>,
    x: f32,
    y: f32,
    radius: f32,
) {
    let r = radius.max(0.0);
    include_world_point(bounds, x - r, y - r);
    include_world_point(bounds, x + r, y + r);
}

/// Order-independent hash of a colliding-reference set — the
/// [`PcbCanvas::gpu_mesh`] cache key. Sorted so two callers with the
/// same set (any iteration order) share the cached mesh.
pub(super) fn mid_drc_cache_key(colliding: &std::collections::HashSet<String>) -> u64 {
    let mut sorted: Vec<&str> = colliding.iter().map(|s| s.as_str()).collect();
    sorted.sort_unstable();
    let d = pcb_geom::canonical_hash::digest_sorted_strings(&sorted).0;
    u64::from_le_bytes([d[0], d[1], d[2], d[3], d[4], d[5], d[6], d[7]])
}

/// 3D MID DRC (Altium `3DMID_DRC1..3_AD26`, H2H-PLAN B3): the
/// footprint references whose extruded bodies collide in 3D — the
/// collision set the wgpu 3D viewport tints red and the `3DMID_DRC`
/// golden snapshots. Home is `oxide_physics::clearance_3d` (both the
/// GUI and `oxide-cli render --mid-drc` consume it); this wrapper
/// keeps the app-side call site short.
pub fn mid_drc_collisions(board: &oxide_types::pcb::PcbBoard) -> std::collections::HashSet<String> {
    oxide_physics::clearance_3d::board_mid_drc_collisions(board)
}

pub(super) fn renderer_snapshot_bounds(snapshot: &PcbSnapshot) -> Option<Rectangle> {
    // P2: a real board outline outranks every content-derived bound.
    // Imported boards routinely carry fab-note text, title blocks and
    // stray primitives far outside the routed area; framing on those
    // shoves the physical PCB into a corner of the viewport. When the
    // outline is present, frame exactly it (with an 8% margin so the
    // 40 px `fit_rect` padding lands the board at ~80% of the canvas).
    if snapshot.board_outline.len() >= 3 {
        let mut min_x = f32::INFINITY;
        let mut min_y = f32::INFINITY;
        let mut max_x = f32::NEG_INFINITY;
        let mut max_y = f32::NEG_INFINITY;
        for &[x, y] in &snapshot.board_outline {
            min_x = min_x.min(x);
            min_y = min_y.min(y);
            max_x = max_x.max(x);
            max_y = max_y.max(y);
        }
        let w = max_x - min_x;
        let h = max_y - min_y;
        if w > 0.0 && h > 0.0 {
            let mx = w * 0.08;
            let my = h * 0.08;
            return Some(Rectangle::new(
                iced::Point::new(min_x - mx, min_y - my),
                iced::Size::new(w + mx * 2.0, h + my * 2.0),
            ));
        }
    }
    let mut xs = Vec::new();
    let mut ys = Vec::new();
    let mut bounds: Option<(f32, f32, f32, f32)> = None;

    for trace in &snapshot.traces {
        let half_w = (trace.width_mm * 0.5).max(0.02);
        include_world_span(&mut bounds, trace.p0[0], trace.p0[1], half_w);
        include_world_span(&mut bounds, trace.p1[0], trace.p1[1], half_w);
        xs.push(trace.p0[0]);
        ys.push(trace.p0[1]);
        xs.push(trace.p1[0]);
        ys.push(trace.p1[1]);
    }

    for via in &snapshot.vias {
        include_world_span(
            &mut bounds,
            via.center[0],
            via.center[1],
            (via.diameter_mm * 0.5).max(0.02),
        );
        xs.push(via.center[0]);
        ys.push(via.center[1]);
    }

    for pad in &snapshot.pads {
        include_world_span(
            &mut bounds,
            pad.center[0],
            pad.center[1],
            (pad.size_mm[0].max(pad.size_mm[1]) * 0.5).max(0.02),
        );
        xs.push(pad.center[0]);
        ys.push(pad.center[1]);
    }

    for zone in &snapshot.zones {
        for vertex in &zone.vertices {
            include_world_point(&mut bounds, vertex[0], vertex[1]);
        }
    }

    for rule_area in &snapshot.rule_areas {
        for vertex in &rule_area.vertices {
            include_world_point(&mut bounds, vertex[0], vertex[1]);
        }
    }

    for line in &snapshot.ratsnest_lines {
        include_world_point(&mut bounds, line.p0[0], line.p0[1]);
        include_world_point(&mut bounds, line.p1[0], line.p1[1]);
    }

    for marker in &snapshot.drc_markers {
        include_world_span(
            &mut bounds,
            marker.center[0],
            marker.center[1],
            marker.radius_mm.max(0.02),
        );
    }

    // B14: Trim extreme single outlier coordinates (e.g. stray imported
    // Altium pads/tracks) when the board has enough primitives so FitAll
    // frames the actual PCB instead of zooming 10× out.
    if xs.len() >= 32 && ys.len() >= 32 {
        xs.sort_by(|a, b| a.total_cmp(b));
        ys.sort_by(|a, b| a.total_cmp(b));
        let lo = (xs.len() / 50).max(1);
        let hi_x = xs.len().saturating_sub(lo + 1);
        let hi_y = ys.len().saturating_sub(lo + 1);
        let (min_x, max_x) = (xs[lo], xs[hi_x]);
        let (min_y, max_y) = (ys[lo], ys[hi_y]);
        if max_x > min_x && max_y > min_y {
            let pad = ((max_x - min_x).max(max_y - min_y) * 0.05).max(2.0);
            return Some(Rectangle::new(
                iced::Point::new(min_x - pad, min_y - pad),
                iced::Size::new((max_x - min_x) + pad * 2.0, (max_y - min_y) + pad * 2.0),
            ));
        }
    }

    bounds.map(|(min_x, min_y, max_x, max_y)| {
        Rectangle::new(
            iced::Point::new(min_x, min_y),
            iced::Size::new((max_x - min_x).max(0.1), (max_y - min_y).max(0.1)),
        )
    })
}

pub(super) fn draw_dashed_line(
    frame: &mut canvas::Frame,
    p0: iced::Point,
    p1: iced::Point,
    width: f32,
    color: Color,
) {
    let dx = p1.x - p0.x;
    let dy = p1.y - p0.y;
    let length = (dx * dx + dy * dy).sqrt();
    if length <= 0.0001 {
        return;
    }

    let dash = 8.0;
    let gap = 5.0;
    let ux = dx / length;
    let uy = dy / length;
    let mut dist = 0.0;

    while dist < length {
        let seg_end = (dist + dash).min(length);
        let sp = iced::Point::new(p0.x + ux * dist, p0.y + uy * dist);
        let ep = iced::Point::new(p0.x + ux * seg_end, p0.y + uy * seg_end);
        let path = canvas::Path::line(sp, ep);
        frame.stroke(
            &path,
            canvas::Stroke::default()
                .with_width(width)
                .with_color(color),
        );
        dist += dash + gap;
    }
}

pub(super) fn draw_lines(
    frame: &mut canvas::Frame,
    lines: &[LineSegment],
    camera: &Camera,
    bounds: Rectangle,
) {
    for line in lines {
        let p0 = world_to_screen(camera, bounds, line.p0);
        let p1 = world_to_screen(camera, bounds, line.p1);
        let width = (line.width * camera.scale).max(0.5);
        let color = color_from_rgba(line.color);

        if line.is_dashed() {
            draw_dashed_line(frame, p0, p1, width, color);
        } else {
            let path = canvas::Path::line(p0, p1);
            frame.stroke(
                &path,
                canvas::Stroke::default()
                    .with_width(width)
                    .with_color(color),
            );
        }
    }
}

pub(super) fn draw_circles(
    frame: &mut canvas::Frame,
    circles: &[GfxCircle],
    camera: &Camera,
    bounds: Rectangle,
) {
    for circle in circles {
        let center = world_to_screen(camera, bounds, circle.center);
        let radius = (circle.radius * camera.scale).max(0.5);
        let stroke_width = (circle.stroke_width * camera.scale).max(0.5);
        let color = color_from_rgba(circle.color);
        let path = canvas::Path::circle(center, radius);

        if circle.is_filled() {
            frame.fill(&path, color);
        } else {
            frame.stroke(
                &path,
                canvas::Stroke::default()
                    .with_width(stroke_width)
                    .with_color(color),
            );
        }
    }
}

pub(super) fn draw_polygons(
    frame: &mut canvas::Frame,
    polygons: &[GpuPolygon],
    camera: &Camera,
    bounds: Rectangle,
) {
    for polygon in polygons {
        if polygon.vertices.len() < 3 {
            continue;
        }

        let points: Vec<iced::Point> = polygon
            .vertices
            .iter()
            .map(|vertex| world_to_screen(camera, bounds, *vertex))
            .collect();

        let path = canvas::Path::new(|builder| {
            builder.move_to(points[0]);
            for point in &points[1..] {
                builder.line_to(*point);
            }
            builder.close();
        });

        frame.fill(&path, color_from_rgba(polygon.fill_color));

        if let Some(stroke_color) = polygon.stroke_color {
            frame.stroke(
                &path,
                canvas::Stroke::default()
                    .with_width((polygon.stroke_width * camera.scale).max(0.5))
                    .with_color(color_from_rgba(stroke_color)),
            );
        }
    }
}

pub(super) fn draw_texts(
    frame: &mut canvas::Frame,
    texts: &[oxide_gfx::primitive::text::TextItem],
    camera: &Camera,
    bounds: Rectangle,
) {
    use oxide_gfx::primitive::text::{TextHAlign, TextVAlign};
    for item in texts {
        let screen_size = item.size_mm * camera.scale;
        if screen_size < 4.5 {
            continue;
        }
        let clamped_size = screen_size.clamp(5.0, 48.0);
        let pos = world_to_screen(camera, bounds, item.position);
        let color = Color::from_rgba(item.color[0], item.color[1], item.color[2], item.color[3]);
        let align_x = match item.h_align {
            TextHAlign::Left => iced::alignment::Horizontal::Left.into(),
            TextHAlign::Center => iced::alignment::Horizontal::Center.into(),
            TextHAlign::Right => iced::alignment::Horizontal::Right.into(),
        };
        let align_y = match item.v_align {
            TextVAlign::Top => iced::alignment::Vertical::Top,
            TextVAlign::Center => iced::alignment::Vertical::Center,
            TextVAlign::Bottom => iced::alignment::Vertical::Bottom,
        };
        if item.rotation.abs() > 1e-4 {
            frame.with_save(|f| {
                f.translate(iced::Vector::new(pos.x, pos.y));
                f.rotate(item.rotation);
                f.fill_text(canvas::Text {
                    content: item.content.clone(),
                    position: iced::Point::ORIGIN,
                    color,
                    size: clamped_size.into(),
                    align_x,
                    align_y,
                    ..Default::default()
                });
            });
        } else {
            frame.fill_text(canvas::Text {
                content: item.content.clone(),
                position: pos,
                color,
                size: clamped_size.into(),
                align_x,
                align_y,
                ..Default::default()
            });
        }
    }
}

pub(super) fn draw_scene(
    frame: &mut canvas::Frame,
    scene: &Scene,
    camera: &Camera,
    bounds: Rectangle,
) {
    // Walk the shared `CPU_PCB_DRAW_ORDER` so this CPU path and the GPU
    // `scene_shader` cannot silently drift apart; the `scene::order` parity test
    // diffs the two orders. Main geometry first, then the overlay pass.
    for &bucket in CPU_PCB_DRAW_ORDER {
        match bucket {
            SceneBucket::Lines => draw_lines(frame, &scene.lines, camera, bounds),
            SceneBucket::Circles => draw_circles(frame, &scene.circles, camera, bounds),
            SceneBucket::Polygons => draw_polygons(frame, &scene.polygons, camera, bounds),
            SceneBucket::OverlayLines => draw_lines(frame, &scene.overlay_lines, camera, bounds),
            SceneBucket::OverlayCircles => {
                draw_circles(frame, &scene.overlay_circles, camera, bounds)
            }
            SceneBucket::OverlayPolygons => {
                draw_polygons(frame, &scene.overlay_polygons, camera, bounds)
            }
            SceneBucket::Texts => draw_texts(frame, &scene.texts, camera, bounds),
            SceneBucket::Arcs
            | SceneBucket::ErcMarkerLines
            | SceneBucket::ErcMarkerCircles
            | SceneBucket::ErcMarkerPolygons => {}
        }
    }
}

/// R18 Phase 1 — live Altium Designer 26 overlay pass on the 2D PCB canvas:
/// - Purple solder-mask expansion halos around pads
/// - Stacked in-pad pin + net labels (culled below `18 px`)
/// - In-track net labels centered on wide/long straight traces
/// - Top-left translucent HUD readout (`HudReadout::lines()`)
/// - Optional live length-tuning gauge bar (`LengthGaugeState`)
pub(super) fn draw_altium_overlays(
    frame: &mut canvas::Frame,
    snapshot: &PcbSnapshot,
    camera: &Camera,
    bounds: Rectangle,
    hud: &crate::pcb_canvas_overlays::HudReadout,
    length_gauge: Option<&crate::pcb_canvas_overlays::LengthGaugeState>,
) {
    use crate::pcb_canvas_overlays as ov;
    let mask_color = color_from_rgba(ov::MASK_EXPANSION_RGBA);
    let mask_expansion_mm = 0.05_f32;

    // 1. Pad purple solder-mask expansion halos + stacked pin/net labels.
    for pad in &snapshot.pads {
        let sx = (pad.size_mm[0] * camera.scale).abs();
        let sy = (pad.size_mm[1] * camera.scale).abs();
        let center = world_to_screen(camera, bounds, pad.center);
        if sx >= 8.0 && sy >= 8.0 {
            let [hx, hy] = ov::mask_expansion_half_extents(
                pad.size_mm[0] * 0.5,
                pad.size_mm[1] * 0.5,
                mask_expansion_mm,
            );
            let hw = hx * camera.scale;
            let hh = hy * camera.scale;
            let rect = canvas::Path::rectangle(
                iced::Point::new(center.x - hw, center.y - hh),
                iced::Size::new(hw * 2.0, hh * 2.0),
            );
            frame.stroke(
                &rect,
                canvas::Stroke::default()
                    .with_width(1.2)
                    .with_color(mask_color),
            );
        }
        if ov::should_draw_pad_label(sy) {
            let net = pad.net_name.as_deref().unwrap_or("");
            let (pin_txt, net_txt) = ov::format_pad_label(&pad.pad_number, net);
            let font_sz = (sy * 0.28).clamp(7.0, 14.0);
            let y_off = if net_txt.is_empty() { 0.0 } else { -font_sz * 0.55 };
            if !pin_txt.is_empty() {
                frame.fill_text(canvas::Text {
                    content: pin_txt,
                    position: iced::Point::new(center.x, center.y + y_off),
                    color: Color::from_rgba(1.0, 1.0, 1.0, 0.92),
                    size: font_sz.into(),
                    align_x: iced::alignment::Horizontal::Center.into(),
                    align_y: iced::alignment::Vertical::Center,
                    ..Default::default()
                });
            }
            if !net_txt.is_empty() {
                frame.fill_text(canvas::Text {
                    content: net_txt,
                    position: iced::Point::new(center.x, center.y + font_sz * 0.55),
                    color: Color::from_rgba(0.95, 0.95, 0.85, 0.88),
                    size: (font_sz * 0.88).max(6.5).into(),
                    align_x: iced::alignment::Horizontal::Center.into(),
                    align_y: iced::alignment::Vertical::Center,
                    ..Default::default()
                });
            }
        }
    }

    // 2. In-track net names along wide/long traces.
    for tr in &snapshot.traces {
        let dx = (tr.p1[0] - tr.p0[0]) * camera.scale;
        let dy = (tr.p1[1] - tr.p0[1]) * camera.scale;
        let len_px = (dx * dx + dy * dy).sqrt();
        let w_px = (tr.width_mm * camera.scale).abs();
        if ov::should_draw_track_net_label(w_px, len_px)
            && let Some(name) = snapshot.net_names.get(&tr.net)
            && !name.is_empty()
        {
            let mid = [
                (tr.p0[0] + tr.p1[0]) * 0.5,
                (tr.p0[1] + tr.p1[1]) * 0.5,
            ];
            let pos = world_to_screen(camera, bounds, mid);
            frame.fill_text(canvas::Text {
                content: name.clone(),
                position: pos,
                color: Color::from_rgba(1.0, 1.0, 1.0, 0.88),
                size: (w_px * 0.58).clamp(7.0, 13.0).into(),
                align_x: iced::alignment::Horizontal::Center.into(),
                align_y: iced::alignment::Vertical::Center,
                ..Default::default()
            });
        }
    }

    // 3. Top-left translucent Altium HUD readout.
    let lines = hud.lines();
    let hud_h = lines.len() as f32 * 14.0 + 10.0;
    let hud_bg = canvas::Path::rectangle(
        iced::Point::new(8.0, 8.0),
        iced::Size::new(340.0, hud_h),
    );
    frame.fill(&hud_bg, Color::from_rgba(0.05, 0.06, 0.08, 0.72));
    for (i, line) in lines.iter().enumerate() {
        frame.fill_text(canvas::Text {
            content: line.clone(),
            position: iced::Point::new(14.0, 14.0 + i as f32 * 14.0),
            color: if i == 1 {
                Color::from_rgba(1.0, 0.88, 0.35, 0.96)
            } else {
                Color::from_rgba(0.92, 0.94, 0.96, 0.92)
            },
            size: 11.0.into(),
            ..Default::default()
        });
    }

    // 4. Optional live Length Tuning gauge bar.
    if let Some(g) = length_gauge {
        let bx = 8.0;
        let by = hud_h + 16.0;
        let bw = 220.0;
        let bh = 12.0;
        frame.fill(
            &canvas::Path::rectangle(iced::Point::new(bx, by), iced::Size::new(bw, bh)),
            Color::from_rgba(0.08, 0.09, 0.12, 0.85),
        );
        let fill_color = if g.in_tolerance() {
            Color::from_rgba(0.20, 0.85, 0.42, 0.92)
        } else {
            Color::from_rgba(0.95, 0.40, 0.22, 0.92)
        };
        frame.fill(
            &canvas::Path::rectangle(
                iced::Point::new(bx, by),
                iced::Size::new(bw * g.normalized(g.current_mm), bh),
            ),
            fill_color,
        );
        frame.fill_text(canvas::Text {
            content: g.readout(),
            position: iced::Point::new(bx + bw + 6.0, by - 1.0),
            color: Color::from_rgba(0.95, 0.95, 0.95, 0.95),
            size: 11.0.into(),
            ..Default::default()
        });
    }
}

#[cfg(test)]
mod framing_tests {
    use super::*;
    use oxide_renderer::pcb::PcbSnapshot;
    use oxide_types::pcb::PcbBoard;

    /// P2: framing must follow the physical board outline, not
    /// content bounds dragged sideways by far-flung fab geometry.
    #[test]
    fn outline_bounds_win_over_far_flung_content() {
        // 101.60 x 69.85 mm outline (FPGA3-class board).
        let board = PcbBoard {
            outline: vec![
                oxide_types::schematic::Point::new(0.0, 0.0),
                oxide_types::schematic::Point::new(101.6, 0.0),
                oxide_types::schematic::Point::new(101.6, 69.85),
                oxide_types::schematic::Point::new(0.0, 69.85),
            ],
            ..Default::default()
        };
        let snapshot = PcbSnapshot::from_board(&board);
        let bounds = renderer_snapshot_bounds(&snapshot).expect("outline bounds");
        // 8% margin each side.
        assert!((bounds.x - (-8.128)).abs() < 0.01, "x={}", bounds.x);
        assert!((bounds.y - (-5.588)).abs() < 0.01, "y={}", bounds.y);
        assert!((bounds.width - 117.856).abs() < 0.01, "w={}", bounds.width);
        assert!((bounds.height - 81.026).abs() < 0.01, "h={}", bounds.height);
    }

    #[test]
    fn empty_outline_falls_back_to_content_bounds() {
        let mut board = PcbBoard::default();
        board.segments.push(oxide_types::pcb::Segment {
            uuid: uuid::Uuid::new_v4(),
            start: oxide_types::schematic::Point::new(10.0, 10.0),
            end: oxide_types::schematic::Point::new(20.0, 15.0),
            width: 0.25,
            layer: "F.Cu".to_string(),
            net: 1,
        });
        let snapshot = PcbSnapshot::from_board(&board);
        let bounds = renderer_snapshot_bounds(&snapshot).expect("content bounds");
        assert!(
            bounds.width > 9.0 && bounds.width < 11.0,
            "w={}",
            bounds.width
        );
        assert!(
            bounds.height > 4.0 && bounds.height < 6.0,
            "h={}",
            bounds.height
        );
    }

    #[test]
    fn overlay_helpers_wired_for_altium_pad_labels_and_mask_halo() {
        assert!(!crate::pcb_canvas_overlays::should_draw_pad_label(12.0));
        assert!(crate::pcb_canvas_overlays::should_draw_pad_label(22.0));
        assert_eq!(
            crate::pcb_canvas_overlays::format_pad_label("1", "GND"),
            ("1".into(), "GND".into())
        );
        assert_eq!(
            crate::pcb_canvas_overlays::mask_expansion_half_extents(0.5, 0.5, 0.1),
            [0.6, 0.6]
        );
    }
}
