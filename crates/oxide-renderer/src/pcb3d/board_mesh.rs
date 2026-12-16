//! Board stackup extrusion → triangle mesh (PLAN Phase 1).
//!
//! Turns a `PcbBoard` into a [`MeshData`] that
//! `oxide_gfx::pipeline::mesh::MeshPipeline` draws: the FR4 substrate slab
//! (ear-clip-extruded board outline), copper pads and tracks per signal
//! layer, and via barrels. This is the cleanroom Rust path to KiCad's
//! `pcb render` 3D surface — no OCCT tax, sculta-class footprint.
//!
//! CLEAN ROOM DECLARATION
//! This module was written without reference to GPL-licensed software.
//! Sources: IPC-2612-1 layer semantics, wgpu/WGSL public docs, the
//! ear-clip triangulator contract in `oxide_sketch::ear_clip`.
//!
//! ## Z layout (v1)
//!
//! Signal layers are distributed evenly through the board thickness
//! (top signal layer just under the top surface, bottom just over the
//! bottom surface). Copper is extruded `copper_thickness_mm` around each
//! layer's Z. Thru-hole pads span the full copper Z range. Silk and
//! soldermask are not meshed yet (tracked in PLAN Phase 1.3).
//!
//! ## Winding
//!
//! Outward normals + CCW-as-seen-from-outside winding, so `FrontFace::Ccw`
//! and the two-sided Lambert light in `mesh.wgsl` agree.

use oxide_gfx::pipeline::mesh::{MeshData, MeshVertex};
use oxide_types::pcb::{PadType, PcbBoard};
use std::collections::HashMap;

/// Render options for [`build_board_mesh`].
#[derive(Clone, Debug)]
pub struct BoardMeshOptions {
    /// Substrate (FR4) colour, RGBA.
    pub substrate_color: [f32; 4],
    /// Copper colour for signal-layer geometry, RGBA.
    pub copper_color: [f32; 4],
    /// Copper extrusion thickness per layer, mm (0.035 ≈ 1 oz).
    pub copper_thickness_mm: f64,
    /// Mesh via barrels as cylinders.
    pub include_vias: bool,
    /// Via barrel radial segments (8 = cheap, 16 = smooth).
    pub via_segments: u32,
}

