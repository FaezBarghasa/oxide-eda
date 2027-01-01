//! Native `pcb-geom` CAD/CSG/Constraint engine API.
//!
//! Unifies:
//! - Real 3D manifold PCB cutout booleans (`cut_mounting_holes`)
//! - 2D polygon offset/expansion for copper pours, solder mask, and keepouts (`offset_polygon_2d`)
//! - 2D geometric constraint partitioning (`partition_distance_constraints`)

use crate::vendor_bridge::{boolean, oxide_constraints, sculta_primitives};
use std::rc::Rc;

/// Circular mounting hole drilled through a PCB substrate (mm).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MountingHoleSpec {
    pub cx_mm: f64,
    pub cy_mm: f64,
    pub radius_mm: f64,
    pub segments: usize,
}

/// Generate a watertight 3D PCB board mesh with real boolean-subtracted cylindrical mounting holes.
pub fn build_pcb_solid_with_holes(
    width_mm: f64,
    length_mm: f64,
    thickness_mm: f64,
    holes: &[MountingHoleSpec],
) -> Result<oxide_cad_core::PolyMesh, String> {
    let mut board = sculta_primitives::make_box(width_mm, length_mm, thickness_mm, 1);
    for (idx, h) in holes.iter().enumerate() {
        let mut cyl = sculta_primitives::make_cylinder(
            h.radius_mm,
            thickness_mm + 2.0,
            h.segments.max(12),
            (idx + 2) as u32,
        );
        cyl.translate(oxide_cad_core::math::Vec3::new(h.cx_mm, h.cy_mm, 0.0));
        board = boolean::boolean_op(
            &board,
            &cyl,
            boolean::BoolOp::Difference,
            None,
            (idx + 100) as u32,
        )?;
    }
    Ok(board)
}

/// Result of 2D geometric constraint partitioning.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ConstraintPartitionSummary {
    pub subsystem_count: usize,
    pub total_constraints: usize,
}

/// Partition a set of 2D point-to-point distance constraints into independent subsystems.
pub fn partition_distance_constraints(
    pairs: &[((f64, f64), (f64, f64), f64)],
) -> ConstraintPartitionSummary {
    let mut sys = oxide_constraints::system::System::new();
    for &(a, b, dist) in pairs {
        let ax = sys.add_param(a.0, false);
        let ay = sys.add_param(a.1, false);
        let bx = sys.add_param(b.0, false);
        let by = sys.add_param(b.1, false);
        let d = sys.add_param(dist, true);
        let pa = oxide_constraints::geo::Point::new(ax, ay);
        let pb = oxide_constraints::geo::Point::new(bx, by);
        sys.add_constraint(Rc::new(
            oxide_constraints::constraints::point_line::P2PDistance::new(pa, pb, d),
        ));
    }
    let subs = sys.partition();
    ConstraintPartitionSummary {
        subsystem_count: subs.len(),
        total_constraints: subs.iter().map(|s| s.constraints().len()).sum(),
    }
}

/// Cut a watertight 3D PCB or enclosure solid with plane `normal · x = offset`
/// via `oxide_cad_core::remesh::bisect_mesh` (caps the cross-section cut face).
pub fn bisect_solid_mesh(
    mesh: &oxide_cad_core::PolyMesh,
    normal: [f64; 3],
    offset: f64,
    keep_above: bool,
) -> Result<oxide_cad_core::PolyMesh, String> {
    let n = oxide_cad_core::math::Vec3::new(normal[0], normal[1], normal[2]);
    oxide_cad_core::remesh::bisect_mesh(mesh, n, offset, keep_above, 900)
}

/// Watertight voxel remesh of a 3D PCB/enclosure solid via `oxide_cad_core::remesh::remesh_voxel`.
pub fn remesh_solid_voxel(
    mesh: &oxide_cad_core::PolyMesh,
    voxel_size_mm: f64,
) -> Result<oxide_cad_core::PolyMesh, String> {
    oxide_cad_core::remesh::remesh_voxel(mesh, voxel_size_mm, 901)
}

/// Smooth-filleted SDF boolean blend (union / subtract / intersect) between two 3D solids
/// via `oxide_cad_core::sdf_blend::smooth_boolean`.
pub fn smooth_boolean_solid(
    a: &oxide_cad_core::PolyMesh,
    b: &oxide_cad_core::PolyMesh,
    op: oxide_cad_core::sdf_blend::SmoothBoolOp,
    blend_radius_mm: f64,
    voxel_size_mm: f64,
) -> Result<oxide_cad_core::PolyMesh, String> {
    oxide_cad_core::sdf_blend::smooth_boolean(a, b, op, blend_radius_mm, voxel_size_mm, 902)
}

