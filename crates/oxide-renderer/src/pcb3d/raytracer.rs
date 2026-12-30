//! Pure-Rust multi-threaded BVH ray-tracer for photorealistic PCB renders.
//!
//! CLEAN ROOM DECLARATION
//! Written from first principles: Möller–Trumbore ray–triangle intersection,
//! midpoint-split AABB BVH, cosine-weighted hemisphere ambient occlusion,
//! 3-point studio lighting with soft area shadows, metallic/dielectric PBR
//! reflection bounces, and ACES filmic tone mapping.

use oxide_gfx::pipeline::mesh::MeshData;

/// Ray-tracing camera specification matching `render_cli` framing.
#[derive(Clone, Copy, Debug)]
pub struct RayCamera {
    pub eye: [f32; 3],
    pub target: [f32; 3],
    pub up: [f32; 3],
    pub half_w: f32,
    pub half_h: f32,
    pub perspective: bool,
    pub fov_y_rad: f32,
}

/// Ray-tracing render parameters.
#[derive(Clone, Copy, Debug)]
pub struct RayTraceConfig {
    pub width: u32,
    pub height: u32,
    pub spp: u32,
    pub bounces: u32,
    pub ao_samples: u32,
    pub ao_radius_mm: f32,
    pub transparent_bg: bool,
    pub bg_color: [f32; 3],
}

impl Default for RayTraceConfig {
    fn default() -> Self {
        Self {
            width: 1600,
            height: 900,
            spp: 2,
            bounces: 2,
            ao_samples: 8,
            ao_radius_mm: 4.5,
            transparent_bg: true,
            bg_color: [0.14, 0.15, 0.17],
        }
    }
}

#[derive(Clone, Copy)]
struct Tri {
    v0: [f32; 3],
    e1: [f32; 3],
    e2: [f32; 3],
    n0: [f32; 3],
    n1: [f32; 3],
    n2: [f32; 3],
    c0: [f32; 3],
    c1: [f32; 3],
    c2: [f32; 3],
    centroid: [f32; 3],
    bmin: [f32; 3],
    bmax: [f32; 3],
}

struct BvhNode {
    bmin: [f32; 3],
    bmax: [f32; 3],
    left: u32,
    first_or_right: u32,
    count: u32, // > 0 => leaf
}

struct Bvh {
    tris: Vec<Tri>,
    nodes: Vec<BvhNode>,
}

struct Hit {
    pos: [f32; 3],
    normal: [f32; 3],
    albedo: [f32; 3],
}

