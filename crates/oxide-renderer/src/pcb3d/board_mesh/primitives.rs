//! Low-level CCW triangle mesh builders for PCB stackup and body primitives.

use oxide_gfx::pipeline::mesh::{MeshData, MeshVertex};

/// Vertex colour helper: copper or substrate slot.
fn v(position: [f32; 3], normal: [f32; 3], color: [f32; 4]) -> MeshVertex {
    MeshVertex {
        position,
        normal,
        color,
    }
}

/// One CCW quad (two triangles) with a shared flat normal.
fn push_quad(mesh: &mut MeshData, corners: [[f32; 3]; 4], normal: [f32; 3], color: [f32; 4]) {
    let base = mesh.vertices.len() as u32;
    for c in corners {
        mesh.vertices.push(v(c, normal, color));
    }
    mesh.indices
        .extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
}

/// Axis-aligned box centred at `centre` (XY mm), spanning `z_span`,
/// with half-extents `half` (mm). Six faces, outward normals, CCW winding.
pub(super) fn push_box(
    mesh: &mut MeshData,
    centre: [f64; 2],
    z_span: (f64, f64),
    half: [f64; 2],
    color: [f32; 4],
) {
    let [cx, cy] = centre.map(|v| v as f32);
    let [hx, hy] = half.map(|v| v as f32);
    let (z0, z1) = (z_span.0 as f32, z_span.1 as f32);
    let x0 = cx - hx;
    let x1 = cx + hx;
    let y0 = cy - hy;
    let y1 = cy + hy;
    // +Z top (CCW seen from above)
    push_quad(
        mesh,
        [[x0, y0, z1], [x1, y0, z1], [x1, y1, z1], [x0, y1, z1]],
        [0.0, 0.0, 1.0],
        color,
    );
    // -Z bottom (CCW seen from below)
    push_quad(
        mesh,
        [[x0, y0, z0], [x0, y1, z0], [x1, y1, z0], [x1, y0, z0]],
        [0.0, 0.0, -1.0],
        color,
    );
    // +X side
    push_quad(
        mesh,
        [[x1, y0, z0], [x1, y1, z0], [x1, y1, z1], [x1, y0, z1]],
        [1.0, 0.0, 0.0],
        color,
    );
    // -X side
    push_quad(
        mesh,
        [[x0, y0, z0], [x0, y0, z1], [x0, y1, z1], [x0, y1, z0]],
        [-1.0, 0.0, 0.0],
        color,
    );
    // +Y side
    push_quad(
        mesh,
        [[x0, y1, z0], [x0, y1, z1], [x1, y1, z1], [x1, y1, z0]],
        [0.0, 1.0, 0.0],
        color,
    );
    // -Y side
    push_quad(
        mesh,
        [[x0, y0, z0], [x1, y0, z0], [x1, y0, z1], [x0, y0, z1]],
        [0.0, -1.0, 0.0],
        color,
    );
}

