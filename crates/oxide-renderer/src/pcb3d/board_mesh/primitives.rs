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
/// sculta/crates/sculta-core/src/primitives.rs`), adapted to the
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
    // Side strip: one quad per segment, radial normal.
    for i in 0..segs {
        let j = (i + 1) % segs;
        let [xi, yi] = ring(i);
        let [xj, yj] = ring(j);
        let th = 2.0 * std::f32::consts::PI * ((i as f32) + 0.5) / (segs as f32);
        push_quad(
            mesh,
            [[xi, yi, z0], [xj, yj, z0], [xj, yj, z1], [xi, yi, z1]],
            [th.cos(), th.sin(), 0.0],
            side_color,
        );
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
    let segs = segs.clamp(4, 96);
    let rings = (segs / 2).clamp(3, 24); // latitude ring count
    if radius <= 1e-6 || height <= 1e-6 {
        return;
    }
    let ring_verts = |k: usize| -> Vec<[f32; 3]> {
        // k = 0 is the base ring (φ = 0), rising to the apex.
        let phi = (std::f32::consts::FRAC_PI_2) * (k as f32) / (rings as f32);
        let (sp, cp) = (phi.sin(), phi.cos());
        let rr = radius * cp;
        let z = z_base + height * sp;
        (0..segs)
            .map(|i| {
                let th = 2.0 * std::f32::consts::PI * (i as f32) / (segs as f32);
                [centre[0] + rr * th.cos(), centre[1] + rr * th.sin(), z]
            })
            .collect()
    };
    let base = ring_verts(0);
    // Intermediate rings: quad strips between consecutive rings.
    for k in 1..rings {
        let lower = if k == 1 {
            base.clone()
        } else {
            ring_verts(k - 1)
        };
        let upper = ring_verts(k);
        for i in 0..segs {
            let j = (i + 1) % segs;
            push_quad_auto(mesh, [lower[i], lower[j], upper[j], upper[i]], color);
        }
    }
    // Apex fan.
    let apex = [centre[0], centre[1], z_base + height];
    let last = ring_verts(rings - 1);
    for i in 0..segs {
        let j = (i + 1) % segs;
        push_quad_auto(mesh, [last[i], last[j], apex, apex], color);
    }
    // Flat base disc (the board-facing face) — CCW seen from below.
    for i in 0..segs {
        let j = (i + 1) % segs;
        push_quad_auto(
            mesh,
            [
                [centre[0], centre[1], z_base],
                [base[j][0], base[j][1], z_base],
                [base[i][0], base[i][1], z_base],
                [base[i][0], base[i][1], z_base],
            ],
            color,
        );
    }
}

/// [`push_quad`] with the normal computed from the winding (first
/// three vertices, right-hand rule) — for curved surfaces where an
/// explicit per-face normal would be guesswork. Degenerate quads
/// (apex fans) fall back to +Z when the cross product vanishes.
fn push_quad_auto(mesh: &mut MeshData, verts: [[f32; 3]; 4], color: [f32; 4]) {
    let e1 = [
        verts[1][0] - verts[0][0],
        verts[1][1] - verts[0][1],
        verts[1][2] - verts[0][2],
    ];
    let e2 = [
        verts[2][0] - verts[0][0],
        verts[2][1] - verts[0][1],
        verts[2][2] - verts[0][2],
    ];
    let n = [
        e1[1] * e2[2] - e1[2] * e2[1],
        e1[2] * e2[0] - e1[0] * e2[2],
        e1[0] * e2[1] - e1[1] * e2[0],
    ];
    let len = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
    let n = if len > 1e-9 {
        [n[0] / len, n[1] / len, n[2] / len]
    } else {
        [0.0, 0.0, 1.0]
    };
    push_quad(mesh, verts, n, color);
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
    // Side wall: per-quad outward normal.
    for i in 0..segments {
        let j = (i + 1) % segments;
        let mid_a = std::f64::consts::TAU * ((i as f64 + 0.5) / segments as f64);
        let normal = [mid_a.cos() as f32, mid_a.sin() as f32, 0.0];
        push_quad(
            mesh,
            [
                ring0[i as usize],
                ring0[j as usize],
                ring1[j as usize],
                ring1[i as usize],
            ],
            normal,
            color,
        );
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
    // Side walls: outward normal per edge, CCW seen from outside.
    let n = contour.len();
    for i in 0..n {
        let p0 = contour[i];
        let p1 = contour[(i + 1) % n];
        let ex = p1[0] - p0[0];
        let ey = p1[1] - p0[1];
        let len = (ex * ex + ey * ey).sqrt();
        if len < 1e-9 {
            continue;
        }
        // Outward normal for a CCW contour: rotate edge direction by -90°.
        let normal = [(ey / len), -(ex / len), 0.0];
        push_quad(
            mesh,
            [
                [p0[0], p0[1], z0 as f32],
                [p1[0], p1[1], z0 as f32],
                [p1[0], p1[1], z1 as f32],
                [p0[0], p0[1], z1 as f32],
            ],
            normal,
            side_color,
        );
    }
}
