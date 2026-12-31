//! `oxide-cli render-2d` — fast headless analytic 2D PCB copper-layer PNG
//! exporter matching the approved Altium/KiCad dark canvas palette:
//! - Background: `#000000`
//! - `F.Cu` / Top Layer: `#FF3B30`
//! - `B.Cu` / Bottom Layer: `#2B7CFF`
//! - Silkscreen / Edge.Cuts: `#FFE600` / `#FFFFFF`
//!
//! Renders tracks (exact capsule SDF), filled copper zones, pads (rect/circle),
//! vias with drilled holes, and board outline with exact analytic sub-pixel AA.

use std::path::PathBuf;

use clap::Args;
use image::{Rgba, RgbaImage};
use oxide_types::pcb::{PadShape, PcbBoard, Point};

#[derive(Args)]
pub struct Render2dArgs {
    /// Input board (`.kicad_pcb`, `.PcbDoc`, `.snxpcb`, JSON).
    #[arg(short, long)]
    pub board: PathBuf,

    /// Layer filter: `F.Cu` | `B.Cu` | `all` | any exact layer name.
    #[arg(short, long, default_value = "F.Cu")]
    pub layer: String,

    /// Output PNG path.
    #[arg(short, long, default_value = "render_2d.png")]
    pub output: PathBuf,

    /// Image width in pixels.
    #[arg(long, default_value_t = 1280)]
    pub width: u32,

    /// Image height in pixels.
    #[arg(long, default_value_t = 720)]
    pub height: u32,

    /// Mirror X (useful for inspecting bottom layer as viewed from below).
    #[arg(long)]
    pub mirror: bool,
}

fn layer_matches(target: &str, candidate: &str) -> bool {
    let t = target.trim().to_ascii_lowercase();
    if t == "all" {
        return true;
    }
    let c = candidate.trim().to_ascii_lowercase();
    if t == "f.cu" || t == "top" || t == "top layer" {
        return c == "f.cu" || c == "top layer" || c == "top";
    }
    if t == "b.cu" || t == "bottom" || t == "bottom layer" {
        return c == "b.cu" || c == "bottom layer" || c == "bottom";
    }
    c == t
}

fn layer_color(layer: &str) -> [u8; 4] {
    let l = layer.trim().to_ascii_lowercase();
    if l == "f.cu" || l == "top layer" || l == "top" {
        [0xFF, 0x3B, 0x30, 0xFF] // #FF3B30
    } else if l == "b.cu" || l == "bottom layer" || l == "bottom" {
        [0x2B, 0x7C, 0xFF, 0xFF] // #2B7CFF
    } else if l.contains("silk") || l.contains("overlay") {
        [0xFF, 0xE6, 0x00, 0xE6] // #FFE600
    } else if l.contains("edge") {
        [0xEE, 0xEE, 0xEE, 0xFF]
    } else {
        [0xB8, 0x9C, 0x3A, 0xD0]
    }
}

fn board_bbox(board: &PcbBoard) -> (f64, f64, f64, f64) {
    let mut min_x = f64::INFINITY;
    let mut min_y = f64::INFINITY;
    let mut max_x = f64::NEG_INFINITY;
    let mut max_y = f64::NEG_INFINITY;
    let mut push = |x: f64, y: f64| {
        if x.is_finite() && y.is_finite() {
            min_x = min_x.min(x);
            min_y = min_y.min(y);
            max_x = max_x.max(x);
            max_y = max_y.max(y);
        }
    };
    for p in &board.outline {
        push(p.x, p.y);
    }
    if board.outline.is_empty() {
        for s in &board.segments {
            push(s.start.x, s.start.y);
            push(s.end.x, s.end.y);
        }
        for fp in &board.footprints {
            push(fp.position.x, fp.position.y);
        }
    }
    drop(push);
    if !min_x.is_finite() {
        return (0.0, 0.0, 50.0, 50.0);
    }
    let pad = ((max_x - min_x).max(max_y - min_y) * 0.08).max(1.5);
    (min_x - pad, min_y - pad, max_x + pad, max_y + pad)
}

fn blend_px(img: &mut RgbaImage, x: i32, y: i32, col: [u8; 4], cov: f32) {
    if x < 0 || y < 0 || x >= img.width() as i32 || y >= img.height() as i32 || cov <= 0.002 {
        return;
    }
    let a = (cov * (col[3] as f32 / 255.0)).clamp(0.0, 1.0);
    let p = img.get_pixel_mut(x as u32, y as u32);
    let inv = 1.0 - a;
    p.0[0] = (col[0] as f32 * a + p.0[0] as f32 * inv).round().clamp(0.0, 255.0) as u8;
    p.0[1] = (col[1] as f32 * a + p.0[1] as f32 * inv).round().clamp(0.0, 255.0) as u8;
    p.0[2] = (col[2] as f32 * a + p.0[2] as f32 * inv).round().clamp(0.0, 255.0) as u8;
    p.0[3] = 255;
}