/// Box centred at `centre` (XY mm), spanning `z_span`, rotated
/// `rot_rad` about Z. Same six-face winding discipline as [`push_box`]
/// — a rotation preserves winding, and the side normals rotate with it.
///
/// Footprint bodies (component packages) need this: their rotation is
/// arbitrary, and an axis-aligned body would visibly disagree with the
/// footprint it packages. Reused verbatim by the footprint-local mesh
/// builder (`oxide-app` `footprint_mesh.rs`, ADR-0009) for rotated
/// pads too.
pub fn push_rotated_box(
    mesh: &mut MeshData,
    centre: [f32; 2],
    z_span: (f32, f32),
    half: [f32; 2],
    rot_rad: f32,
    top_color: [f32; 4],
    side_color: [f32; 4],
) {
    let (cr, sr) = (rot_rad.cos(), rot_rad.sin());
    let rot =
        |x: f32, y: f32| -> [f32; 2] { [centre[0] + x * cr - y * sr, centre[1] + x * sr + y * cr] };
    let [x0, y0] = rot(-half[0], -half[1]);
    let [x1, y1] = rot(half[0], -half[1]);
    let [x2, y2] = rot(half[0], half[1]);
    let [x3, y3] = rot(-half[0], half[1]);
    let (z0, z1) = z_span;
    // +Z top (CCW seen from above)
    push_quad(
        mesh,
        [[x0, y0, z1], [x1, y1, z1], [x2, y2, z1], [x3, y3, z1]],
        [0.0, 0.0, 1.0],
        top_color,
    );
    // -Z bottom (CCW seen from below)
    push_quad(
        mesh,
        [[x0, y0, z0], [x3, y3, z0], [x2, y2, z0], [x1, y1, z0]],
        [0.0, 0.0, -1.0],
        side_color,
    );
    // +X side — normal rotates with the box.
    push_quad(
        mesh,
        [[x1, y1, z0], [x2, y2, z0], [x2, y2, z1], [x1, y1, z1]],
        [cr, sr, 0.0],
        side_color,
    );
    // -X side
    push_quad(
        mesh,
        [[x0, y0, z0], [x0, y0, z1], [x3, y3, z1], [x3, y3, z0]],
        [-cr, -sr, 0.0],
        side_color,
    );
    // +Y side
    push_quad(
        mesh,
        [[x3, y3, z0], [x3, y3, z1], [x2, y2, z1], [x2, y2, z0]],
        [-sr, cr, 0.0],
        side_color,
    );
    // -Y side
    push_quad(
        mesh,
        [[x0, y0, z0], [x1, y1, z0], [x1, y1, z1], [x0, y0, z1]],
        [sr, -cr, 0.0],
        side_color,
    );
}

/// Cylindrical footprint body (H2H-PLAN B3 — electrolytics, crystals):
/// a radial side strip plus flat caps. The lat/long ring maths mirrors
/// sculta's `make_cone(radius, radius, height, segs)` (`reference/
/// sculta/crates/oxide-cad-core/src/primitives.rs`), adapted to the
/// board's per-face normal convention: side quads carry the radial
/// normal, caps the axial one. `side_color` shades the strip,
/// `top_color` the caps. Reused verbatim by the footprint-local mesh
/// builder (`oxide-app` `footprint_mesh.rs`, ADR-0009).
pub fn push_body_cylinder(
    mesh: &mut MeshData,
    centre: [f32; 2],
    z_span: (f32, f32),
    radius: f32,
    segs: usize,
    side_color: [f32; 4],
    top_color: [f32; 4],
) {
    let segs = segs.clamp(3, 128);
    let (z0, z1) = z_span;
    if radius <= 1e-6 || (z1 - z0).abs() <= 1e-6 {
        return;
    }
    let ring = |i: usize| -> [f32; 2] {
        let th = 2.0 * std::f32::consts::PI * (i as f32) / (segs as f32);
        [centre[0] + radius * th.cos(), centre[1] + radius * th.sin()]
    };
    // Side strip: smooth radial vertex normals per segment for curved shading.
    for i in 0..segs {
        let j = (i + 1) % segs;
        let [xi, yi] = ring(i);
        let [xj, yj] = ring(j);
        let thi = 2.0 * std::f32::consts::PI * (i as f32) / (segs as f32);
        let thj = 2.0 * std::f32::consts::PI * (j as f32) / (segs as f32);
        let ni = [thi.cos(), thi.sin(), 0.0];
        let nj = [thj.cos(), thj.sin(), 0.0];
        let base = mesh.vertices.len() as u32;
        mesh.vertices.push(v([xi, yi, z0], ni, side_color));
        mesh.vertices.push(v([xj, yj, z0], nj, side_color));
        mesh.vertices.push(v([xj, yj, z1], nj, side_color));
        mesh.vertices.push(v([xi, yi, z1], ni, side_color));
        mesh.indices
            .extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
    }
    // Top cap — fan of degenerate quads (triangle + repeated vertex).
    let c = [centre[0], centre[1], z1];
    for i in 0..segs {
        let j = (i + 1) % segs;
        let [xi, yi] = ring(i);
        let [xj, yj] = ring(j);
        push_quad(
            mesh,
            [c, [xi, yi, z1], [xj, yj, z1], [xj, yj, z1]],
            [0.0, 0.0, 1.0],
            top_color,
        );
    }
    // Bottom cap.
    let cb = [centre[0], centre[1], z0];
    for i in 0..segs {
        let j = (i + 1) % segs;
        let [xi, yi] = ring(i);
        let [xj, yj] = ring(j);
        push_quad(
            mesh,
            [cb, [xj, yj, z0], [xi, yi, z0], [xi, yi, z0]],
            [0.0, 0.0, -1.0],
            top_color,
        );
    }
}

