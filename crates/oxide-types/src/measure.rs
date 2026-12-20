//! OrCAD X 26.1 point-to-point measurement (H2H-PLAN C11):
//! **P2PSS** (point-to-point single-segment — straight-line distance
//! between two clicked points) and **P2PMS** (point-to-point
//! multi-segment — chained distance through every clicked point).
//!
//! Measurements are *retained* on the canvas after completion (the
//! OrCAD behaviour: results stay visible until cleared), unlike a
//! transient hover readout. Snap/database points: callers snap
//! clicked coordinates before handing them here (the app's grid snap
//! in the click handler); this module is pure geometry over mm
//! points, headless-testable.

use serde::{Deserialize, Serialize};

use crate::schematic::Point;

/// Which point-to-point mode a measurement uses.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MeasureMode {
    /// Single-segment: straight-line distance between the first and
    /// last clicked points.
    P2pss,
    /// Multi-segment: chained distance through every clicked point,
    /// in click order.
    P2pms,
}

impl MeasureMode {
    /// Human-readable mode name (status-bar / canvas label).
    pub fn label(self) -> &'static str {
        match self {
            Self::P2pss => "P2PSS",
            Self::P2pms => "P2PMS",
        }
    }

    /// Minimum points needed to complete a measurement in this mode.
    pub fn min_points(self) -> usize {
        match self {
            Self::P2pss => 2,
            Self::P2pms => 2,
        }
    }

    /// Whether the measurement completes automatically at
    /// `point_count` points (P2PSS at 2; P2PMS needs an explicit
    /// finish gesture — double-click / Enter).
    pub fn completes_at(self, point_count: usize) -> bool {
        match self {
            Self::P2pss => point_count >= 2,
            Self::P2pms => false,
        }
    }
}

/// A completed, canvas-retained measurement.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RetainedMeasurement {
    /// Monotonic id within the session (render-order stable).
    pub id: u64,
    pub mode: MeasureMode,
    /// Clicked points in click order (mm, already snapped by caller).
    pub points: Vec<Point>,
    /// Measured length in mm (see [`measurement_length_mm`]).
    pub length_mm: f64,
}

/// Length of a measurement over `points` in `mode`:
/// P2PSS = straight first→last distance; P2PMS = chained sum.
/// Fewer than 2 points measures 0.
pub fn measurement_length_mm(mode: MeasureMode, points: &[Point]) -> f64 {
    if points.len() < 2 {
        return 0.0;
    }
    match mode {
        MeasureMode::P2pss => {
            let (a, b) = (points[0], points[points.len() - 1]);
            ((b.x - a.x).powi(2) + (b.y - a.y).powi(2)).sqrt()
        }
        MeasureMode::P2pms => points
            .windows(2)
            .map(|w| ((w[1].x - w[0].x).powi(2) + (w[1].y - w[0].y).powi(2)).sqrt())
            .sum(),
    }
}

/// Build a retained measurement from completed points. Returns
/// `None` when there are fewer than the mode's minimum points.
pub fn complete_measurement(
    id: u64,
    mode: MeasureMode,
    points: Vec<Point>,
) -> Option<RetainedMeasurement> {
    if points.len() < mode.min_points() {
        return None;
    }
    let length_mm = measurement_length_mm(mode, &points);
    Some(RetainedMeasurement {
        id,
        mode,
        points,
        length_mm,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn p(x: f64, y: f64) -> Point {
        Point::new(x, y)
    }

    #[test]
    fn p2pss_is_straight_line_first_to_last() {
        // 3-4-5 triangle: first→last is the hypotenuse (5) even with
        // a detour point in between (P2PSS uses only the endpoints).
        let pts = vec![p(0.0, 0.0), p(3.0, 0.0), p(3.0, 4.0)];
        assert!((measurement_length_mm(MeasureMode::P2pss, &pts) - 5.0).abs() < 1e-9);
    }

    #[test]
    fn p2pms_chains_every_segment() {
        // Same points: 3 + 4 = 7 along the chain.
        let pts = vec![p(0.0, 0.0), p(3.0, 0.0), p(3.0, 4.0)];
        assert!((measurement_length_mm(MeasureMode::P2pms, &pts) - 7.0).abs() < 1e-9);
    }

    #[test]
    fn completion_requires_two_points() {
        assert!(complete_measurement(1, MeasureMode::P2pss, vec![p(0.0, 0.0)]).is_none());
        let done = complete_measurement(1, MeasureMode::P2pss, vec![p(0.0, 0.0), p(1.0, 1.0)])
            .expect("two points complete P2PSS");
        assert!((done.length_mm - std::f64::consts::SQRT_2).abs() < 1e-9);
        assert_eq!(done.mode.label(), "P2PSS");
    }

    #[test]
    fn auto_complete_rules() {
        assert!(MeasureMode::P2pss.completes_at(2));
        assert!(!MeasureMode::P2pms.completes_at(2));
        assert!(!MeasureMode::P2pms.completes_at(5));
    }
}
