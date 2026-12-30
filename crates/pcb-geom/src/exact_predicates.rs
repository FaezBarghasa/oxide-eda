//! E6 Exact Geometric Predicates (zero-rounding, overflow-free, zero external deps).
//!
//! Coordinates use exact `i64` nanometers (`±10 m` range = `±10^10 nm`), where:
//! - `orient2d_i64` uses exact `i128` cross-products (no overflow up to `±1.5e18` nm).
//! - `incircle_i64` uses exact signed 256-bit arithmetic (`I256`) so circumcircle tests
//!   never overflow or flip sign on near-cocircular PCB pads/vias.
//! - `orient2d_f64` applies a fast Shewchuk error-bound filter with exact `i64` fallback.

/// Signed 256-bit integer (two's-complement, little-endian `[lo, hi]`) for exact `incircle`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct U256(u128, u128); // (lo, hi)

impl U256 {
    const ZERO: Self = Self(0, 0);

    #[inline]
    fn mul_u128(a: u128, b: u128) -> Self {
        let a_lo = a as u64 as u128;
        let a_hi = a >> 64;
        let b_lo = b as u64 as u128;
        let b_hi = b >> 64;

        let p0 = a_lo * b_lo;
        let p1 = a_lo * b_hi;
        let p2 = a_hi * b_lo;
        let p3 = a_hi * b_hi;

        let mid = (p0 >> 64) + (p1 as u64 as u128) + (p2 as u64 as u128);
        let lo = (p0 & 0xFFFF_FFFF_FFFF_FFFF) | (mid << 64);
        let hi = p3 + (p1 >> 64) + (p2 >> 64) + (mid >> 64);
        Self(lo, hi)
    }

    #[inline]
    fn add(self, rhs: Self) -> Self {
        let (lo, c) = self.0.overflowing_add(rhs.0);
        let hi = self.1.wrapping_add(rhs.1).wrapping_add(c as u128);
        Self(lo, hi)
    }

    #[inline]
    fn sub(self, rhs: Self) -> Self {
        let (lo, b) = self.0.overflowing_sub(rhs.0);
        let hi = self.1.wrapping_sub(rhs.1).wrapping_sub(b as u128);
        Self(lo, hi)
    }

    #[inline]
    fn neg(self) -> Self {
        Self::ZERO.sub(self)
    }

    #[inline]
    fn cmp_signed(self, rhs: Self) -> std::cmp::Ordering {
        let a_neg = (self.1 >> 127) != 0;
        let b_neg = (rhs.1 >> 127) != 0;
        match (a_neg, b_neg) {
            (true, false) => std::cmp::Ordering::Less,
            (false, true) => std::cmp::Ordering::Greater,
            _ => (self.1, self.0).cmp(&(rhs.1, rhs.0)),
        }
    }
}

#[inline]
fn mul_i128_exact(a: i128, b: i128) -> U256 {
    let neg = (a < 0) ^ (b < 0);
    let prod = U256::mul_u128(a.unsigned_abs(), b.unsigned_abs());
    if neg { prod.neg() } else { prod }
}

/// Exact 2D orientation determinant in `i64` nanometers.
/// Returns: `+1` if CCW (left turn), `-1` if CW (right turn), `0` if strictly collinear.
#[inline]
pub fn orient2d_i64(a: [i64; 2], b: [i64; 2], c: [i64; 2]) -> i8 {
    let abx = b[0] as i128 - a[0] as i128;
    let aby = b[1] as i128 - a[1] as i128;
    let acx = c[0] as i128 - a[0] as i128;
    let acy = c[1] as i128 - a[1] as i128;
    let det = abx * acy - aby * acx;
    det.signum() as i8
}

/// Exact error-free sum: `a + b == s + e` (Knuth Two-Sum, IEEE-754 round-to-nearest).
#[inline]
fn two_sum(a: f64, b: f64) -> (f64, f64) {
    let s = a + b;
    let b_virt = s - a;
    let a_virt = s - b_virt;
    let b_err = b - b_virt;
    let a_err = a - a_virt;
    (s, a_err + b_err)
}

