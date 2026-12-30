//! Interactive routing corner mode state machine and waypoint generators.
//!
//! Curved modes (`FortyFiveArc`, `SmoothG1`, `SmoothG2`) delegate directly to
//! `pcb_geom::continuity_curve` for exact Hermite Bézier joins (cubic for G1
//! tangent continuity, quintic for G2 curvature continuity with zero endpoint
//! curvature against straight runs).

use crate::geometry::Point2D;
use pcb_geom::continuity_curve::{
    BezierCurve, ContinuityOrder, ContinuityTolerances, CurvatureCombSample, CurveJet,
    check_join_continuity, join_bezier_with_continuity, optimize_hermite_speed_ratio,
    sample_curvature_comb,
};
use serde::{Deserialize, Serialize};

/// Routing corner transition mode during interactive drag.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum CornerMode {
    /// Standard 45-degree angle routing with straight bevels (default in Altium).
    #[default]
    FortyFiveDeg,
    /// 45-degree angle routing with smooth G1 tangent-continuous cubic Bézier fillets.
    FortyFiveArc,
    /// 90-degree orthogonal Manhattan routing.
    NinetyDeg,
    /// Freeform direct line / any-angle routing.
    AnyAngle,
    /// Native G1 (tangent-continuous, degree-3 cubic Hermite Bézier) corner routing.
    SmoothG1,
    /// Native G2 (curvature-continuous, degree-5 quintic Hermite Bézier) corner routing.
    SmoothG2,
    /// Native G3 (curvature-rate-continuous, degree-7 septic Hermite Bézier) corner routing.
    SmoothG3,
    /// Native G4 (curvature-acceleration-continuous, degree-9 nonic Hermite Bézier) corner routing.
    SmoothG4,
    /// Native G5 (curvature-snap-continuous, degree-11 Hermite Bézier) corner routing.
    SmoothG5,
}

impl CornerMode {
    /// Cycle to the next corner mode (Shift+Space gesture).
    #[must_use]
    pub fn cycle_forward(self) -> Self {
        match self {
            Self::FortyFiveDeg => Self::FortyFiveArc,
            Self::FortyFiveArc => Self::NinetyDeg,
            Self::NinetyDeg => Self::AnyAngle,
            Self::AnyAngle => Self::SmoothG1,
            Self::SmoothG1 => Self::SmoothG2,
            Self::SmoothG2 => Self::SmoothG3,
            Self::SmoothG3 => Self::SmoothG4,
            Self::SmoothG4 => Self::SmoothG5,
            Self::SmoothG5 => Self::FortyFiveDeg,
        }
    }

    /// Cycle to the previous corner mode.
    #[must_use]
    pub fn cycle_backward(self) -> Self {
        match self {
            Self::FortyFiveDeg => Self::SmoothG5,
            Self::FortyFiveArc => Self::FortyFiveDeg,
            Self::NinetyDeg => Self::FortyFiveArc,
            Self::AnyAngle => Self::NinetyDeg,
            Self::SmoothG1 => Self::AnyAngle,
            Self::SmoothG2 => Self::SmoothG1,
            Self::SmoothG3 => Self::SmoothG2,
            Self::SmoothG4 => Self::SmoothG3,
            Self::SmoothG5 => Self::SmoothG4,
        }
    }

    /// Human-readable label for HUD and status bar display.
    pub fn label(self) -> &'static str {
        match self {
            Self::FortyFiveDeg => "45° Bevel",
            Self::FortyFiveArc => "45° Arc",
            Self::NinetyDeg => "90° Orthogonal",
            Self::AnyAngle => "Any Angle",
            Self::SmoothG1 => "G1 Tangent",
            Self::SmoothG2 => "G2 Curvature",
            Self::SmoothG3 => "G3 Curvature Rate",
            Self::SmoothG4 => "G4 Curvature Accel",
            Self::SmoothG5 => "G5 Hyper-Smooth",
        }
    }
}

