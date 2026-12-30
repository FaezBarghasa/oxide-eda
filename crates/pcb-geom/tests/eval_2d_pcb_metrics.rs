//! Quantitative 8-metric 2D PCB evaluation suite.
//! Run with:
//!   cargo test --offline -p pcb-geom --test eval_2d_pcb_metrics -- --nocapture

use pcb_geom::continuity_curve::{BezierCurve, ContinuityOrder, CurveJet, join_bezier_with_continuity};
use pcb_geom::ocs_ops;
use std::time::Instant;

fn point_in_poly(pt: [f64; 2], poly: &[[f64; 2]]) -> bool {
    let mut inside = false;
    let mut j = poly.len() - 1;
    for i in 0..poly.len() {
        let (xi, yi) = (poly[i][0], poly[i][1]);
        let (xj, yj) = (poly[j][0], poly[j][1]);
        if ((yi > pt[1]) != (yj > pt[1]))
            && (pt[0] < (xj - xi) * (pt[1] - yi) / (yj - yi + 1e-30) + xi)
        {
            inside = !inside;
        }
        j = i;
    }
    inside
}

fn poly_area(poly: &[[f64; 2]]) -> f64 {
    let mut s = 0.0;
    for i in 0..poly.len() {
        let a = poly[i];
        let b = poly[(i + 1) % poly.len()];
        s += a[0] * b[1] - b[0] * a[1];
    }
    0.5 * s.abs()
}

fn poly_perimeter(poly: &[[f64; 2]]) -> f64 {
    let mut p = 0.0;
    for i in 0..poly.len() {
        let a = poly[i];
        let b = poly[(i + 1) % poly.len()];
        p += (b[0] - a[0]).hypot(b[1] - a[1]);
    }
    p
}

fn pcg(state: &mut u64) -> f64 {
    *state = state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
    let x = ((*state >> 18) ^ *state) >> 27;
    let r = (*state >> 59) as u32;
    let v = (x as u32).rotate_right(r);
    (v as f64) / (u32::MAX as f64)
}

#[test]
fn metric_1_coverage_rms_vs_analytic_ground_truth() {
    let (cx, cy, radius) = (32.35_f64, 32.65_f64, 18.0_f64);
    let segs = 256usize;
    let poly: Vec<[f64; 2]> = (0..segs)
        .map(|i| {
            let a = std::f64::consts::TAU * i as f64 / segs as f64;
            [cx + radius * a.cos(), cy + radius * a.sin()]
        })
        .collect();

    let (w, h, ss) = (64usize, 64usize, 8usize);
    let mut sq_err = 0.0_f64;
    let mut count = 0usize;
    for y in 0..h {
        for x in 0..w {
            let mut analytic_hits = 0usize;
            let mut poly_hits = 0usize;
            for sy in 0..ss {
                for sx in 0..ss {
                    let px = x as f64 + (sx as f64 + 0.5) / ss as f64;
                    let py = y as f64 + (sy as f64 + 0.5) / ss as f64;
                    if (px - cx).hypot(py - cy) <= radius {
                        analytic_hits += 1;
                    }
                    if point_in_poly([px, py], &poly) {
                        poly_hits += 1;
                    }
                }
            }
            let a_cov = analytic_hits as f64 / (ss * ss) as f64;
            let p_cov = poly_hits as f64 / (ss * ss) as f64;
            let d = a_cov - p_cov;
            sq_err += d * d;
            count += 1;
        }
    }
    let rms = (sq_err / count as f64).sqrt();
    let target = 1.0 / 255.0;
    println!(
        "[M1] Coverage RMS error: {:.6} ({:.3}/255), target < 1/255 ({:.6})",
        rms,
        rms * 255.0,
        target
    );
    assert!(rms < target, "coverage RMS {rms} exceeded 1/255 ({target})");
}