/// Exact error-free product: `a * b == p + e` (Dekker/Veltkamp splitting, `SPLITTER = 2^27 + 1`).
#[inline]
fn two_product(a: f64, b: f64) -> (f64, f64) {
    const SPLITTER: f64 = 134_217_729.0; // (1 << 27) + 1
    let p = a * b;
    let ca = SPLITTER * a;
    let a_hi = ca - (ca - a);
    let a_lo = a - a_hi;
    let cb = SPLITTER * b;
    let b_hi = cb - (cb - b);
    let b_lo = b - b_hi;
    let e = a_lo * b_lo - (((p - a_hi * b_hi) - a_lo * b_hi) - a_hi * b_lo);
    (p, e)
}

/// Shewchuk `grow_expansion`: add scalar `b` to non-overlapping increasing expansion `e`.
fn grow_expansion(e: &[f64], b: f64) -> Vec<f64> {
    let mut out = Vec::with_capacity(e.len() + 1);
    let mut q = b;
    for &ei in e {
        let (q_next, h) = two_sum(q, ei);
        q = q_next;
        if h != 0.0 {
            out.push(h);
        }
    }
    if q != 0.0 || out.is_empty() {
        out.push(q);
    }
    out
}

/// Exact sign of a Shewchuk floating-point expansion `a + b` without overflow/rounding.
fn expansion_sum_sign(a: &[f64], b: &[f64]) -> f64 {
    let mut acc = Vec::with_capacity(a.len() + b.len());
    for &v in a {
        acc = grow_expansion(&acc, v);
    }
    for &v in b {
        acc = grow_expansion(&acc, v);
    }
    *acc.last().unwrap_or(&0.0)
}

/// Exact `orient2d` in IEEE-754 `f64` using error-free Shewchuk expansion arithmetic (E5).
/// Zero rounding error across arbitrary sub-nanometre perturbations.
pub fn orient2d_f64_exact(a: [f64; 2], b: [f64; 2], c: [f64; 2]) -> f64 {
    let (ax, ax_t) = two_sum(a[0], -c[0]);
    let (by, by_t) = two_sum(b[1], -c[1]);
    let (ay, ay_t) = two_sum(a[1], -c[1]);
    let (bx, bx_t) = two_sum(b[0], -c[0]);

    // Expand (ax + ax_t) * (by + by_t) - (ay + ay_t) * (bx + bx_t) exactly.
    let mut pos = Vec::with_capacity(8);
    let mut neg = Vec::with_capacity(8);
    for (u, v) in [(ax, by), (ax, by_t), (ax_t, by), (ax_t, by_t)] {
        if u != 0.0 && v != 0.0 {
            let (p, e) = two_product(u, v);
            if e != 0.0 {
                pos.push(e);
            }
            if p != 0.0 {
                pos.push(p);
            }
        }
    }
    for (u, v) in [(ay, bx), (ay, bx_t), (ay_t, bx), (ay_t, bx_t)] {
        if u != 0.0 && v != 0.0 {
            let (p, e) = two_product(u, v);
            if e != 0.0 {
                neg.push(-e);
            }
            if p != 0.0 {
                neg.push(-p);
            }
        }
    }
    expansion_sum_sign(&pos, &neg)
}

/// Fast Shewchuk-filtered `orient2d` in `f64` with exact expansion arithmetic fallback (E5).
/// Returns `> 0.0` (CCW), `< 0.0` (CW), or `0.0` (strictly collinear).
pub fn orient2d_f64(a: [f64; 2], b: [f64; 2], c: [f64; 2]) -> f64 {
    let det_l = (a[0] - c[0]) * (b[1] - c[1]);
    let det_r = (a[1] - c[1]) * (b[0] - c[0]);
    let det = det_l - det_r;
    let detsum = det_l.abs() + det_r.abs();
    const ERRBOUND: f64 = 3.330_669_073_875_471_6e-16;
    if det.abs() >= ERRBOUND * detsum {
        return det;
    }
    orient2d_f64_exact(a, b, c)
}

