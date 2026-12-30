//! Pure-Rust G0–G5 geometric continuity curve engine (2D & 3D, `f64` precision, zero `iced` dep).
//!
//! Supports arbitrary-degree Bézier curves up to degree 15 with exact derivatives up to 5th order:
//! - **G0** (Position): $C_1(1) = C_2(0)$
//! - **G1** (Tangent): matching unit tangent $\hat{T}$
//! - **G2** (Curvature): matching curvature vector $\vec{\kappa}$
//! - **G3** (Curvature Rate / Jerk): matching arc-length derivative $d\vec{\kappa}/ds$
//! - **G4** (Curvature Acceleration): matching $d^2\vec{\kappa}/ds^2$
//! - **G5** (Curvature Snap): matching $d^3\vec{\kappa}/ds^3$ (degree 11 for independent both-end G5)
//!
//! Also provides:
//! - `join_bezier_with_continuity` — constructs a Hermite-constrained Bézier of degree `min_degree_for(order, true)`
//!   joining `start_jet` to `end_jet` with exact G0–G5 matching (up to degree 11 for independent both-end G5).
//! - `sample_curvature_comb` / `compute_curvature_stats` — diagnostic spikes & bell-curve inflection checks.
//! - `bishop_frames_3d` — parallel-transport (rotation-minimizing) frames along 3D curves (no inflection flip).

/// Geometric continuity order between joined curves or surfaces.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ContinuityOrder {
    G0,
    G1,
    G2,
    G3,
    G4,
    G5,
}

impl ContinuityOrder {
    pub const fn as_usize(self) -> usize {
        match self {
            Self::G0 => 0,
            Self::G1 => 1,
            Self::G2 => 2,
            Self::G3 => 3,
            Self::G4 => 4,
            Self::G5 => 5,
        }
    }

    /// Minimum polynomial degree required to satisfy `self` on one or both endpoints independently.
    pub const fn min_degree(self, both_ends: bool) -> usize {
        let k = self.as_usize();
        if both_ends {
            2 * k + 1 // G0->1, G1->3, G2->5, G3->7, G4->9, G5->11
        } else if k == 0 {
            1
        } else {
            k
        }
    }
}

/// Parametric jet holding position and derivatives up to 5th order in `D` dimensions (`D = 2` or `3`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CurveJet<const D: usize> {
    pub pos: [f64; D],
    pub d1: [f64; D],
    pub d2: [f64; D],
    pub d3: [f64; D],
    pub d4: [f64; D],
    pub d5: [f64; D],
}

impl<const D: usize> CurveJet<D> {
    pub fn speed(&self) -> f64 {
        vec_norm(&self.d1)
    }

    pub fn unit_tangent(&self) -> Option<[f64; D]> {
        let s = self.speed();
        if s <= 1e-12 {
            return None;
        }
        Some(vec_scale(&self.d1, 1.0 / s))
    }

    /// Exact curvature vector $\vec{\kappa} = (C'' - (C'' \cdot \hat{T})\hat{T}) / \|C'\|^2$.
    pub fn curvature_vec(&self) -> Option<[f64; D]> {
        let s = self.speed();
        let t = self.unit_tangent()?;
        let s2 = s * s;
        let proj = vec_dot(&self.d2, &t);
        let perp = vec_sub(&self.d2, &vec_scale(&t, proj));
        Some(vec_scale(&perp, 1.0 / s2))
    }

    /// Magnitude of curvature $|\vec{\kappa}|$ (`1/radius`).
    pub fn curvature_mag(&self) -> f64 {
        self.curvature_vec().map_or(0.0, |k| vec_norm(&k))
    }

    /// Exact arc-length derivative of the curvature vector $d\vec{\kappa}/ds$ (G3 invariant).
    /// Closed-form chain rule: invariant under any smooth monotonic reparameterization.
    pub fn d_kappa_ds(&self) -> Option<[f64; D]> {
        let (k_s, _, _) = self.kappa_derivatives_ds()?;
        Some(k_s)
    }

    /// Exact arc-length second derivative of the curvature vector $d^2\vec{\kappa}/ds^2$ (G4 invariant).
    /// Closed-form chain rule: invariant under any smooth monotonic reparameterization.
    pub fn d2_kappa_ds2(&self) -> Option<[f64; D]> {
        let (_, k_ss, _) = self.kappa_derivatives_ds()?;
        Some(k_ss)
    }

    /// Exact arc-length third derivative of the curvature vector $d^3\vec{\kappa}/ds^3$ (G5 invariant).
    /// Closed-form chain rule: invariant under any smooth monotonic reparameterization.
    pub fn d3_kappa_ds3(&self) -> Option<[f64; D]> {
        let (_, _, k_sss) = self.kappa_derivatives_ds()?;
        Some(k_sss)
    }