fn draw_capsule(img: &mut RgbaImage, p0: [f32; 2], p1: [f32; 2], radius_px: f32, col: [u8; 4]) {
    let r = radius_px.max(0.5);
    let x0 = (p0[0].min(p1[0]) - r - 1.5).floor() as i32;
    let x1 = (p0[0].max(p1[0]) + r + 1.5).ceil() as i32;
    let y0 = (p0[1].min(p1[1]) - r - 1.5).floor() as i32;
    let y1 = (p0[1].max(p1[1]) + r + 1.5).ceil() as i32;
    let vx = p1[0] - p0[0];
    let vy = p1[1] - p0[1];
    let len2 = (vx * vx + vy * vy).max(1e-12);
    for py in y0.max(0)..=y1.min(img.height() as i32 - 1) {
        for px in x0.max(0)..=x1.min(img.width() as i32 - 1) {
            let fx = px as f32 + 0.5;
            let fy = py as f32 + 0.5;
            let t = (((fx - p0[0]) * vx + (fy - p0[1]) * vy) / len2).clamp(0.0, 1.0);
            let dx = fx - (p0[0] + vx * t);
            let dy = fy - (p0[1] + vy * t);
            let d = (dx * dx + dy * dy).sqrt() - r;
            let cov = (0.5 - d).clamp(0.0, 1.0);
            blend_px(img, px, py, col, cov);
        }
    }
}

fn draw_disc(img: &mut RgbaImage, c: [f32; 2], radius_px: f32, col: [u8; 4]) {
    draw_capsule(img, c, c, radius_px, col);
}

fn draw_rect_rot(
    img: &mut RgbaImage,
    c: [f32; 2],
    hx: f32,
    hy: f32,
    rot_rad: f32,
    col: [u8; 4],
) {
    let bound = (hx * hx + hy * hy).sqrt() + 1.5;
    let x0 = (c[0] - bound).floor() as i32;
    let x1 = (c[0] + bound).ceil() as i32;
    let y0 = (c[1] - bound).floor() as i32;
    let y1 = (c[1] + bound).ceil() as i32;
    let (sn, cs) = rot_rad.sin_cos();
    for py in y0.max(0)..=y1.min(img.height() as i32 - 1) {
        for px in x0.max(0)..=x1.min(img.width() as i32 - 1) {
            let dx = (px as f32 + 0.5) - c[0];
            let dy = (py as f32 + 0.5) - c[1];
            let lx = (dx * cs + dy * sn).abs() - hx;
            let ly = (-dx * sn + dy * cs).abs() - hy;
            let out_x = lx.max(0.0);
            let out_y = ly.max(0.0);
            let d = (out_x * out_x + out_y * out_y).sqrt() + lx.max(ly).min(0.0);
            let cov = (0.5 - d).clamp(0.0, 1.0);
            blend_px(img, px, py, col, cov);
        }
    }
}

fn point_in_poly(x: f64, y: f64, poly: &[Point]) -> bool {
    let mut inside = false;
    let n = poly.len();
    let mut j = n.saturating_sub(1);
    for i in 0..n {
        let a = poly[i];
        let b = poly[j];
        if ((a.y > y) != (b.y > y))
            && (x < (b.x - a.x) * (y - a.y) / (b.y - a.y).max(1e-12) + a.x)
        {
            inside = !inside;
        }
        j = i;
    }
    inside
}