fn unit_dir_f64(from: Point2D, to: Point2D) -> Option<[f64; 2]> {
    let dx = (to.x - from.x) as f64;
    let dy = (to.y - from.y) as f64;
    let len = (dx * dx + dy * dy).sqrt();
    (len > 1e-9).then_some([dx / len, dy / len])
}

/// Construct an exact Hermite Bézier corner curve joining the incoming segment
/// `p_prev -> p_curr` to the outgoing segment `p_curr -> p_next` with the
/// requested [`ContinuityOrder`] (`G1` → cubic degree 3, `G2` → quintic degree 5
/// with zero endpoint curvature so it blends seamlessly into straight traces).
pub fn join_corner_curve(
    p_prev: Point2D,
    p_curr: Point2D,
    p_next: Point2D,
    fillet_r: f64,
    order: ContinuityOrder,
) -> BezierCurve<2> {
    let u_in = unit_dir_f64(p_prev, p_curr).unwrap_or([1.0, 0.0]);
    let u_out = unit_dir_f64(p_curr, p_next).unwrap_or([1.0, 0.0]);
    let cx = p_curr.x as f64;
    let cy = p_curr.y as f64;

    let start_pos = [cx - u_in[0] * fillet_r, cy - u_in[1] * fillet_r];
    let end_pos = [cx + u_out[0] * fillet_r, cy + u_out[1] * fillet_r];
    let chord_len = (end_pos[0] - start_pos[0]).hypot(end_pos[1] - start_pos[1]);
    let speed = optimize_hermite_speed_ratio(start_pos, end_pos, u_in, u_out, order, chord_len);

    let start_jet = CurveJet {
        pos: start_pos,
        d1: [u_in[0] * speed, u_in[1] * speed],
        d2: [0.0, 0.0],
        d3: [0.0, 0.0],
        d4: [0.0, 0.0],
        d5: [0.0, 0.0],
    };
    let end_jet = CurveJet {
        pos: end_pos,
        d1: [u_out[0] * speed, u_out[1] * speed],
        d2: [0.0, 0.0],
        d3: [0.0, 0.0],
        d4: [0.0, 0.0],
        d5: [0.0, 0.0],
    };

    join_bezier_with_continuity(&start_jet, &end_jet, order)
}

/// Verify geometric continuity at both endpoints of a corner curve against the
/// straight incoming (`p_prev -> p_curr`) and outgoing (`p_curr -> p_next`) runs.
pub fn verify_corner_continuity(
    curve: &BezierCurve<2>,
    p_prev: Point2D,
    p_curr: Point2D,
    p_next: Point2D,
    tol: ContinuityTolerances,
) -> (Option<ContinuityOrder>, Option<ContinuityOrder>) {
    let u_in = unit_dir_f64(p_prev, p_curr).unwrap_or([1.0, 0.0]);
    let u_out = unit_dir_f64(p_curr, p_next).unwrap_or([1.0, 0.0]);

    let c0 = curve.eval_jet(0.0);
    let c1 = curve.eval_jet(1.0);
    let s_in = c0.speed().max(1.0);
    let s_out = c1.speed().max(1.0);

    let in_jet = CurveJet {
        pos: c0.pos,
        d1: [u_in[0] * s_in, u_in[1] * s_in],
        d2: [0.0, 0.0],
        d3: [0.0, 0.0],
        d4: [0.0, 0.0],
        d5: [0.0, 0.0],
    };
    let out_jet = CurveJet {
        pos: c1.pos,
        d1: [u_out[0] * s_out, u_out[1] * s_out],
        d2: [0.0, 0.0],
        d3: [0.0, 0.0],
        d4: [0.0, 0.0],
        d5: [0.0, 0.0],
    };

    (
        check_join_continuity(&in_jet, &c0, tol),
        check_join_continuity(&c1, &out_jet, tol),
    )
}

/// Sample curvature-comb spikes along a corner curve for 2D/3D HUD diagnostics.
pub fn corner_curvature_comb(
    curve: &BezierCurve<2>,
    samples: usize,
    scale_mm: f64,
) -> Vec<CurvatureCombSample<2>> {
    sample_curvature_comb(curve, samples, scale_mm)
}

