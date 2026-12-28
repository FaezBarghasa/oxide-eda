//! Pure-Rust RGBA top/bottom PCB surface atlas baker for 3D PBR rendering.
//!
//! Rasterizes solder mask, copper tracks (under-mask darker trace sheen),
//! exposed ENIG/HASL pads, white silkscreen graphics, and alpha drill cutouts
//! into bounded (`max_dim <= 2048`) albedo + metallic/roughness RGBA buffers
//! ready for direct GPU upload into `oxide_gfx::pipeline::pcb_slab::PcbSlabPipeline`.

use oxide_gfx::pipeline::pcb_slab::SlabVertex;
use oxide_types::pcb::PcbBoard;

/// Minimal textured PCB slab geometry (top + bottom quads + perimeter skirt).
#[derive(Debug, Clone, Default)]
pub struct SlabMeshData {
    pub vertices: Vec<SlabVertex>,
    pub indices: Vec<u32>,
}

/// Baked PBR texture pair for one face (top or bottom) of a PCB slab.
#[derive(Debug, Clone)]
pub struct BoardSurfaceAtlas {
    pub width: u32,
    pub height: u32,
    /// sRGB RGBA8 albedo (`alpha == 0` marks drilled through-holes for shader discard).
    pub rgba: Vec<u8>,
    /// Linear RGBA8 metallic/roughness (`G = roughness`, `B = metalness`).
    pub mr_rgba: Vec<u8>,
    pub bounds_mm: (f64, f64, f64, f64),
}

/// Which PCB face to rasterize.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BoardFace {
    Top,
    Bottom,
}

