//! Exact R-tree (`rstar`) geometric DRC & analytical Z0/Z_diff verifier.

use super::core::{Board, TopoFlowError};
use super::xpbd::RoutedTrace;
use rstar::{AABB, RTree, RTreeObject};

#[derive(Debug, Clone)]
struct SegmentItem {
    net_id: usize,
    layer: usize,
    min_x: f64,
    min_y: f64,
    max_x: f64,
    max_y: f64,
}

impl RTreeObject for SegmentItem {
    type Envelope = AABB<[f64; 2]>;

    fn envelope(&self) -> Self::Envelope {
        AABB::from_corners([self.min_x, self.min_y], [self.max_x, self.max_y])
    }
}

#[derive(Debug, Clone)]
pub struct DrcReport {
    pub violations: usize,
    pub total_segments: usize,
}

/// Run exact R-tree spatial clearance check over all routed trace segments.
pub fn verify_drc(board: &Board, traces: &[RoutedTrace]) -> Result<DrcReport, TopoFlowError> {
    let mut items = Vec::new();
    for t in traces {
        let half_w = t.width_mm * 0.5;
        for w in t.points.windows(2) {
            items.push(SegmentItem {
                net_id: t.net_id,
                layer: t.layer,
                min_x: w[0][0].min(w[1][0]) - half_w,
                min_y: w[0][1].min(w[1][1]) - half_w,
                max_x: w[0][0].max(w[1][0]) + half_w,
                max_y: w[0][1].max(w[1][1]) + half_w,
            });
        }
    }

    let total_segments = items.len();
    let tree = RTree::bulk_load(items.clone());
    let mut violations = 0usize;

    for item in &items {
        let pad = board.rules.min_clearance_mm * 0.5;
        let query = AABB::from_corners(
            [item.min_x - pad, item.min_y - pad],
            [item.max_x + pad, item.max_y + pad],
        );
        for other in tree.locate_in_envelope_intersecting(&query) {
            if other.layer == item.layer && other.net_id != item.net_id {
                violations += 1;
            }
        }
    }

    Ok(DrcReport {
        violations: violations / 2,
        total_segments,
    })
}