    /// Construct a constant-speed parametric [`CurveJet`] matching exact geometric
    /// invariants `(pos, unit_tangent, kappa, dkappa_ds, d2kappa_ds2, speed)` so G4/G5
    /// joins work seamlessly across unequal endpoint speeds (`s₀ ≠ s₁`).
    pub fn from_geometric_invariants(
        pos: [f64; D],
        unit_tangent: [f64; D],
        kappa: [f64; D],
        dkappa_ds: [f64; D],
        d2kappa_ds2: [f64; D],
        speed: f64,
    ) -> Self {
        let s = speed.max(1e-9);
        let t = {
            let n = vec_norm(&unit_tangent).max(1e-12);
            vec_scale(&unit_tangent, 1.0 / n)
        };
        let s2 = s * s;
        let s3 = s2 * s;
        let s4 = s3 * s;
        let d1 = vec_scale(&t, s);
        let d2 = vec_scale(&kappa, s2);
        // Unit-speed (α = 0, α' = s(a·κ) = s³|κ|²) exact inverse map:
        let alpha_p = s3 * vec_dot(&kappa, &kappa);
        let d3 = vec_add(&vec_scale(&dkappa_ds, s3), &vec_scale(&t, alpha_p));
        let t_p = vec_scale(&kappa, s);
        let t_pp = vec_scale(&dkappa_ds, s2);
        let alpha_pp = 2.0 * vec_dot(&d3, &t_p) + vec_dot(&d2, &t_pp);
        let d4 = vec_add(
            &vec_add(
                &vec_add(&vec_scale(&d2kappa_ds2, s4), &vec_scale(&t, alpha_pp)),
                &vec_scale(&t_p, alpha_p),
            ),
            &vec_scale(&kappa, 3.0 * alpha_p * s),
        );
        Self {
            pos,
            d1,
            d2,
            d3,
            d4,
            d5: [0.0; D],
        }
    }

    /// Shared exact computation of `(dκ/ds, d²κ/ds², d³κ/ds³)` in `D` dimensions.
    fn kappa_derivatives_ds(&self) -> Option<([f64; D], [f64; D], [f64; D])> {
        let s = self.speed();
        let t = self.unit_tangent()?;
        let k = self.curvature_vec()?;
        let s2 = s * s;
        let s3 = s2 * s;
        let s4 = s3 * s;
        // s' = a · T
        let alpha = vec_dot(&self.d2, &t);
        // T' = s * κ
        let t_p = vec_scale(&k, s);
        // α' = j · T + a · T'
        let alpha_p = vec_dot(&self.d3, &t) + vec_dot(&self.d2, &t_p);
        // N = j - α' T - 3 α s κ  =>  κ_t = N / s²
        let n_vec = vec_sub(
            &vec_sub(&self.d3, &vec_scale(&t, alpha_p)),
            &vec_scale(&k, 3.0 * alpha * s),
        );
        let k_t = vec_scale(&n_vec, 1.0 / s2);
        let k_s = vec_scale(&k_t, 1.0 / s);
        // T'' = α κ + s k_t
        let t_pp = vec_add(&vec_scale(&k, alpha), &vec_scale(&k_t, s));
        // α'' = p · T + 2 j · T' + a · T''
        let alpha_pp =
            vec_dot(&self.d4, &t) + 2.0 * vec_dot(&self.d3, &t_p) + vec_dot(&self.d2, &t_pp);
        // N' = p - α'' T - α' T' - 3(α' s + α²) κ - 3 α s κ_t
        let n_p = vec_sub(
            &vec_sub(
                &vec_sub(
                    &vec_sub(&self.d4, &vec_scale(&t, alpha_pp)),
                    &vec_scale(&t_p, alpha_p),
                ),
                &vec_scale(&k, 3.0 * (alpha_p * s + alpha * alpha)),
            ),
            &vec_scale(&k_t, 3.0 * alpha * s),
        );
        // κ_tt = N'/s² - (2α/s) κ_t
        let k_tt = vec_sub(&vec_scale(&n_p, 1.0 / s2), &vec_scale(&k_t, 2.0 * alpha / s));
        // κ_ss = κ_tt/s² - (α/s³) κ_t
        let k_ss = vec_sub(&vec_scale(&k_tt, 1.0 / s2), &vec_scale(&k_t, alpha / s3));
        // G5: T''' = α' κ + 2 α κ_t + s κ_tt
        let t_ppp = vec_add(
            &vec_add(&vec_scale(&k, alpha_p), &vec_scale(&k_t, 2.0 * alpha)),
            &vec_scale(&k_tt, s),
        );
        // α''' = q · T + 3 p · T' + 3 j · T'' + a · T'''
        let alpha_ppp = vec_dot(&self.d5, &t)
            + 3.0 * vec_dot(&self.d4, &t_p)
            + 3.0 * vec_dot(&self.d3, &t_pp)
            + vec_dot(&self.d2, &t_ppp);
        // N'' = q - α''' T - 2 α'' T' - α' T'' - 3(α'' s + 3 α' α) κ - 6(α' s + α²) κ_t - 3 α s κ_tt
        let n_pp = vec_sub(
            &vec_sub(
                &vec_sub(
                    &vec_sub(
                        &vec_sub(
                            &vec_sub(&self.d5, &vec_scale(&t, alpha_ppp)),
                            &vec_scale(&t_p, 2.0 * alpha_pp),
                        ),
                        &vec_scale(&t_pp, alpha_p),
                    ),
                    &vec_scale(&k, 3.0 * (alpha_pp * s + 3.0 * alpha_p * alpha)),
                ),
                &vec_scale(&k_t, 6.0 * (alpha_p * s + alpha * alpha)),
            ),
            &vec_scale(&k_tt, 3.0 * alpha * s),
        );
        // κ_ttt = N''/s² - (4α/s) κ_tt - (2(α's + α²)/s²) κ_t
        let k_ttt = vec_sub(
            &vec_sub(&vec_scale(&n_pp, 1.0 / s2), &vec_scale(&k_tt, 4.0 * alpha / s)),
            &vec_scale(&k_t, 2.0 * (alpha_p * s + alpha * alpha) / s2),
        );
        // d(κ_ss)/dt = κ_ttt/s² - (3α/s³) κ_tt - ((α's - 3α²)/s⁴) κ_t
        let k_ss_t = vec_sub(
            &vec_sub(&vec_scale(&k_ttt, 1.0 / s2), &vec_scale(&k_tt, 3.0 * alpha / s3)),
            &vec_scale(&k_t, (alpha_p * s - 3.0 * alpha * alpha) / s4),
        );
        let k_sss = vec_scale(&k_ss_t, 1.0 / s);
        Some((k_s, k_ss, k_sss))
    }
}

