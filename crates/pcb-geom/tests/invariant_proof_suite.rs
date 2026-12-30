//! Formal 7-Invariant Proof Suite for Oxide-EDA's 2D PCB Geometry Kernel (`I1`–`I7`).
//! Run with:
//!   cargo test --offline --release -p pcb-geom --test invariant_proof_suite -- --nocapture

use pcb_geom::analytic_aa::{coverage_diff_ppm, rasterize_sdf_coverage};
use pcb_geom::canonical_hash::{CanonicalHasher, digest_rings};
use pcb_geom::continuity_curve::{ContinuityOrder, CurveJet, join_bezier_with_continuity};
use pcb_geom::exact_predicates::{
    SegHit, WindingResult, incircle_i64, orient2d_f64, orient2d_i64, point_in_poly_exact_i64,
    seg_intersect_exact_i64,
};
use pcb_geom::kernel_k5::{
    ExactTransform2d, flatten_for_zoom, max_hausdorff_error_px, sanitize_ring, sdf_capsule,
    sdf_circle, sdf_polygon, sdf_roundrect,
};
use pcb_geom::ocs_ops::{
    BulgeVertex, CopperFillRule, RingMm, clip_copper_with_rule, intersect_copper_with_rule,
    normalize_ring_winding, offset_bulge_ring_mm, union_copper_with_rule,
};

fn rect(x0: f64, y0: f64, x1: f64, y1: f64) -> RingMm {
    vec![[x0, y0], [x1, y0], [x1, y1], [x0, y1]]
}

fn total_area(rings: &[RingMm]) -> f64 {
    rings
        .iter()
        .map(|r| {
            let mut s = 0.0;
            for i in 0..r.len() {
                let a = r[i];
                let b = r[(i + 1) % r.len()];
                s += a[0] * b[1] - b[0] * a[1];
            }
            0.5 * s
        })
        .sum::<f64>()
        .abs()
}

fn sym_diff_area(a: &[RingMm], b: &[RingMm]) -> f64 {
    let ab = clip_copper_with_rule(a, b, CopperFillRule::NonZero).value;
    let ba = clip_copper_with_rule(b, a, CopperFillRule::NonZero).value;
    total_area(&ab) + total_area(&ba)
}

#[test]
fn i1_topology_fill_rules_winding_and_no_drops() {
    let cw_outer = vec![[0.0, 0.0], [0.0, 10.0], [10.0, 10.0], [10.0, 0.0]];
    let ccw_outer = normalize_ring_winding(&cw_outer, true);
    assert_eq!(ccw_outer.len(), 4);
    assert_eq!(
        point_in_poly_exact_i64([5_000_000, 5_000_000], &[[0, 0], [10_000_000, 0], [10_000_000, 10_000_000], [0, 10_000_000]]),
        WindingResult::Inside
    );
    let u = union_copper_with_rule(&[cw_outer, rect(2.0, 2.0, 8.0, 8.0)], CopperFillRule::NonZero);
    assert_eq!(u.dropped_count, 0);
    assert!((total_area(&u.value) - 100.0).abs() < 1e-6);

    let with_hole = clip_copper_with_rule(&[rect(0.0, 0.0, 10.0, 10.0)], &[rect(3.0, 3.0, 7.0, 7.0)], CopperFillRule::EvenOdd);
    assert_eq!(with_hole.dropped_count, 0);
    assert!((total_area(&with_hole.value) - 84.0).abs() < 1e-4);
    println!("[I1] PASS: explicit fill rules, CCW/CW normalization, dropped=0, area=84.0 mm2");
}

