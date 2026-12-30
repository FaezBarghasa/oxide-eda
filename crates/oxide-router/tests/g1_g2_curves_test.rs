//! TDD tests for native G1 (tangent-continuous) and G2 (curvature-continuous)
//! routing curves powered by `pcb_geom::continuity_curve`.

use oxide_router::geometry::Point2D;
use oxide_router::interactive::{CornerMode, generate_corner_waypoints};
use pcb_geom::continuity_curve::{ContinuityOrder, ContinuityTolerances};

#[test]
fn forty_five_arc_produces_smooth_g1_curve_not_two_point_bevel() {
    let start = Point2D::new(0, 0);
    let target = Point2D::new(2000, 1000);
    let pts = generate_corner_waypoints(start, target, CornerMode::FortyFiveArc, true);
    // Old implementation only inserted 2 straight bevel points (len == 4).
    assert!(
        pts.len() > 6,
        "FortyFiveArc must sample a real G1 curve, got {} points",
        pts.len()
    );
    assert_eq!(pts.first().copied(), Some(start));
    assert_eq!(pts.last().copied(), Some(target));
}

#[test]
fn smooth_g1_mode_generates_cubic_hermite_tangent_continuous_curve() {
    use oxide_router::interactive::corner_modes::{join_corner_curve, verify_corner_continuity};

    let p_prev = Point2D::new(0, 0);
    let p_curr = Point2D::new(1000, 0);
    let p_next = Point2D::new(2000, 1000);
    let curve = join_corner_curve(p_prev, p_curr, p_next, 300.0, ContinuityOrder::G1);

    assert_eq!(curve.degree(), 3, "G1 both-end Hermite Bézier must be cubic (degree 3)");
    let (c_start, c_end) =
        verify_corner_continuity(&curve, p_prev, p_curr, p_next, ContinuityTolerances::default());
    assert!(
        c_start.is_some_and(|o| o >= ContinuityOrder::G1),
        "expected >= G1 at start join, got {c_start:?}"
    );
    assert!(
        c_end.is_some_and(|o| o >= ContinuityOrder::G1),
        "expected >= G1 at end join, got {c_end:?}"
    );

    let pts = generate_corner_waypoints(p_prev, p_next, CornerMode::SmoothG1, true);
    assert!(pts.len() > 6);
    assert_eq!(pts.first().copied(), Some(p_prev));
    assert_eq!(pts.last().copied(), Some(p_next));
}

#[test]
fn smooth_g2_mode_generates_quintic_curvature_continuous_curve() {
    use oxide_router::interactive::corner_modes::{join_corner_curve, verify_corner_continuity};

    let p_prev = Point2D::new(0, 0);
    let p_curr = Point2D::new(1000, 0);
    let p_next = Point2D::new(2000, 1000);
    let curve = join_corner_curve(p_prev, p_curr, p_next, 300.0, ContinuityOrder::G2);

    assert_eq!(
        curve.degree(),
        5,
        "G2 both-end Hermite Bézier must be quintic (degree 5)"
    );
    let (c_start, c_end) =
        verify_corner_continuity(&curve, p_prev, p_curr, p_next, ContinuityTolerances::default());
    assert!(
        c_start.is_some_and(|o| o >= ContinuityOrder::G2),
        "expected >= G2 at start join (kappa=0), got {c_start:?}"
    );
    assert!(
        c_end.is_some_and(|o| o >= ContinuityOrder::G2),
        "expected >= G2 at end join (kappa=0), got {c_end:?}"
    );

    // Endpoint curvature magnitude must vanish so it blends seamlessly with straight traces.
    let k0 = curve.eval_jet(0.0).curvature_mag();
    let k1 = curve.eval_jet(1.0).curvature_mag();
    assert!(k0 < 1e-6, "expected zero start curvature, got {k0}");
    assert!(k1 < 1e-6, "expected zero end curvature, got {k1}");

    let pts = generate_corner_waypoints(p_prev, p_next, CornerMode::SmoothG2, true);
    assert!(pts.len() > 6);
    assert_eq!(pts.first().copied(), Some(p_prev));
    assert_eq!(pts.last().copied(), Some(p_next));
}