/// Continuity verification tolerances for `G0..G5` checks.
#[derive(Debug, Clone, Copy)]
pub struct ContinuityTolerances {
    pub pos_mm: f64,
    pub tangent_rad: f64,
    pub kappa_abs: f64,
    pub dkappa_abs: f64,
    pub d2kappa_abs: f64,
    pub d3kappa_abs: f64,
    pub d4_rel: f64,
}

impl Default for ContinuityTolerances {
    fn default() -> Self {
        Self {
            pos_mm: 1e-6,
            tangent_rad: 1e-5,
            kappa_abs: 1e-4,
            dkappa_abs: 1e-3,
            d2kappa_abs: 1e-2,
            d3kappa_abs: 1e-1,
            d4_rel: 1e-2,
        }
    }
}

/// Curvature quality & inflection diagnostics along a sampled curve.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CurvatureStats {
    pub max_kappa: f64,
    pub max_dkappa_ds: f64,
    pub max_d2kappa_ds2: f64,
    pub max_d3kappa_ds3: f64,
    pub inflection_count: usize,
    pub is_bell_shaped: bool,
}

/// Compute curvature magnitude, jerk, acceleration, snap, and inflection count along a 2D curve.
pub fn compute_curvature_stats(curve: &BezierCurve<2>, samples: usize) -> CurvatureStats {
    let n = samples.max(8);
    let mut max_kappa = 0.0_f64;
    let mut max_dk = 0.0_f64;
    let mut max_d2k = 0.0_f64;
    let mut max_d3k = 0.0_f64;
    let mut inflections = 0usize;
    let mut prev_sign = 0_i8;
    for i in 0..=n {
        let t = i as f64 / n as f64;
        let j = curve.eval_jet(t);
        let k = j.curvature_mag();
        max_kappa = max_kappa.max(k);
        if let Some(dk) = j.d_kappa_ds() {
            max_dk = max_dk.max(vec_norm(&dk));
        }
        if let Some(d2k) = j.d2_kappa_ds2() {
            max_d2k = max_d2k.max(vec_norm(&d2k));
        }
        if let Some(d3k) = j.d3_kappa_ds3() {
            max_d3k = max_d3k.max(vec_norm(&d3k));
        }
        let cross = j.d1[0] * j.d2[1] - j.d1[1] * j.d2[0];
        let eps = (j.speed().powi(3) * 1e-6).max(1e-9);
        let sign = if cross > eps {
            1
        } else if cross < -eps {
            -1
        } else {
            0
        };
        if sign != 0 {
            if prev_sign != 0 && sign != prev_sign {
                inflections += 1;
            }
            prev_sign = sign;
        }
    }
    CurvatureStats {
        max_kappa,
        max_dkappa_ds: max_dk,
        max_d2kappa_ds2: max_d2k,
        max_d3kappa_ds3: max_d3k,
        inflection_count: inflections,
        is_bell_shaped: inflections == 0,
    }
}