fn smooth_waypoints_with_continuity(
    base_waypoints: &[Point2D],
    order: ContinuityOrder,
) -> Vec<Point2D> {
    if base_waypoints.len() <= 2 {
        return base_waypoints.to_vec();
    }

    let mut smoothed = Vec::with_capacity(base_waypoints.len() + 12);
    smoothed.push(base_waypoints[0]);

    for i in 1..base_waypoints.len() - 1 {
        let p_prev = base_waypoints[i - 1];
        let p_curr = base_waypoints[i];
        let p_next = base_waypoints[i + 1];

        let len1 = p_curr.distance_to(p_prev);
        let len2 = p_curr.distance_to(p_next);
        let fillet_r = (100i64.min(len1 * 2 / 5).min(len2 * 2 / 5)) as f64;

        if fillet_r > 1.0 {
            let curve = join_corner_curve(p_prev, p_curr, p_next, fillet_r, order);
            let max_chord = (fillet_r * 0.015).max(0.5);
            for pt in curve.sample_adaptive(max_chord, 24) {
                let q = Point2D::new(pt[0].round() as i64, pt[1].round() as i64);
                if smoothed.last().copied() != Some(q) {
                    smoothed.push(q);
                }
            }
        } else if smoothed.last().copied() != Some(p_curr) {
            smoothed.push(p_curr);
        }
    }

    if let Some(&last) = base_waypoints.last()
        && smoothed.last().copied() != Some(last)
    {
        smoothed.push(last);
    }
    smoothed
}