/// Ellipsoidal-cap dome body (H2H-PLAN B3 — LEDs, TO-92): a base ring
/// at `z_base` of radius `radius` rising to an apex `height` above it.
/// The cap parameterisation mirrors sculta's `make_sphere` latitude
/// rings (`phi = -π/2 + π·iv/v_segs`), cut to the upper hemisphere and
/// stretched to the body's real height; per-face normals come from the
/// quad's own winding (a sphere normal would shade a stretched cap
/// wrong). Reused verbatim by the footprint-local mesh builder
/// (`oxide-app` `footprint_mesh.rs`, ADR-0009).
pub fn push_body_dome(
    mesh: &mut MeshData,
    centre: [f32; 2],
    z_base: f32,
    height: f32,
    radius: f32,
    segs: usize,
    color: [f32; 4],
) {
    let segs = segs.clamp(8, 128);
    let rings = (segs / 2).clamp(6, 48); // latitude ring count
    if radius <= 1e-6 || height <= 1e-6 {
        return;
    }
    let ring_verts = |k: usize| -> Vec<([f32; 3], [f32; 3])> {
        // Analytical ellipsoid position & outward normal:
        // n(θ, φ) = normalize(cosφ cosθ / r, cosφ sinθ / r, sinφ / h).
        let phi = (std::f32::consts::FRAC_PI_2) * (k as f32) / (rings as f32);
        let (sp, cp) = (phi.sin(), phi.cos());
        let rr = radius * cp;
        let z = z_base + height * sp;
        (0..segs)
            .map(|i| {
                let th = 2.0 * std::f32::consts::PI * (i as f32) / (segs as f32);
                let (ct, st) = (th.cos(), th.sin());
                let pos = [centre[0] + rr * ct, centre[1] + rr * st, z];
                let raw = [cp * ct / radius, cp * st / radius, sp / height];
                let len = (raw[0] * raw[0] + raw[1] * raw[1] + raw[2] * raw[2])
                    .sqrt()
                    .max(1e-9);
                (pos, [raw[0] / len, raw[1] / len, raw[2] / len])
            })
            .collect()
    };
    let base = ring_verts(0);
    // Intermediate rings: smooth-normal quad strips.
    for k in 1..rings {
        let lower = if k == 1 {
            base.clone()
        } else {
            ring_verts(k - 1)
        };
        let upper = ring_verts(k);
        for i in 0..segs {
            let j = (i + 1) % segs;
            let b = mesh.vertices.len() as u32;
            mesh.vertices.push(v(lower[i].0, lower[i].1, color));
            mesh.vertices.push(v(lower[j].0, lower[j].1, color));
            mesh.vertices.push(v(upper[j].0, upper[j].1, color));
            mesh.vertices.push(v(upper[i].0, upper[i].1, color));
            mesh.indices
                .extend_from_slice(&[b, b + 1, b + 2, b, b + 2, b + 3]);
        }
    }
    // Smooth apex fan.
    let apex_pos = [centre[0], centre[1], z_base + height];
    let apex_nrm = [0.0, 0.0, 1.0];
    let last = ring_verts(rings - 1);
    for i in 0..segs {
        let j = (i + 1) % segs;
        let b = mesh.vertices.len() as u32;
        mesh.vertices.push(v(last[i].0, last[i].1, color));
        mesh.vertices.push(v(last[j].0, last[j].1, color));
        mesh.vertices.push(v(apex_pos, apex_nrm, color));
        mesh.indices.extend_from_slice(&[b, b + 1, b + 2]);
    }
    // Flat base disc (the board-facing face) — CCW seen from below.
    for i in 0..segs {
        let j = (i + 1) % segs;
        push_quad(
            mesh,
            [
                [centre[0], centre[1], z_base],
                [base[j].0[0], base[j].0[1], z_base],
                [base[i].0[0], base[i].0[1], z_base],
                [base[i].0[0], base[i].0[1], z_base],
            ],
            [0.0, 0.0, -1.0],
            color,
        );
    }
}