impl BoardSurfaceAtlas {
    /// Bake a solder-mask + copper + ENIG pad + silkscreen + drill PBR atlas for `face`.
    pub fn bake(board: &PcbBoard, face: BoardFace, max_dim: u32) -> Option<Self> {
        let (x0, y0, x1, y1) = super::board_bounds(board)?;
        let bw = (x1 - x0).max(0.5);
        let bh = (y1 - y0).max(0.5);
        let cap = max_dim.clamp(64, 2048) as f64;
        let scale = (cap / bw.max(bh)).min(24.0);
        let width = (bw * scale).round().max(16.0) as u32;
        let height = (bh * scale).round().max(16.0) as u32;
        let byte_len = (width * height * 4) as usize;

        // Matte solder-mask green base (#1B4326), roughness 0.55 (140), metalness 0.0.
        let mut rgba = vec![0u8; byte_len];
        let mut mr_rgba = vec![0u8; byte_len];
        for px in rgba.chunks_exact_mut(4) {
            px.copy_from_slice(&[0x1B, 0x43, 0x26, 0xFF]);
        }
        for px in mr_rgba.chunks_exact_mut(4) {
            px.copy_from_slice(&[0x00, 140, 0x00, 0xFF]);
        }

        let to_px = |wx: f64, wy: f64| -> (f64, f64) {
            let u = (wx - x0) / bw;
            let v = (wy - y0) / bh;
            let px = if face == BoardFace::Bottom {
                (1.0 - u) * (width as f64 - 1.0)
            } else {
                u * (width as f64 - 1.0)
            };
            let py = v * (height as f64 - 1.0);
            (px, py)
        };

        let mut paint_disc = |cx: f64, cy: f64, r_px: f64, color: [u8; 4], mr: [u8; 4]| {
            let r = r_px.max(0.8);
            let min_x = (cx - r).floor().max(0.0) as u32;
            let max_x = (cx + r).ceil().min(width as f64 - 1.0) as u32;
            let min_y = (cy - r).floor().max(0.0) as u32;
            let max_y = (cy + r).ceil().min(height as f64 - 1.0) as u32;
            let r2 = r * r;
            for py in min_y..=max_y {
                for px in min_x..=max_x {
                    let dx = px as f64 - cx;
                    let dy = py as f64 - cy;
                    if dx * dx + dy * dy <= r2 {
                        let idx = ((py * width + px) * 4) as usize;
                        rgba[idx..idx + 4].copy_from_slice(&color);
                        mr_rgba[idx..idx + 4].copy_from_slice(&mr);
                    }
                }
            }
        };

        let layer_matches = |layer: &str| -> bool {
            let low = layer.to_ascii_lowercase();
            match face {
                BoardFace::Top => {
                    low == "f.cu" || low.contains("top layer") || low.contains("multi")
                }
                BoardFace::Bottom => {
                    low == "b.cu" || low.contains("bottom layer") || low.contains("multi")
                }
            }
        };
        let silk_matches = |layer: &str| -> bool {
            let low = layer.to_ascii_lowercase();
            match face {
                BoardFace::Top => low == "f.silks" || low.contains("top overlay"),
                BoardFace::Bottom => low == "b.silks" || low.contains("bottom overlay"),
            }
        };

        // 1. Under-mask copper tracks (olive-green sheen, roughness 0.42).
        let cu_color = [0x34, 0x6E, 0x3D, 0xFF];
        let cu_mr = [0x00, 107, 0x00, 0xFF];
        for seg in &board.segments {
            if !layer_matches(&seg.layer) {
                continue;
            }
            let (sx, sy) = to_px(seg.start.x, seg.start.y);
            let (ex, ey) = to_px(seg.end.x, seg.end.y);
            let dist = ((ex - sx).powi(2) + (ey - sy).powi(2)).sqrt();
            let steps = dist.ceil().max(1.0) as usize;
            let r = (seg.width * 0.5 * scale).max(0.6);
            for i in 0..=steps {
                let t = i as f64 / steps as f64;
                paint_disc(sx + (ex - sx) * t, sy + (ey - sy) * t, r, cu_color, cu_mr);
            }
        }

        // 2. White silkscreen footprint graphic lines (roughness 0.78).
        let silk_color = [0xEC, 0xEC, 0xE8, 0xFF];
        let silk_mr = [0x00, 200, 0x00, 0xFF];
        for fp in &board.footprints {
            let a = (-fp.rotation).to_radians();
            let (cos_a, sin_a) = (a.cos(), a.sin());
            let xform = |lx: f64, ly: f64| {
                (
                    fp.position.x + lx * cos_a - ly * sin_a,
                    fp.position.y + lx * sin_a + ly * cos_a,
                )
            };
            for g in &fp.graphics {
                if g.graphic_type.eq_ignore_ascii_case("line")
                    && silk_matches(&g.layer)
                    && let (Some(start), Some(end)) = (g.start, g.end)
                {
                    let (wx0, wy0) = xform(start.x, start.y);
                    let (wx1, wy1) = xform(end.x, end.y);
                    let (sx, sy) = to_px(wx0, wy0);
                    let (ex, ey) = to_px(wx1, wy1);
                    let dist = ((ex - sx).powi(2) + (ey - sy).powi(2)).sqrt();
                    let steps = dist.ceil().max(1.0) as usize;
                    let r = (g.width * 0.5 * scale).max(0.5);
                    for i in 0..=steps {
                        let t = i as f64 / steps as f64;
                        paint_disc(
                            sx + (ex - sx) * t,
                            sy + (ey - sy) * t,
                            r,
                            silk_color,
                            silk_mr,
                        );
                    }
                }
            }
        }

        // 3. Exposed pads (ENIG gold #D6B048, roughness 0.22, metalness 0.92) + alpha drills.
        let pad_color = [0xD6, 0xB0, 0x48, 0xFF];
        let pad_mr = [0x00, 56, 235, 0xFF];
        let drill_color = [0x0A, 0x0C, 0x0E, 0x00];
        let drill_mr = [0x00, 230, 0x00, 0xFF];
        for fp in &board.footprints {
            let is_bottom = fp.layer.to_ascii_lowercase().contains("bottom")
                || fp.layer.eq_ignore_ascii_case("b.cu");
            let a = (-fp.rotation).to_radians();
            let (cos_a, sin_a) = (a.cos(), a.sin());
            for pad in &fp.pads {
                let on_face = pad.layers.is_empty()
                    || pad.layers.iter().any(|l| {
                        let low = l.to_ascii_lowercase();
                        low == "*.cu" || layer_matches(l)
                    });
                if !on_face {
                    continue;
                }
                let lx = if is_bottom {
                    -pad.position.x
                } else {
                    pad.position.x
                };
                let ly = pad.position.y;
                let wx = fp.position.x + lx * cos_a - ly * sin_a;
                let wy = fp.position.y + lx * sin_a + ly * cos_a;
                let (cx, cy) = to_px(wx, wy);
                let r = (pad.size.x.max(pad.size.y) * 0.45 * scale).max(1.0);
                paint_disc(cx, cy, r, pad_color, pad_mr);
                if let Some(drill) = &pad.drill
                    && drill.diameter > 0.0
                {
                    paint_disc(cx, cy, drill.diameter * 0.5 * scale, drill_color, drill_mr);
                }
            }
        }

        // 4. Vias (ENIG annular ring + alpha drill cutout).
        for via in &board.vias {
            let (cx, cy) = to_px(via.position.x, via.position.y);
            paint_disc(
                cx,
                cy,
                (via.diameter * 0.5 * scale).max(1.0),
                pad_color,
                pad_mr,
            );
            if via.drill > 0.0 {
                paint_disc(
                    cx,
                    cy,
                    (via.drill * 0.5 * scale).max(0.6),
                    drill_color,
                    drill_mr,
                );
            }
        }

        Some(Self {
            width,
            height,
            rgba,
            mr_rgba,
            bounds_mm: (x0, y0, x1, y1),
        })
    }
}

