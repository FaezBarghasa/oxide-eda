//! Headless tests for `build_footprint_mesh` (ADR-0009 Phase 3 task 2).
//!
//! The footprint editor's Body-3D pane mounts the main-canvas
//! `MeshPipeline` on footprint-local geometry; these tests pin the
//! mesh the builder produces — per-pad top/bottom/wall arithmetic,
//! courtyard + body-outline vertices, per-layer pad colours, non-
//! transparent vertex colours, unit-length normals — without a
//! window (the same headless discipline as `mesh_3d_viewport_test.rs`).
//! The mount itself is Phase 3 task 3; the CPU iso stub
//! (`preview3d.rs`) keeps its `TODO(v2.x)` until then.

use oxide_app::library::editor::footprint::footprint_mesh::{
    BODY_SEGMENTS, COURTYARD_THICKNESS_MM, PAD_THICKNESS_MM, build_footprint_mesh,
};
use oxide_app::library::editor::footprint::preview3d::pad_color;
use oxide_library::{
    Body3D, BodyShape, Drill, Footprint, LayerId, Pad, PadKind, PadShape, Polygon,
};

/// `preview3d::pad_color`'s mappings, pinned here so the mesh builder
/// and the CPU iso stub cannot silently diverge.
const F_CU: [f32; 4] = [0.85, 0.55, 0.20, 1.0];
const B_CU: [f32; 4] = [0.30, 0.45, 0.90, 1.0];
const OTHER_CU: [f32; 4] = [0.75, 0.50, 0.20, 1.0];
/// The stub's courtyard stroke yellow, alpha 0.85.
const COURTYARD_COLOR: [f32; 4] = [0.95, 0.85, 0.20, 0.85];
/// QFP-16 body colours (distinct from every pad/courtyard colour so
/// per-colour vertex counts stay unambiguous).
const BODY_TOP: [f32; 4] = [0.16, 0.17, 0.20, 1.0];
const BODY_SIDE: [f32; 4] = [0.12, 0.13, 0.15, 1.0];

/// A 0.5 × 1.6 mm SMD pad at `position`, rotated `rotation` degrees,
/// on `layer`.
fn smd_pad(number: &str, position: [f64; 2], rotation: f64, layer: &str) -> Pad {
    Pad {
        number: number.to_string(),
        kind: PadKind::Smd,
        shape: PadShape::Rect,
        size: [0.5, 1.6],
        position,
        rotation,
        layers: vec![LayerId::new(layer)],
        ..Pad::default()
    }
}

/// QFP-16 test footprint: 4 pads per side (16 total). N/S + E + 2 W
/// pads are F.Cu; one W pad is B.Cu (bottom-layer colour); one W pad
/// is on an unknown layer (generic-copper fallback). E/W pads carry
/// 90° rotation — the builder must rotate their copper. Courtyard:
/// an 11 × 11 mm rectangle. Body: a 6 × 6 mm extruded outline, 1.4 mm
/// tall, sitting 0.04 mm proud of z=0.
fn qfp16() -> Footprint {
    let mut fp = Footprint::empty("QFP-16");
    // `Pad.rotation` is DEGREES (pad.rs:139) — the builder converts
    // with `to_radians()`; passing FRAC_PI_2 here double-converted.
    let quarter_turn = 90.0;
    for i in 0..4 {
        let t = (i as f64 - 1.5) * 1.0; // 1 mm pitch
        fp.pads
            .push(smd_pad(&format!("N{}", i + 1), [t, -4.0], 0.0, "F.Cu"));
        fp.pads
            .push(smd_pad(&format!("S{}", i + 1), [t, 4.0], 0.0, "F.Cu"));
    }
    for i in 0..4 {
        let t = (i as f64 - 1.5) * 1.0;
        fp.pads.push(smd_pad(
            &format!("E{}", i + 1),
            [4.0, t],
            quarter_turn,
            "F.Cu",
        ));
    }
    fp.pads
        .push(smd_pad("W1", [-4.0, -1.5], quarter_turn, "F.Cu"));
    fp.pads
        .push(smd_pad("W2", [-4.0, -0.5], quarter_turn, "B.Cu"));
    fp.pads
        .push(smd_pad("W3", [-4.0, 0.5], quarter_turn, "F.SilkS")); // unknown layer
    fp.pads
        .push(smd_pad("W4", [-4.0, 1.5], quarter_turn, "F.Cu"));
    fp.courtyard = Polygon::new(vec![[-5.5, -5.5], [5.5, -5.5], [5.5, 5.5], [-5.5, 5.5]]);
    fp.body_3d = Body3D {
        shape: BodyShape::Extrude,
        height_mm: 1.4,
        offset_z_mm: 0.04,
        top_color: BODY_TOP,
        side_color: BODY_SIDE,
        outline: Some(Polygon::new(vec![
            [-3.0, -3.0],
            [3.0, -3.0],
            [3.0, 3.0],
            [-3.0, 3.0],
        ])),
        model_path: None,
    };
    fp
}