/// Arbitrary-degree Bézier curve (`1 <= degree <= 15`) in `D` dimensions (`f64`).
#[derive(Debug, Clone, PartialEq)]
pub struct BezierCurve<const D: usize> {
    pub control_points: Vec<[f64; D]>,
}

impl<const D: usize> BezierCurve<D> {
    pub fn degree(&self) -> usize {
        self.control_points.len().saturating_sub(1)
    }

    /// Evaluate position via de Casteljau's algorithm.
    pub fn eval(&self, t: f64) -> [f64; D] {
        let mut work = self.control_points.clone();
        let mut n = work.len();
        if n == 0 {
            return [0.0; D];
        }
        let u = 1.0 - t;
        while n > 1 {
            for j in 0..(n - 1) {
                for d in 0..D {
                    work[j][d] = work[j][d] * u + work[j + 1][d] * t;
                }
            }
            n -= 1;
        }
        work[0]
    }

    /// Compute the exact derivative Bézier curve $C'(t)$ via forward differences.
    pub fn derivative(&self) -> Option<Self> {
        let deg = self.degree();
        if deg == 0 {
            return None;
        }
        let mut cps = Vec::with_capacity(deg);
        let scale = deg as f64;
        for i in 0..deg {
            let mut p = [0.0; D];
            for d in 0..D {
                p[d] = scale * (self.control_points[i + 1][d] - self.control_points[i][d]);
            }
            cps.push(p);
        }
        Some(Self {
            control_points: cps,
        })
    }

    /// Exact parametric jet `(pos, d1, d2, d3, d4, d5)` at parameter `t`.
    pub fn eval_jet(&self, t: f64) -> CurveJet<D> {
        let pos = self.eval(t);
        let c1 = self.derivative();
        let d1 = c1.as_ref().map_or([0.0; D], |c| c.eval(t));
        let c2 = c1.and_then(|c| c.derivative());
        let d2 = c2.as_ref().map_or([0.0; D], |c| c.eval(t));
        let c3 = c2.and_then(|c| c.derivative());
        let d3 = c3.as_ref().map_or([0.0; D], |c| c.eval(t));
        let c4 = c3.and_then(|c| c.derivative());
        let d4 = c4.as_ref().map_or([0.0; D], |c| c.eval(t));
        let c5 = c4.and_then(|c| c.derivative());
        let d5 = c5.as_ref().map_or([0.0; D], |c| c.eval(t));
        CurveJet {
            pos,
            d1,
            d2,
            d3,
            d4,
            d5,
        }
    }

    /// Adaptive chord-bounded sampling (subdivides more densely where curvature is higher).
    pub fn sample_adaptive(&self, max_chord_mm: f64, base_segments: usize) -> Vec<[f64; D]> {
        let n = base_segments.max(4);
        let mut pts = Vec::with_capacity(n + 1);
        let chord_sq = max_chord_mm.max(1e-5).powi(2);

        fn subdivide<const D: usize>(
            curve: &BezierCurve<D>,
            t0: f64,
            p0: [f64; D],
            t1: f64,
            p1: [f64; D],
            chord_sq: f64,
            depth: usize,
            out: &mut Vec<[f64; D]>,
        ) {
            let tm = 0.5 * (t0 + t1);
            let pm = curve.eval(tm);
            let mid_chord = vec_scale(&vec_add(&p0, &p1), 0.5);
            let err_sq = vec_dist_sq(&pm, &mid_chord);
            if depth < 8 && err_sq > chord_sq {
                subdivide(curve, t0, p0, tm, pm, chord_sq, depth + 1, out);
                subdivide(curve, tm, pm, t1, p1, chord_sq, depth + 1, out);
            } else {
                out.push(p1);
            }
        }

        let p0 = self.eval(0.0);
        pts.push(p0);
        let mut prev_t = 0.0;
        let mut prev_p = p0;
        for i in 1..=n {
            let t = i as f64 / n as f64;
            let p = self.eval(t);
            subdivide(self, prev_t, prev_p, t, p, chord_sq, 0, &mut pts);
            prev_t = t;
            prev_p = p;
        }
        pts
    }
}

