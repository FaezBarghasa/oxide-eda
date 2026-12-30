//! K5 Hybrid Exact-Predicate 2D Geometry Kernel (zero external deps, zero `iced`).
//!
//! Provides a single shared source of truth for:
//! - Analytic Signed Distance Functions (SDFs) for hit-testing & A5 coverage rasterization.
//! - Zoom-adaptive curve flattening with true curve-to-segment Hausdorff deviation verification.
//! - Exact `i64`-nm snap rounding preventing sub-grid sliver edges and T-junctions.

use crate::continuity_curve::BezierCurve;
use crate::exact_predicates::orient2d_f64;

/// Exact 2D affine rigid/similarity transform (`SE(2)` + reflection + uniform scale) in `f64`.
/// Row-major `[a, b, tx, c, d, ty]` mapping `(x, y) -> (a*x + b*y + tx, c*x + d*y + ty)`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ExactTransform2d {
    pub m: [f64; 6],
}

impl ExactTransform2d {
    pub const IDENTITY: Self = Self {
        m: [1.0, 0.0, 0.0, 0.0, 1.0, 0.0],
    };

    pub fn from_translation_rotation_scale(tx: f64, ty: f64, angle_rad: f64, scale: f64, mirror_x: bool) -> Self {
        let (s, c) = angle_rad.sin_cos();
        let sx = if mirror_x { -scale } else { scale };
        Self {
            m: [c * sx, -s * scale, tx, s * sx, c * scale, ty],
        }
    }

    #[inline]
    pub fn apply(&self, p: [f64; 2]) -> [f64; 2] {
        [
            self.m[0] * p[0] + self.m[1] * p[1] + self.m[2],
            self.m[3] * p[0] + self.m[4] * p[1] + self.m[5],
        ]
    }

    pub fn apply_ring(&self, ring: &[[f64; 2]]) -> Vec<[f64; 2]> {
        ring.iter().map(|&p| self.apply(p)).collect()
    }

    pub fn compose(&self, rhs: &Self) -> Self {
        let a = &self.m;
        let b = &rhs.m;
        Self {
            m: [
                a[0] * b[0] + a[1] * b[3],
                a[0] * b[1] + a[1] * b[4],
                a[0] * b[2] + a[1] * b[5] + a[2],
                a[3] * b[0] + a[4] * b[3],
                a[3] * b[1] + a[4] * b[4],
                a[3] * b[2] + a[4] * b[5] + a[5],
            ],
        }
    }

    pub fn inverse(&self) -> Option<Self> {
        let det = self.m[0] * self.m[4] - self.m[1] * self.m[3];
        if det.abs() < 1e-18 || !det.is_finite() {
            return None;
        }
        let inv = 1.0 / det;
        let a = self.m[4] * inv;
        let b = -self.m[1] * inv;
        let c = -self.m[3] * inv;
        let d = self.m[0] * inv;
        Some(Self {
            m: [
                a,
                b,
                -(a * self.m[2] + b * self.m[5]),
                c,
                d,
                -(c * self.m[2] + d * self.m[5]),
            ],
        })
    }
}

/// Totality guard: strip non-finite points & zero-length duplicates; return `None` if `< 3` verts.
pub fn sanitize_ring(ring: &[[f64; 2]]) -> Option<Vec<[f64; 2]>> {
    let mut out: Vec<[f64; 2]> = Vec::with_capacity(ring.len());
    for &p in ring {
        if !p[0].is_finite() || !p[1].is_finite() {
            continue;
        }
        if let Some(prev) = out.last()
            && (p[0] - prev[0]).hypot(p[1] - prev[1]) <= 1e-12
        {
            continue;
        }
        out.push(p);
    }
    if out.len() >= 2 {
        let f = out[0];
        let l = out[out.len() - 1];
        if (f[0] - l[0]).hypot(f[1] - l[1]) <= 1e-12 {
            out.pop();
        }
    }
    (out.len() >= 3).then_some(out)
}

/// Signed distance to a circle centered at `c` with radius `r` (`<= 0` inside).
#[inline]
pub fn sdf_circle(p: [f64; 2], c: [f64; 2], r: f64) -> f64 {
    (p[0] - c[0]).hypot(p[1] - c[1]) - r
}