/// The builder's baked vertex colour for a pad — the stub's
/// `pad_color` mapping, converted to the mesh's RGBA form.
fn pad_mesh_color(pad: &Pad) -> [f32; 4] {
    let c = pad_color(pad);
    [c.r, c.g, c.b, c.a]
}

/// Vertex/face arithmetic: 16 pads × 24 verts (4 top + 4 bottom +
/// 4 wall quads × 4) + courtyard slab 28 + body slab 28 = 440
/// vertices; 16 × 36 + 36 + 36 = 648 indices; triangle-list indices,
/// all in range.
#[test]
fn mesh_has_vertices_and_triangle_indices() {
    let fp = qfp16();
    let mesh = build_footprint_mesh(&fp);
    assert!(
        !mesh.vertices.is_empty(),
        "a QFP-16 footprint must mesh to non-empty geometry"
    );
    assert_eq!(
        mesh.vertices.len(),
        440,
        "vertex arithmetic: 16 pads × 24 + courtyard 28 + body 28"
    );
    assert_eq!(
        mesh.indices.len(),
        648,
        "index arithmetic: 16 pads × 36 + courtyard 36 + body 36"
    );
    assert_eq!(mesh.indices.len() % 3, 0, "triangle-list indices");
    assert!(
        mesh.indices
            .iter()
            .all(|&i| (i as usize) < mesh.vertices.len()),
        "every index must address a real vertex"
    );
}

/// Every pad contributes a top cap (4 verts at z = PAD_THICKNESS), a
/// bottom cap (4 at z = 0), and four side walls (16) — checked per
/// pad by walking its four ROTATED corner positions: each corner
/// column carries 6 verts of the pad's layer colour (top 1 + bottom
/// 1 + 2 wall quads × 2 z-levels = 3 at each z level). Layer colours
/// bake in per family: 14 F.Cu pads × 24, 1 B.Cu, 1 unknown-layer.
#[test]
fn every_pad_contributes_top_cap_bottom_cap_and_four_side_walls() {
    let fp = qfp16();
    let mesh = build_footprint_mesh(&fp);
    let eps = 1e-3;
    let count_at = |x: f64, y: f64, z: f64, color: [f32; 4]| {
        mesh.vertices
            .iter()
            .filter(|v| {
                v.color == color
                    && (v.position[0] as f64 - x).abs() < eps
                    && (v.position[1] as f64 - y).abs() < eps
                    && (v.position[2] as f64 - z).abs() < eps
            })
            .count()
    };
    for pad in &fp.pads {
        let color = pad_mesh_color(pad);
        let rot = pad.rotation.to_radians();
        let (cr, sr) = (rot.cos(), rot.sin());
        let hx = pad.size[0] * 0.5;
        let hy = pad.size[1] * 0.5;
        for (sx, sy) in [(hx, hy), (hx, -hy), (-hx, -hy), (-hx, hy)] {
            // Same rotation push_rotated_box applies to the corners.
            let x = pad.position[0] + sx * cr - sy * sr;
            let y = pad.position[1] + sx * sr + sy * cr;
            let at_bottom = count_at(x, y, 0.0, color);
            let at_top = count_at(x, y, PAD_THICKNESS_MM, color);
            assert_eq!(
                at_bottom + at_top,
                6,
                "pad {} corner ({x},{y}): top cap + bottom cap + 2 wall \
                 quads must give 6 verts in the corner column",
                pad.number
            );
            assert_eq!(
                at_bottom, 3,
                "pad {} corner ({x},{y}): bottom cap (1) + wall feet (2) \
                 at z=0",
                pad.number
            );
            assert_eq!(
                at_top, 3,
                "pad {} corner ({x},{y}): top cap (1) + wall tops (2) at \
                 z={PAD_THICKNESS_MM}",
                pad.number
            );
        }
    }
    // Per-layer colour families: 14 F.Cu pads, 1 B.Cu, 1 unknown.
    let family = |color: [f32; 4]| mesh.vertices.iter().filter(|v| v.color == color).count();
    assert_eq!(family(F_CU), 14 * 24, "F.Cu pads bake the copper orange");
    assert_eq!(family(B_CU), 24, "B.Cu pad bakes the bottom-layer blue");
    assert_eq!(
        family(OTHER_CU),
        24,
        "unknown-layer pad falls back to generic copper"
    );
}