/// Exact rational intersection point `((x_num, y_num), den)` for two properly intersecting
/// segments `[a, b]` and `[c, d]` in `i64` nanometers (`den > 0`).
pub fn seg_intersect_point_exact_i64(
    a: [i64; 2],
    b: [i64; 2],
    c: [i64; 2],
    d: [i64; 2],
) -> Option<([i128; 2], i128)> {
    let rx = b[0] as i128 - a[0] as i128;
    let ry = b[1] as i128 - a[1] as i128;
    let sx = d[0] as i128 - c[0] as i128;
    let sy = d[1] as i128 - c[1] as i128;
    let mut den = rx * sy - ry * sx;
    if den == 0 {
        return None;
    }
    let acx = c[0] as i128 - a[0] as i128;
    let acy = c[1] as i128 - a[1] as i128;
    let mut t_num = acx * sy - acy * sx;
    let mut u_num = acx * ry - acy * rx;
    if den < 0 {
        den = -den;
        t_num = -t_num;
        u_num = -u_num;
    }
    if t_num < 0 || t_num > den || u_num < 0 || u_num > den {
        return None;
    }
    let x_num = (a[0] as i128) * den + rx * t_num;
    let y_num = (a[1] as i128) * den + ry * t_num;
    Some(([x_num, y_num], den))
}

/// Exact 2D circumcircle test in `i64` nanometers using signed 256-bit arithmetic.
/// Assumes `(a, b, c)` are oriented CCW; returns `+1` if `d` is strictly inside,
/// `-1` if strictly outside, `0` if strictly cocircular.
pub fn incircle_i64(a: [i64; 2], b: [i64; 2], c: [i64; 2], d: [i64; 2]) -> i8 {
    let adx = a[0] as i128 - d[0] as i128;
    let ady = a[1] as i128 - d[1] as i128;
    let bdx = b[0] as i128 - d[0] as i128;
    let bdy = b[1] as i128 - d[1] as i128;
    let cdx = c[0] as i128 - d[0] as i128;
    let cdy = c[1] as i128 - d[1] as i128;

    let alift = adx * adx + ady * ady;
    let blift = bdx * bdx + bdy * bdy;
    let clift = cdx * cdx + cdy * cdy;

    let bc_det = bdx * cdy - bdy * cdx;
    let ca_det = cdx * ady - cdy * adx;
    let ab_det = adx * bdy - ady * bdx;

    let term1 = mul_i128_exact(alift, bc_det);
    let term2 = mul_i128_exact(blift, ca_det);
    let term3 = mul_i128_exact(clift, ab_det);

    let det = term1.add(term2).add(term3);
    match det.cmp_signed(U256::ZERO) {
        std::cmp::Ordering::Greater => 1,
        std::cmp::Ordering::Less => -1,
        std::cmp::Ordering::Equal => 0,
    }
}

/// Exact classification of two closed segments `[a, b]` and `[c, d]` in `i64` nanometers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SegHit {
    None,
    Proper,
    Endpoint,
    Collinear,
}

#[inline]
fn on_segment(a: [i64; 2], b: [i64; 2], p: [i64; 2]) -> bool {
    p[0] >= a[0].min(b[0])
        && p[0] <= a[0].max(b[0])
        && p[1] >= a[1].min(b[1])
        && p[1] <= a[1].max(b[1])
}

/// Exact segment–segment intersection classification (zero floating-point rounding).
pub fn seg_intersect_exact_i64(a: [i64; 2], b: [i64; 2], c: [i64; 2], d: [i64; 2]) -> SegHit {
    let o1 = orient2d_i64(a, b, c);
    let o2 = orient2d_i64(a, b, d);
    let o3 = orient2d_i64(c, d, a);
    let o4 = orient2d_i64(c, d, b);

    if o1 != o2 && o3 != o4 && o1 != 0 && o2 != 0 && o3 != 0 && o4 != 0 {
        return SegHit::Proper;
    }
    if o1 == 0 && o2 == 0 {
        if on_segment(a, b, c) || on_segment(a, b, d) || on_segment(c, d, a) || on_segment(c, d, b) {
            return SegHit::Collinear;
        }
        return SegHit::None;
    }
    if (o1 == 0 && on_segment(a, b, c))
        || (o2 == 0 && on_segment(a, b, d))
        || (o3 == 0 && on_segment(c, d, a))
        || (o4 == 0 && on_segment(c, d, b))
    {
        return SegHit::Endpoint;
    }
    SegHit::None
}

/// Exact winding-number classification result.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WindingResult {
    Outside,
    OnBoundary,
    Inside,
}