#[test]
fn smooth_g3_mode_generates_septic_curvature_rate_continuous_curve() {
    use oxide_router::interactive::corner_modes::{join_corner_curve, verify_corner_continuity};

    let p_prev = Point2D::new(0, 0);
    let p_curr = Point2D::new(1000, 0);
    let p_next = Point2D::new(2000, 1000);
    let curve = join_corner_curve(p_prev, p_curr, p_next, 300.0, ContinuityOrder::G3);

    assert_eq!(
        curve.degree(),
        7,
        "G3 both-end Hermite Bézier must be septic (degree 7)"
    );
    let (c_start, c_end) =
        verify_corner_continuity(&curve, p_prev, p_curr, p_next, ContinuityTolerances::default());
    assert!(
        c_start.is_some_and(|o| o >= ContinuityOrder::G3),
        "expected >= G3 at start join (dkappa/ds=0), got {c_start:?}"
    );
    assert!(
        c_end.is_some_and(|o| o >= ContinuityOrder::G3),
        "expected >= G3 at end join (dkappa/ds=0), got {c_end:?}"
    );

    let j0 = curve.eval_jet(0.0);
    let j1 = curve.eval_jet(1.0);
    let dk0 = j0.d_kappa_ds().unwrap_or([0.0; 2]);
    let dk1 = j1.d_kappa_ds().unwrap_or([0.0; 2]);
    assert!(j0.curvature_mag() < 1e-6);
    assert!(j1.curvature_mag() < 1e-6);
    assert!((dk0[0] * dk0[0] + dk0[1] * dk0[1]).sqrt() < 1e-6);
    assert!((dk1[0] * dk1[0] + dk1[1] * dk1[1]).sqrt() < 1e-6);

    let pts = generate_corner_waypoints(p_prev, p_next, CornerMode::SmoothG3, true);
    assert!(pts.len() > 6);
    assert_eq!(pts.first().copied(), Some(p_prev));
    assert_eq!(pts.last().copied(), Some(p_next));
}

#[test]
fn smooth_g4_mode_generates_nonic_curvature_accel_continuous_curve() {
    use oxide_router::interactive::corner_modes::{join_corner_curve, verify_corner_continuity};

    let p_prev = Point2D::new(0, 0);
    let p_curr = Point2D::new(1000, 0);
    let p_next = Point2D::new(2000, 1000);
    let curve = join_corner_curve(p_prev, p_curr, p_next, 300.0, ContinuityOrder::G4);

    assert_eq!(
        curve.degree(),
        9,
        "G4 both-end Hermite Bézier must be nonic (degree 9)"
    );
    let (c_start, c_end) =
        verify_corner_continuity(&curve, p_prev, p_curr, p_next, ContinuityTolerances::default());
    assert_eq!(
        c_start,
        Some(ContinuityOrder::G4),
        "expected G4 at start join, got {c_start:?}"
    );
    assert_eq!(
        c_end,
        Some(ContinuityOrder::G4),
        "expected G4 at end join, got {c_end:?}"
    );

    let j0 = curve.eval_jet(0.0);
    let j1 = curve.eval_jet(1.0);
    let norm2 = |v: [f64; 2]| (v[0] * v[0] + v[1] * v[1]).sqrt();
    assert!(j0.curvature_mag() < 1e-6);
    assert!(j1.curvature_mag() < 1e-6);
    assert!(norm2(j0.d_kappa_ds().unwrap_or([0.0; 2])) < 1e-6);
    assert!(norm2(j1.d_kappa_ds().unwrap_or([0.0; 2])) < 1e-6);
    assert!(norm2(j0.d4) < 1e-6);
    assert!(norm2(j1.d4) < 1e-6);

    let pts = generate_corner_waypoints(p_prev, p_next, CornerMode::SmoothG4, true);
    assert!(pts.len() > 6);
    assert_eq!(pts.first().copied(), Some(p_prev));
    assert_eq!(pts.last().copied(), Some(p_next));
}