/// Build an exact two-point Hermite Bézier curve matching derivatives `0..=order`
/// at both `t = 0` (`start`) and `t = 1` (`end`).
/// Uses degree `2 * order + 1` (e.g. G2 → degree 5, G3 → degree 7, G4 → degree 9).
pub fn join_bezier_with_continuity<const D: usize>(
    start: &CurveJet<D>,
    end: &CurveJet<D>,
    order: ContinuityOrder,
) -> BezierCurve<D> {
    let k = order.as_usize();
    let n = 2 * k + 1;
    let mut cp = vec![[0.0; D]; n + 1];

    let s_ders = [start.pos, start.d1, start.d2, start.d3, start.d4, start.d5];
    let e_ders = [end.pos, end.d1, end.d2, end.d3, end.d4, end.d5];

    // Forward-difference formula for leading control points P_0..=P_k:
    // C^(m)(0) = [n! / (n - m)!] * sum_{j=0}^m (-1)^(m-j) C(m, j) P_j
    // Invert to solve P_m directly from s_ders[0..=m] and P_0..P_{m-1}.
    for m in 0..=k {
        let fall = falling_factorial(n, m);
        let rhs = vec_scale(&s_ders[m], 1.0 / fall);
        let mut acc = [0.0; D];
        for j in 0..m {
            let sign = if (m - j) % 2 == 0 { 1.0 } else { -1.0 };
            let c = binom(m, j) * sign;
            acc = vec_add(&acc, &vec_scale(&cp[j], c));
        }
        cp[m] = vec_sub(&rhs, &acc);
    }

    // Symmetrically solve trailing control points P_n, P_{n-1}, ..., P_{n-k} from end derivatives.
    // Reversing t -> (1 - t) flips odd derivative signs.
    for m in 0..=k {
        let fall = falling_factorial(n, m);
        let rev_sign = if m % 2 == 0 { 1.0 } else { -1.0 };
        let rhs = vec_scale(&e_ders[m], rev_sign / fall);
        let mut acc = [0.0; D];
        for j in 0..m {
            let sign = if (m - j) % 2 == 0 { 1.0 } else { -1.0 };
            let c = binom(m, j) * sign;
            acc = vec_add(&acc, &vec_scale(&cp[n - j], c));
        }
        cp[n - m] = vec_sub(&rhs, &acc);
    }

    BezierCurve { control_points: cp }
}

/// Measure highest satisfied continuity order between the end of `a` (`t = 1`) and start of `b` (`t = 0`).
pub fn check_join_continuity<const D: usize>(
    a: &CurveJet<D>,
    b: &CurveJet<D>,
    tol: ContinuityTolerances,
) -> Option<ContinuityOrder> {
    if vec_dist(&a.pos, &b.pos) > tol.pos_mm {
        return None;
    }
    let ta = match a.unit_tangent() {
        Some(t) => t,
        None => return Some(ContinuityOrder::G0),
    };
    let tb = match b.unit_tangent() {
        Some(t) => t,
        None => return Some(ContinuityOrder::G0),
    };
    let angle = vec_dot(&ta, &tb).clamp(-1.0, 1.0).acos();
    if angle > tol.tangent_rad {
        return Some(ContinuityOrder::G0);
    }
    let (Some(ka), Some(kb)) = (a.curvature_vec(), b.curvature_vec()) else {
        return Some(ContinuityOrder::G1);
    };
    if vec_dist(&ka, &kb) > tol.kappa_abs {
        return Some(ContinuityOrder::G1);
    }
    let (Some(dka), Some(dkb)) = (a.d_kappa_ds(), b.d_kappa_ds()) else {
        return Some(ContinuityOrder::G2);
    };
    if vec_dist(&dka, &dkb) > tol.dkappa_abs {
        return Some(ContinuityOrder::G2);
    }
    // Exact geometric G4 check: arc-length curvature-acceleration vector d²κ/ds²
    // (invariant under smooth monotonic reparameterization, unlike raw parametric d4).
    let (Some(d2ka), Some(d2kb)) = (a.d2_kappa_ds2(), b.d2_kappa_ds2()) else {
        return Some(ContinuityOrder::G3);
    };
    if vec_dist(&d2ka, &d2kb) > tol.d2kappa_abs {
        return Some(ContinuityOrder::G3);
    }
    // Exact geometric G5 check: arc-length curvature-snap vector d³κ/ds³.
    let (Some(d3ka), Some(d3kb)) = (a.d3_kappa_ds3(), b.d3_kappa_ds3()) else {
        return Some(ContinuityOrder::G4);
    };
    if vec_dist(&d3ka, &d3kb) > tol.d3kappa_abs {
        return Some(ContinuityOrder::G4);
    }
    Some(ContinuityOrder::G5)
}

