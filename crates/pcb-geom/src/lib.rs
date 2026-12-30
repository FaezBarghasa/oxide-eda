//! Pure 2D/3D PCB geometry, clearance queries, and LookAhead routing solver (zero iced dependency).

pub mod analytic_aa;
pub mod bvh4;
pub mod canonical_hash;
pub mod constraint_matrix;
pub mod continuity_curve;
pub mod csg_partition;
pub mod dirty_tile_drc;
pub mod dirty_zones;
pub mod exact_predicates;
pub mod expr_eval;
pub mod flat_bvh;
pub mod gloss;
pub mod incremental_drc;
pub mod kernel_k5;
pub mod native_cad;
pub mod ocs_ops;
pub mod off_board;
pub mod pctf;
pub mod query_vm;
pub mod ratsnest;
pub mod rtree;
pub mod soa_arena;
pub mod unigraph;
pub mod vendor_bridge;

use oxide_types::routing_hud::{LookAheadSegment, compute_lookahead_45};
use oxide_types::schematic::Point;

/// Minimum Euclidean distance between two 2D segments `(a0, a1)` and `(b0, b1)`.
pub fn segment_distance_mm(a0: Point, a1: Point, b0: Point, b1: Point) -> f64 {
    let d1 = point_to_segment_distance(a0, b0, b1);
    let d2 = point_to_segment_distance(a1, b0, b1);
    let d3 = point_to_segment_distance(b0, a0, a1);
    let d4 = point_to_segment_distance(b1, a0, a1);
    d1.min(d2).min(d3).min(d4)
}

pub fn point_to_segment_distance(p: Point, a: Point, b: Point) -> f64 {
    let vx = b.x - a.x;
    let vy = b.y - a.y;
    let wx = p.x - a.x;
    let wy = p.y - a.y;
    let len_sq = vx * vx + vy * vy;
    if len_sq <= 1e-12 {
        return (wx * wx + wy * wy).sqrt();
    }
    let t = ((wx * vx + wy * vy) / len_sq).clamp(0.0, 1.0);
    let proj_x = a.x + t * vx;
    let proj_y = a.y + t * vy;
    ((p.x - proj_x).powi(2) + (p.y - proj_y).powi(2)).sqrt()
}

pub fn solve_lookahead_45(
    start: Point,
    cursor: Point,
    width_mm: f64,
    layer: &str,
) -> LookAheadSegment {
    compute_lookahead_45(start, cursor, width_mm, layer)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn segment_clearance_and_lookahead_work_headless() {
        let d = segment_distance_mm(
            Point::new(0.0, 0.0),
            Point::new(10.0, 0.0),
            Point::new(0.0, 2.5),
            Point::new(10.0, 2.5),
        );
        assert!((d - 2.5).abs() < 1e-9);
        let seg = solve_lookahead_45(Point::new(0.0, 0.0), Point::new(5.0, 5.0), 0.2, "F.Cu");
        assert!((seg.elbow.x - 5.0).abs() < 1e-9);
    }
}
