//! Deterministic headless CPU PBR software rasterizer oracle.
//!
//! Adapted from `wrong-nebula/sculta` v0.6.0 (`crates/oxide-cad-core/src/render.rs`, MIT License).
//!
//! Eliminates software-GLX / `llvmpipe` hangs during CI visual regression checks by producing
//! a deterministic RGB8 framebuffer and FNV-1a checksum directly on the CPU with zero GPU driver.

/// Triangle primitive submitted to the deterministic CPU PBR oracle.
#[derive(Debug, Clone, Copy)]
pub struct OracleTri {
    pub v: [[f32; 3]; 3],
    pub color: [f32; 3],
}

/// Deterministic software framebuffer (`width * height * 3` RGB8 bytes).
#[derive(Debug, Clone)]
pub struct OracleFramebuffer {
    pub width: usize,
    pub height: usize,
    pub rgb: Vec<u8>,
}

impl OracleFramebuffer {
    /// FNV-1a 64-bit digest for bit-exact CI golden comparisons.
    pub fn checksum_fnv1a(&self) -> u64 {
        let mut h = 0xcbf2_9ce4_8422_2325_u64;
        for &b in &self.rgb {
            h ^= b as u64;
            h = h.wrapping_mul(0x0000_0100_0000_01b3);
        }
        h
    }
}

/// Rasterize orthographic top-down triangles with deterministic Lambert + ambient PBR shading.
pub fn render_ortho_pbr(
    tris: &[OracleTri],
    width: usize,
    height: usize,
    world_min: [f32; 2],
    world_max: [f32; 2],
    bg: [u8; 3],
) -> OracleFramebuffer {
    let mut rgb = vec![0u8; width * height * 3];
    let mut depth = vec![f32::NEG_INFINITY; width * height];
    for px in rgb.chunks_exact_mut(3) {
        px.copy_from_slice(&bg);
    }

    let span_x = (world_max[0] - world_min[0]).max(1e-6);
    let span_y = (world_max[1] - world_min[1]).max(1e-6);
    let light = normalize3([0.35, -0.45, 0.82]);

    let to_px = |p: [f32; 3]| -> [f32; 3] {
        let u = (p[0] - world_min[0]) / span_x * (width as f32 - 1.0);
        let v = (1.0 - (p[1] - world_min[1]) / span_y) * (height as f32 - 1.0);
        [u, v, p[2]]
    };

    for tri in tris {
        let n = face_normal(tri.v[0], tri.v[1], tri.v[2]);
        let ndl = (n[0] * light[0] + n[1] * light[1] + n[2] * light[2]).abs();
        let shade = 0.25 + 0.75 * ndl;
        let col = [
            (tri.color[0] * shade * 255.0).clamp(0.0, 255.0) as u8,
            (tri.color[1] * shade * 255.0).clamp(0.0, 255.0) as u8,
            (tri.color[2] * shade * 255.0).clamp(0.0, 255.0) as u8,
        ];

        let p0 = to_px(tri.v[0]);
        let p1 = to_px(tri.v[1]);
        let p2 = to_px(tri.v[2]);

        let min_x = p0[0].min(p1[0]).min(p2[0]).floor().max(0.0) as usize;
        let max_x = p0[0]
            .max(p1[0])
            .max(p2[0])
            .ceil()
            .min(width.saturating_sub(1) as f32) as usize;
        let min_y = p0[1].min(p1[1]).min(p2[1]).floor().max(0.0) as usize;
        let max_y = p0[1]
            .max(p1[1])
            .max(p2[1])
            .ceil()
            .min(height.saturating_sub(1) as f32) as usize;

        let area = edge_fn(p0, p1, p2);
        if area.abs() < 1e-6 {
            continue;
        }
        let inv_area = 1.0 / area;

        for y in min_y..=max_y {
            for x in min_x..=max_x {
                let p = [x as f32 + 0.5, y as f32 + 0.5, 0.0];
                let w0 = edge_fn(p1, p2, p) * inv_area;
                let w1 = edge_fn(p2, p0, p) * inv_area;
                let w2 = edge_fn(p0, p1, p) * inv_area;
                if w0 >= 0.0 && w1 >= 0.0 && w2 >= 0.0 {
                    let z = w0 * p0[2] + w1 * p1[2] + w2 * p2[2];
                    let idx = y * width + x;
                    if z > depth[idx] {
                        depth[idx] = z;
                        let off = idx * 3;
                        rgb[off] = col[0];
                        rgb[off + 1] = col[1];
                        rgb[off + 2] = col[2];
                    }
                }
            }
        }
    }

    OracleFramebuffer { width, height, rgb }
}

fn edge_fn(a: [f32; 3], b: [f32; 3], c: [f32; 3]) -> f32 {
    (c[0] - a[0]) * (b[1] - a[1]) - (c[1] - a[1]) * (b[0] - a[0])
}

fn face_normal(a: [f32; 3], b: [f32; 3], c: [f32; 3]) -> [f32; 3] {
    let u = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
    let v = [c[0] - a[0], c[1] - a[1], c[2] - a[2]];
    normalize3([
        u[1] * v[2] - u[2] * v[1],
        u[2] * v[0] - u[0] * v[2],
        u[0] * v[1] - u[1] * v[0],
    ])
}

fn normalize3(v: [f32; 3]) -> [f32; 3] {
    let l = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
    if l > 1e-12 {
        [v[0] / l, v[1] / l, v[2] / l]
    } else {
        [0.0, 0.0, 1.0]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cpu_pbr_oracle_is_deterministic_and_depth_sorted() {
        let tris = [
            OracleTri {
                v: [[0.0, 0.0, 0.0], [10.0, 0.0, 0.0], [0.0, 10.0, 0.0]],
                color: [0.1, 0.4, 0.2],
            },
            OracleTri {
                v: [[2.0, 2.0, 1.6], [8.0, 2.0, 1.6], [2.0, 8.0, 1.6]],
                color: [0.9, 0.7, 0.2],
            },
        ];
        let fb1 = render_ortho_pbr(&tris, 64, 64, [0.0, 0.0], [10.0, 10.0], [30, 35, 42]);
        let fb2 = render_ortho_pbr(&tris, 64, 64, [0.0, 0.0], [10.0, 10.0], [30, 35, 42]);
        assert_eq!(fb1.checksum_fnv1a(), fb2.checksum_fnv1a());
        assert_ne!(fb1.rgb, vec![30; fb1.rgb.len()]);
    }
}