/// The courtyard outline becomes a thin extruded slab (the ADR's
/// `push_slab` choice — a triangle list has no line primitive): 28
/// verts (ear-clip top 6 + bottom 6 + 4 wall quads × 4), and every
/// courtyard point stands on the slab's top rim.
#[test]
fn courtyard_slab_vertices_present() {
    let fp = qfp16();
    let mesh = build_footprint_mesh(&fp);
    let slab: Vec<_> = mesh
        .vertices
        .iter()
        .filter(|v| v.color == COURTYARD_COLOR)
        .collect();
    assert_eq!(
        slab.len(),
        28,
        "courtyard slab: 2-tri top cap + 2-tri bottom cap + 4 wall quads"
    );
    let eps = 1e-3;
    for [x, y] in &fp.courtyard.points {
        let (x, y) = (*x, *y);
        assert!(
            slab.iter().any(|v| (v.position[0] as f64 - x).abs() < eps
                && (v.position[1] as f64 - y).abs() < eps
                && (v.position[2] as f64 - COURTYARD_THICKNESS_MM).abs() < eps),
            "courtyard point ({x},{y}) must stand on the slab's top rim"
        );
    }
}

/// Body3D outline extrusion: the ear-clip top cap carries `top_color`
/// (2 triangles = 6 verts, every outline point present at z = z1);
/// the bottom cap + 4 side walls carry `side_color` (6 + 16 = 22).
#[test]
fn body_outline_extrudes_with_top_and_side_colors() {
    let fp = qfp16();
    let mesh = build_footprint_mesh(&fp);
    let eps = 1e-3;
    let top: Vec<_> = mesh
        .vertices
        .iter()
        .filter(|v| v.color == BODY_TOP)
        .collect();
    let side: Vec<_> = mesh
        .vertices
        .iter()
        .filter(|v| v.color == BODY_SIDE)
        .collect();
    assert_eq!(
        top.len(),
        6,
        "ear-clip top cap of a 4-point outline = 2 triangles"
    );
    assert_eq!(side.len(), 22, "bottom cap (6) + 4 wall quads (16)");
    let z_top = 0.04_f64 + 1.4;
    let outline = fp.body_3d.outline.as_ref().expect("test body has outline");
    for [x, y] in &outline.points {
        assert!(
            top.iter().any(|v| (v.position[0] as f64 - x).abs() < eps
                && (v.position[1] as f64 - y).abs() < eps
                && (v.position[2] as f64 - z_top).abs() < eps),
            "outline point ({x},{y}) must cap the body at z={z_top}"
        );
    }
}

/// Every vertex colour is non-transparent (alpha > 0) — the mesh
/// shader alpha-blends, so a zero-alpha body colour would vanish.
#[test]
fn all_vertex_colors_are_non_transparent() {
    for fp in [qfp16(), cylinder_fixture(), dome_fixture()] {
        let mesh = build_footprint_mesh(&fp);
        assert!(
            mesh.vertices.iter().all(|v| v.color[3] > 0.0),
            "footprint {}: every vertex colour must be non-transparent",
            fp.name
        );
    }
}