/// Rotated box with a multi-segment smooth rounded fillet rim (continuous
/// epoxy specular highlights across IC, QFN, MLCC, and resistor packages).
pub fn push_beveled_box(
    mesh: &mut MeshData,
    centre: [f32; 2],
    z_span: (f32, f32),
    half: [f32; 2],
    rot_rad: f32,
    top_color: [f32; 4],
    side_color: [f32; 4],
) {
    let (z0, z1) = z_span;
    let h = z1 - z0;
    let r = (h * 0.14).min(half[0] * 0.18).min(half[1] * 0.18);
    if r < 0.02 || h < 0.18 {
        push_rotated_box(mesh, centre, z_span, half, rot_rad, top_color, side_color);
        return;
    }
    let fillet_segs = 5usize;
    let z_fillet_start = z1 - r;
    let (cr, sr) = (rot_rad.cos(), rot_rad.sin());
    let rot =
        |x: f32, y: f32| -> [f32; 2] { [centre[0] + x * cr - y * sr, centre[1] + x * sr + y * cr] };
    let ring_at = |inset: f32| -> [[f32; 2]; 4] {
        let hx = half[0] - inset;
        let hy = half[1] - inset;
        [
            rot(-hx, -hy),
            rot(hx, -hy),
            rot(hx, hy),
            rot(-hx, hy),
        ]
    };
    let outer = ring_at(0.0);
    let inner = ring_at(r);
    // Top flat face.
    push_quad(
        mesh,
        [
            [inner[0][0], inner[0][1], z1],
            [inner[1][0], inner[1][1], z1],
            [inner[2][0], inner[2][1], z1],
            [inner[3][0], inner[3][1], z1],
        ],
        [0.0, 0.0, 1.0],
        top_color,
    );
    // Bottom face.
    push_quad(
        mesh,
        [
            [outer[0][0], outer[0][1], z0],
            [outer[3][0], outer[3][1], z0],
            [outer[2][0], outer[2][1], z0],
            [outer[1][0], outer[1][1], z0],
        ],
        [0.0, 0.0, -1.0],
        side_color,
    );
    let side_nrms = [[sr, -cr, 0.0], [cr, sr, 0.0], [-sr, cr, 0.0], [-cr, -sr, 0.0]];
    for i in 0..4 {
        let j = (i + 1) % 4;
        let sn = side_nrms[i];
        // Vertical wall.
        push_quad(
            mesh,
            [
                [outer[i][0], outer[i][1], z0],
                [outer[j][0], outer[j][1], z0],
                [outer[j][0], outer[j][1], z_fillet_start],
                [outer[i][0], outer[i][1], z_fillet_start],
            ],
            sn,
            side_color,
        );
        // Smooth quarter-arc rounded fillet rim (5 strips with analytical vertex normals).
        for s in 0..fillet_segs {
            let p0 = std::f32::consts::FRAC_PI_2 * (s as f32) / (fillet_segs as f32);
            let p1 = std::f32::consts::FRAC_PI_2 * ((s + 1) as f32) / (fillet_segs as f32);
            let (s0, c0) = (p0.sin(), p0.cos());
            let (s1, c1) = (p1.sin(), p1.cos());
            let r0 = ring_at(r * (1.0 - c0));
            let r1 = ring_at(r * (1.0 - c1));
            let zz0 = z_fillet_start + r * s0;
            let zz1 = z_fillet_start + r * s1;
            let n0 = [sn[0] * c0, sn[1] * c0, s0];
            let n1 = [sn[0] * c1, sn[1] * c1, s1];
            let blend = (s as f32 + 0.5) / (fillet_segs as f32);
            let col = [
                side_color[0] + (top_color[0] - side_color[0]) * blend,
                side_color[1] + (top_color[1] - side_color[1]) * blend,
                side_color[2] + (top_color[2] - side_color[2]) * blend,
                top_color[3],
            ];
            let b = mesh.vertices.len() as u32;
            mesh.vertices.push(v([r0[i][0], r0[i][1], zz0], n0, col));
            mesh.vertices.push(v([r0[j][0], r0[j][1], zz0], n0, col));
            mesh.vertices.push(v([r1[j][0], r1[j][1], zz1], n1, col));
            mesh.vertices.push(v([r1[i][0], r1[i][1], zz1], n1, col));
            mesh.indices
                .extend_from_slice(&[b, b + 1, b + 2, b, b + 2, b + 3]);
        }
    }
}