impl Default for BoardMeshOptions {
    fn default() -> Self {
        Self {
            // FR4 substrate: the dark olive-green of a bare board.
            substrate_color: [0.16, 0.24, 0.18, 1.0],
            // Copper: warm metallic orange, lit by the mesh shader.
            copper_color: [0.82, 0.55, 0.28, 1.0],
            copper_thickness_mm: 0.035,
            include_vias: true,
            via_segments: 12,
        }
    }
}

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
fn push_box(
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

/// Oriented box along a segment direction (tracks): extrudes a width-`w`
/// ribbon from `start` to `end` across `z0..z1`.
fn push_track_box(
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
fn push_cylinder(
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
/// faces plus side walls along every contour edge.
fn push_slab(mesh: &mut MeshData, contour: &[[f32; 2]], z0: f64, z1: f64, color: [f32; 4]) {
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
                .push(v([pt[0], pt[1], zz as f32], [0.0, 0.0, 1.0], color));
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
                .push(v([pt[0], pt[1], zz as f32], [0.0, 0.0, -1.0], color));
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
            color,
        );
    }
}

/// Map every signal/jumper layer name to its Z (mm) within the board
/// thickness, top-down. **Outermost signal layers sit ON the board
/// surface** (`±thickness/2`) — real-stackup semantics, so top/bottom
/// copper is visible in 3D renders instead of buried inside the slab.
/// Inner layers distribute evenly between them; a single-layer board
/// puts its copper on the top surface.
fn layer_z_map(board: &PcbBoard) -> HashMap<String, f64> {
    let signal: Vec<&oxide_types::pcb::LayerDef> = board
        .layers
        .iter()
        .filter(|l| l.layer_type == "signal" || l.layer_type == "jumper")
        .collect();
    let t = if board.thickness > 0.0 {
        board.thickness
    } else {
        1.6
    };
    let mut map = HashMap::new();
    let n = signal.len().max(1);
    let span = (n - 1).max(1) as f64;
    for (i, layer) in signal.iter().enumerate() {
        let z = t / 2.0 - t * (i as f64) / span;
        map.insert(layer.name.clone(), z);
    }
    map
}

/// Board-space bounding box over every placed entity (footprint origin +
/// pad world positions, segments, vias). Used for the substrate fallback
/// and camera framing.
pub fn board_bounds(board: &PcbBoard) -> Option<(f64, f64, f64, f64)> {
    let mut min_x = f64::MAX;
    let mut min_y = f64::MAX;
    let mut max_x = f64::MIN;
    let mut max_y = f64::MIN;
    let mut hit = false;
    let mut extend = |x: f64, y: f64| {
        min_x = min_x.min(x);
        min_y = min_y.min(y);
        max_x = max_x.max(x);
        max_y = max_y.max(y);
        hit = true;
    };
    for p in &board.outline {
        extend(p.x, p.y);
    }
    for fp in &board.footprints {
        for pad in &fp.pads {
            let a = fp.rotation.to_radians();
            let wx = fp.position.x + pad.position.x * a.cos() - pad.position.y * a.sin();
            let wy = fp.position.y + pad.position.x * a.sin() + pad.position.y * a.cos();
            extend(wx, wy);
        }
    }
    for s in &board.segments {
        extend(s.start.x, s.start.y);
        extend(s.end.x, s.end.y);
    }
    for via in &board.vias {
        extend(via.position.x, via.position.y);
    }
    hit.then_some((min_x, min_y, max_x, max_y))
}

/// Build the board's triangle mesh. Returns an empty `MeshData` for a
/// board with no outline and no placed geometry.
pub fn build_board_mesh(board: &PcbBoard, options: &BoardMeshOptions) -> MeshData {
    let mut mesh = MeshData::default();
    let z_map = layer_z_map(board);
    let t = if board.thickness > 0.0 {
        board.thickness
    } else {
        1.6
    };
    let ct = options.copper_thickness_mm.max(0.001) / 2.0;

    // 1. Substrate slab: the board outline when present, else the
    //    bounding box of every placed entity (never empty geometry gets
    //    a slab — an empty board renders as empty).
    let outline: Option<Vec<[f32; 2]>> = if board.outline.len() >= 3 {
        Some(
            board
                .outline
                .iter()
                .map(|p| [p.x as f32, p.y as f32])
                .collect(),
        )
    } else {
        board_bounds(board).map(|(x0, y0, x1, y1)| {
            let pad = 0.5;
            vec![
                [(x0 - pad) as f32, (y0 - pad) as f32],
                [(x1 + pad) as f32, (y0 - pad) as f32],
                [(x1 + pad) as f32, (y1 + pad) as f32],
                [(x0 - pad) as f32, (y1 + pad) as f32],
            ]
        })
    };
    if let Some(contour) = outline {
        push_slab(
            &mut mesh,
            &contour,
            -t / 2.0,
            t / 2.0,
            options.substrate_color,
        );
    }

    // 2. Copper pads per layer.
    for fp in &board.footprints {
        let a = fp.rotation.to_radians();
        let (cos_a, sin_a) = (a.cos(), a.sin());
        for pad in &fp.pads {
            let wx = fp.position.x + pad.position.x * cos_a - pad.position.y * sin_a;
            let wy = fp.position.y + pad.position.x * sin_a + pad.position.y * cos_a;
            let hx = pad.size.x.max(0.0) / 2.0;
            let hy = pad.size.y.max(0.0) / 2.0;
            if hx <= 0.0 || hy <= 0.0 {
                continue;
            }
            match pad.pad_type {
                PadType::Smd => {
                    // SMD copper sits on its declared layer(s).
                    let layers: Vec<&str> = if pad.layers.is_empty() {
                        vec![&fp.layer]
                    } else {
                        pad.layers.iter().map(|s| s.as_str()).collect()
                    };
                    for lname in layers {
                        if let Some(&z) = z_map.get(lname) {
                            push_box(
                                &mut mesh,
                                [wx, wy],
                                (z - ct, z + ct),
                                [hx, hy],
                                options.copper_color,
                            );
                        }
                    }
                }
                // Thru-hole / connect / NPTH: barrel spans the full copper
                // Z range (v1 approximation — a drilled hole is not cut).
                _ => {
                    let zs: Vec<f64> = z_map.values().copied().collect();
                    let (z0, z1) = if zs.is_empty() {
                        (-t / 2.0 + ct, t / 2.0 - ct)
                    } else {
                        let lo = zs.iter().copied().fold(f64::MAX, f64::min);
                        let hi = zs.iter().copied().fold(f64::MIN, f64::max);
                        (lo - ct, hi + ct)
                    };
                    push_box(
                        &mut mesh,
                        [wx, wy],
                        (z0, z1),
                        [hx, hy],
                        options.copper_color,
                    );
                }
            }
        }
    }

    // 3. Track ribbons on their layer.
    for seg in &board.segments {
        let w = if seg.width > 0.0 { seg.width } else { 0.25 };
        if let Some(&z) = z_map.get(&seg.layer) {
            push_track_box(
                &mut mesh,
                (seg.start.x, seg.start.y),
                (seg.end.x, seg.end.y),
                w,
                z - ct,
                z + ct,
                options.copper_color,
            );
        } else if z_map.is_empty() {
            // No layer info at all: centre copper in the slab.
            push_track_box(
                &mut mesh,
                (seg.start.x, seg.start.y),
                (seg.end.x, seg.end.y),
                w,
                -ct,
                ct,
                options.copper_color,
            );
        }
    }

    // 4. Via barrels.
    if options.include_vias {
        for via in &board.vias {
            let r = if via.diameter > 0.0 {
                via.diameter / 2.0
            } else {
                0.3
            };
            let zs: Vec<f64> = via
                .layers
                .iter()
                .filter_map(|l| z_map.get(l).copied())
                .collect();
            let (z0, z1) = if zs.is_empty() {
                (-t / 2.0 + ct, t / 2.0 - ct)
            } else {
                let lo = zs.iter().copied().fold(f64::MAX, f64::min);
                let hi = zs.iter().copied().fold(f64::MIN, f64::max);
                (lo - ct, hi + ct)
            };
            push_cylinder(
                &mut mesh,
                [via.position.x, via.position.y],
                (z0, z1),
                r,
                options.via_segments,
                options.copper_color,
            );
        }
    }

    mesh
}

#[cfg(test)]
mod tests {
    use super::*;
    use oxide_types::pcb::{Footprint, LayerDef, Pad, Point, Segment, Via};

    fn two_layer_board() -> PcbBoard {
        PcbBoard {
            thickness: 1.6,
            layers: vec![
                LayerDef {
                    id: 0,
                    name: "F.Cu".into(),
                    layer_type: "signal".into(),
                },
                LayerDef {
                    id: 1,
                    name: "B.Cu".into(),
                    layer_type: "signal".into(),
                },
            ],
            outline: vec![
                Point { x: 0.0, y: 0.0 },
                Point { x: 50.0, y: 0.0 },
                Point { x: 50.0, y: 40.0 },
                Point { x: 0.0, y: 40.0 },
            ],
            ..Default::default()
        }
    }

    #[test]
    fn empty_board_yields_empty_mesh() {
        let board = PcbBoard::default();
        let mesh = build_board_mesh(&board, &BoardMeshOptions::default());
        assert!(
            mesh.is_empty(),
            "a board with nothing on it meshes to nothing"
        );
    }

    #[test]
    fn substrate_slab_covers_the_outline() {
        let board = two_layer_board();
        let mesh = build_board_mesh(&board, &BoardMeshOptions::default());
        assert!(!mesh.is_empty());
        assert_eq!(mesh.indices.len() % 3, 0, "triangle-list indices");
        // Substrate top face spans the outline: some vertex near (50,40,+0.8).
        let has_top_corner = mesh.vertices.iter().any(|v| {
            (v.position[0] - 50.0).abs() < 0.01
                && (v.position[1] - 40.0).abs() < 0.01
                && (v.position[2] - 0.8).abs() < 0.01
        });
        assert!(
            has_top_corner,
            "substrate must extrude the outline to ±thickness/2"
        );
        // Top-face vertices carry +Z normals.
        let top_normals = mesh
            .vertices
            .iter()
            .filter(|v| v.normal == [0.0, 0.0, 1.0])
            .count();
        assert!(top_normals >= 2, "top cap needs +Z normals");
    }

    #[test]
    fn smd_pad_lands_on_its_signal_layer_z() {
        let mut board = two_layer_board();
        board.footprints.push(Footprint {
            reference: "U1".into(),
            position: Point { x: 25.0, y: 20.0 },
            pads: vec![Pad {
                number: "1".into(),
                pad_type: oxide_types::pcb::PadType::Smd,
                shape: oxide_types::pcb::PadShape::Rect,
                position: Point { x: 0.0, y: 0.0 },
                size: Point { x: 2.0, y: 1.0 },
                layers: vec!["F.Cu".into()],
                ..Default::default()
            }],
            ..Default::default()
        });
        let mesh = build_board_mesh(&board, &BoardMeshOptions::default());
        // F.Cu is the first signal layer → z = +t/2 = 0.8 (outer copper
        // sits ON the surface — real-stackup semantics).
        let expected_z = 0.8;
        let has_copper = mesh.vertices.iter().any(|v| {
            v.normal == [0.0, 0.0, 1.0]
                && (v.position[2] as f64 - (expected_z + 0.0175)).abs() < 1e-3
                && (v.position[0] - 25.0).abs() < 1.1
        });
        assert!(has_copper, "SMD pad copper must sit at its layer's Z");
    }

    #[test]
    fn thru_pad_spans_the_copper_range() {
        let mut board = two_layer_board();
        board.footprints.push(Footprint {
            reference: "J1".into(),
            position: Point { x: 10.0, y: 10.0 },
            pads: vec![Pad {
                number: "1".into(),
                pad_type: oxide_types::pcb::PadType::Thru,
                shape: oxide_types::pcb::PadShape::Circle,
                position: Point { x: 0.0, y: 0.0 },
                size: Point { x: 1.6, y: 1.6 },
                layers: vec!["F.Cu".into(), "B.Cu".into()],
                ..Default::default()
            }],
            ..Default::default()
        });
        let mesh = build_board_mesh(&board, &BoardMeshOptions::default());
        let near = |v: &oxide_gfx::pipeline::mesh::MeshVertex| {
            (v.position[0] - 10.0).abs() < 1.0 && (v.position[1] - 10.0).abs() < 1.0
        };
        let zmin = mesh
            .vertices
            .iter()
            .filter(|v| near(v))
            .map(|v| v.position[2] as f64)
            .fold(f64::MAX, f64::min);
        let zmax = mesh
            .vertices
            .iter()
            .filter(|v| near(v))
            .map(|v| v.position[2] as f64)
            .fold(f64::MIN, f64::max);
        let zspan = zmax - zmin;
        assert!(
            zspan > 0.5,
            "thru barrel must span both layers (got {zspan})"
        );
    }

    #[test]
    fn track_ribbon_lands_on_its_layer() {
        let mut board = two_layer_board();
        board.segments.push(Segment {
            start: Point { x: 5.0, y: 5.0 },
            end: Point { x: 45.0, y: 5.0 },
            width: 0.25,
            layer: "B.Cu".into(),
            ..Default::default()
        });
        let mesh = build_board_mesh(&board, &BoardMeshOptions::default());
        // B.Cu is the last signal layer → z = -t/2 = -0.8 (surface copper).
        let has_bottom_copper = mesh.vertices.iter().any(|v| {
            (v.position[2] as f64 - (-0.8 - 0.0175)).abs() < 1e-3
                && (v.position[0] - 5.0).abs() < 5.0
        });
        assert!(has_bottom_copper, "track copper must sit at its layer's Z");
    }

    #[test]
    fn via_barrel_is_meshed_when_enabled() {
        let mut board = two_layer_board();
        board.vias.push(Via {
            position: Point { x: 25.0, y: 20.0 },
            diameter: 0.6,
            drill: 0.3,
            layers: vec!["F.Cu".into(), "B.Cu".into()],
            ..Default::default()
        });
        let on = build_board_mesh(
            &board,
            &BoardMeshOptions {
                include_vias: true,
                ..Default::default()
            },
        );
        let off = build_board_mesh(
            &board,
            &BoardMeshOptions {
                include_vias: false,
                ..Default::default()
            },
        );
        assert!(
            on.vertices.len() > off.vertices.len(),
            "vias add barrel geometry"
        );
        // Cylinder side wall: 12 segments × 4 verts = 48 side verts at the via.
        let barrel_verts = on
            .vertices
            .iter()
            .filter(|v| (v.position[0] - 25.0).abs() < 0.5 && (v.position[1] - 20.0).abs() < 0.5)
            .count();
        assert!(
            barrel_verts >= 12,
            "via barrel must exist (found {barrel_verts})"
        );
    }

    #[test]
    fn board_bounds_covers_placed_entities() {
        let mut board = two_layer_board();
        board.footprints.push(Footprint {
            reference: "U9".into(),
            position: Point { x: 48.0, y: 38.0 },
            pads: vec![Pad {
                position: Point { x: 1.0, y: 1.0 },
                size: Point { x: 1.0, y: 1.0 },
                ..Default::default()
            }],
            ..Default::default()
        });
        let (x0, y0, x1, y1) = board_bounds(&board).expect("bounds");
        assert!(
            x1 >= 49.0 && y1 >= 39.0,
            "pad world position must extend bounds"
        );
        assert!(x0 <= 0.0 && y0 <= 0.0, "outline anchors the low corner");
    }
}