/// Synthesize route intermediate waypoints from start to target cursor position.
pub fn generate_corner_waypoints(
    start: Point2D,
    target: Point2D,
    mode: CornerMode,
    horizontal_first: bool,
) -> Vec<Point2D> {
    if start.x == target.x && start.y == target.y {
        return vec![start];
    }

    match mode {
        CornerMode::AnyAngle => {
            vec![start, target]
        }
        CornerMode::NinetyDeg => {
            if horizontal_first {
                vec![start, Point2D::new(target.x, start.y), target]
            } else {
                vec![start, Point2D::new(start.x, target.y), target]
            }
        }
        CornerMode::FortyFiveDeg => {
            let dx = target.x - start.x;
            let dy = target.y - start.y;
            let abs_dx = dx.abs();
            let abs_dy = dy.abs();

            if abs_dx == 0 || abs_dy == 0 || abs_dx == abs_dy {
                return vec![start, target];
            }

            if horizontal_first {
                if abs_dx > abs_dy {
                    // Long horizontal run, then 45-degree bevel to target
                    let mid_x = target.x - dy.signum() * dx.signum() * abs_dy;
                    vec![start, Point2D::new(mid_x, start.y), target]
                } else {
                    // 45-degree bevel first, then vertical run to target
                    let mid_y = start.y + dy.signum() * dx.signum() * abs_dx;
                    vec![start, Point2D::new(target.x, mid_y), target]
                }
            } else if abs_dy > abs_dx {
                // Long vertical run, then 45-degree bevel to target
                let mid_y = target.y - dx.signum() * dy.signum() * abs_dx;
                vec![start, Point2D::new(start.x, mid_y), target]
            } else {
                // 45-degree bevel first, then horizontal run to target
                let mid_x = start.x + dx.signum() * dy.signum() * abs_dy;
                vec![start, Point2D::new(mid_x, target.y), target]
            }
        }
        CornerMode::FortyFiveArc | CornerMode::SmoothG1 => {
            let base = generate_corner_waypoints(
                start,
                target,
                CornerMode::FortyFiveDeg,
                horizontal_first,
            );
            smooth_waypoints_with_continuity(&base, ContinuityOrder::G1)
        }
        CornerMode::SmoothG2 => {
            let base = generate_corner_waypoints(
                start,
                target,
                CornerMode::FortyFiveDeg,
                horizontal_first,
            );
            smooth_waypoints_with_continuity(&base, ContinuityOrder::G2)
        }
        CornerMode::SmoothG3 => {
            let base = generate_corner_waypoints(
                start,
                target,
                CornerMode::FortyFiveDeg,
                horizontal_first,
            );
            smooth_waypoints_with_continuity(&base, ContinuityOrder::G3)
        }
        CornerMode::SmoothG4 => {
            let base = generate_corner_waypoints(
                start,
                target,
                CornerMode::FortyFiveDeg,
                horizontal_first,
            );
            smooth_waypoints_with_continuity(&base, ContinuityOrder::G4)
        }
        CornerMode::SmoothG5 => {
            let base = generate_corner_waypoints(
                start,
                target,
                CornerMode::FortyFiveDeg,
                horizontal_first,
            );
            smooth_waypoints_with_continuity(&base, ContinuityOrder::G5)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_corner_mode_cycling() {
        let mode = CornerMode::FortyFiveDeg;
        assert_eq!(mode.cycle_forward(), CornerMode::FortyFiveArc);
        assert_eq!(mode.cycle_forward().cycle_forward(), CornerMode::NinetyDeg);
        assert_eq!(
            mode.cycle_forward().cycle_forward().cycle_forward(),
            CornerMode::AnyAngle
        );
        assert_eq!(
            mode.cycle_forward()
                .cycle_forward()
                .cycle_forward()
                .cycle_forward(),
            CornerMode::SmoothG1
        );
        assert_eq!(
            mode.cycle_forward()
                .cycle_forward()
                .cycle_forward()
                .cycle_forward()
                .cycle_forward(),
            CornerMode::SmoothG2
        );
        assert_eq!(
            mode.cycle_forward()
                .cycle_forward()
                .cycle_forward()
                .cycle_forward()
                .cycle_forward()
                .cycle_forward(),
            CornerMode::SmoothG3
        );
        assert_eq!(
            mode.cycle_forward()
                .cycle_forward()
                .cycle_forward()
                .cycle_forward()
                .cycle_forward()
                .cycle_forward()
                .cycle_forward(),
            CornerMode::SmoothG4
        );
        assert_eq!(
            mode.cycle_forward()
                .cycle_forward()
                .cycle_forward()
                .cycle_forward()
                .cycle_forward()
                .cycle_forward()
                .cycle_forward()
                .cycle_forward(),
            CornerMode::SmoothG5
        );
        assert_eq!(
            mode.cycle_forward()
                .cycle_forward()
                .cycle_forward()
                .cycle_forward()
                .cycle_forward()
                .cycle_forward()
                .cycle_forward()
                .cycle_forward()
                .cycle_forward(),
            CornerMode::FortyFiveDeg
        );
    }

    #[test]
    fn test_ninety_deg_waypoints() {
        let start = Point2D::new(0, 0);
        let target = Point2D::new(100, 50);
        let pts_h = generate_corner_waypoints(start, target, CornerMode::NinetyDeg, true);
        assert_eq!(pts_h.len(), 3);
        assert_eq!(pts_h[1], Point2D::new(100, 0));

        let pts_v = generate_corner_waypoints(start, target, CornerMode::NinetyDeg, false);
        assert_eq!(pts_v.len(), 3);
        assert_eq!(pts_v[1], Point2D::new(0, 50));
    }

    #[test]
    fn test_forty_five_deg_waypoints() {
        let start = Point2D::new(0, 0);
        let target = Point2D::new(100, 40);
        let pts = generate_corner_waypoints(start, target, CornerMode::FortyFiveDeg, true);
        assert_eq!(pts.len(), 3);
        assert_eq!(pts[0], start);
        assert_eq!(*pts.last().unwrap(), target);
        // Slope of second segment is 45 degrees
        let d = Point2D::new(target.x - pts[1].x, target.y - pts[1].y);
        assert_eq!(d.x.abs(), d.y.abs());
    }
}