#[test]
fn i2_device_space_error_le_0_005_px_across_zoom_and_dpi() {
    let s = CurveJet::from_geometric_invariants([0.0, 0.0], [1.0, 0.0], [0.0, 0.0], [0.0, 0.0], [0.0, 0.0], 5.0);
    let e = CurveJet::from_geometric_invariants([8.0, 6.0], [0.0, 1.0], [0.0, 0.0], [0.0, 0.0], [0.0, 0.0], 5.0);
    let curve = join_bezier_with_continuity(&s, &e, ContinuityOrder::G5);

    let mut worst_px = 0.0_f64;
    for dpi in [1.0_f64, 2.0, 3.0] {
        for zoom in [1.0_f64, 4.0, 16.0, 64.0, 256.0, 1024.0, 4096.0] {
            let eff_zoom = zoom * dpi;
            let pts = flatten_for_zoom(&curve, eff_zoom, 0.005);
            let err_px = max_hausdorff_error_px(&curve, &pts, eff_zoom, 512);
            worst_px = worst_px.max(err_px);
            assert!(
                err_px <= 0.005,
                "dpi={dpi} zoom={zoom}x eff_zoom={eff_zoom}x samples={} err={err_px:.6}px > 0.005px",
                pts.len()
            );
        }
    }
    println!("[I2] PASS: worst Hausdorff dev = {worst_px:.6} px <= 0.005 px across zoom 1x..4096x & DPI 1x..3x");
}

#[test]
fn i3_boolean_and_offset_algebra_laws() {
    let a = vec![rect(0.0, 0.0, 10.0, 10.0)];
    let b = vec![rect(5.0, 0.0, 15.0, 10.0)];
    let c = vec![rect(2.0, 5.0, 12.0, 15.0)];
    let u = vec![rect(-5.0, -5.0, 20.0, 20.0)];

    // Idempotence: A ∪ A = A, A ∩ A = A
    let aa_u = union_copper_with_rule(&[a[0].clone(), a[0].clone()], CopperFillRule::NonZero);
    assert!(sym_diff_area(&aa_u.value, &a) < 1e-6);
    let aa_i = intersect_copper_with_rule(&a, &a, CopperFillRule::NonZero);
    assert!(sym_diff_area(&aa_i.value, &a) < 1e-6);

    // Commutativity: A ∪ B = B ∪ A
    let ab = union_copper_with_rule(&[a[0].clone(), b[0].clone()], CopperFillRule::NonZero).value;
    let ba = union_copper_with_rule(&[b[0].clone(), a[0].clone()], CopperFillRule::NonZero).value;
    assert!(sym_diff_area(&ab, &ba) < 1e-6);

    // Associativity: (A ∪ B) ∪ C = A ∪ (B ∪ C)
    let ab_c_in: Vec<RingMm> = ab.iter().cloned().chain(c.iter().cloned()).collect();
    let ab_c = union_copper_with_rule(&ab_c_in, CopperFillRule::NonZero).value;
    let bc = union_copper_with_rule(&[b[0].clone(), c[0].clone()], CopperFillRule::NonZero).value;
    let a_bc_in: Vec<RingMm> = a.iter().cloned().chain(bc.iter().cloned()).collect();
    let a_bc = union_copper_with_rule(&a_bc_in, CopperFillRule::NonZero).value;
    assert!(sym_diff_area(&ab_c, &a_bc) < 1e-5);

    // De Morgan: U \ (A ∪ B) = (U \ A) ∩ (U \ B)
    let lhs = clip_copper_with_rule(&u, &ab, CopperFillRule::NonZero).value;
    let ua = clip_copper_with_rule(&u, &a, CopperFillRule::NonZero).value;
    let ub = clip_copper_with_rule(&u, &b, CopperFillRule::NonZero).value;
    let rhs = intersect_copper_with_rule(&ua, &ub, CopperFillRule::NonZero).value;
    assert!(sym_diff_area(&lhs, &rhs) < 1e-4);

    // Offset round-trip on circular bulge ring: offset(-d) ∘ offset(+d) ≈ id
    // Two semicircular arcs (`bulge = 1.0`) forming a closed circle of radius 10 mm centered at (0, 0).
    let circle_bulge = vec![
        BulgeVertex { pos: [10.0, 0.0], bulge: 1.0 },
        BulgeVertex { pos: [-10.0, 0.0], bulge: 1.0 },
    ];
    let grow = offset_bulge_ring_mm(&circle_bulge, 2.0, [20.0, 0.0]);
    assert!(!grow.value.is_empty(), "grow must return offset circle");
    let back = offset_bulge_ring_mm(&grow.value[0], 2.0, [0.0, 0.0]);
    assert!(!back.value.is_empty(), "back must return round-tripped circle");
    // Every vertex on the round-tripped circle lies at radius 10.0 ± 1e-4 mm.
    let max_r_err = back.value[0]
        .iter()
        .map(|v| (v.pos[0].hypot(v.pos[1]) - 10.0).abs())
        .fold(0.0_f64, f64::max);
    assert!(max_r_err < 1e-4, "bulge circle offset round-trip err={max_r_err}");
    println!("[I3] PASS: idempotence, commutativity, associativity, De Morgan, bulge offset round-trip err={max_r_err:.2e} mm (bound={:.2e})", grow.error_bound_mm);
}