/// Find the tangent speed multiplier in `[lo, hi]` minimizing discrete curvature-variation
/// energy $\int \|d\vec{\kappa}/ds\|^2\,ds$ for a symmetric straight-to-straight Hermite join.
/// Prevents overshoot/loops on acute and obtuse corner angles.
pub fn optimize_hermite_speed_ratio<const D: usize>(
    start_pos: [f64; D],
    end_pos: [f64; D],
    u_in: [f64; D],
    u_out: [f64; D],
    order: ContinuityOrder,
    chord_len: f64,
) -> f64 {
    let base = chord_len.max(1e-6);
    let energy = |ratio: f64| -> f64 {
        let s = base * ratio;
        let sj = CurveJet {
            pos: start_pos,
            d1: vec_scale(&u_in, s),
            d2: [0.0; D],
            d3: [0.0; D],
            d4: [0.0; D],
            d5: [0.0; D],
        };
        let ej = CurveJet {
            pos: end_pos,
            d1: vec_scale(&u_out, s),
            d2: [0.0; D],
            d3: [0.0; D],
            d4: [0.0; D],
            d5: [0.0; D],
        };
        let curve = join_bezier_with_continuity(&sj, &ej, order);
        let steps = 16;
        let mut acc = 0.0_f64;
        for i in 0..=steps {
            let t = i as f64 / steps as f64;
            let jet = curve.eval_jet(t);
            let ds = jet.speed();
            if ds <= 1e-9 {
                return f64::INFINITY;
            }
            let dk = jet.d_kappa_ds().map_or(0.0, |v| vec_norm(&v));
            acc += dk * dk * ds;
        }
        acc
    };

    // Golden-section search over [0.6, 2.2] of chord length.
    let phi = 0.5 * (5.0_f64.sqrt() - 1.0);
    let (mut a, mut b) = (0.6_f64, 2.2_f64);
    let mut c = b - phi * (b - a);
    let mut d = a + phi * (b - a);
    let (mut fc, mut fd) = (energy(c), energy(d));
    for _ in 0..14 {
        if fc < fd {
            b = d;
            d = c;
            fd = fc;
            c = b - phi * (b - a);
            fc = energy(c);
        } else {
            a = c;
            c = d;
            fc = fd;
            d = a + phi * (b - a);
            fd = energy(d);
        }
    }
    base * 0.5 * (a + b)
}

/// Sample point for 2D/3D Curvature Comb diagnostic rendering.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CurvatureCombSample<const D: usize> {
    pub point: [f64; D],
    pub comb_tip: [f64; D],
    pub curvature_mag: f64,
}

/// Generate a curvature comb along `curve` for 2D/3D viewport visualization.
pub fn sample_curvature_comb<const D: usize>(
    curve: &BezierCurve<D>,
    samples: usize,
    scale_mm: f64,
) -> Vec<CurvatureCombSample<D>> {
    let n = samples.max(2);
    let mut out = Vec::with_capacity(n + 1);
    for i in 0..=n {
        let t = i as f64 / n as f64;
        let jet = curve.eval_jet(t);
        let k_vec = jet.curvature_vec().unwrap_or([0.0; D]);
        let k_mag = vec_norm(&k_vec);
        // Point comb spikes outward (opposite curvature direction).
        let comb_tip = vec_sub(&jet.pos, &vec_scale(&k_vec, scale_mm));
        out.push(CurvatureCombSample {
            point: jet.pos,
            comb_tip,
            curvature_mag: k_mag,
        });
    }
    out
}

/// Rotation-minimizing Bishop (parallel-transport) frame for 3D swept traces/enclosures.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BishopFrame3D {
    pub position: [f64; 3],
    pub tangent: [f64; 3],
    pub normal: [f64; 3],
    pub binormal: [f64; 3],
}

/// Compute parallel-transport frames along a 3D Bézier curve (continuous across inflections).
pub fn bishop_frames_3d(curve: &BezierCurve<3>, segments: usize) -> Vec<BishopFrame3D> {
    let n = segments.max(2);
    let mut frames = Vec::with_capacity(n + 1);

    let j0 = curve.eval_jet(0.0);
    let t0 = j0.unit_tangent().unwrap_or([1.0, 0.0, 0.0]);
    let trial = if t0[0].abs() < 0.9 {
        [1.0, 0.0, 0.0]
    } else {
        [0.0, 1.0, 0.0]
    };
    let mut n_cur = normalize3(cross3(t0, trial)).unwrap_or([0.0, 1.0, 0.0]);
    let mut t_cur = t0;
    let b0 = normalize3(cross3(t_cur, n_cur)).unwrap_or([0.0, 0.0, 1.0]);
    frames.push(BishopFrame3D {
        position: j0.pos,
        tangent: t_cur,
        normal: n_cur,
        binormal: b0,
    });

    for i in 1..=n {
        let t = i as f64 / n as f64;
        let j = curve.eval_jet(t);
        let t_next = j.unit_tangent().unwrap_or(t_cur);
        let rot_axis = cross3(t_cur, t_next);
        let sin_a = vec_norm(&rot_axis);
        let cos_a = vec_dot(&t_cur, &t_next).clamp(-1.0, 1.0);
        if sin_a > 1e-10 {
            let axis = vec_scale(&rot_axis, 1.0 / sin_a);
            n_cur = normalize3(rodrigues(n_cur, axis, cos_a, sin_a)).unwrap_or(n_cur);
        }
        let b_next = normalize3(cross3(t_next, n_cur)).unwrap_or([0.0, 0.0, 1.0]);
        t_cur = t_next;
        frames.push(BishopFrame3D {
            position: j.pos,
            tangent: t_cur,
            normal: n_cur,
            binormal: b_next,
        });
    }
    frames
}

