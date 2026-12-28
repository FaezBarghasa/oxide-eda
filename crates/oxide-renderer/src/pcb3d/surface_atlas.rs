//! Pure-Rust RGBA top/bottom PCB surface atlas baker for 3D PBR rendering.
//!
//! Rasterizes solder mask, copper tracks (under-mask darker trace sheen),
//! exposed ENIG/HASL pads, and circular drill cutouts into a bounded
//! (`max_dim <= 2048`) RGBA buffer ready for GPU texture upload.

use oxide_types::pcb::PcbBoard;

/// Baked RGBA texture for one face (top or bottom) of a PCB slab.
#[derive(Debug, Clone)]
pub struct BoardSurfaceAtlas {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
    pub bounds_mm: (f64, f64, f64, f64),
}

/// Which PCB face to rasterize.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BoardFace {
    Top,
    Bottom,
}

impl BoardSurfaceAtlas {
    /// Bake a clean solder-mask + copper + pad + drill RGBA atlas for `face`.
    pub fn bake(board: &PcbBoard, face: BoardFace, max_dim: u32) -> Option<Self> {
        let (x0, y0, x1, y1) = super::board_bounds(board)?;
        let bw = (x1 - x0).max(0.5);
        let bh = (y1 - y0).max(0.5);
        let cap = max_dim.clamp(64, 2048) as f64;
        let scale = (cap / bw.max(bh)).min(24.0);
        let width = (bw * scale).round().max(16.0) as u32;
        let height = (bh * scale).round().max(16.0) as u32;

        // Matte solder-mask green base (#1B4326).
        let mut rgba = vec![0u8; (width * height * 4) as usize];
        for px in rgba.chunks_exact_mut(4) {
            px[0] = 0x1B;
            px[1] = 0x43;
            px[2] = 0x26;
            px[3] = 0xFF;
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

        let mut paint_disc = |cx: f64, cy: f64, r_px: f64, color: [u8; 4]| {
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

        // Under-mask copper tracks (lighter olive-green sheen).
        let cu_color = [0x34, 0x6E, 0x3D, 0xFF];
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
                paint_disc(sx + (ex - sx) * t, sy + (ey - sy) * t, r, cu_color);
            }
        }

        // Exposed pads (ENIG gold #D6B048) + drills (alpha cutout #00000000).
        let pad_color = [0xD6, 0xB0, 0x48, 0xFF];
        let drill_color = [0x0A, 0x0C, 0x0E, 0xFF];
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
                paint_disc(cx, cy, r, pad_color);
                if let Some(drill) = &pad.drill
                    && drill.diameter > 0.0
                {
                    paint_disc(cx, cy, drill.diameter * 0.5 * scale, drill_color);
                }
            }
        }

        // Vias (ENIG annular ring + dark drill hole).
        for via in &board.vias {
            let (cx, cy) = to_px(via.position.x, via.position.y);
            paint_disc(cx, cy, (via.diameter * 0.5 * scale).max(1.0), pad_color);
            if via.drill > 0.0 {
                paint_disc(cx, cy, (via.drill * 0.5 * scale).max(0.6), drill_color);
            }
        }

        Some(Self {
            width,
            height,
            rgba,
            bounds_mm: (x0, y0, x1, y1),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use oxide_types::schematic::Point;

    #[test]
    fn bakes_non_empty_solder_mask_and_via_atlas() {
        let mut board = PcbBoard::default();
        board.outline = vec![
            Point::new(0.0, 0.0),
            Point::new(20.0, 0.0),
            Point::new(20.0, 10.0),
            Point::new(0.0, 10.0),
        ];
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
        // Center pixel should be the dark drill hole.
        let cx = atlas.width / 2;
        let cy = atlas.height / 2;
        let idx = ((cy * atlas.width + cx) * 4) as usize;
        assert_eq!(atlas.rgba[idx], 0x0A);
    }
}