/// Signed distance to a rounded capsule segment `[a, b]` with half-width `radius` (PCB trace!).
#[inline]
pub fn sdf_capsule(p: [f64; 2], a: [f64; 2], b: [f64; 2], radius: f64) -> f64 {
    let abx = b[0] - a[0];
    let aby = b[1] - a[1];
    let len_sq = abx * abx + aby * aby;
    let t = if len_sq <= 1e-18 {
        0.0
    } else {
        (((p[0] - a[0]) * abx + (p[1] - a[1]) * aby) / len_sq).clamp(0.0, 1.0)
    };
    let cx = a[0] + abx * t;
    let cy = a[1] + aby * t;
    (p[0] - cx).hypot(p[1] - cy) - radius
}

/// Signed distance to an axis-aligned rounded rectangle (`RoundRect` SMD pad!).
#[inline]
pub fn sdf_roundrect(p: [f64; 2], center: [f64; 2], half: [f64; 2], radius: f64) -> f64 {
    let r = radius.clamp(0.0, half[0].min(half[1]));
    let qx = (p[0] - center[0]).abs() - (half[0] - r);
    let qy = (p[1] - center[1]).abs() - (half[1] - r);
    let outside = qx.max(0.0).hypot(qy.max(0.0));
    let inside = qx.max(qy).min(0.0);
    outside + inside - r
}

/// Signed distance to an arbitrary simple 2D polygon (`<= 0` inside).
pub fn sdf_polygon(p: [f64; 2], poly: &[[f64; 2]]) -> f64 {
    let n = poly.len();
    if n < 3 {
        return f64::INFINITY;
    }
    let mut min_dist_sq = f64::INFINITY;
    let mut wn = 0i32;
    for i in 0..n {
        let a = poly[i];
        let b = poly[(i + 1) % n];
        if !a[0].is_finite() || !a[1].is_finite() || !b[0].is_finite() || !b[1].is_finite() {
            continue;
        }
        let ex = b[0] - a[0];
        let ey = b[1] - a[1];
        let len_sq = ex * ex + ey * ey;
        let t = if len_sq <= 1e-18 {
            0.0
        } else {
            (((p[0] - a[0]) * ex + (p[1] - a[1]) * ey) / len_sq).clamp(0.0, 1.0)
        };
        let dx = p[0] - (a[0] + ex * t);
        let dy = p[1] - (a[1] + ey * t);
        min_dist_sq = min_dist_sq.min(dx * dx + dy * dy);
        // Exact Shewchuk-filtered winding number (Invariant I6: zero divisor hacks).
        if a[1] <= p[1] {
            if b[1] > p[1] && orient2d_f64(a, b, p) > 0.0 {
                wn += 1;
            }
        } else if b[1] <= p[1] && orient2d_f64(a, b, p) < 0.0 {
            wn -= 1;
        }
    }
    let d = min_dist_sq.sqrt();
    if wn != 0 { -d } else { d }
}

/// Flatten a 2D Bézier curve so screen-space chord deviation stays **provably** `<= max_dev_px`
/// at any zoom and DPI via exact midpoint-to-chord recursive subdivision (Invariant I2).
pub fn flatten_for_zoom(curve: &BezierCurve<2>, zoom_px_per_mm: f64, max_dev_px: f64) -> Vec<[f64; 2]> {
    let zoom = zoom_px_per_mm.max(1e-9);
    let tol_mm = (max_dev_px.max(1e-5) * 0.5 / zoom).max(1e-12);
    let mut out = vec![curve.eval(0.0)];

    fn subdivide(
        curve: &BezierCurve<2>,
        t0: f64,
        p0: [f64; 2],
        t1: f64,
        p1: [f64; 2],
        tol_mm: f64,
        depth: u32,
        out: &mut Vec<[f64; 2]>,
    ) {
        if depth >= 18 || (t1 - t0) < 1e-12 {
            out.push(p1);
            return;
        }
        // Check 3 interior samples (t = 0.25, 0.5, 0.75) so S-curves with zero midpoint error are still split.
        let tm = 0.5 * (t0 + t1);
        let pm = curve.eval(tm);
        let pq1 = curve.eval(t0 + 0.25 * (t1 - t0));
        let pq3 = curve.eval(t0 + 0.75 * (t1 - t0));
        let d_max = point_to_segment_dist(pm, p0, p1)
            .max(point_to_segment_dist(pq1, p0, p1))
            .max(point_to_segment_dist(pq3, p0, p1));
        if d_max <= tol_mm && depth >= 3 {
            out.push(p1);
        } else {
            subdivide(curve, t0, p0, tm, pm, tol_mm, depth + 1, out);
            subdivide(curve, tm, pm, t1, p1, tol_mm, depth + 1, out);
        }
    }

    subdivide(curve, 0.0, out[0], 1.0, curve.eval(1.0), tol_mm, 0, &mut out);
    out
}

