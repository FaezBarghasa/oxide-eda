//! Shared 3D component-clearance body extraction for `run_drc` and `run_drc_parallel`.

use oxide_physics::clearance_3d::{Aabb3d, Body3d, Vec3};
use oxide_types::pcb::PcbBoard;

fn is_graphic_only_footprint(fp: &oxide_types::pcb::Footprint) -> bool {
    if !fp.pads.is_empty() || !fp.bodies.is_empty() {
        return false;
    }
    let ref_upper = fp.reference.to_ascii_uppercase();
    let id_lower = fp.footprint_id.to_ascii_lowercase();
    ref_upper.starts_with("LOGO")
        || ref_upper.starts_with("G**")
        || ref_upper.starts_with("REF")
        || ref_upper.starts_with("FID")
        || id_lower.contains("logo")
        || id_lower.contains("graphic")
        || id_lower.contains("artwork")
        || id_lower.contains("oshw")
}

/// Build rotated pad-derived 3D AABBs for DRC clearance checking, skipping
/// graphic-only footprints (e.g. silkscreen logos) and
/// carrier/breakout/socket footprints whose bbox encloses `>= 2` other parts.
pub(crate) fn collect_3d_drc_bodies(board: &PcbBoard) -> Vec<Body3d> {
    let thickness = board.thickness.max(0.0);
    let mut bodies = Vec::with_capacity(board.footprints.len());
    for fp in &board.footprints {
        if is_graphic_only_footprint(fp) {
            continue;
        }
        let a = fp.rotation.to_radians();
        let (cos_a, sin_a) = (a.cos(), a.sin());
        let (mut min_x, mut max_x, mut min_y, mut max_y) = if fp.pads.is_empty() {
            (
                fp.position.x - 1.0,
                fp.position.x + 1.0,
                fp.position.y - 1.0,
                fp.position.y + 1.0,
            )
        } else {
            (f64::MAX, f64::MIN, f64::MAX, f64::MIN)
        };
        for pad in &fp.pads {
            let w = fp.pad_world_position(pad);
            let hx = (pad.size.x * cos_a.abs() + pad.size.y * sin_a.abs()) * 0.5;
            let hy = (pad.size.x * sin_a.abs() + pad.size.y * cos_a.abs()) * 0.5;
            min_x = min_x.min(w.x - hx);
            max_x = max_x.max(w.x + hx);
            min_y = min_y.min(w.y - hy);
            max_y = max_y.max(w.y + hy);
        }
        let enclosed = board
            .footprints
            .iter()
            .filter(|other| {
                other.uuid != fp.uuid
                    && !other.pads.is_empty()
                    && other.is_bottom_layer() == fp.is_bottom_layer()
                    && other.position.x > min_x
                    && other.position.x < max_x
                    && other.position.y > min_y
                    && other.position.y < max_y
            })
            .count();
        if enclosed >= 2 {
            continue;
        }
        let height_mm = fp
            .properties
            .iter()
            .find(|p| p.key.eq_ignore_ascii_case("height"))
            .and_then(|p| p.value.parse::<f64>().ok())
            .unwrap_or(2.0);
        // Separate top-side and bottom-side parts across the FR4 thickness so
        // opposite-side SMD components never falsely collide through the PCB.
        let (z_min, z_max) = if fp.is_bottom_layer() {
            (-thickness - height_mm, -thickness)
        } else {
            (0.0, height_mm)
        };
        bodies.push(Body3d {
            id: fp.uuid.to_string(),
            reference: if fp.reference.is_empty() {
                fp.footprint_id.clone()
            } else {
                fp.reference.clone()
            },
            aabb: Aabb3d::new(
                Vec3::new(min_x, min_y, z_min),
                Vec3::new(max_x, max_y, z_max),
            ),
            height_mm,
            mesh: None,
            bvh: None,
        });
    }
    bodies
}