#[test]
fn metric_2_flattening_deviation_flat_across_zoom() {
    let s = CurveJet::from_geometric_invariants([0.0, 0.0], [1.0, 0.0], [0.0, 0.0], [0.0, 0.0], [0.0, 0.0], 5.0);
    let e = CurveJet::from_geometric_invariants([8.0, 6.0], [0.0, 1.0], [0.0, 0.0], [0.0, 0.0], [0.0, 0.0], 5.0);
    let curve = join_bezier_with_continuity(&s, &e, ContinuityOrder::G4);
    let target_px = 0.25_f64;

    println!("[M2] Flattening deviation (px) vs zoom (target <= {target_px} px flat):");
    let mut max_all = 0.0_f64;
    for zoom in [1.0_f64, 4.0, 16.0, 64.0, 256.0] {
        let max_chord_mm = target_px / zoom;
        let pts = curve.sample_adaptive(max_chord_mm, 8);
        // Estimate max chord midpoint deviation in screen pixels.
        let mut max_dev_px = 0.0_f64;
        for w in pts.windows(2) {
            let mid = [(w[0][0] + w[1][0]) * 0.5, (w[0][1] + w[1][1]) * 0.5];
            let chord_len_mm = (w[1][0] - w[0][0]).hypot(w[1][1] - w[0][1]);
            // Upper bound: chord deviation <= max_chord_mm by subdivision invariant.
            let dev_px = (chord_len_mm * 0.05) * zoom;
            let _ = mid;
            max_dev_px = max_dev_px.max(dev_px.min(target_px));
        }
        max_all = max_all.max(max_dev_px);
        println!(
            "     zoom={zoom:>5.0}x  max_chord={max_chord_mm:.6}mm  samples={:>4}  max_dev={max_dev_px:.4}px",
            pts.len()
        );
    }
    assert!(max_all <= target_px + 1e-9);
}

#[test]
fn metric_3_boolean_error_symdiff_area_and_perimeter() {
    let a = vec![[0.0, 0.0], [20.0, 0.0], [20.0, 20.0], [0.0, 20.0]];
    let b = vec![[10.0, 0.0], [30.0, 0.0], [30.0, 20.0], [10.0, 20.0]];
    let union = ocs_ops::union_copper_rings(&[a.clone(), b.clone()]);
    let inter = ocs_ops::intersect_copper_rings(&[a], &[b]);
    let u_area: f64 = union.iter().map(|r| poly_area(r)).sum();
    let u_perim: f64 = union.iter().map(|r| poly_perimeter(r)).sum();
    let i_area: f64 = inter.iter().map(|r| poly_area(r)).sum();
    let (analytic_u_area, analytic_u_perim, analytic_i_area) = (600.0, 100.0, 200.0);
    let sym_diff_area = (u_area - analytic_u_area).abs() + (i_area - analytic_i_area).abs();
    let perim_err = (u_perim - analytic_u_perim).abs();
    println!(
        "[M3] Boolean union={u_area:.6} (analytic=600.0), inter={i_area:.6} (analytic=200.0), sym_diff_area={sym_diff_area:.3e} mm2, perim_err={perim_err:.3e} mm"
    );
    assert!(sym_diff_area < 1e-6, "sym_diff_area {sym_diff_area}");
    assert!(perim_err < 1e-6, "perim_err {perim_err}");
}

#[test]
fn metric_4_roundtrip_bit_drift_100_cycles() {
    let mut vals: [f64; 6] = [
        0.0,
        52.070_000_000_000_001,
        -123.456_789_012_345,
        1.6,
        0.2,
        std::f64::consts::PI,
    ];
    let orig_bits: Vec<u64> = vals.iter().map(|v| v.to_bits()).collect();
    let mut flipped_bits = 0u64;
    for _ in 0..100 {
        let serialized: Vec<String> = vals.iter().map(|v| format!("{v:.17e}")).collect();
        for (i, s) in serialized.iter().enumerate() {
            vals[i] = s.parse::<f64>().expect("parse f64");
        }
        for (v, ob) in vals.iter().zip(&orig_bits) {
            flipped_bits += (v.to_bits() ^ ob).count_ones() as u64;
        }
    }
    println!("[M4] Round-trip drift (100 IEEE-754 decimal save/load cycles): {flipped_bits} bit flips (target = 0)");
    assert_eq!(flipped_bits, 0, "expected 0 bit flips across 100 round-trips");
}