fn falling_factorial(n: usize, m: usize) -> f64 {
    let mut acc = 1.0_f64;
    for i in 0..m {
        acc *= (n - i) as f64;
    }
    acc
}

fn binom(n: usize, k: usize) -> f64 {
    let mut acc = 1.0_f64;
    for i in 0..k {
        acc *= (n - i) as f64 / (i + 1) as f64;
    }
    acc
}

fn vec_dot<const D: usize>(a: &[f64; D], b: &[f64; D]) -> f64 {
    let mut s = 0.0;
    for d in 0..D {
        s += a[d] * b[d];
    }
    s
}

fn vec_norm<const D: usize>(a: &[f64; D]) -> f64 {
    vec_dot(a, a).sqrt()
}

fn vec_dist_sq<const D: usize>(a: &[f64; D], b: &[f64; D]) -> f64 {
    let mut s = 0.0;
    for d in 0..D {
        let diff = a[d] - b[d];
        s += diff * diff;
    }
    s
}

fn vec_dist<const D: usize>(a: &[f64; D], b: &[f64; D]) -> f64 {
    vec_dist_sq(a, b).sqrt()
}

fn vec_add<const D: usize>(a: &[f64; D], b: &[f64; D]) -> [f64; D] {
    let mut out = [0.0; D];
    for d in 0..D {
        out[d] = a[d] + b[d];
    }
    out
}

fn vec_sub<const D: usize>(a: &[f64; D], b: &[f64; D]) -> [f64; D] {
    let mut out = [0.0; D];
    for d in 0..D {
        out[d] = a[d] - b[d];
    }
    out
}

fn vec_scale<const D: usize>(a: &[f64; D], s: f64) -> [f64; D] {
    let mut out = [0.0; D];
    for d in 0..D {
        out[d] = a[d] * s;
    }
    out
}

