//! Procedural fallback body classification & perforated slab extrusion helpers
//! extracted from `board_mesh/mod.rs` to keep the module under the 1000-line cap.

use oxide_gfx::pipeline::mesh::{MeshData, MeshVertex};
use oxide_types::bodies::BodyShape;

/// True when a footprint without a STEP model or library body should NOT emit a
/// solid dark-grey fallback brick (mounting holes, lone THT/NPTH pads, sockets,
/// fiducials, testpoints, and PCB edge-connector trace fingers).
pub(crate) fn should_skip_fallback_proxy(fp: &oxide_types::pcb::Footprint) -> bool {
    let pkg = fp.footprint_id.to_ascii_lowercase();
    for pat in [
        "mountinghole",
        "mounting_hole",
        "fiducial",
        "testpoint",
        "test_point",
        "tube",
        "valve",
        "socket",
        "usb_a_plug",
        "usb_a_pcb",
        "pcb_traces",
        "edge_connector",
        "edgeconnector",
        "edge_finger",
        "gold_finger",
    ] {
        if pkg.contains(pat) {
            return true;
        }
    }
    if fp.pads.len() == 1 {
        let p = &fp.pads[0];
        if p.pad_type == oxide_types::pcb::PadType::NpThru
            || p.pad_type == oxide_types::pcb::PadType::Thru
        {
            return true;
        }
    }
    false
}

/// Procedural fallback body color & shape for unmodeled passives/ICs so boards
/// distinguish capacitors, resistors, inductors, and ICs instead of rendering
/// every unmodeled part as an identical charcoal brick.
pub(crate) fn procedural_body_style(
    fp: &oxide_types::pcb::Footprint,
) -> ([f32; 4], [f32; 4], BodyShape) {
    let ref_upper = fp.reference.trim().to_ascii_uppercase();
    let pkg = fp.footprint_id.to_ascii_lowercase();
    let has_tht = fp
        .pads
        .iter()
        .any(|p| p.pad_type == oxide_types::pcb::PadType::Thru);
    if ref_upper.starts_with('C') {
        if has_tht && (pkg.contains("radial") || pkg.contains("cp_")) {
            let blue = [0.16, 0.36, 0.72, 1.0];
            let silver_top = [0.76, 0.78, 0.80, 1.0];
            return (silver_top, blue, BodyShape::Cylinder);
        }
        let mlcc_tan = [0.62, 0.44, 0.24, 1.0];
        return (mlcc_tan, [0.52, 0.36, 0.20, 1.0], BodyShape::Extrude);
    }
    if ref_upper.starts_with('R') {
        if has_tht {
            let beige = [0.78, 0.66, 0.44, 1.0];
            return (beige, [0.68, 0.56, 0.36, 1.0], BodyShape::Extrude);
        }
        return ([0.14, 0.15, 0.17, 1.0], [0.11, 0.12, 0.14, 1.0], BodyShape::Extrude);
    }
    if ref_upper.starts_with('L') {
        let ferrite = [0.28, 0.30, 0.33, 1.0];
        return (ferrite, [0.22, 0.24, 0.27, 1.0], BodyShape::Extrude);
    }
    ([0.16, 0.17, 0.19, 1.0], [0.12, 0.13, 0.15, 1.0], BodyShape::Extrude)
}