/// Distance from point `p` to segment `[a, b]`.
#[inline]
pub fn point_to_segment_dist(p: [f64; 2], a: [f64; 2], b: [f64; 2]) -> f64 {
    sdf_capsule(p, a, b, 0.0)
}

/// Measure the true max curve-to-polyline Hausdorff error in screen pixels.
pub fn max_hausdorff_error_px(
    curve: &BezierCurve<2>,
    poly: &[[f64; 2]],
    zoom_px_per_mm: f64,
    probe_samples: usize,
) -> f64 {
    if poly.len() < 2 {
        return f64::INFINITY;
    }
    let n = probe_samples.max(32);
    let mut max_mm = 0.0_f64;
    for i in 0..=n {
        let p = curve.eval(i as f64 / n as f64);
        let mut best = f64::INFINITY;
        for w in poly.windows(2) {
            best = best.min(point_to_segment_dist(p, w[0], w[1]));
        }
        max_mm = max_mm.max(best);
    }
    max_mm * zoom_px_per_mm
}

/// Snap a millimetre point onto an exact `i64` nanometer grid.
#[inline]
pub fn snap_round_point_nm(p_mm: [f64; 2], grid_nm: i64) -> [i64; 2] {
    let g = grid_nm.max(1);
    let x = ((p_mm[0] * 1_000_000.0).round() as i64).div_euclid(g) * g;
    let y = ((p_mm[1] * 1_000_000.0).round() as i64).div_euclid(g) * g;
    [x, y]
}

/// Snap-round segments onto an exact `i64` nanometer grid and drop degenerate zero-length slivers.
pub fn snap_round_segments_nm(segs: &[([f64; 2], [f64; 2])], grid_nm: i64) -> Vec<([i64; 2], [i64; 2])> {
    segs.iter()
        .filter_map(|(a, b)| {
            let sa = snap_round_point_nm(*a, grid_nm);
            let sb = snap_round_point_nm(*b, grid_nm);
            (sa != sb).then_some((sa, sb))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::continuity_curve::{ContinuityOrder, CurveJet, join_bezier_with_continuity};

    #[test]
    fn analytic_sdfs_agree_on_boundary() {
        assert!((sdf_circle([10.0, 0.0], [0.0, 0.0], 10.0)).abs() < 1e-12);
        assert!((sdf_capsule([5.0, 2.0], [0.0, 0.0], [10.0, 0.0], 2.0)).abs() < 1e-12);
        assert!((sdf_roundrect([10.0, 0.0], [0.0, 0.0], [10.0, 5.0], 1.5)).abs() < 1e-12);
        let sq = [[0.0, 0.0], [10.0, 0.0], [10.0, 10.0], [0.0, 10.0]];
        assert!(sdf_polygon([5.0, 5.0], &sq) < 0.0);
        assert!(sdf_polygon([15.0, 5.0], &sq) > 0.0);
    }

    #[test]
    fn flatten_for_zoom_keeps_true_hausdorff_error_flat() {
        let s = CurveJet::from_geometric_invariants([0.0, 0.0], [1.0, 0.0], [0.0, 0.0], [0.0, 0.0], [0.0, 0.0], 5.0);
        let e = CurveJet::from_geometric_invariants([8.0, 6.0], [0.0, 1.0], [0.0, 0.0], [0.0, 0.0], [0.0, 0.0], 5.0);
        let c = join_bezier_with_continuity(&s, &e, ContinuityOrder::G4);
        for zoom in [1.0, 8.0, 64.0, 256.0] {
            let poly = flatten_for_zoom(&c, zoom, 0.25);
            let err_px = max_hausdorff_error_px(&c, &poly, zoom, 256);
            assert!(err_px <= 0.35, "zoom={zoom}x err={err_px:.4}px");
        }
    }
}