/// Every vertex normal is unit-length — the builder computes normals
/// CPU-side (explicit face normals on boxes/cylinders, winding-derived
/// on the dome), never leaving the pipeline to derive them.
#[test]
fn all_vertex_normals_are_unit_length() {
    for fp in [qfp16(), cylinder_fixture(), dome_fixture()] {
        let mesh = build_footprint_mesh(&fp);
        for v in &mesh.vertices {
            let len =
                (v.normal[0] * v.normal[0] + v.normal[1] * v.normal[1] + v.normal[2] * v.normal[2])
                    .sqrt();
            assert!(
                (len - 1.0).abs() < 1e-4,
                "footprint {}: normal {:?} is not unit length (len {len})",
                fp.name,
                v.normal
            );
        }
    }
}

/// Two SMD pads + a Cylinder body (the ADR's mesh-unit pattern): the
/// side strip carries `side_color` (BODY_SEGMENTS quads × 4), both
/// cap fans carry `top_color` (2 × BODY_SEGMENTS quads × 4).
#[test]
fn cylinder_body_tessellates_side_strip_and_caps() {
    let mesh = build_footprint_mesh(&cylinder_fixture());
    let side = mesh
        .vertices
        .iter()
        .filter(|v| v.color == [0.08, 0.08, 0.30, 1.0])
        .count();
    let top = mesh
        .vertices
        .iter()
        .filter(|v| v.color == [0.10, 0.10, 0.35, 1.0])
        .count();
    assert_eq!(
        side,
        BODY_SEGMENTS * 4,
        "cylinder side strip = one quad per radial segment"
    );
    assert_eq!(
        top,
        BODY_SEGMENTS * 8,
        "cylinder top + bottom cap fans = two quad fans"
    );
}

/// Dome body (LED/TO-92): non-empty cap geometry carrying the layer's
/// body colour, a zero-alpha colour floored at 0.85 (the stub's
/// `.max(0.85)`), an apex vertex at z_base + height, and the pad's
/// layer colour present beside it (ADR: "vertices carry the layer/
/// body colours").
#[test]
fn dome_body_tessellates_with_floored_alpha_and_apex() {
    let mesh = build_footprint_mesh(&dome_fixture());
    let dome: Vec<_> = mesh
        .vertices
        .iter()
        .filter(|v| v.color[0] == 0.9 && v.color[1] == 0.1 && v.color[2] == 0.1)
        .collect();
    assert!(!dome.is_empty(), "Dome body must mesh cap geometry");
    assert!(
        dome.iter().all(|v| (v.color[3] - 0.85).abs() < 1e-6),
        "zero-alpha body colour must floor at 0.85 (stub's .max(0.85))"
    );
    assert!(
        dome.iter().any(|v| v.position[0].abs() < 1e-3
            && v.position[1].abs() < 1e-3
            && (v.position[2] as f64 - 4.04).abs() < 1e-3),
        "the dome apex must sit at z_base + height"
    );
    assert!(
        mesh.vertices.iter().any(|v| v.color == F_CU),
        "the footprint's pad colour must be baked into the mesh"
    );
}

/// Pad rotation reaches the copper: E1 (90° at (4,−1.5)) puts its
/// corners at ±0.8 mm in X and ±0.25 mm in Y — the unrotated box
/// would put them at ±0.25 X / ±0.8 Y instead.
#[test]
fn pad_rotation_turns_the_copper() {
    let fp = qfp16();
    let mesh = build_footprint_mesh(&fp);
    let eps = 1e-3;
    let count_at = |x: f64, y: f64| {
        mesh.vertices
            .iter()
            .filter(|v| {
                v.color == F_CU
                    && (v.position[0] as f64 - x).abs() < eps
                    && (v.position[1] as f64 - y).abs() < eps
            })
            .count()
    };
    // Rotated corner: (4 − 0.8, −1.5 + 0.25) = (3.2, −1.25).
    assert_eq!(
        count_at(3.2, -1.25),
        6,
        "the 90°-rotated corner column must carry the full pad box"
    );
    // Unrotated corner: (4 + 0.25, −1.5 − 0.8) = (4.25, −2.3) — must
    // be ABSENT (the box turned).
    assert_eq!(
        count_at(4.25, -2.3),
        0,
        "the unrotated corner must not exist on a 90° pad"
    );
}

