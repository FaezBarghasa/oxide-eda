//! OrCAD scribble routing + multi-net bus routing (H2H-PLAN C7).
//!
//! OrCAD's *scribble* mode lets the designer draw a freehand stroke
//! roughly along the intended route; the editor completes it into a
//! trace. This module is that completion step, headless-testable:
//! a stroke (dense [`Point2D`] samples in microns) is simplified with
//! Ramer–Douglas–Peucker to a polyline within `tolerance_um` of the
//! stroke, then emitted as a [`RoutingPath`] of straight segments.
//!
//! The "snake" variant of scribble (arc-segment completion of a
//! freehand stroke) is documented here as a limitation: emitted
//! segments are all [`SegmentType::Straight`]; arc emission needs
//! curvature fitting the engine does not do today.
//!
//! Bus routing reuses the same completion per stroke:
//! [`scribble_to_bus`] completes one stroke per net into parallel
//! [`RoutingPath`]s (length matching across the bus is
//! `LengthTuningOptimizer::tune_matched_bus`'s job, C1).

use oxide_physics::Microns;

use crate::geometry::Point2D;
use crate::{LayerId, NetId, RouteSegment, RoutingPath};

/// Perpendicular distance from `p` to the infinite line through
/// `a`–`b` (microns). Degenerate `a == b` falls back to point distance.
fn perp_distance(p: Point2D, a: Point2D, b: Point2D) -> f64 {
    let (ax, ay) = (a.x as f64, a.y as f64);
    let (bx, by) = (b.x as f64, b.y as f64);
    let (px, py) = (p.x as f64, p.y as f64);
    let dx = bx - ax;
    let dy = by - ay;
    let len_sq = dx * dx + dy * dy;
    if len_sq == 0.0 {
        return ((px - ax) * (px - ax) + (py - ay) * (py - ay)).sqrt();
    }
    ((px - ax) * dy - (py - ay) * dx).abs() / len_sq.sqrt()
}

/// Ramer–Douglas–Peucker simplification: the shortest polyline that
/// stays within `tolerance_um` of every stroke point. Endpoints are
/// always kept. Strokes with < 3 points pass through unchanged.
pub fn simplify_scribble(stroke: &[Point2D], tolerance_um: Microns) -> Vec<Point2D> {
    if stroke.len() <= 2 {
        return stroke.to_vec();
    }
    let tol = tolerance_um.max(0) as f64;
    let mut keep = vec![false; stroke.len()];
    keep[0] = true;
    keep[stroke.len() - 1] = true;
    let mut stack = vec![(0usize, stroke.len() - 1)];
    while let Some((first, last)) = stack.pop() {
        let (a, b) = (stroke[first], stroke[last]);
        let mut max_dist = -1.0f64;
        let mut max_idx = None;
        // RDP needs indices (kept-set + recursion), hence the range
        // loop — clippy's iterator suggestion cannot express it.
        #[allow(clippy::needless_range_loop)]
        for i in (first + 1)..last {
            let d = perp_distance(stroke[i], a, b);
            if d > max_dist {
                max_dist = d;
                max_idx = Some(i);
            }
        }
        if let Some(idx) = max_idx
            && max_dist > tol
        {
            keep[idx] = true;
            stack.push((first, idx));
            stack.push((idx, last));
        }
    }
    stroke
        .iter()
        .zip(keep.iter())
        .filter_map(|(p, k)| k.then_some(*p))
        .collect()
}

/// Complete one freehand stroke into a routed path: simplify, then
/// emit one straight segment per polyline edge. `total_length` is
/// the simplified polyline length (the scribble's completed length,
/// not the raw stroke length — by design, matching OrCAD).
pub fn scribble_to_path(
    stroke: &[Point2D],
    tolerance_um: Microns,
    width: Microns,
    layer: LayerId,
    net_id: NetId,
) -> RoutingPath {
    let points = simplify_scribble(stroke, tolerance_um);
    let mut segments = Vec::new();
    let mut total_length: Microns = 0;
    for pair in points.windows(2) {
        let seg = RouteSegment {
            start_point: pair[0],
            end_point: pair[1],
            width,
            layer,
            net_id,
            segment_type: crate::SegmentType::Straight,
        };
        total_length += seg.length();
        segments.push(seg);
    }
    RoutingPath {
        net_id,
        segments,
        vias: Vec::new(),
        total_length,
        layer_transitions: Vec::new(),
    }
}

/// Complete a multi-net bus: one scribble stroke per net, each
/// completed with [`scribble_to_path`]. `net_ids` must match
/// `strokes.len()` (extra strokes are dropped, missing nets skipped —
/// the caller owns the pairing, exactly like OrCAD's bus-route
/// net picker).
pub fn scribble_to_bus(
    strokes: &[Vec<Point2D>],
    tolerance_um: Microns,
    width: Microns,
    layer: LayerId,
    net_ids: &[NetId],
) -> Vec<RoutingPath> {
    strokes
        .iter()
        .zip(net_ids.iter())
        .map(|(stroke, net)| scribble_to_path(stroke, tolerance_um, width, layer, *net))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pt(x: i64, y: i64) -> Point2D {
        Point2D::new(x, y)
    }

    #[test]
    fn simplify_drops_collinear_samples() {
        // Straight horizontal stroke with dense samples + tiny jitter.
        let stroke: Vec<Point2D> = (0..=20)
            .map(|i| pt(i * 1000, if i % 2 == 0 { 0 } else { 5 }))
            .collect();
        let simple = simplify_scribble(&stroke, 50);
        assert_eq!(
            simple.len(),
            2,
            "collinear stroke simplifies to endpoints: {simple:?}"
        );
        assert_eq!(simple[0], pt(0, 0));
        assert_eq!(simple[1], pt(20_000, 0));
    }

    #[test]
    fn simplify_keeps_real_detours() {
        // L-shaped stroke: corner must survive a tight tolerance.
        let stroke = vec![pt(0, 0), pt(5000, 100), pt(10_000, 0), pt(10_000, 10_000)];
        let simple = simplify_scribble(&stroke, 50);
        assert!(
            simple.contains(&pt(10_000, 0)),
            "the corner must be kept: {simple:?}"
        );
    }

    #[test]
    fn scribble_to_path_emits_segments_and_length() {
        let stroke = vec![pt(0, 0), pt(3000, 4000), pt(6000, 0)];
        let path = scribble_to_path(&stroke, 10, 200, 0, 7);
        assert_eq!(path.segments.len(), 2);
        assert_eq!(path.total_length, 5000 + 5000, "3-4-5 triangles: {path:?}");
        assert_eq!(path.net_id, 7);
    }

    #[test]
    fn scribble_to_bus_pairs_strokes_with_nets() {
        let strokes = vec![
            vec![pt(0, 0), pt(10_000, 0)],
            vec![pt(0, 500), pt(10_000, 500)],
        ];
        let bus = scribble_to_bus(&strokes, 10, 150, 1, &[11, 12]);
        assert_eq!(bus.len(), 2);
        assert_eq!(bus[0].net_id, 11);
        assert_eq!(bus[1].net_id, 12);
        assert_eq!(bus[0].total_length, bus[1].total_length);
    }
}