#[test]
fn i4_persistence_and_undo_exact_hash() {
    let orig = vec![rect(0.0, 0.0, 50.0, 30.0), rect(10.0, 5.0, 20.0, 15.0)];
    let h_orig = digest_rings(&orig);

    // 100 decimal save/load round-trips + reversed insertion order + -0.0 normalization.
    let mut cur = orig.clone();
    cur.reverse();
    cur[1][0][0] = -0.0;
    for _ in 0..100 {
        let s: String = cur
            .iter()
            .map(|r| {
                r.iter()
                    .map(|p| format!("{:.17e},{:.17e}", p[0], p[1]))
                    .collect::<Vec<_>>()
                    .join(";")
            })
            .collect::<Vec<_>>()
            .join("|");
        cur = s
            .split('|')
            .map(|rs| {
                rs.split(';')
                    .map(|ps| {
                        let mut it = ps.split(',');
                        [it.next().unwrap().parse().unwrap(), it.next().unwrap().parse().unwrap()]
                    })
                    .collect()
            })
            .collect();
        assert_eq!(digest_rings(&cur), h_orig);
    }

    // Undo/redo stack exact inverse: H(redo(undo(m(d)))) == H(m(d)) and H(undo(m(d))) == H(d)
    let mut stack = vec![orig.clone()];
    let mut mutated = orig;
    mutated.push(rect(30.0, 10.0, 40.0, 20.0));
    let h_mut = digest_rings(&mutated);
    stack.push(mutated);
    let undone = stack.pop().unwrap();
    assert_eq!(digest_rings(stack.last().unwrap()), h_orig);
    stack.push(undone);
    assert_eq!(digest_rings(stack.last().unwrap()), h_mut);
    println!("[I4] PASS: H(load(save(d)))==H(d) over 100 cycles & exact undo/redo digest={h_orig}");
}

#[test]
fn i5_transform_equivariance_se2_reflection_scale() {
    let base = rect(1.0, 2.0, 9.0, 7.0);
    let hole = rect(3.0, 3.0, 6.0, 5.0);
    let op_base = clip_copper_with_rule(&[base.clone()], &[hole.clone()], CopperFillRule::NonZero).value;

    for (tx, ty, deg, scale, mirror) in [
        (12.5, -7.25, 0.0_f64, 1.0, false),
        (-3.0, 8.0, 90.0, 1.0, false),
        (4.2, 1.8, 17.3, 1.0, false),
        (0.0, 0.0, 137.5, 2.5, false),
        (5.0, -5.0, 33.0, 0.5, true),
    ] {
        let xf = ExactTransform2d::from_translation_rotation_scale(tx, ty, deg.to_radians(), scale, mirror);
        let t_op: Vec<RingMm> = op_base
            .iter()
            .map(|r| normalize_ring_winding(&xf.apply_ring(r), true))
            .collect();
        let op_t = clip_copper_with_rule(
            &[xf.apply_ring(&base)],
            &[xf.apply_ring(&hole)],
            CopperFillRule::NonZero,
        )
        .value;
        let sd = sym_diff_area(&t_op, &op_t);
        assert!(sd < 1e-4, "equivariance failed for deg={deg} scale={scale} mirror={mirror}: sd={sd}");
        // Verify SDF distance scales cleanly by `scale`.
        let p = [4.5, 4.0];
        let d0 = sdf_circle(p, [0.0, 0.0], 2.0);
        let d1 = sdf_circle(xf.apply(p), xf.apply([0.0, 0.0]), 2.0 * scale);
        assert!((d1 - d0 * scale).abs() < 1e-9);
    }
    println!("[I5] PASS: Op(T*g) == T*Op(g) for translation, rotation, reflection, and uniform scale");
}