/// No outline → the body falls back to the stub's `body_bbox` rule:
/// (a) a padless footprint extrudes the default content box
/// (−3,−2,3,2) shrunk by 0.5 mm; (b) a pad-carrying footprint
/// extrudes its pad bbox shrunk by 0.5 mm.
#[test]
fn body_without_outline_falls_back_to_the_content_bbox() {
    // (a) Padless: default content box shrunk → corners at ±2.5/±1.5.
    let bare = Footprint::empty("BARE");
    let mesh = build_footprint_mesh(&bare);
    let top: Vec<_> = mesh
        .vertices
        .iter()
        .filter(|v| v.color == [0.20, 0.20, 0.20, 1.0])
        .collect();
    assert_eq!(
        top.len(),
        6,
        "padless body still extrudes the default bbox (ear-clip top cap)"
    );
    assert!(
        top.iter().any(|v| (v.position[0] as f64 - 2.5).abs() < 1e-3
            && (v.position[1] as f64 - 1.5).abs() < 1e-3
            && (v.position[2] as f64 - 1.0).abs() < 1e-3),
        "the fallback body must cap at the shrunk default bbox corner (2.5, 1.5, 1.0)"
    );

    // (b) Pad-carrying: a 2×2 pad at the origin → bbox (−1,−1,1,1)
    // shrunk by 0.5 mm → corners at ±0.5.
    let mut with_pad = Footprint::empty("PAD-BODY");
    with_pad.pads.push(Pad {
        number: "1".to_string(),
        kind: PadKind::Smd,
        shape: PadShape::Rect,
        size: [2.0, 2.0],
        position: [0.0, 0.0],
        rotation: 0.0,
        layers: vec![LayerId::new("F.Cu")],
        ..Pad::default()
    });
    let mesh = build_footprint_mesh(&with_pad);
    assert!(
        mesh.vertices
            .iter()
            .any(|v| v.color == [0.20, 0.20, 0.20, 1.0]
                && (v.position[0] as f64 - 0.5).abs() < 1e-3
                && (v.position[1] as f64 - 0.5).abs() < 1e-3),
        "pad-derived fallback body must cap at the shrunk pad bbox corner (0.5, 0.5)"
    );
}

/// Two F.Cu/B.Cu thru pads at ±2 mm + a 7 mm Cylinder body. The pads
/// are 2 mm tall in Y so the shrunk pad bbox (the no-outline fallback
/// subtracts 0.5 mm per side) keeps a positive radius.
fn cylinder_fixture() -> Footprint {
    let mut fp = Footprint::empty("CYL");
    let thru = |number: &str, position: [f64; 2]| Pad {
        number: number.to_string(),
        kind: PadKind::Tht,
        shape: PadShape::Rect,
        size: [1.0, 2.0],
        position,
        rotation: 0.0,
        layers: vec![LayerId::new("F.Cu"), LayerId::new("B.Cu")],
        drill: Some(Drill {
            diameter: 0.5,
            slot_length: None,
        }),
        ..Pad::default()
    };
    fp.pads.push(thru("1", [-2.0, 0.0]));
    fp.pads.push(thru("2", [2.0, 0.0]));
    fp.body_3d = Body3D {
        shape: BodyShape::Cylinder,
        height_mm: 7.0,
        offset_z_mm: 0.0,
        top_color: [0.10, 0.10, 0.35, 1.0],
        side_color: [0.08, 0.08, 0.30, 1.0],
        outline: None,
        model_path: None,
    };
    fp
}

/// One F.Cu SMD pad at the origin (3 × 3 mm → shrunk pad bbox 2 mm →
/// drives the 1 mm dome radius) + a 4 mm Dome body with a ZERO-ALPHA
/// top colour (the alpha floor must rescue it).
fn dome_fixture() -> Footprint {
    let mut fp = Footprint::empty("DOME");
    fp.pads.push(smd_pad("1", [0.0, 0.0], 0.0, "F.Cu"));
    fp.pads[0].size = [3.0, 3.0];
    fp.body_3d = Body3D {
        shape: BodyShape::Dome,
        height_mm: 4.0,
        offset_z_mm: 0.04,
        top_color: [0.9, 0.1, 0.1, 0.0], // zero alpha → floored to 0.85
        side_color: [0.8, 0.1, 0.1, 1.0],
        outline: None,
        model_path: None,
    };
    fp
}