/// Rasterize one 2D layer of `board` onto a dark `#000000` canvas.
pub fn render_board_2d(board: &PcbBoard, layer: &str, width: u32, height: u32, mirror: bool) -> RgbaImage {
    let mut img = RgbaImage::from_pixel(width, height, Rgba([0, 0, 0, 255]));
    let (min_x, min_y, max_x, max_y) = board_bbox(board);
    let bw = (max_x - min_x).max(1.0);
    let bh = (max_y - min_y).max(1.0);
    let scale = (width as f64 / bw).min(height as f64 / bh);
    let ox = (width as f64 - bw * scale) * 0.5;
    let oy = (height as f64 - bh * scale) * 0.5;
    let map = |x: f64, y: f64| -> [f32; 2] {
        let mx = if mirror { max_x - x + min_x } else { x };
        [
            (ox + (mx - min_x) * scale) as f32,
            (oy + (y - min_y) * scale) as f32,
        ]
    };

    // 1. Filled copper zones (semi-transparent so traces & pads read clearly).
    for zone in &board.zones {
        if !layer_matches(layer, &zone.layer) || zone.outline.len() < 3 {
            continue;
        }
        let mut zcol = layer_color(&zone.layer);
        zcol[3] = 0x55;
        let (mut zx0, mut zy0, mut zx1, mut zy1) = (f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY);
        for p in &zone.outline {
            zx0 = zx0.min(p.x);
            zy0 = zy0.min(p.y);
            zx1 = zx1.max(p.x);
            zy1 = zy1.max(p.y);
        }
        let s0 = map(zx0, zy0);
        let s1 = map(zx1, zy1);
        let px0 = s0[0].min(s1[0]).floor().max(0.0) as i32;
        let px1 = s0[0].max(s1[0]).ceil().min(width as f32 - 1.0) as i32;
        let py0 = s0[1].min(s1[1]).floor().max(0.0) as i32;
        let py1 = s0[1].max(s1[1]).ceil().min(height as f32 - 1.0) as i32;
        for py in py0..=py1 {
            let wy = min_y + ((py as f64 + 0.5) - oy) / scale;
            for px in px0..=px1 {
                let wx_raw = min_x + ((px as f64 + 0.5) - ox) / scale;
                let wx = if mirror { max_x - wx_raw + min_x } else { wx_raw };
                if point_in_poly(wx, wy, &zone.outline) {
                    blend_px(&mut img, px, py, zcol, 1.0);
                }
            }
        }
    }

    // 2. Routed copper tracks.
    for seg in &board.segments {
        if !layer_matches(layer, &seg.layer) {
            continue;
        }
        let p0 = map(seg.start.x, seg.start.y);
        let p1 = map(seg.end.x, seg.end.y);
        let r = (seg.width * 0.5 * scale) as f32;
        draw_capsule(&mut img, p0, p1, r, layer_color(&seg.layer));
    }

    // 3. Footprint pads (SMD & THT).
    for fp in &board.footprints {
        let rot = fp.rotation.to_radians();
        let (sn, cs) = rot.sin_cos();
        for pad in &fp.pads {
            let on_layer = pad.layers.iter().any(|l| {
                l == "*"
                    || l.eq_ignore_ascii_case("*.cu")
                    || layer_matches(layer, l)
            }) || layer_matches(layer, &fp.layer);
            if !on_layer {
                continue;
            }
            let wx = fp.position.x + pad.position.x * cs - pad.position.y * sn;
            let wy = fp.position.y + pad.position.x * sn + pad.position.y * cs;
            let c = map(wx, wy);
            let hx = (pad.size.x * 0.5 * scale) as f32;
            let hy = (pad.size.y * 0.5 * scale) as f32;
            let pcol = if layer.eq_ignore_ascii_case("all") {
                [0xE5, 0xC1, 0x58, 0xFF]
            } else {
                layer_color(layer)
            };
            match pad.shape {
                PadShape::Circle => draw_disc(&mut img, c, hx.max(hy), pcol),
                _ => {
                    let eff_rot = if mirror { -rot } else { rot } as f32;
                    draw_rect_rot(&mut img, c, hx, hy, eff_rot, pcol);
                }
            }
            if let Some(d) = &pad.drill
                && d.diameter >= 0.05
            {
                draw_disc(&mut img, c, (d.diameter * 0.5 * scale) as f32, [0x00, 0x00, 0x00, 0xFF]);
            }
        }
    }

    // 4. Vias & drill holes.
    for via in &board.vias {
        let c = map(via.position.x, via.position.y);
        draw_disc(&mut img, c, (via.diameter * 0.5 * scale) as f32, [0xC8, 0xC8, 0xC8, 0xFF]);
        if via.drill >= 0.05 {
            draw_disc(&mut img, c, (via.drill * 0.5 * scale) as f32, [0x00, 0x00, 0x00, 0xFF]);
        }
    }

    // 5. Board outline (`Edge.Cuts`).
    if board.outline.len() >= 2 {
        let edge_col = [0xFF, 0xE6, 0x00, 0xFF];
        for i in 0..board.outline.len() {
            let a = board.outline[i];
            let b = board.outline[(i + 1) % board.outline.len()];
            draw_capsule(&mut img, map(a.x, a.y), map(b.x, b.y), 1.0, edge_col);
        }
    }
    img
}

pub fn run_render_2d_command(args: Render2dArgs) -> Result<(), String> {
    let board = crate::load_board(&args.board).map_err(|e| format!("load board: {e}"))?;
    let img = render_board_2d(&board, &args.layer, args.width, args.height, args.mirror);
    if let Some(parent) = args.output.parent()
        && !parent.as_os_str().is_empty()
    {
        std::fs::create_dir_all(parent).map_err(|e| format!("mkdir: {e}"))?;
    }
    img.save(&args.output).map_err(|e| format!("save png: {e}"))?;
    println!(
        "Rendered 2D {} → {} ({}×{}, layer={}, mirror={})",
        args.board.display(),
        args.output.display(),
        args.width,
        args.height,
        args.layer,
        args.mirror
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use oxide_types::pcb::Segment;

    #[test]
    fn render_2d_emits_non_blank_layer_pixels() {
        let mut board = PcbBoard::default();
        board.outline = vec![
            Point { x: 0.0, y: 0.0 },
            Point { x: 20.0, y: 0.0 },
            Point { x: 20.0, y: 20.0 },
            Point { x: 0.0, y: 20.0 },
        ];
        board.segments.push(Segment {
            layer: "F.Cu".into(),
            start: Point { x: 2.0, y: 10.0 },
            end: Point { x: 18.0, y: 10.0 },
            width: 0.8,
            ..Default::default()
        });
        let img = render_board_2d(&board, "F.Cu", 320, 240, false);
        let red_px = img
            .pixels()
            .filter(|p| p.0[0] > 200 && p.0[1] < 100)
            .count();
        assert!(red_px > 50, "expected F.Cu #FF3B30 trace pixels, got {red_px}");
    }
}