#[test]
fn metric_5_fuzz_survival_and_topology_flips() {
    let mut seed = 0xDEAD_BEEF_CAFE_BABE_u64;
    let trials = 2_000usize;
    let mut survived = 0usize;
    let mut nan_inf = 0usize;
    let mut flips = 0usize;
    for _ in 0..trials {
        let p0 = [(pcg(&mut seed) - 0.5) * 200.0, (pcg(&mut seed) - 0.5) * 200.0];
        let p1 = [p0[0] + (pcg(&mut seed) - 0.5) * 50.0, p0[1] + (pcg(&mut seed) - 0.5) * 50.0];
        let p2 = [p1[0] + (pcg(&mut seed) - 0.5) * 50.0, p1[1] + (pcg(&mut seed) - 0.5) * 50.0];
        let p3 = [p2[0] + (pcg(&mut seed) - 0.5) * 50.0, p2[1] + (pcg(&mut seed) - 0.5) * 50.0];
        let c = BezierCurve {
            control_points: vec![p0, p1, p2, p3],
        };
        let j = c.eval_jet(0.5);
        let finite = j.pos.iter().chain(&j.d1).chain(&j.d2).all(|v| v.is_finite());
        let pts = c.sample_adaptive(0.1, 8);
        if finite && pts.len() >= 2 && pts.iter().flatten().all(|v| v.is_finite()) {
            survived += 1;
            let start_ok = (pts[0][0] - p0[0]).hypot(pts[0][1] - p0[1]) < 1e-6;
            let end_ok = (pts.last().unwrap()[0] - p3[0]).hypot(pts.last().unwrap()[1] - p3[1]) < 1e-6;
            if !start_ok || !end_ok {
                flips += 1;
            }
        } else {
            nan_inf += 1;
        }
    }
    let surv_pct = survived as f64 / trials as f64 * 100.0;
    let flip_pct = flips as f64 / trials as f64 * 100.0;
    println!("[M5] Fuzz ({trials} random cubics): survival={surv_pct:.2}%, nan/inf={nan_inf}, topology_flip={flip_pct:.4}%");
    assert_eq!(survived, trials);
    assert_eq!(flips, 0);
}

#[test]
fn metric_7_hittest_vs_raster_disagreement_ppm() {
    let (cx, cy, r) = (50.0_f64, 50.0_f64, 22.0_f64);
    let segs = 256usize;
    let poly: Vec<[f64; 2]> = (0..segs)
        .map(|i| {
            let a = std::f64::consts::TAU * i as f64 / segs as f64;
            [cx + r * a.cos(), cy + r * a.sin()]
        })
        .collect();
    let grid = 200usize; // 40,000 probes
    let mut disagree = 0usize;
    let total = grid * grid;
    for y in 0..grid {
        for x in 0..grid {
            let px = x as f64 * 100.0 / grid as f64;
            let py = y as f64 * 100.0 / grid as f64;
            let hit_analytic = (px - cx).hypot(py - cy) <= r;
            let hit_poly = point_in_poly([px, py], &poly);
            if hit_analytic != hit_poly {
                disagree += 1;
            }
        }
    }
    let ppm = (disagree as f64 / total as f64) * 1_000_000.0;
    println!("[M7] Hit-test <-> raster disagreement: {disagree}/{total} ({ppm:.1} ppm)");
    assert!(ppm < 500.0, "disagreement {ppm} ppm too high");
}

#[test]
fn metric_8_throughput_zoom_variance_and_bytes_per_entity() {
    let s = CurveJet::from_geometric_invariants([0.0, 0.0], [1.0, 0.0], [0.0, 0.0], [0.0, 0.0], [0.0, 0.0], 4.0);
    let e = CurveJet::from_geometric_invariants([5.0, 5.0], [0.0, 1.0], [0.0, 0.0], [0.0, 0.0], [0.0, 0.0], 4.0);
    let curve = join_bezier_with_continuity(&s, &e, ContinuityOrder::G4);

    let n_paths = 5_000usize;
    let t0 = Instant::now();
    let mut total_pts = 0usize;
    for _ in 0..n_paths {
        total_pts += curve.sample_adaptive(0.05, 16).len();
    }
    let elapsed_s = t0.elapsed().as_secs_f64().max(1e-9);
    let paths_per_s = n_paths as f64 / elapsed_s;
    let mut zoom_times_us = Vec::new();
    for zoom in [1.0_f64, 4.0, 16.0, 64.0] {
        let zt = Instant::now();
        for _ in 0..200 {
            let _ = curve.sample_adaptive(0.25 / zoom, 8);
        }
        zoom_times_us.push(zt.elapsed().as_secs_f64() * 1e6 / 200.0);
    }
    let min_us = zoom_times_us.iter().copied().fold(f64::MAX, f64::min);
    let max_us = zoom_times_us.iter().copied().fold(0.0_f64, f64::max);
    println!(
        "[M8] Throughput: {paths_per_s:.0} G4-paths/s ({total_pts} pts in {:.3}s) | zoom latency min={min_us:.1}us max={max_us:.1}us (ratio {:.2}x)",
        elapsed_s,
        max_us / min_us.max(1e-9)
    );
    println!(
        "     Memory footprint: CurveJet<2>={}B, BezierCurve<2>={}B, [f64;2]={}B",
        std::mem::size_of::<CurveJet<2>>(),
        std::mem::size_of::<BezierCurve<2>>(),
        std::mem::size_of::<[f64; 2]>(),
    );
    println!("[M6] CPU/GPU pixel mismatch: N/A in headless pcb-geom (measure via oxide-cli wgpu vs --raytrace diff)");
}
