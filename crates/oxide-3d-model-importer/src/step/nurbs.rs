//! Clean-room pure-Rust rational NURBS (Cox–de Boor) curve & surface evaluator
//! for ISO-10303-21 `B_SPLINE_CURVE_WITH_KNOTS` and `B_SPLINE_SURFACE_WITH_KNOTS`.

use super::surfaces::{cross, normalize_or};

/// Hard safety cap preventing adversarial files from allocating unbounded points.
pub const MAX_CURVE_SAMPLES: usize = 256;

/// Maximum supported NURBS degree (supports G3/G4 degree 5–9 and matches `sculta-cad` / OCCT).
pub const MAX_NURBS_DEGREE: usize = 25;

/// Expand STEP `B_SPLINE_*_WITH_KNOTS` multiplicity + unique-knot arrays into a flat knot vector.
pub fn expand_step_knots(mults: &[usize], unique_knots: &[f32]) -> Result<Vec<f32>, String> {
    if mults.len() != unique_knots.len() || mults.is_empty() {
        return Err(
            "STEP knot multiplicities and unique knots must be non-empty and same length".into(),
        );
    }
    let mut out = Vec::new();
    for (&m, &k) in mults.iter().zip(unique_knots.iter()) {
        if !k.is_finite() {
            return Err("STEP knot value is not finite".into());
        }
        if let Some(&prev) = out.last() {
            if k < prev {
                return Err("STEP knot vector must be non-decreasing".into());
            }
        }
        let m_clamped = m.min(MAX_NURBS_DEGREE + 1);
        for _ in 0..m_clamped {
            out.push(k);
        }
    }
    Ok(out)
}

/// Evaluate Cox–de Boor basis functions and derivatives up to order `max_deriv` (Algorithm A2.3).
/// Returns `ders[k][j]` = k-th derivative of `N_{span - degree + j, degree}(t)`.
pub fn basis_and_derivatives(
    span: usize,
    t: f32,
    degree: usize,
    max_deriv: usize,
    knots: &[f32],
) -> Vec<Vec<f32>> {
    let p = degree;
    let n_der = max_deriv.min(p);
    let mut ndu = vec![vec![0.0_f32; p + 1]; p + 1];
    let mut left = vec![0.0_f32; p + 1];
    let mut right = vec![0.0_f32; p + 1];
    ndu[0][0] = 1.0;

    for j in 1..=p {
        left[j] = t - knots[span + 1 - j];
        right[j] = knots[span + j] - t;
        let mut saved = 0.0_f32;
        for r in 0..j {
            ndu[j][r] = right[r + 1] + left[j - r];
            let temp = if ndu[j][r].abs() > 1e-12 {
                ndu[r][j - 1] / ndu[j][r]
            } else {
                0.0
            };
            ndu[r][j] = saved + right[r + 1] * temp;
            saved = left[j - r] * temp;
        }
        ndu[j][j] = saved;
    }

    let mut ders = vec![vec![0.0_f32; p + 1]; max_deriv + 1];
    for j in 0..=p {
        ders[0][j] = ndu[j][p];
    }

    let mut a = vec![vec![0.0_f32; p + 1]; 2];
    for r in 0..=p {
        let mut s1 = 0usize;
        let mut s2 = 1usize;
        a[0][0] = 1.0;
        for k in 1..=n_der {
            let mut d = 0.0_f32;
            let rk = r as isize - k as isize;
            let pk = p as isize - k as isize;
            if rk >= 0 {
                let denom = ndu[pk as usize + 1][rk as usize];
                a[s2][0] = if denom.abs() > 1e-12 {
                    a[s1][0] / denom
                } else {
                    0.0
                };
                d = a[s2][0] * ndu[rk as usize][pk as usize];
            }
            let j1 = if rk >= -1 { 1 } else { (-rk) as usize };
            let j2 = if (r as isize - 1) <= pk { k - 1 } else { p - r };
            for j in j1..=j2 {
                let denom = ndu[pk as usize + 1][(rk + j as isize) as usize];
                a[s2][j] = if denom.abs() > 1e-12 {
                    (a[s1][j] - a[s1][j - 1]) / denom
                } else {
                    0.0
                };
                d += a[s2][j] * ndu[(rk + j as isize) as usize][pk as usize];
            }
            if r <= pk as usize {
                let denom = ndu[pk as usize + 1][r];
                a[s2][k] = if denom.abs() > 1e-12 {
                    -a[s1][k - 1] / denom
                } else {
                    0.0
                };
                d += a[s2][k] * ndu[r][pk as usize];
            }
            ders[k][r] = d;
            std::mem::swap(&mut s1, &mut s2);
        }
    }

    let mut r = p as f32;
    for k in 1..=n_der {
        for j in 0..=p {
            ders[k][j] *= r;
        }
        r *= (p.saturating_sub(k)) as f32;
    }
    ders
}

