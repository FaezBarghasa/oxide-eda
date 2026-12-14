//! Interactive PCB Routing: LookAhead segment solver, RoutingHUD, ClearanceBoundary,
//! BoardPlanningMode, and RelativeOrigin (headless-testable, zero iced dependency).

use crate::schematic::Point;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum RoutingMode {
    #[default]
    Walkaround,
    PushAndShove,
    HugAndPush,
    IgnoreObstacles,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LookAheadSegment {
    pub start: Point,
    pub elbow: Point,
    pub end: Point,
    pub width_mm: f64,
    pub layer: String,
    pub total_length_mm: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ClearanceBoundary {
    pub net_name: String,
    pub clearance_mm: f64,
    pub active: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RoutingHudState {
    pub active_net: String,
    pub layer: String,
    pub track_width_mm: f64,
    pub via_diameter_mm: f64,
    pub via_hole_mm: f64,
    pub clearance_mm: f64,
    pub routed_length_mm: f64,
    pub mode: RoutingMode,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum BoardPlanningMode {
    #[default]
    Standard2D,
    BoardPlanning,
    Native3D,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, Default)]
pub struct RelativeOrigin {
    pub origin: Point,
    pub active: bool,
}

/// Computes a 45-degree mitered LookAhead segment from `start` to `cursor`.
pub fn compute_lookahead_45(
    start: Point,
    cursor: Point,
    width_mm: f64,
    layer: impl Into<String>,
) -> LookAheadSegment {
    let dx = cursor.x - start.x;
    let dy = cursor.y - start.y;
    let adx = dx.abs();
    let ady = dy.abs();
    let diag = adx.min(ady);
    let sx = if dx >= 0.0 { 1.0 } else { -1.0 };
    let sy = if dy >= 0.0 { 1.0 } else { -1.0 };

    let elbow = Point::new(start.x + sx * diag, start.y + sy * diag);
    let len1 = (diag * diag + diag * diag).sqrt();
    let len2 = ((cursor.x - elbow.x).powi(2) + (cursor.y - elbow.y).powi(2)).sqrt();

    LookAheadSegment {
        start,
        elbow,
        end: cursor,
        width_mm,
        layer: layer.into(),
        total_length_mm: len1 + len2,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lookahead_45_computes_mitered_elbow_and_length() {
        let seg = compute_lookahead_45(Point::new(0.0, 0.0), Point::new(10.0, 4.0), 0.25, "F.Cu");
        assert!((seg.elbow.x - 4.0).abs() < 1e-9);
        assert!((seg.elbow.y - 4.0).abs() < 1e-9);
        let expected_len = (32.0_f64).sqrt() + 6.0;
        assert!((seg.total_length_mm - expected_len).abs() < 1e-9);
    }
}