/// Exact point-in-polygon winding predicate in `i64` nanometers (zero rounding flips).
pub fn point_in_poly_exact_i64(p: [i64; 2], poly: &[[i64; 2]]) -> WindingResult {
    let n = poly.len();
    if n < 3 {
        return WindingResult::Outside;
    }
    let mut wn = 0i32;
    for i in 0..n {
        let a = poly[i];
        let b = poly[(i + 1) % n];
        if orient2d_i64(a, b, p) == 0 && on_segment(a, b, p) {
            return WindingResult::OnBoundary;
        }
        if a[1] <= p[1] {
            if b[1] > p[1] && orient2d_i64(a, b, p) > 0 {
                wn += 1;
            }
        } else if b[1] <= p[1] && orient2d_i64(a, b, p) < 0 {
            wn -= 1;
        }
    }
    if wn != 0 {
        WindingResult::Inside
    } else {
        WindingResult::Outside
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn orient2d_handles_near_collinear_nanometers() {
        let a = [0i64, 0];
        let b = [1_000_000_000, 1_000_000_000];
        let c_on = [500_000_000, 500_000_000];
        let c_left = [500_000_000, 500_000_001];
        let c_right = [500_000_000, 499_999_999];
        assert_eq!(orient2d_i64(a, b, c_on), 0);
        assert_eq!(orient2d_i64(a, b, c_left), 1);
        assert_eq!(orient2d_i64(a, b, c_right), -1);
    }

    #[test]
    fn incircle_exact_on_unit_circle_and_nm_perturbation() {
        let r = 1_000_000_000i64;
        let a = [r, 0];
        let b = [0, r];
        let c = [-r, 0];
        assert_eq!(incircle_i64(a, b, c, [0, -r]), 0);
        assert_eq!(incircle_i64(a, b, c, [0, -r + 1]), 1);
        assert_eq!(incircle_i64(a, b, c, [0, -r - 1]), -1);
    }

    #[test]
    fn seg_intersect_and_winding_exact() {
        assert_eq!(
            seg_intersect_exact_i64([0, 0], [10, 10], [0, 10], [10, 0]),
            SegHit::Proper
        );
        assert_eq!(
            seg_intersect_exact_i64([0, 0], [10, 0], [5, 0], [15, 0]),
            SegHit::Collinear
        );
        assert_eq!(
            seg_intersect_exact_i64([0, 0], [10, 0], [10, 0], [10, 10]),
            SegHit::Endpoint
        );
        let sq = [[0, 0], [100, 0], [100, 100], [0, 100]];
        assert_eq!(point_in_poly_exact_i64([50, 50], &sq), WindingResult::Inside);
        assert_eq!(point_in_poly_exact_i64([0, 50], &sq), WindingResult::OnBoundary);
        assert_eq!(point_in_poly_exact_i64([150, 50], &sq), WindingResult::Outside);
    }

    #[test]
    fn orient2d_f64_exact_resolves_sub_picometre_and_huge_coords() {
        let a = [0.0, 0.0];
        let b = [1.0e8, 1.0e8];
        let c_on = [0.5e8, 0.5e8];
        let c_up = [0.5e8, 0.5e8 + 1.0e-7];
        let c_dn = [0.5e8, 0.5e8 - 1.0e-7];
        assert_eq!(orient2d_f64(a, b, c_on), 0.0);
        assert!(orient2d_f64(a, b, c_up) > 0.0);
        assert!(orient2d_f64(a, b, c_dn) < 0.0);
        // Classic Shewchuk killer near-collinear case where naive f64 fails.
        let p = [0.5, 0.5];
        let q = [12.0, 12.0];
        let r = [24.0, 24.0 + 1e-13];
        assert!(orient2d_f64(p, q, r) > 0.0);
    }

    #[test]
    fn seg_intersect_point_exact_returns_exact_rational() {
        let hit = seg_intersect_point_exact_i64([0, 0], [10, 10], [0, 10], [10, 0]).unwrap();
        let ([xn, yn], den) = hit;
        assert_eq!(xn, 5 * den);
        assert_eq!(yn, 5 * den);
        assert!(seg_intersect_point_exact_i64([0, 0], [10, 0], [0, 1], [10, 1]).is_none());
    }
}