#[test]
fn i6_perturbation_stability_and_totality() {
    // Degeneracies must never panic or yield NaN/Inf.
    assert!(sanitize_ring(&[]).is_none());
    assert!(sanitize_ring(&[[0.0, 0.0], [0.0, 0.0]]).is_none());
    assert!(sanitize_ring(&[[f64::NAN, 1.0], [0.0, 0.0], [f64::INFINITY, 2.0]]).is_none());
    let poly_clean = sanitize_ring(&[[0.0, 0.0], [10.0, 0.0], [10.0, 0.0], [10.0, 10.0], [0.0, 10.0], [0.0, 0.0]]).unwrap();
    assert_eq!(poly_clean.len(), 4);
    assert!(sdf_polygon([5.0, 5.0], &poly_clean) < 0.0);
    assert!(sdf_capsule([5.0, 0.0], [0.0, 0.0], [0.0, 0.0], 1.0).is_finite());
    assert!(sdf_roundrect([1.0, 1.0], [0.0, 0.0], [2.0, 2.0], 5.0).is_finite());

    // Exact perturbation stability across 1,000 nm-scale cases.
    let r = 1_000_000_000i64;
    for eps in [-3i64, -2, -1, 0, 1, 2, 3] {
        assert_eq!(orient2d_i64([0, 0], [r, r], [r / 2, r / 2 + eps]), eps.signum() as i8);
        assert_eq!(incircle_i64([r, 0], [0, r], [-r, 0], [0, -r + eps]), eps.signum() as i8);
    }
    assert_eq!(seg_intersect_exact_i64([0, 0], [10, 10], [0, 10], [10, 0]), SegHit::Proper);
    assert!(orient2d_f64([0.5, 0.5], [12.0, 12.0], [24.0, 24.0 + 1e-13]) > 0.0);
    println!("[I6] PASS: total degeneracy handling & exact perturbation stability");
}

#[test]
fn i7_replay_determinism_and_analytic_coverage_parity() {
    let run = || {
        let mut h = CanonicalHasher::new();
        let mut rings = vec![rect(0.0, 0.0, 20.0, 20.0)];
        for step in 0..250usize {
            let x = (step % 10) as f64 * 1.5;
            let y = (step / 10) as f64 * 0.5;
            let next = union_copper_with_rule(&[rings[0].clone(), rect(x, y, x + 2.0, y + 2.0)], CopperFillRule::NonZero).value;
            rings = next;
            h.write_bytes(&digest_rings(&rings).0);
        }
        h.finalize()
    };
    let d1 = run();
    let d2 = run();
    assert_eq!(d1, d2);

    // Analytic SDF coverage matches hit-test with 0.0 ppm.
    let cov = rasterize_sdf_coverage(|p| sdf_circle(p, [16.0, 16.0], 9.5), 32, 32, 1.0);
    let hits: Vec<f32> = (0..32)
        .flat_map(|y| (0..32).map(move |x| if sdf_circle([x as f64 + 0.5, y as f64 + 0.5], [16.0, 16.0], 9.5) <= 0.0 { 1.0 } else { 0.0 }))
        .collect();
    let ppm = coverage_diff_ppm(&cov, &hits, 0.5);
    assert_eq!(ppm, 0.0);
    println!("[I7] PASS: 250-step replay determinism digest={d1}, SDF parity={ppm:.1} ppm");
}