#[inline]
fn add3(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
#[inline]
fn sub3(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
#[inline]
fn mul3(a: [f32; 3], s: f32) -> [f32; 3] {
    [a[0] * s, a[1] * s, a[2] * s]
}
#[inline]
fn dot3(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
#[inline]
fn cross3(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
#[inline]
fn norm3(a: [f32; 3]) -> [f32; 3] {
    let l = dot3(a, a).sqrt();
    if l > 1e-8 {
        mul3(a, 1.0 / l)
    } else {
        [0.0, 0.0, 1.0]
    }
}
#[inline]
fn reflect3(v: [f32; 3], n: [f32; 3]) -> [f32; 3] {
    sub3(v, mul3(n, 2.0 * dot3(v, n)))
}
#[inline]
fn min3(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[0].min(b[0]), a[1].min(b[1]), a[2].min(b[2])]
}
#[inline]
fn max3(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[0].max(b[0]), a[1].max(b[1]), a[2].max(b[2])]
}

impl Bvh {
    fn build(mesh: &MeshData) -> Self {
        let mut tris = Vec::with_capacity(mesh.indices.len() / 3);
        for idx in mesh.indices.chunks_exact(3) {
            let (Some(a), Some(b), Some(c)) = (
                mesh.vertices.get(idx[0] as usize),
                mesh.vertices.get(idx[1] as usize),
                mesh.vertices.get(idx[2] as usize),
            ) else {
                continue;
            };
            let e1 = sub3(b.position, a.position);
            let e2 = sub3(c.position, a.position);
            if dot3(cross3(e1, e2), cross3(e1, e2)) < 1e-12 {
                continue;
            }
            let bmin = min3(min3(a.position, b.position), c.position);
            let bmax = max3(max3(a.position, b.position), c.position);
            let centroid = mul3(add3(add3(a.position, b.position), c.position), 1.0 / 3.0);
            let lin = |c: [f32; 4]| [c[0].max(0.0).powf(2.2), c[1].max(0.0).powf(2.2), c[2].max(0.0).powf(2.2)];
            tris.push(Tri {
                v0: a.position,
                e1,
                e2,
                n0: a.normal,
                n1: b.normal,
                n2: c.normal,
                c0: lin(a.color),
                c1: lin(b.color),
                c2: lin(c.color),
                centroid,
                bmin,
                bmax,
            });
        }
        let mut bvh = Self {
            tris,
            nodes: Vec::with_capacity(mesh.indices.len() / 6 + 4),
        };
        if !bvh.tris.is_empty() {
            let count = bvh.tris.len();
            bvh.build_node(0, count);
        }
        bvh
    }

    fn build_node(&mut self, start: usize, count: usize) -> u32 {
        let mut bmin = [f32::MAX; 3];
        let mut bmax = [f32::MIN; 3];
        let mut cmin = [f32::MAX; 3];
        let mut cmax = [f32::MIN; 3];
        for t in &self.tris[start..start + count] {
            bmin = min3(bmin, t.bmin);
            bmax = max3(bmax, t.bmax);
            cmin = min3(cmin, t.centroid);
            cmax = max3(cmax, t.centroid);
        }
        let node_idx = self.nodes.len() as u32;
        self.nodes.push(BvhNode {
            bmin,
            bmax,
            left: 0,
            first_or_right: start as u32,
            count: count as u32,
        });
        if count <= 8 {
            return node_idx;
        }
        let ext = sub3(cmax, cmin);
        let axis = if ext[0] >= ext[1] && ext[0] >= ext[2] {
            0
        } else if ext[1] >= ext[2] {
            1
        } else {
            2
        };
        if ext[axis] < 1e-6 {
            return node_idx;
        }
        let mid_val = 0.5 * (cmin[axis] + cmax[axis]);
        let mut left_end = start;
        for i in start..start + count {
            if self.tris[i].centroid[axis] < mid_val {
                self.tris.swap(i, left_end);
                left_end += 1;
            }
        }
        if left_end == start || left_end == start + count {
            left_end = start + count / 2;
        }
        let l = self.build_node(start, left_end - start);
        let r = self.build_node(left_end, start + count - left_end);
        self.nodes[node_idx as usize].left = l;
        self.nodes[node_idx as usize].first_or_right = r;
        self.nodes[node_idx as usize].count = 0;
        node_idx
    }

    #[inline]
    fn intersect_aabb(bmin: [f32; 3], bmax: [f32; 3], ro: [f32; 3], inv_d: [f32; 3], tmax: f32) -> bool {
        let mut t0 = 0.0_f32;
        let mut t1 = tmax;
        for k in 0..3 {
            let a = (bmin[k] - ro[k]) * inv_d[k];
            let b = (bmax[k] - ro[k]) * inv_d[k];
            let (lo, hi) = if a < b { (a, b) } else { (b, a) };
            t0 = t0.max(lo);
            t1 = t1.min(hi);
            if t1 < t0 {
                return false;
            }
        }
        true
    }

    fn trace(&self, ro: [f32; 3], rd: [f32; 3], max_t: f32) -> Option<Hit> {
        if self.nodes.is_empty() {
            return None;
        }
        let inv_d = [
            if rd[0].abs() > 1e-8 { 1.0 / rd[0] } else { 1e30_f32.copysign(rd[0]) },
            if rd[1].abs() > 1e-8 { 1.0 / rd[1] } else { 1e30_f32.copysign(rd[1]) },
            if rd[2].abs() > 1e-8 { 1.0 / rd[2] } else { 1e30_f32.copysign(rd[2]) },
        ];
        let mut stack = [0u32; 64];
        let mut sp = 1usize;
        let mut best_t = max_t;
        let mut best: Option<(usize, f32, f32)> = None;

        while sp > 0 {
            sp -= 1;
            let n = &self.nodes[stack[sp] as usize];
            if !Self::intersect_aabb(n.bmin, n.bmax, ro, inv_d, best_t) {
                continue;
            }
            if n.count > 0 {
                let s = n.first_or_right as usize;
                let e = s + n.count as usize;
                for i in s..e {
                    let tri = &self.tris[i];
                    let pvec = cross3(rd, tri.e2);
                    let det = dot3(tri.e1, pvec);
                    if det.abs() < 1e-8 {
                        continue;
                    }
                    let inv_det = 1.0 / det;
                    let tvec = sub3(ro, tri.v0);
                    let u = dot3(tvec, pvec) * inv_det;
                    if !(0.0..=1.0).contains(&u) {
                        continue;
                    }
                    let qvec = cross3(tvec, tri.e1);
                    let v = dot3(rd, qvec) * inv_det;
                    if v < 0.0 || u + v > 1.0 {
                        continue;
                    }
                    let t = dot3(tri.e2, qvec) * inv_det;
                    if t > 1e-4 && t < best_t {
                        best_t = t;
                        best = Some((i, u, v));
                    }
                }
            } else if sp + 2 <= 64 {
                stack[sp] = n.left;
                stack[sp + 1] = n.first_or_right;
                sp += 2;
            }
        }

        let (idx, u, v) = best?;
        let tri = &self.tris[idx];
        let w = 1.0 - u - v;
        let mut normal = norm3(add3(
            add3(mul3(tri.n0, w), mul3(tri.n1, u)),
            mul3(tri.n2, v),
        ));
        if dot3(normal, rd) > 0.0 {
            normal = mul3(normal, -1.0);
        }
        let albedo = add3(add3(mul3(tri.c0, w), mul3(tri.c1, u)), mul3(tri.c2, v));
        Some(Hit {
            pos: add3(ro, mul3(rd, best_t)),
            normal,
            albedo,
        })
    }

    fn occluded(&self, ro: [f32; 3], rd: [f32; 3], max_t: f32) -> bool {
        self.trace(ro, rd, max_t).is_some()
    }
}

/// Deterministic fast PCG hash for low-discrepancy jitter/AO rays.
#[inline]
fn hash_u32(mut x: u32) -> f32 {
    x ^= x >> 16;
    x = x.wrapping_mul(0x7FEB_352D);
    x ^= x >> 15;
    x = x.wrapping_mul(0x846C_A68B);
    x ^= x >> 16;
    (x as f32) * (1.0 / 4_294_967_296.0)
}

/// Infer `(metallic, roughness)` from linear vertex color for realistic PCB materials.
#[inline]
fn infer_material(albedo: [f32; 3]) -> (f32, f32) {
    let max_c = albedo[0].max(albedo[1]).max(albedo[2]);
    let min_c = albedo[0].min(albedo[1]).min(albedo[2]);
    let sat = max_c - min_c;
    // Brushed metallic USB shields (bright neutral grey).
    if sat < 0.08 && max_c > 0.55 {
        return (0.90, 0.24);
    }
    // Gold ENIG pads / copper traces (warm yellow/orange).
    if albedo[0] > 0.50 && albedo[1] > 0.35 && albedo[2] < 0.45 {
        return (0.85, 0.22);
    }
    // FR4 soldermask (dark green).
    if albedo[1] > albedo[0] * 1.15 && albedo[1] > albedo[2] * 1.15 {
        return (0.05, 0.42);
    }
    // Satin epoxy packages / passives.
    (0.08, 0.36)
}

/// ACES filmic tone mapping + sRGB gamma 2.2 encoding.
#[inline]
fn aces_to_srgb(x: f32) -> u8 {
    let x = x.max(0.0);
    let mapped = ((x * (2.51 * x + 0.03)) / (x * (2.43 * x + 0.59) + 0.14)).clamp(0.0, 1.0);
    let gamma = mapped.powf(1.0 / 2.2);
    (gamma * 255.0 + 0.5) as u8
}

fn shade_ray(
    bvh: &Bvh,
    ro: [f32; 3],
    rd: [f32; 3],
    depth: u32,
    ao_samples: u32,
    ao_radius: f32,
    seed: u32,
    bg: [f32; 3],
) -> Option<[f32; 3]> {
    let hit = bvh.trace(ro, rd, 1e4)?;
    let (metallic, roughness) = infer_material(hit.albedo);
    let n = hit.normal;
    let v = mul3(rd, -1.0);
    let origin = add3(hit.pos, mul3(n, 0.015));

    // Studio 3-point lighting rig (warm key, cool sky fill, crisp rim).
    let lights: [([f32; 3], [f32; 3], f32); 3] = [
        (norm3([0.45, 0.55, 0.72]), [1.0, 0.96, 0.90], 2.2),
        (norm3([-0.65, -0.30, 0.70]), [0.76, 0.86, 1.0], 0.95),
        (norm3([-0.25, 0.75, 0.45]), [1.0, 0.98, 0.95], 0.65),
    ];

    let mut color = [0.0f32; 3];
    let shininess = ((1.0 - roughness).max(0.05)).powi(2) * 160.0 + 8.0;

    for (li, &(ldir, lcol, lint)) in lights.iter().enumerate() {
        let ndl = dot3(n, ldir).max(0.0);
        if ndl <= 0.0 {
            continue;
        }
        // Subtle area-light jitter on shadow ray for soft penumbrae.
        let j1 = (hash_u32(seed.wrapping_add(li as u32 * 97)) - 0.5) * 0.04;
        let j2 = (hash_u32(seed.wrapping_add(li as u32 * 193 + 11)) - 0.5) * 0.04;
        let sdir = norm3([ldir[0] + j1, ldir[1] + j2, ldir[2]]);
        let vis = if bvh.occluded(origin, sdir, 200.0) {
            0.08
        } else {
            1.0
        };
        let h = norm3(add3(ldir, v));
        let spec = dot3(n, h).max(0.0).powf(shininess) * (0.15 + metallic * 0.85);
        let diff = ndl * (1.0 - metallic * 0.75);
        for c in 0..3 {
            let f0 = hit.albedo[c] * metallic + 0.04 * (1.0 - metallic);
            color[c] += vis * lcol[c] * lint * (hit.albedo[c] * diff * 0.45 + f0 * spec);
        }
    }

    // Cosine-weighted hemisphere Ambient Occlusion (contact shadows & hole darkening).
    let mut occ = 0.0_f32;
    if ao_samples > 0 {
        let up_ref = if n[2].abs() < 0.9 {
            [0.0, 0.0, 1.0]
        } else {
            [1.0, 0.0, 0.0]
        };
        let tx = norm3(cross3(up_ref, n));
        let ty = cross3(n, tx);
        for i in 0..ao_samples {
            let r1 = hash_u32(seed.wrapping_add(i.wrapping_mul(733) + 3));
            let r2 = hash_u32(seed.wrapping_add(i.wrapping_mul(1607) + 7));
            let rad = r1.sqrt();
            let phi = std::f32::consts::TAU * r2;
            let lx = rad * phi.cos();
            let ly = rad * phi.sin();
            let lz = (1.0 - r1).max(0.0).sqrt();
            let ao_dir = norm3(add3(add3(mul3(tx, lx), mul3(ty, ly)), mul3(n, lz)));
            if bvh.occluded(origin, ao_dir, ao_radius) {
                occ += 1.0;
            }
        }
        occ /= ao_samples as f32;
    }
    let ao = (1.0 - occ * 0.82).clamp(0.15, 1.0);
    let hemi = 0.5 * (n[2] + 1.0);
    let amb = [
        0.18 + 0.16 * hemi,
        0.20 + 0.18 * hemi,
        0.22 + 0.22 * hemi,
    ];
    for c in 0..3 {
        color[c] += hit.albedo[c] * amb[c] * ao;
    }

    // Recursive mirror/glossy reflection bounce on metallic & glossy surfaces.
    if depth > 0 && metallic > 0.35 {
        let rdir = norm3(reflect3(rd, n));
        let refl_col = shade_ray(
            bvh,
            origin,
            rdir,
            depth - 1,
            0,
            ao_radius,
            seed.wrapping_add(4099),
            bg,
        )
        .unwrap_or([0.32, 0.36, 0.42]);
        let fresnel = metallic * (1.0 - roughness * 0.65) * 0.55;
        for c in 0..3 {
            color[c] = color[c] * (1.0 - fresnel) + refl_col[c] * fresnel;
        }
    }

    Some(color)
}

/// Render `mesh` to an RGBA8 pixel buffer using the multi-threaded BVH ray-tracer.
pub fn raytrace_mesh_rgba(mesh: &MeshData, cam: RayCamera, cfg: RayTraceConfig) -> Vec<u8> {
    let bvh = Bvh::build(mesh);
    let w = cfg.width.max(1) as usize;
    let h = cfg.height.max(1) as usize;
    let spp = cfg.spp.max(1);
    let fwd = norm3(sub3(cam.target, cam.eye));
    let right = norm3(cross3(fwd, cam.up));
    let up = norm3(cross3(right, fwd));
    let mut out = vec![0u8; w * h * 4];
    let threads = std::thread::available_parallelism()
        .map(|n| n.get())
        .unwrap_or(4)
        .clamp(1, 16);
    let rows_per_chunk = h.div_ceil(threads);

    std::thread::scope(|scope| {
        for (chunk_idx, chunk) in out.chunks_mut(rows_per_chunk * w * 4).enumerate() {
            let y_start = chunk_idx * rows_per_chunk;
            let bvh_ref = &bvh;
            scope.spawn(move || {
                let row_count = chunk.len() / (w * 4);
                for ry in 0..row_count {
                    let y = y_start + ry;
                    for x in 0..w {
                        let mut acc = [0.0f32; 3];
                        let mut hits = 0u32;
                        for s in 0..spp {
                            let seed = ((y as u32).wrapping_mul(73856093))
                                ^ ((x as u32).wrapping_mul(19349663))
                                ^ s.wrapping_mul(83492791);
                            let jx = if spp > 1 { hash_u32(seed) - 0.5 } else { 0.0 };
                            let jy = if spp > 1 {
                                hash_u32(seed.wrapping_add(17)) - 0.5
                            } else {
                                0.0
                            };
                            let nx = ((x as f32 + 0.5 + jx) / w as f32) * 2.0 - 1.0;
                            let ny = 1.0 - ((y as f32 + 0.5 + jy) / h as f32) * 2.0;
                            let (ro, rd) = if cam.perspective {
                                let tan_h = (cam.fov_y_rad * 0.5).tan();
                                let aspect = w as f32 / h as f32;
                                let dir = norm3(add3(
                                    add3(fwd, mul3(right, nx * tan_h * aspect)),
                                    mul3(up, ny * tan_h),
                                ));
                                (cam.eye, dir)
                            } else {
                                let ro = add3(
                                    add3(cam.eye, mul3(right, nx * cam.half_w)),
                                    mul3(up, ny * cam.half_h),
                                );
                                (ro, fwd)
                            };
                            if let Some(col) = shade_ray(
                                bvh_ref,
                                ro,
                                rd,
                                cfg.bounces,
                                cfg.ao_samples,
                                cfg.ao_radius_mm,
                                seed,
                                cfg.bg_color,
                            ) {
                                acc[0] += col[0];
                                acc[1] += col[1];
                                acc[2] += col[2];
                                hits += 1;
                            }
                        }
                        let off = (ry * w + x) * 4;
                        if hits == 0 && cfg.transparent_bg {
                            chunk[off..off + 4].copy_from_slice(&[0, 0, 0, 0]);
                        } else if hits == 0 {
                            chunk[off] = aces_to_srgb(cfg.bg_color[0]);
                            chunk[off + 1] = aces_to_srgb(cfg.bg_color[1]);
                            chunk[off + 2] = aces_to_srgb(cfg.bg_color[2]);
                            chunk[off + 3] = 255;
                        } else {
                            let inv = 1.0 / hits as f32;
                            chunk[off] = aces_to_srgb(acc[0] * inv);
                            chunk[off + 1] = aces_to_srgb(acc[1] * inv);
                            chunk[off + 2] = aces_to_srgb(acc[2] * inv);
                            chunk[off + 3] = ((hits as f32 / spp as f32) * 255.0 + 0.5) as u8;
                        }
                    }
                }
            });
        }
    });
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pcb3d::board_mesh::push_beveled_box;

    #[test]
    fn raytracer_hits_beveled_box_and_produces_shaded_pixels() {
        let mut mesh = MeshData::default();
        push_beveled_box(
            &mut mesh,
            [0.0, 0.0],
            (0.0, 2.0),
            [4.0, 4.0],
            0.0,
            [0.7, 0.5, 0.25, 1.0],
            [0.2, 0.2, 0.25, 1.0],
        );
        let cam = RayCamera {
            eye: [0.0, -8.0, 12.0],
            target: [0.0, 0.0, 1.0],
            up: [0.0, 0.0, 1.0],
            half_w: 8.0,
            half_h: 8.0,
            perspective: false,
            fov_y_rad: 0.7,
        };
        let cfg = RayTraceConfig {
            width: 32,
            height: 32,
            spp: 1,
            bounces: 1,
            ao_samples: 4,
            ao_radius_mm: 3.0,
            transparent_bg: true,
            bg_color: [0.1, 0.1, 0.12],
        };
        let rgba = raytrace_mesh_rgba(&mesh, cam, cfg);
        assert_eq!(rgba.len(), 32 * 32 * 4);
        let opaque = rgba.chunks_exact(4).filter(|p| p[3] == 255).count();
        assert!(opaque > 50, "expected hit pixels, got {opaque}");
    }
}
