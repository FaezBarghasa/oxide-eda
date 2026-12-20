//! OrCAD *scalpel* cut traces (H2H-PLAN C8): edit a portion of
//! existing routing by cutting a cline at a point.
//!
//! The scalpel gesture grabs an existing segment and cuts it at the
//! grab point, producing two segments that share the cut endpoint —
//! the first step of every partial-cline edit (re-route the tail,
//! insert a via, attach a branch). This module is that cut,
//! headless-testable: [`split_segment_at`] cuts one segment at a
//! distance along it; [`cut_path_at`] splices the cut back into a
//! whole [`RoutingPath`] with `total_length` preserved.

use oxide_physics::Microns;

use crate::geometry::Point2D;
use crate::{RouteSegment, RoutingPath};

/// Point at `distance_um` along `seg` from its start (clamped to the
/// segment ends). Interpolation is linear in microns — segments are
/// straight, so this is exact.
pub fn point_along(seg: &RouteSegment, distance_um: Microns) -> Point2D {
    let len = seg.length();
    if len <= 0 {
        return seg.start_point;
    }
    let t = (distance_um.clamp(0, len) as f64) / (len as f64);
    let lerp = |a: Microns, b: Microns| -> Microns {
        (a as f64 + (b as f64 - a as f64) * t).round() as Microns
    };
    Point2D::new(
        lerp(seg.start_point.x, seg.end_point.x),
        lerp(seg.start_point.y, seg.end_point.y),
    )
}

/// Cut `seg` into two segments at `distance_um` from its start.
/// Returns `None` when the cut is not strictly inside the segment
/// (at or beyond either end) — a scalpel cut at an endpoint is a
/// no-op, not a zero-length segment.
pub fn split_segment_at(
    seg: &RouteSegment,
    distance_um: Microns,
) -> Option<(RouteSegment, RouteSegment)> {
    let len = seg.length();
    if distance_um <= 0 || distance_um >= len {
        return None;
    }
    let cut = point_along(seg, distance_um);
    let first = RouteSegment {
        start_point: seg.start_point,
        end_point: cut,
        width: seg.width,
        layer: seg.layer,
        net_id: seg.net_id,
        segment_type: seg.segment_type,
    };
    let second = RouteSegment {
        start_point: cut,
        end_point: seg.end_point,
        width: seg.width,
        layer: seg.layer,
        net_id: seg.net_id,
        segment_type: seg.segment_type,
    };
    Some((first, second))
}

/// Splice a scalpel cut into a whole path: replace
/// `path.segments[index]` (cut at `distance_um` along it) with the
/// two halves. `total_length` is preserved exactly (the halves sum
/// to the whole, up to micron rounding in `point_along`).
/// Returns `None` for an out-of-range index or an end cut.
pub fn cut_path_at(path: &RoutingPath, index: usize, distance_um: Microns) -> Option<RoutingPath> {
    let seg = path.segments.get(index)?;
    let (first, second) = split_segment_at(seg, distance_um)?;
    let mut segments = Vec::with_capacity(path.segments.len() + 1);
    segments.extend_from_slice(&path.segments[..index]);
    segments.push(first);
    segments.push(second);
    segments.extend_from_slice(&path.segments[index + 1..]);
    let total_length: Microns = segments.iter().map(|s| s.length()).sum();
    Some(RoutingPath {
        net_id: path.net_id,
        segments,
        vias: path.vias.clone(),
        total_length,
        layer_transitions: path.layer_transitions.clone(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::SegmentType;

    fn horizontal() -> RouteSegment {
        RouteSegment {
            start_point: Point2D::new(0, 0),
            end_point: Point2D::new(10_000, 0),
            width: 200,
            layer: 0,
            net_id: 3,
            segment_type: SegmentType::Straight,
        }
    }

    #[test]
    fn split_at_midpoint_shares_the_cut_point() {
        let seg = horizontal();
        let (a, b) = split_segment_at(&seg, 4000).expect("interior cut");
        assert_eq!(a.end_point, Point2D::new(4000, 0));
        assert_eq!(b.start_point, a.end_point, "halves share the cut endpoint");
        assert_eq!(a.length() + b.length(), seg.length(), "length is preserved");
        assert_eq!(b.end_point, seg.end_point);
    }

    #[test]
    fn split_rejects_end_cuts() {
        let seg = horizontal();
        assert!(split_segment_at(&seg, 0).is_none());
        assert!(split_segment_at(&seg, 10_000).is_none());
        assert!(split_segment_at(&seg, 20_000).is_none());
    }

    #[test]
    fn cut_path_splices_and_preserves_total() {
        let path = RoutingPath {
            net_id: 3,
            segments: vec![
                horizontal(),
                RouteSegment {
                    start_point: Point2D::new(10_000, 0),
                    end_point: Point2D::new(10_000, 6000),
                    width: 200,
                    layer: 0,
                    net_id: 3,
                    segment_type: SegmentType::Straight,
                },
            ],
            vias: Vec::new(),
            total_length: 16_000,
            layer_transitions: Vec::new(),
        };
        let cut = cut_path_at(&path, 1, 2500).expect("interior cut on segment 1");
        assert_eq!(cut.segments.len(), 3);
        assert_eq!(cut.total_length, 16_000);
        assert_eq!(cut.segments[1].end_point, Point2D::new(10_000, 2500));
        assert!(cut_path_at(&path, 5, 100).is_none(), "out-of-range index");
    }
}