/// Rounded SMD pad (`Circle`, `Oval`, or `RoundRect`) extruded cleanly across `z0..z1`.
pub(super) fn push_rounded_pad(
    mesh: &mut MeshData,
    centre: [f64; 2],
    z_span: (f64, f64),
    half: [f64; 2],
    corner_r: f64,
    rot_rad: f64,
    corner_segs: usize,
    color: [f32; 4],
) {
    let r = corner_r.clamp(0.0, half[0].min(half[1]));
    if r < 1e-4 {
        push_rotated_box(
            mesh,
            [centre[0] as f32, centre[1] as f32],
            (z_span.0 as f32, z_span.1 as f32),
            [half[0] as f32, half[1] as f32],
            rot_rad as f32,
            color,
            color,
        );
        return;
    }
    let cs = corner_segs.clamp(4, 32);
    let (cr, sr) = (rot_rad.cos(), rot_rad.sin());
    let mut ring = Vec::with_capacity(cs * 4);
    let corners = [
        (half[0] - r, half[1] - r, 0.0_f64),
        (-(half[0] - r), half[1] - r, std::f64::consts::FRAC_PI_2),
        (-(half[0] - r), -(half[1] - r), std::f64::consts::PI),
        (
            half[0] - r,
            -(half[1] - r),
            3.0 * std::f64::consts::FRAC_PI_2,
        ),
    ];
    for (ox, oy, a0) in corners {
        for s in 0..=cs {
            let a = a0 + std::f64::consts::FRAC_PI_2 * (s as f64) / (cs as f64);
            let lx = ox + r * a.cos();
            let ly = oy + r * a.sin();
            ring.push([
                (centre[0] + lx * cr - ly * sr) as f32,
                (centre[1] + lx * sr + ly * cr) as f32,
            ]);
        }
    }
    let (z0, z1) = (z_span.0 as f32, z_span.1 as f32);
    let cx = centre[0] as f32;
    let cy = centre[1] as f32;
    let n = ring.len();
    for i in 0..n {
        let j = (i + 1) % n;
        let [xi, yi] = ring[i];
        let [xj, yj] = ring[j];
        // Top fan.
        let b = mesh.vertices.len() as u32;
        mesh.vertices.push(v([cx, cy, z1], [0.0, 0.0, 1.0], color));
        mesh.vertices.push(v([xi, yi, z1], [0.0, 0.0, 1.0], color));
        mesh.vertices.push(v([xj, yj, z1], [0.0, 0.0, 1.0], color));
        mesh.indices.extend_from_slice(&[b, b + 1, b + 2]);
        // Side wall.
        let ex = xj - xi;
        let ey = yj - yi;
        let elen = (ex * ex + ey * ey).sqrt().max(1e-9);
        push_quad(
            mesh,
            [[xi, yi, z0], [xj, yj, z0], [xj, yj, z1], [xi, yi, z1]],
            [ey / elen, -ex / elen, 0.0],
            color,
        );
    }
}

