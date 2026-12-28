//! Shared 3D component-clearance body extraction for `run_drc` and `run_drc_parallel`.

use oxide_physics::clearance_3d::{Aabb3d, Body3d, Vec3};
use oxide_types::pcb::PcbBoard;

/// Build rotated pad-derived 3D AABBs for DRC clearance checking, skipping
/// carrier/breakout/socket footprints whose bbox encloses `>= 2` other parts.
pub(crate) fn collect_3d_drc_bodies(board: &PcbBoard) -> Vec<Body3d> {
    let mut bodies = Vec::with_capacity(board.footprints.len());
    for fp in &board.footprints {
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
            let wx = fp.position.x + pad.position.x * cos_a - pad.position.y * sin_a;
            let wy = fp.position.y + pad.position.x * sin_a + pad.position.y * cos_a;
            let hx = (pad.size.x * cos_a.abs() + pad.size.y * sin_a.abs()) * 0.5;
            let hy = (pad.size.x * sin_a.abs() + pad.size.y * cos_a.abs()) * 0.5;
            min_x = min_x.min(wx - hx);
            max_x = max_x.max(wx + hx);
            min_y = min_y.min(wy - hy);
            max_y = max_y.max(wy + hy);
        }
        if !fp.pads.is_empty() {
            let enclosed = board
                .footprints
                .iter()
                .filter(|other| {
                    other.uuid != fp.uuid
                        && other.position.x > min_x
                        && other.position.x < max_x
                        && other.position.y > min_y
                        && other.position.y < max_y
                })
                .count();
            if enclosed >= 2 {
                continue;
            }
        }
        let height_mm = fp
            .properties
            .iter()
            .find(|p| p.key.eq_ignore_ascii_case("height"))
            .and_then(|p| p.value.parse::<f64>().ok())
            .unwrap_or(2.0);
        bodies.push(Body3d {
            id: fp.uuid.to_string(),
            reference: if fp.reference.is_empty() {
                fp.footprint_id.clone()
            } else {
                fp.reference.clone()
            },
            aabb: Aabb3d::new(
                Vec3::new(min_x, min_y, 0.0),
                Vec3::new(max_x, max_y, height_mm),
            ),
            height_mm,
            mesh: None,
            bvh: None,
        });
    }
    bodies
}