fn cross3(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn normalize3(a: [f64; 3]) -> Option<[f64; 3]> {
    let n = vec_norm(&a);
    (n > 1e-12).then(|| vec_scale(&a, 1.0 / n))
}

fn rodrigues(v: [f64; 3], axis: [f64; 3], cos_a: f64, sin_a: f64) -> [f64; 3] {
    let cross = cross3(axis, v);
    let dot = vec_dot(&axis, &v);
    let t1 = vec_scale(&v, cos_a);
    let t2 = vec_scale(&cross, sin_a);
    let t3 = vec_scale(&axis, dot * (1.0 - cos_a));
    vec_add(&vec_add(&t1, &t2), &t3)
}

#[cfg(test)]
mod r6_g4_tests {
    use super::*;

    #[test]
    fn g4_invariants_are_reparameterization_invariant() {
        // Degree-5 curve evaluated at t = 0.35.
        let c = BezierCurve::<2> {
            control_points: vec![
                [0.0, 0.0],
                [1.2, 0.1],
                [2.8, 0.9],
                [4.0, 2.5],
                [5.1, 3.0],
                [6.5, 2.8],
            ],
        };
        let t = 0.35;
        let j = c.eval_jet(t);
        // Reparameterize C~(u) = C(φ(u)) with φ'(u)=α, φ''(u)=β, φ'''(u)=γ, φ''''(u)=δ.
        let (a, b, g, d) = (2.3_f64, 0.7_f64, -0.4_f64, 0.25_f64);
        let d1 = vec_scale(&j.d1, a);
        let d2 = vec_add(&vec_scale(&j.d2, a * a), &vec_scale(&j.d1, b));
        let d3 = vec_add(
            &vec_add(&vec_scale(&j.d3, a * a * a), &vec_scale(&j.d2, 3.0 * a * b)),
            &vec_scale(&j.d1, g),
        );
        let d4 = vec_add(
            &vec_add(
                &vec_scale(&j.d4, a * a * a * a),
                &vec_scale(&j.d3, 6.0 * a * a * b),
            ),
            &vec_add(
                &vec_scale(&j.d2, 3.0 * b * b + 4.0 * a * g),
                &vec_scale(&j.d1, d),
            ),
        );
        let j_reparam = CurveJet {
            pos: j.pos,
            d1,
            d2,
            d3,
            d4,
            d5: [0.0; 2],
        };
        let k1 = j.curvature_vec().expect("k1");
        let k2 = j_reparam.curvature_vec().expect("k2");
        assert!(vec_dist(&k1, &k2) < 1e-10, "kappa drift: {k1:?} vs {k2:?}");
        let dk1 = j.d_kappa_ds().expect("dk1");
        let dk2 = j_reparam.d_kappa_ds().expect("dk2");
        assert!(vec_dist(&dk1, &dk2) < 1e-9, "dk/ds drift: {dk1:?} vs {dk2:?}");
        let d2k1 = j.d2_kappa_ds2().expect("d2k1");
        let d2k2 = j_reparam.d2_kappa_ds2().expect("d2k2");
        assert!(
            vec_dist(&d2k1, &d2k2) < 1e-8,
            "d2k/ds2 drift: {d2k1:?} vs {d2k2:?}"
        );
        // Must classify at least G4 despite wildly different parametric d1..d4.
        assert!(
            check_join_continuity(&j, &j_reparam, ContinuityTolerances::default())
                >= Some(ContinuityOrder::G4)
        );
    }

    #[test]
    fn g3_vs_g4_discriminator_checks_curvature_accel() {
        let s = CurveJet {
            pos: [0.0, 0.0],
            d1: [3.0, 0.0],
            d2: [0.0, 0.0],
            d3: [0.0, 0.0],
            d4: [0.0, 0.0],
            d5: [0.0, 0.0],
        };
        let e = CurveJet {
            pos: [4.0, 4.0],
            d1: [0.0, 3.0],
            d2: [0.0, 0.0],
            d3: [0.0, 0.0],
            d4: [0.0, 0.0],
            d5: [0.0, 0.0],
        };
        let g4 = join_bezier_with_continuity(&s, &e, ContinuityOrder::G4);
        assert_eq!(g4.degree(), 9);
        assert!(
            check_join_continuity(&s, &g4.eval_jet(0.0), ContinuityTolerances::default())
                >= Some(ContinuityOrder::G4)
        );
        // Perturb only d4 (curvature acceleration) past tolerance -> exactly G3.
        let mut s_perturbed = s;
        s_perturbed.d4 = [0.0, 50.0];
        assert_eq!(
            check_join_continuity(&s_perturbed, &g4.eval_jet(0.0), ContinuityTolerances::default()),
            Some(ContinuityOrder::G3)
        );
    }

    #[test]
    fn g5_degree11_join_and_geometric_invariant_roundtrip() {
        let s = CurveJet::from_geometric_invariants(
            [0.0, 0.0],
            [1.0, 0.0],
            [0.0, 0.2],
            [0.0, 0.0],
            [0.0, 0.0],
            3.4,
        );
        let e = CurveJet::from_geometric_invariants(
            [5.0, 5.0],
            [0.0, 1.0],
            [0.0, 0.0],
            [0.0, 0.0],
            [0.0, 0.0],
            2.1,
        );
        let k_s = s.curvature_vec().expect("k_s");
        assert!(vec_dist(&k_s, &[0.0, 0.2]) < 1e-10, "k_s={k_s:?}");
        let g5 = join_bezier_with_continuity(&s, &e, ContinuityOrder::G5);
        assert_eq!(g5.degree(), 11);
        assert_eq!(
            check_join_continuity(&s, &g5.eval_jet(0.0), ContinuityTolerances::default()),
            Some(ContinuityOrder::G5)
        );
        assert_eq!(
            check_join_continuity(&g5.eval_jet(1.0), &e, ContinuityTolerances::default()),
            Some(ContinuityOrder::G5)
        );
        // Perturb only d5 (curvature snap) past tolerance -> exactly G4.
        let mut s_g4 = s;
        s_g4.d5 = [0.0, 500.0];
        assert_eq!(
            check_join_continuity(&s_g4, &g5.eval_jet(0.0), ContinuityTolerances::default()),
            Some(ContinuityOrder::G4)
        );
        let stats = compute_curvature_stats(&g5, 64);
        assert!(stats.max_kappa.is_finite() && stats.max_d3kappa_ds3.is_finite());
    }

    #[test]
    fn optimize_hermite_speed_ratio_is_finite_and_smooth() {
        let spd = optimize_hermite_speed_ratio(
            [0.0, 0.0],
            [2.0, 2.0],
            [1.0, 0.0],
            [0.0, 1.0],
            ContinuityOrder::G4,
            2.0_f64.hypot(2.0),
        );
        assert!(spd.is_finite() && spd > 0.5 && spd < 10.0, "spd={spd}");
    }
}