/// Capsule track segment: rectangular copper ribbon plus rounded endcap discs
/// so 45° and curved bends merge seamlessly with zero outer V-notches.
pub(super) fn push_track_capsule(
    mesh: &mut MeshData,
    start: (f64, f64),
    end: (f64, f64),
    width: f64,
    z0: f64,
    z1: f64,
    cap_segs: u32,
    color: [f32; 4],
) {
    let r = (width * 0.5).max(1e-4);
    let dx = end.0 - start.0;
    let dy = end.1 - start.1;
    let len = (dx * dx + dy * dy).sqrt();
    if len < 1e-9 {
        push_cylinder(mesh, [start.0, start.1], (z0, z1), r, cap_segs.max(12), color);
        return;
    }
    push_track_box(mesh, start, end, width, z0, z1, color);
    let segs = cap_segs.clamp(12, 64);
    push_cylinder(mesh, [start.0, start.1], (z0, z1), r, segs, color);
    push_cylinder(mesh, [end.0, end.1], (z0, z1), r, segs, color);
}

/// Oriented box along a segment direction (tracks): extrudes a width-`w`
/// ribbon from `start` to `end` across `z0..z1`.
pub(super) fn push_track_box(
    mesh: &mut MeshData,
    start: (f64, f64),
    end: (f64, f64),
    width: f64,
    z0: f64,
    z1: f64,
    color: [f32; 4],
) {
    let dx = end.0 - start.0;
    let dy = end.1 - start.1;
    let len = (dx * dx + dy * dy).sqrt();
    if len < 1e-9 {
        // Degenerate segment: a dot.
        push_box(
            mesh,
            [start.0, start.1],
            (z0, z1),
            [width / 2.0, width / 2.0],
            color,
        );
        return;
    }
    // Unit direction + perpendicular.
    let ux = dx / len;
    let uy = dy / len;
    let px = -uy * (width / 2.0);
    let py = ux * (width / 2.0);
    let corners: [[f32; 3]; 4] = [
        [(start.0 - px) as f32, (start.1 - py) as f32, z0 as f32],
        [(end.0 - px) as f32, (end.1 - py) as f32, z0 as f32],
        [(end.0 + px) as f32, (end.1 + py) as f32, z0 as f32],
        [(start.0 + px) as f32, (start.1 + py) as f32, z0 as f32],
    ];
    let top: [[f32; 3]; 4] = [
        [corners[0][0], corners[0][1], z1 as f32],
        [corners[1][0], corners[1][1], z1 as f32],
        [corners[2][0], corners[2][1], z1 as f32],
        [corners[3][0], corners[3][1], z1 as f32],
    ];
    // Top face (+Z-ish normal: use the ribbon's plane normal — exact Z
    // for horizontal ribbons; lighting is two-sided so an approximation
    // on the sides is invisible).
    push_quad(mesh, top, [0.0, 0.0, 1.0], color);
    // Bottom face.
    let mut bot = corners;
    bot.reverse();
    push_quad(mesh, bot, [0.0, 0.0, -1.0], color);
    // Side walls: outward normals perpendicular to the ribbon direction.
    let nx = px.signum();
    let ny = py.signum();
    push_quad(
        mesh,
        [corners[0], corners[1], top[1], top[0]],
        [(-ux * ny) as f32, (uy * nx) as f32, 0.0],
        color,
    );
    push_quad(
        mesh,
        [corners[2], corners[3], top[3], top[2]],
        [(ux * ny) as f32, (-uy * nx) as f32, 0.0],
        color,
    );
    // End caps.
    push_quad(
        mesh,
        [corners[1], corners[2], top[2], top[1]],
        [ux as f32, uy as f32, 0.0],
        color,
    );
    push_quad(
        mesh,
        [corners[0], top[0], top[3], corners[3]],
        [-ux as f32, -uy as f32, 0.0],
        color,
    );
}