/// Non-rational or rational 3D B-spline curve.
#[derive(Debug, Clone)]
pub struct NurbsCurve {
    pub degree: usize,
    pub control_points: Vec<[f32; 3]>,
    pub weights: Option<Vec<f32>>,
    pub knots: Vec<f32>,
}

/// Non-rational or rational 3D B-spline surface.
#[derive(Debug, Clone)]
pub struct NurbsSurface {
    pub u_degree: usize,
    pub v_degree: usize,
    /// Row-major `[u_count][v_count]`.
    pub control_points: Vec<Vec<[f32; 3]>>,
    pub weights: Option<Vec<Vec<f32>>>,
    pub u_knots: Vec<f32>,
    pub v_knots: Vec<f32>,
}

/// Evaluate Cox–de Boor basis functions `N_{span-p..=span, p}(t)`.
pub fn basis_functions(span: usize, t: f32, degree: usize, knots: &[f32]) -> Vec<f32> {
    let mut n = vec![0.0_f32; degree + 1];
    let mut left = vec![0.0_f32; degree + 1];
    let mut right = vec![0.0_f32; degree + 1];
    n[0] = 1.0;

    for j in 1..=degree {
        left[j] = t - knots[span + 1 - j];
        right[j] = knots[span + j] - t;
        let mut saved = 0.0_f32;
        for r in 0..j {
            let denom = right[r + 1] + left[j - r];
            let temp = if denom.abs() > 1e-12 {
                n[r] / denom
            } else {
                0.0
            };
            n[r] = saved + right[r + 1] * temp;
            saved = left[j - r] * temp;
        }
        n[j] = saved;
    }
    n
}

/// Find the knot span index containing parameter `t`.
pub fn find_span(n_ctrl: usize, degree: usize, t: f32, knots: &[f32]) -> usize {
    let n = n_ctrl.saturating_sub(1);
    if t >= knots[n + 1] {
        return n;
    }
    if t <= knots[degree] {
        return degree;
    }
    let mut low = degree;
    let mut high = n + 1;
    let mut mid = (low + high) / 2;
    while t < knots[mid] || t >= knots[mid + 1] {
        if t < knots[mid] {
            high = mid;
        } else {
            low = mid;
        }
        let next_mid = (low + high) / 2;
        if next_mid == mid {
            break;
        }
        mid = next_mid;
    }
    mid
}

impl NurbsCurve {
    pub fn domain(&self) -> (f32, f32) {
        let p = self.degree;
        let n = self.control_points.len();
        if self.knots.len() <= n || n <= p {
            return (0.0, 1.0);
        }
        (self.knots[p], self.knots[n])
    }

    pub fn eval(&self, t: f32) -> [f32; 3] {
        let n_ctrl = self.control_points.len();
        if n_ctrl == 0 || self.knots.len() < n_ctrl + self.degree + 1 {
            return [0.0; 3];
        }
        let (t0, t1) = self.domain();
        let tc = t.clamp(t0, t1);
        let span = find_span(n_ctrl, self.degree, tc, &self.knots);
        let basis = basis_functions(span, tc, self.degree, &self.knots);

        let mut num = [0.0_f32; 3];
        let mut den = 0.0_f32;
        for (i, &bi) in basis.iter().enumerate() {
            let idx = (span - self.degree + i).min(n_ctrl - 1);
            let w = self
                .weights
                .as_ref()
                .and_then(|ws| ws.get(idx).copied())
                .unwrap_or(1.0);
            let bw = bi * w;
            let cp = self.control_points[idx];
            num[0] += cp[0] * bw;
            num[1] += cp[1] * bw;
            num[2] += cp[2] * bw;
            den += bw;
        }
        if den.abs() > 1e-12 {
            [num[0] / den, num[1] / den, num[2] / den]
        } else {
            self.control_points[0]
        }
    }

    pub fn sample(&self, segments: usize) -> Vec<[f32; 3]> {
        let segs = segments.clamp(1, MAX_CURVE_SAMPLES);
        let (t0, t1) = self.domain();
        (0..=segs)
            .map(|i| self.eval(t0 + (t1 - t0) * (i as f32 / segs as f32)))
            .collect()
    }
}