/// Extrude UTF-8 silkscreen / enclosure marking text from a TrueType font buffer
/// into a watertight 3D mesh via `oxide_cad_core::ttf::make_text_3d_ttf`.
pub fn emboss_text_3d_ttf(
    text: &str,
    font_bytes: &[u8],
    height_mm: f64,
    depth_mm: f64,
) -> Result<oxide_cad_core::PolyMesh, String> {
    oxide_cad_core::ttf::make_text_3d_ttf(text, font_bytes, height_mm, depth_mm, 903)
}

/// Build a conservative directed-rounding 4-wide SIMD BVH over world-space AABBs
/// via `oxide_cad_core::bvh4::Bvh4` (guaranteed never to false-negative a clearance hit).
pub fn build_conservative_bvh4(boxes: &[([f64; 3], [f64; 3])]) -> oxide_cad_core::bvh4::Bvh4 {
    oxide_cad_core::bvh4::Bvh4::build(
        boxes.len(),
        |i| {
            let (mn, mx) = boxes[i];
            oxide_cad_core::math::Aabb {
                min: oxide_cad_core::math::Vec3::new(mn[0], mn[1], mn[2]),
                max: oxide_cad_core::math::Vec3::new(mx[0], mx[1], mx[2]),
            }
        },
        |i| {
            let (mn, mx) = boxes[i];
            oxide_cad_core::math::Vec3::new(
                0.5 * (mn[0] + mx[0]),
                0.5 * (mn[1] + mx[1]),
                0.5 * (mn[2] + mx[2]),
            )
        },
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn native_pcb_solid_subtracts_two_mounting_holes() {
        let holes = [
            MountingHoleSpec {
                cx_mm: -15.0,
                cy_mm: -10.0,
                radius_mm: 1.6,
                segments: 20,
            },
            MountingHoleSpec {
                cx_mm: 15.0,
                cy_mm: 10.0,
                radius_mm: 1.6,
                segments: 20,
            },
        ];
        let solid = build_pcb_solid_with_holes(50.0, 40.0, 1.6, &holes)
            .expect("boolean PCB solid must succeed");
        let full = 50.0 * 40.0 * 1.6;
        let expected = full - 2.0 * std::f64::consts::PI * 1.6_f64.powi(2) * 1.6;
        let got = solid.signed_volume().abs();
        let rel_err = (got - expected).abs() / expected;
        assert!(rel_err < 0.05, "got={got:.2} expected={expected:.2}");
    }

    #[test]
    fn native_constraint_partitioner_splits_disjoint_pairs() {
        let summary = partition_distance_constraints(&[
            ((0.0, 0.0), (10.0, 0.0), 10.0),
            ((50.0, 50.0), (60.0, 50.0), 10.0),
        ]);
        assert_eq!(summary.subsystem_count, 2);
        assert_eq!(summary.total_constraints, 2);
    }

    #[test]
    fn bisect_solid_mesh_halves_box_volume() {
        let box_mesh = sculta_primitives::make_box(40.0, 20.0, 10.0, 1);
        let half = bisect_solid_mesh(&box_mesh, [1.0, 0.0, 0.0], 0.0, false)
            .expect("bisect must succeed");
        let full_v = box_mesh.signed_volume().abs();
        let half_v = half.signed_volume().abs();
        assert!(
            ((half_v / full_v) - 0.5).abs() < 0.05,
            "expected ~0.5 volume ratio, got {:.3}",
            half_v / full_v
        );
    }

    #[test]
    fn smooth_boolean_union_blends_two_overlapping_boxes() {
        let a = sculta_primitives::make_box(10.0, 10.0, 10.0, 1);
        let mut b = sculta_primitives::make_box(10.0, 10.0, 10.0, 2);
        b.translate(oxide_cad_core::math::Vec3::new(6.0, 0.0, 0.0));
        let blended = smooth_boolean_solid(
            &a,
            &b,
            oxide_cad_core::sdf_blend::SmoothBoolOp::Union,
            1.5,
            0.8,
        )
        .expect("smooth_boolean union must succeed");
        assert!(!blended.faces.is_empty());
        assert!(blended.signed_volume().abs() > 1000.0);
    }

    #[test]
    fn conservative_bvh4_builds_over_component_boxes() {
        let boxes = [
            ([0.0, 0.0, 0.0], [5.0, 5.0, 1.5]),
            ([10.0, 0.0, 0.0], [14.0, 4.0, 2.0]),
            ([0.0, 10.0, 0.0], [8.0, 12.0, 3.0]),
        ];
        let bvh = build_conservative_bvh4(&boxes);
        let lo = oxide_cad_core::bvh4::f64_to_f32_down(0.1);
        let hi = oxide_cad_core::bvh4::f64_to_f32_up(0.1);
        assert!(lo as f64 <= 0.1 && hi as f64 >= 0.1);
        assert!(!bvh.nodes.is_empty());
    }
}