/// Cylinder (via barrel) from `z_span.0..z_span.1` at `centre` (XY mm)
/// with `radius`.
pub(super) fn push_cylinder(
    mesh: &mut MeshData,
    centre: [f64; 2],
    z_span: (f64, f64),
    radius: f64,
    segments: u32,
    color: [f32; 4],
) {
    let segments = segments.max(3);
    let (z0, z1) = (z_span.0, z_span.1);
    let [cx, cy] = centre;
    let mut ring0 = Vec::with_capacity(segments as usize);
    let mut ring1 = Vec::with_capacity(segments as usize);
    for i in 0..segments {
        let a = std::f64::consts::TAU * (i as f64 / segments as f64);
        let x = cx + radius * a.cos();
        let y = cy + radius * a.sin();
        ring0.push([x as f32, y as f32, z0 as f32]);
        ring1.push([x as f32, y as f32, z1 as f32]);
    }
    // Side wall: smooth radial vertex normals per segment (no vertical facet stripes).
    for i in 0..segments {
        let j = (i + 1) % segments;
        let ai = std::f64::consts::TAU * (i as f64 / segments as f64);
        let aj = std::f64::consts::TAU * (j as f64 / segments as f64);
        let ni = [ai.cos() as f32, ai.sin() as f32, 0.0];
        let nj = [aj.cos() as f32, aj.sin() as f32, 0.0];
        let base = mesh.vertices.len() as u32;
        mesh.vertices.push(v(ring0[i as usize], ni, color));
        mesh.vertices.push(v(ring0[j as usize], nj, color));
        mesh.vertices.push(v(ring1[j as usize], nj, color));
        mesh.vertices.push(v(ring1[i as usize], ni, color));
        mesh.indices
            .extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
    }
    // Top cap fan (+Z) and bottom cap fan (-Z).
    let base_side = mesh.vertices.len() as u32;
    for i in 0..segments {
        mesh.vertices
            .push(v(ring1[i as usize], [0.0, 0.0, 1.0], color));
    }
    for i in 1..segments.saturating_sub(1) {
        mesh.indices
            .extend_from_slice(&[base_side, base_side + i, base_side + i + 1]);
    }
    let base_bot = mesh.vertices.len() as u32;
    for i in 0..segments {
        mesh.vertices
            .push(v(ring0[i as usize], [0.0, 0.0, -1.0], color));
    }
    for i in 1..segments.saturating_sub(1) {
        mesh.indices
            .extend_from_slice(&[base_bot, base_bot + i + 1, base_bot + i]);
    }
}

/// Signed polygon area (shoelace). Positive = CCW.
fn signed_area(contour: &[[f32; 2]]) -> f64 {
    let mut sum = 0.0f64;
    for i in 0..contour.len() {
        let [x0, y0] = contour[i].map(f64::from);
        let [x1, y1] = contour[(i + 1) % contour.len()].map(f64::from);
        sum += x0 * y1 - x1 * y0;
    }
    sum / 2.0
}

