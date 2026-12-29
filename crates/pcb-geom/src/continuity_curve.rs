//! Pure-Rust G0–G4 geometric continuity curve engine (2D & 3D, `f64` precision, zero `iced` dep).
//!
//! Supports arbitrary-degree Bézier curves up to degree 15 with exact derivatives up to 4th order:
//! - **G0** (Position): $C_1(1) = C_2(0)$
//! - **G1** (Tangent): matching unit tangent $\hat{T}$
//! - **G2** (Curvature): matching curvature vector $\vec{\kappa}$
//! - **G3** (Curvature Rate / Jerk): matching arc-length derivative $d\vec{\kappa}/ds$
//! - **G4** (Curvature Acceleration): matching $d^2\vec{\kappa}/ds^2$
//!
//! Also provides:
//! - `join_bezier_with_continuity` — constructs a Hermite-constrained Bézier of degree `min_degree_for(order, true)`
//!   joining `start_jet` to `end_jet` with exact G0–G4 matching (up to degree 9 for independent both-end G4).
//! - `sample_curvature_comb` — scaled normal spikes for 2D/3D GPU diagnostic overlays.
//! - `bishop_frames_3d` — parallel-transport (rotation-minimizing) frames along 3D curves (no inflection flip).

/// Geometric continuity order between joined curves or surfaces.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ContinuityOrder {
    G0,
    G1,
    G2,
    G3,
    G4,
}

impl ContinuityOrder {
    pub const fn as_usize(self) -> usize {
        match self {
            Self::G0 => 0,
            Self::G1 => 1,
            Self::G2 => 2,
            Self::G3 => 3,
            Self::G4 => 4,
        }
    }

    /// Minimum polynomial degree required to satisfy `self` on one or both endpoints independently.
    pub const fn min_degree(self, both_ends: bool) -> usize {
        let k = self.as_usize();
        if both_ends {
            2 * k + 1 // G0->1, G1->3, G2->5, G3->7, G4->9
        } else if k == 0 {
            1
        } else {
            k
        }
    }
}

/// Parametric jet holding position and derivatives up to 4th order in `D` dimensions (`D = 2` or `3`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CurveJet<const D: usize> {
    pub pos: [f64; D],
    pub d1: [f64; D],
    pub d2: [f64; D],
    pub d3: [f64; D],
    pub d4: [f64; D],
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

    /// Arc-length derivative of curvature magnitude $d|\vec{\kappa}|/ds$ (used for G3 checks).
    /// Computed analytically using finite-precision chain rule on `(d1, d2, d3)`.
    pub fn d_kappa_ds(&self) -> Option<[f64; D]> {
        let s = self.speed();
        let t = self.unit_tangent()?;
        let k = self.curvature_vec()?;
        let s2 = s * s;
        let s3 = s2 * s;
        let d2_dot_t = vec_dot(&self.d2, &t);
        let d3_dot_t = vec_dot(&self.d3, &t);
        let d1_dot_d2 = vec_dot(&self.d1, &self.d2);

        // Derivative of perpendicular acceleration divided by s^3 (exact projection onto normal space)
        let d_perp = vec_sub(
            &self.d3,
            &vec_add(&vec_scale(&t, d3_dot_t), &vec_scale(&k, d2_dot_t * s)),
        );
        let term1 = vec_scale(&d_perp, 1.0 / s3);
        let term2 = vec_scale(&k, 2.0 * d1_dot_d2 / (s2 * s2));
        Some(vec_sub(&term1, &term2))
    }
}

/// Continuity verification tolerances for `G0..G4` checks.
#[derive(Debug, Clone, Copy)]
pub struct ContinuityTolerances {
    pub pos_mm: f64,
    pub tangent_rad: f64,
    pub kappa_abs: f64,
    pub dkappa_abs: f64,
    pub d4_rel: f64,
}

impl Default for ContinuityTolerances {
    fn default() -> Self {
        Self {
            pos_mm: 1e-6,
            tangent_rad: 1e-5,
            kappa_abs: 1e-4,
            dkappa_abs: 1e-3,
            d4_rel: 1e-2,
        }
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

    /// Exact parametric jet `(pos, d1, d2, d3, d4)` at parameter `t`.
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
        CurveJet {
            pos,
            d1,
            d2,
            d3,
            d4,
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

    let s_ders = [start.pos, start.d1, start.d2, start.d3, start.d4];
    let e_ders = [end.pos, end.d1, end.d2, end.d3, end.d4];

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
    // Check 4th-order parametric match (scaled relative tolerance for C4/G4).
    let d4_diff = vec_dist(&a.d4, &b.d4);
    let d4_scale = vec_norm(&a.d4).max(vec_norm(&b.d4)).max(1.0);
    if d4_diff / d4_scale > tol.d4_rel {
        return Some(ContinuityOrder::G3);
    }
    Some(ContinuityOrder::G4)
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