/// Emit a top/bottom perforated slab + outer skirt + inner hole barrel walls
/// using `pcb_geom::ocs_ops::triangulate_polygon_with_holes` (`ocs_geom`).
pub(crate) fn push_slab_with_holes(
    mesh: &mut MeshData,
    rings: &[pcb_geom::ocs_ops::RingMm],
    z0: f64,
    z1: f64,
    cap_color: [f32; 4],
    wall_color: [f32; 4],
) {
    let (verts2d, tris) = pcb_geom::ocs_ops::triangulate_polygon_with_holes(rings);
    let (z0f, z1f) = (z0 as f32, z1 as f32);
    if !tris.is_empty() {
        let base_top = mesh.vertices.len() as u32;
        for &[x, y] in &verts2d {
            mesh.vertices.push(MeshVertex {
                position: [x as f32, y as f32, z1f],
                normal: [0.0, 0.0, 1.0],
                color: cap_color,
            });
        }
        for &[i, j, k] in &tris {
            mesh.indices
                .extend_from_slice(&[base_top + i as u32, base_top + j as u32, base_top + k as u32]);
        }

        let base_bot = mesh.vertices.len() as u32;
        for &[x, y] in &verts2d {
            mesh.vertices.push(MeshVertex {
                position: [x as f32, y as f32, z0f],
                normal: [0.0, 0.0, -1.0],
                color: cap_color,
            });
        }
        for &[i, j, k] in &tris {
            mesh.indices
                .extend_from_slice(&[base_bot + i as u32, base_bot + k as u32, base_bot + j as u32]);
        }
    }

    // Perimeter skirts (outer contour + each drilled hole barrel).
    for (ring_idx, ring) in rings.iter().enumerate() {
        let n = ring.len();
        if n < 3 {
            continue;
        }
        let inward = ring_idx > 0;
        for i in 0..n {
            let a = ring[i];
            let b = ring[(i + 1) % n];
            let dx = b[0] - a[0];
            let dy = b[1] - a[1];
            let len = (dx * dx + dy * dy).sqrt();
            if len < 1e-9 {
                continue;
            }
            let (mut nx, mut ny) = (dy / len, -dx / len);
            if inward {
                nx = -nx;
                ny = -ny;
            }
            let norm = [nx as f32, ny as f32, 0.0];
            let base = mesh.vertices.len() as u32;
            mesh.vertices.push(MeshVertex {
                position: [a[0] as f32, a[1] as f32, z0f],
                normal: norm,
                color: wall_color,
            });
            mesh.vertices.push(MeshVertex {
                position: [b[0] as f32, b[1] as f32, z0f],
                normal: norm,
                color: wall_color,
            });
            mesh.vertices.push(MeshVertex {
                position: [b[0] as f32, b[1] as f32, z1f],
                normal: norm,
                color: wall_color,
            });
            mesh.vertices.push(MeshVertex {
                position: [a[0] as f32, a[1] as f32, z1f],
                normal: norm,
                color: wall_color,
            });
            mesh.indices
                .extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
        }
    }
}

#[cfg(test)]
mod r4_tests {
    use super::should_skip_fallback_proxy;
    use oxide_types::pcb::{DrillDef, Footprint, Pad, PadShape, PadType};
    use oxide_types::schematic::Point;
    use uuid::Uuid;

    fn mk_fp(reference: &str, footprint_id: &str, pads: Vec<Pad>) -> Footprint {
        Footprint {
            uuid: Uuid::new_v4(),
            reference: reference.to_string(),
            value: String::new(),
            footprint_id: footprint_id.to_string(),
            position: Point::new(0.0, 0.0),
            rotation: 0.0,
            layer: "F.Cu".to_string(),
            pads,
            graphics: Vec::new(),
            bodies: Vec::new(),
            properties: Vec::new(),
            cavity: None,
            locked: false,
        }
    }

    #[test]
    fn skips_proxy_box_for_mounting_holes_sockets_and_edge_fingers() {
        let mh = mk_fp("P5", "MountingHole_3.2mm_M3", Vec::new());
        assert!(should_skip_fallback_proxy(&mh));
        let sock = mk_fp("U1", "Valve_ECC83_Socket", Vec::new());
        assert!(should_skip_fallback_proxy(&sock));
        let usb_edge = mk_fp("J1", "footprints:USB_A_PCB_traces_small", Vec::new());
        assert!(should_skip_fallback_proxy(&usb_edge));
        let single_tht = mk_fp(
            "P6",
            "Pin_Custom",
            vec![Pad {
                uuid: Uuid::new_v4(),
                number: "1".into(),
                pad_type: PadType::Thru,
                shape: PadShape::Circle,
                position: Point::new(0.0, 0.0),
                size: Point::new(3.0, 3.0),
                drill: Some(DrillDef {
                    diameter: 1.6,
                    shape: String::new(),
                }),
                layers: vec!["F.Cu".into(), "B.Cu".into()],
                net: None,
                roundrect_ratio: 0.0,
                testpoint: Default::default(),
            }],
        );
        assert!(should_skip_fallback_proxy(&single_tht));
        let ic = mk_fp("U2", "QFN-24", Vec::new());
        assert!(!should_skip_fallback_proxy(&ic));
    }
}