/// Extrude a closed 2D contour between `z0..z1`: ear-clip top/bottom
/// faces plus side walls along every contour edge. The top cap takes
/// `top_color`; the bottom cap and side walls take `side_color` — the
/// two-tone convention of [`push_rotated_box`]. Single-colour callers
/// (substrate, floor) pass the same colour twice.
pub fn push_slab(
    mesh: &mut MeshData,
    contour: &[[f32; 2]],
    z0: f64,
    z1: f64,
    top_color: [f32; 4],
    side_color: [f32; 4],
) {
    if contour.len() < 3 {
        return;
    }
    // Ensure CCW (seen from +Z) for the top face.
    let contour = if signed_area(contour) < 0.0 {
        let mut c = contour.to_vec();
        c.reverse();
        c
    } else {
        contour.to_vec()
    };
    let tris = oxide_sketch::geom::ear_clip(
        &contour
            .iter()
            .map(|[x, y]| oxide_sketch::geom::Point2::new(*x as f64, *y as f64))
            .collect::<Vec<_>>(),
    );
    // Top face (+Z): ear-clip triangles are CCW in XY.
    let base_top = mesh.vertices.len() as u32;
    for [a, b, c] in &tris {
        for (pt, zz) in [(contour[*a], z1), (contour[*b], z1), (contour[*c], z1)] {
            mesh.vertices
                .push(v([pt[0], pt[1], zz as f32], [0.0, 0.0, 1.0], top_color));
        }
    }
    for t in 0..tris.len() as u32 {
        mesh.indices.extend_from_slice(&[
            base_top + t * 3,
            base_top + t * 3 + 1,
            base_top + t * 3 + 2,
        ]);
    }
    // Bottom face (-Z): same triangles, reversed winding, at z0.
    let base_bot = mesh.vertices.len() as u32;
    for [a, b, c] in &tris {
        for (pt, zz) in [(contour[*a], z0), (contour[*c], z0), (contour[*b], z0)] {
            mesh.vertices
                .push(v([pt[0], pt[1], zz as f32], [0.0, 0.0, -1.0], side_color));
        }
    }
    for t in 0..tris.len() as u32 {
        mesh.indices.extend_from_slice(&[
            base_bot + t * 3,
            base_bot + t * 3 + 1,
            base_bot + t * 3 + 2,
        ]);
    }
    // Side walls: crease-angle-aware smooth vertex normals (cos 35° ≈ 0.819)
    // so curved board corners render silky smooth while sharp 90° corners stay crisp.
    let n = contour.len();
    let mut edge_nrms = vec![[0.0f32; 3]; n];
    for i in 0..n {
        let p0 = contour[i];
        let p1 = contour[(i + 1) % n];
        let ex = p1[0] - p0[0];
        let ey = p1[1] - p0[1];
        let len = (ex * ex + ey * ey).sqrt();
        if len >= 1e-9 {
            edge_nrms[i] = [ey / len, -ex / len, 0.0];
        }
    }
    let avg_crease = |na: [f32; 3], nb: [f32; 3]| -> [f32; 3] {
        let dot = na[0] * nb[0] + na[1] * nb[1] + na[2] * nb[2];
        if dot > 0.819 {
            let s = [na[0] + nb[0], na[1] + nb[1], 0.0];
            let l = (s[0] * s[0] + s[1] * s[1]).sqrt().max(1e-9);
            [s[0] / l, s[1] / l, 0.0]
        } else {
            na
        }
    };
    for i in 0..n {
        let p0 = contour[i];
        let p1 = contour[(i + 1) % n];
        let na = edge_nrms[i];
        if na[0] == 0.0 && na[1] == 0.0 {
            continue;
        }
        let n_prev = edge_nrms[(i + n - 1) % n];
        let n_next = edge_nrms[(i + 1) % n];
        let n0 = avg_crease(na, n_prev);
        let n1 = avg_crease(na, n_next);
        let b = mesh.vertices.len() as u32;
        mesh.vertices.push(v([p0[0], p0[1], z0 as f32], n0, side_color));
        mesh.vertices.push(v([p1[0], p1[1], z0 as f32], n1, side_color));
        mesh.vertices.push(v([p1[0], p1[1], z1 as f32], n1, side_color));
        mesh.vertices.push(v([p0[0], p0[1], z1 as f32], n0, side_color));
        mesh.indices
            .extend_from_slice(&[b, b + 1, b + 2, b, b + 2, b + 3]);
    }
}