impl NurbsSurface {
    /// Construct from STEP `B_SPLINE_SURFACE_WITH_KNOTS` multiplicity + unique-knot arrays.
    #[allow(clippy::too_many_arguments)]
    pub fn from_step_knots(
        u_degree: usize,
        v_degree: usize,
        u_mults: &[usize],
        u_unique_knots: &[f32],
        v_mults: &[usize],
        v_unique_knots: &[f32],
        control_points: Vec<Vec<[f32; 3]>>,
        weights: Option<Vec<Vec<f32>>>,
    ) -> Result<Self, String> {
        let nu = control_points.len();
        let nv = control_points.first().map_or(0, Vec::len);
        if nu < 2 || nv < 2 || control_points.iter().any(|r| r.len() != nv) {
            return Err("NURBS control net must be rectangular and at least 2x2".into());
        }
        if u_degree == 0 || u_degree >= nu || u_degree > MAX_NURBS_DEGREE {
            return Err(format!("invalid u_degree {u_degree} for nu={nu}"));
        }
        if v_degree == 0 || v_degree >= nv || v_degree > MAX_NURBS_DEGREE {
            return Err(format!("invalid v_degree {v_degree} for nv={nv}"));
        }
        let u_knots = expand_step_knots(u_mults, u_unique_knots)?;
        let v_knots = expand_step_knots(v_mults, v_unique_knots)?;
        if u_knots.len() != nu + u_degree + 1 || v_knots.len() != nv + v_degree + 1 {
            return Err("expanded STEP knot vector length mismatch".into());
        }
        if let Some(ref w) = weights {
            if w.len() != nu
                || w.iter()
                    .any(|r| r.len() != nv || r.iter().any(|&x| !x.is_finite() || x <= 0.0))
            {
                return Err("NURBS weights must match control net and be strictly positive".into());
            }
        }
        Ok(Self {
            u_degree,
            v_degree,
            control_points,
            weights,
            u_knots,
            v_knots,
        })
    }

    pub fn eval(&self, u: f32, v: f32) -> [f32; 3] {
        let nu = self.control_points.len();
        let nv = self.control_points.first().map_or(0, Vec::len);
        if nu == 0
            || nv == 0
            || self.u_knots.len() < nu + self.u_degree + 1
            || self.v_knots.len() < nv + self.v_degree + 1
        {
            return [0.0; 3];
        }
        let uc = u.clamp(self.u_knots[self.u_degree], self.u_knots[nu]);
        let vc = v.clamp(self.v_knots[self.v_degree], self.v_knots[nv]);
        let su = find_span(nu, self.u_degree, uc, &self.u_knots);
        let sv = find_span(nv, self.v_degree, vc, &self.v_knots);
        let bu = basis_functions(su, uc, self.u_degree, &self.u_knots);
        let bv = basis_functions(sv, vc, self.v_degree, &self.v_knots);

        let mut num = [0.0_f32; 3];
        let mut den = 0.0_f32;
        for (i, &bui) in bu.iter().enumerate() {
            let ui = (su - self.u_degree + i).min(nu - 1);
            for (j, &bvj) in bv.iter().enumerate() {
                let vj = (sv - self.v_degree + j).min(nv - 1);
                let w = self
                    .weights
                    .as_ref()
                    .and_then(|ws| ws.get(ui))
                    .and_then(|row| row.get(vj).copied())
                    .unwrap_or(1.0);
                let bw = bui * bvj * w;
                let cp = self.control_points[ui][vj];
                num[0] += cp[0] * bw;
                num[1] += cp[1] * bw;
                num[2] += cp[2] * bw;
                den += bw;
            }
        }
        if den.abs() > 1e-12 {
            [num[0] / den, num[1] / den, num[2] / den]
        } else {
            self.control_points[0][0]
        }
    }

    pub fn eval_normal(&self, u: f32, v: f32) -> [f32; 3] {
        let eps = 1e-3;
        let pu0 = self.eval(u - eps, v);
        let pu1 = self.eval(u + eps, v);
        let pv0 = self.eval(u, v - eps);
        let pv1 = self.eval(u, v + eps);
        let du = [pu1[0] - pu0[0], pu1[1] - pu0[1], pu1[2] - pu0[2]];
        let dv = [pv1[0] - pv0[0], pv1[1] - pv0[1], pv1[2] - pv0[2]];
        normalize_or(cross(du, dv), [0.0, 0.0, 1.0])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quadratic_rational_nurbs_evaluates_exact_midpoint() {
        let curve = NurbsCurve {
            degree: 2,
            control_points: vec![[0.0, 0.0, 0.0], [1.0, 2.0, 0.0], [2.0, 0.0, 0.0]],
            weights: Some(vec![1.0, 1.0, 1.0]),
            knots: vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0],
        };
        let mid = curve.eval(0.5);
        assert!((mid[0] - 1.0).abs() < 1e-5);
        assert!((mid[1] - 1.0).abs() < 1e-5);
        assert_eq!(curve.sample(8).len(), 9);
    }

    #[test]
    fn bilinear_nurbs_surface_normal_points_z_up() {
        let surf = NurbsSurface {
            u_degree: 1,
            v_degree: 1,
            control_points: vec![
                vec![[0.0, 0.0, 0.0], [0.0, 10.0, 0.0]],
                vec![[10.0, 0.0, 0.0], [10.0, 10.0, 0.0]],
            ],
            weights: None,
            u_knots: vec![0.0, 0.0, 1.0, 1.0],
            v_knots: vec![0.0, 0.0, 1.0, 1.0],
        };
        let p = surf.eval(0.5, 0.5);
        let n = surf.eval_normal(0.5, 0.5);
        assert!((p[0] - 5.0).abs() < 1e-4 && (p[1] - 5.0).abs() < 1e-4);
        assert!(n[2] > 0.99);
    }
}
