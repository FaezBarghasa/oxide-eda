use pcb_geom::continuity_curve::{
    BezierCurve, ContinuityOrder, ContinuityTolerances, CurveJet, bishop_frames_3d,
    check_join_continuity, join_bezier_with_continuity, sample_curvature_comb,
};

#[test]
fn g0_through_g4_2d_joins_meet_exact_order() {
    let start = CurveJet {
        pos: [0.0, 0.0],
        d1: [10.0, 0.0],
        d2: [0.0, 4.0],
        d3: [0.0, 2.0],
        d4: [0.0, -1.0],
        d5: [0.0, 0.0],
    };
    let end = CurveJet {
        pos: [20.0, 10.0],
        d1: [10.0, 0.0],
        d2: [0.0, -4.0],
        d3: [0.0, 1.5],
        d4: [0.0, 0.5],
        d5: [0.0, 0.0],
    };
    let tol = ContinuityTolerances::default();

    for order in [
        ContinuityOrder::G0,
        ContinuityOrder::G1,
        ContinuityOrder::G2,
        ContinuityOrder::G3,
        ContinuityOrder::G4,
    ] {
        let curve = join_bezier_with_continuity(&start, &end, order);
        assert_eq!(curve.degree(), order.min_degree(true));
        let j0 = curve.eval_jet(0.0);
        let j1 = curve.eval_jet(1.0);
        let measured_start = check_join_continuity(&start, &j0, tol).expect("at least G0 at start");
        let measured_end = check_join_continuity(&j1, &end, tol).expect("at least G0 at end");
        assert!(
            measured_start >= order,
            "expected >= {order:?} at start, got {measured_start:?}"
        );
        assert!(
            measured_end >= order,
            "expected >= {order:?} at end, got {measured_end:?}"
        );
    }
}

#[test]
fn g4_3d_join_and_bishop_frames_stay_continuous_across_inflection() {
    let start = CurveJet {
        pos: [0.0, 0.0, 0.0],
        d1: [12.0, 0.0, 0.0],
        d2: [0.0, 6.0, 2.0],
        d3: [0.0, -2.0, 1.0],
        d4: [0.0, 0.5, -0.5],
        d5: [0.0, 0.0, 0.0],
    };
    let end = CurveJet {
        pos: [30.0, 12.0, 8.0],
        d1: [12.0, 0.0, 0.0],
        d2: [0.0, -6.0, -2.0],
        d3: [0.0, 2.0, -1.0],
        d4: [0.0, -0.5, 0.5],
        d5: [0.0, 0.0, 0.0],
    };
    let curve = join_bezier_with_continuity(&start, &end, ContinuityOrder::G4);
    assert_eq!(curve.degree(), 9);
    let tol = ContinuityTolerances::default();
    assert!(check_join_continuity(&start, &curve.eval_jet(0.0), tol) >= Some(ContinuityOrder::G4));
    assert!(check_join_continuity(&curve.eval_jet(1.0), &end, tol) >= Some(ContinuityOrder::G4));

    let frames = bishop_frames_3d(&curve, 32);
    assert_eq!(frames.len(), 33);
    for w in frames.windows(2) {
        let dot_n = w[0].normal[0] * w[1].normal[0]
            + w[0].normal[1] * w[1].normal[1]
            + w[0].normal[2] * w[1].normal[2];
        assert!(dot_n > 0.9, "Bishop frame flipped: dot_n={dot_n}");
    }

    let comb = sample_curvature_comb(&curve, 16, 5.0);
    assert_eq!(comb.len(), 17);
    assert!(comb.iter().all(|s| s.curvature_mag.is_finite()));
}

#[test]
fn negative_kink_fails_g1_check() {
    let a = CurveJet {
        pos: [5.0, 5.0],
        d1: [1.0, 0.0],
        d2: [0.0, 0.0],
        d3: [0.0, 0.0],
        d4: [0.0, 0.0],
        d5: [0.0, 0.0],
    };
    let b = CurveJet {
        pos: [5.0, 5.0],
        d1: [0.0, 1.0],
        d2: [0.0, 0.0],
        d3: [0.0, 0.0],
        d4: [0.0, 0.0],
        d5: [0.0, 0.0],
    };
    assert_eq!(
        check_join_continuity(&a, &b, ContinuityTolerances::default()),
        Some(ContinuityOrder::G0)
    );
}

#[test]
fn adaptive_sampling_respects_chord_density() {
    let curve = BezierCurve {
        control_points: vec![[0.0, 0.0], [0.0, 10.0], [10.0, 10.0], [10.0, 0.0]],
    };
    let coarse = curve.sample_adaptive(2.0, 4);
    let fine = curve.sample_adaptive(0.05, 4);
    assert!(fine.len() > coarse.len());
}