/// Build the ultra-lightweight UV-mapped PCB slab (`12` triangles) matching
/// `BoardSurfaceAtlas` bounds and `board.thickness` — replacing tens of
/// thousands of extruded copper track triangles with a single textured slab.
pub fn build_textured_slab_mesh(board: &PcbBoard) -> Option<SlabMeshData> {
    let (x0, y0, x1, y1) = super::board_bounds(board)?;
    let (x0, y0, x1, y1) = (x0 as f32, y0 as f32, x1 as f32, y1 as f32);
    let hz = (board.thickness.max(0.2) * 0.5) as f32;

    let mut vertices = Vec::with_capacity(24);
    let mut indices = Vec::with_capacity(36);

    let mut push_quad = |p: [[f32; 3]; 4], n: [f32; 3], uvs: [[f32; 2]; 4]| {
        let base = vertices.len() as u32;
        for i in 0..4 {
            vertices.push(SlabVertex {
                position: p[i],
                normal: n,
                uv: uvs[i],
            });
        }
        indices.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
    };

    // Top face (+Z)
    push_quad(
        [[x0, y0, hz], [x1, y0, hz], [x1, y1, hz], [x0, y1, hz]],
        [0.0, 0.0, 1.0],
        [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]],
    );
    // Bottom face (-Z, mirrored U to match BoardFace::Bottom atlas)
    push_quad(
        [[x0, y0, -hz], [x0, y1, -hz], [x1, y1, -hz], [x1, y0, -hz]],
        [0.0, 0.0, -1.0],
        [[1.0, 0.0], [1.0, 1.0], [0.0, 1.0], [0.0, 0.0]],
    );
    // 4 perimeter FR4 skirt walls
    push_quad(
        [[x0, y0, -hz], [x1, y0, -hz], [x1, y0, hz], [x0, y0, hz]],
        [0.0, -1.0, 0.0],
        [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]],
    );
    push_quad(
        [[x1, y0, -hz], [x1, y1, -hz], [x1, y1, hz], [x1, y0, hz]],
        [1.0, 0.0, 0.0],
        [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]],
    );
    push_quad(
        [[x1, y1, -hz], [x0, y1, -hz], [x0, y1, hz], [x1, y1, hz]],
        [0.0, 1.0, 0.0],
        [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]],
    );
    push_quad(
        [[x0, y1, -hz], [x0, y0, -hz], [x0, y0, hz], [x0, y1, hz]],
        [-1.0, 0.0, 0.0],
        [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]],
    );

    Some(SlabMeshData { vertices, indices })
}

#[cfg(test)]
mod tests {
    use super::*;
    use oxide_types::schematic::Point;

    #[test]
    fn bakes_pbr_albedo_mr_drill_alpha_and_minimal_slab() {
        let mut board = PcbBoard {
            outline: vec![
                Point::new(0.0, 0.0),
                Point::new(20.0, 0.0),
                Point::new(20.0, 10.0),
                Point::new(0.0, 10.0),
            ],
            ..Default::default()
        };
        board.vias.push(oxide_types::pcb::Via {
            uuid: uuid::Uuid::new_v4(),
            position: Point::new(10.0, 5.0),
            diameter: 0.8,
            drill: 0.4,
            net: 0,
            layers: vec!["F.Cu".to_string(), "B.Cu".to_string()],
            via_type: oxide_types::pcb::ViaType::Through,
            via_span: None,
            back_drill_depth_um: None,
        });
        let atlas = BoardSurfaceAtlas::bake(&board, BoardFace::Top, 128).expect("bake atlas");
        assert!(atlas.width >= 64 && atlas.height >= 32);
        assert_eq!(atlas.rgba.len(), (atlas.width * atlas.height * 4) as usize);
        assert_eq!(
            atlas.mr_rgba.len(),
            (atlas.width * atlas.height * 4) as usize
        );
        // Center pixel should be the transparent alpha drill hole.
        let cx = atlas.width / 2;
        let cy = atlas.height / 2;
        let idx = ((cy * atlas.width + cx) * 4) as usize;
        assert_eq!(atlas.rgba[idx], 0x0A);
        assert_eq!(atlas.rgba[idx + 3], 0x00);
        // Corner pixel should be matte solder mask (roughness 140, metalness 0).
        assert_eq!(atlas.mr_rgba[1], 140);
        assert_eq!(atlas.mr_rgba[2], 0);

        let slab = build_textured_slab_mesh(&board).expect("slab");
        assert_eq!(slab.indices.len() / 3, 12);
    }
}
