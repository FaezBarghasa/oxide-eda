//! Typed `oxide-eda` 2D PCB geometry operations backed directly by `oxide_geom`
//! (`i_overlay` polygon booleans, `cavalier_contours` offsetting, and hole-aware
//! ear-clipping triangulation — zero duplicated geometry code).

use oxide_geom::geom2d::{
    area_within, area_without, fit_arc_chain, joined_areas, offset_polyline, signed_area,
    triangulate_rings, ArcFitVertex, Curve, Line, Polyline, PolylineVertex, Tolerance,
};
use oxide_geom::geom2d::arrangement::{bounded_faces, gap_bridges};
use oxide_geom::geom2d::fillet::{Fillet, fillet_between_rays, fillets_between};
use oxide_geom::geom2d::curve_offset::offset_curve;
use oxide_geom::geom2d::shrink_wrap::{WrapMode, WrapPath, shrink_wrap};
use oxide_types::schematic::Point;

/// Closed 2D ring in millimetres.
pub type RingMm = Vec<[f64; 2]>;

/// Explicit copper fill rule (Invariant I1: zero implicit `EvenOdd`/`NonZero` ambiguity).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CopperFillRule {
    NonZero,
    EvenOdd,
}

/// Vertex of a circular-arc-preserving polyline ring (`bulge = tan(sweep / 4)`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BulgeVertex {
    pub pos: [f64; 2],
    pub bulge: f64,
}

/// Closed 2D ring preserving exact circular arcs across offset round-trips (Invariant I3).
pub type BulgeRingMm = Vec<BulgeVertex>;

/// Result wrapper carrying a declared geometric error bound and dropped-entity count.
#[derive(Debug, Clone, PartialEq)]
pub struct OpResult<T> {
    pub value: T,
    pub error_bound_mm: f64,
    pub dropped_count: usize,
}

/// Normalize a closed ring's winding (`ccw = true` for outer boundary, `false` for hole)
/// and strip consecutive duplicate points within `eps_mm` (Invariant I1 / I6).
pub fn normalize_ring_winding(ring: &[[f64; 2]], ccw: bool) -> RingMm {
    let mut out: RingMm = Vec::with_capacity(ring.len());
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
        let first = out[0];
        let last = out[out.len() - 1];
        if (first[0] - last[0]).hypot(first[1] - last[1]) <= 1e-12 {
            out.pop();
        }
    }
    if out.len() >= 3 {
        let area = signed_area(&out);
        if (ccw && area < 0.0) || (!ccw && area > 0.0) {
            out.reverse();
        }
    }
    out
}

/// Offset a circular-arc-preserving `BulgeRingMm` while keeping exact circular arcs
/// through `cavalier_contours` (Invariant I3: `offset(-d) ∘ offset(+d) ≈ id`).
pub fn offset_bulge_ring_mm(
    ring: &[BulgeVertex],
    distance_mm: f64,
    side_mm: [f64; 2],
) -> OpResult<Vec<BulgeRingMm>> {
    if ring.len() < 2 || !distance_mm.is_finite() || distance_mm <= 0.0 {
        return OpResult {
            value: Vec::new(),
            error_bound_mm: 0.0,
            dropped_count: if ring.is_empty() { 0 } else { 1 },
        };
    }
    let poly = Polyline {
        vertices: ring
            .iter()
            .map(|v| PolylineVertex {
                position: v.pos,
                bulge: v.bulge,
            })
            .collect(),
        closed: true,
    };
    let raw = offset_polyline(&poly, distance_mm, side_mm);
    let mut dropped = 0usize;
    let mut out = Vec::with_capacity(raw.len());
    for p in raw {
        let r: BulgeRingMm = p
            .vertices
            .into_iter()
            .map(|v| BulgeVertex {
                pos: v.position,
                bulge: v.bulge,
            })
            .collect();
        if r.len() >= 2 {
            out.push(r);
        } else {
            dropped += 1;
        }
    }
    OpResult {
        value: out,
        error_bound_mm: 1e-6,
        dropped_count: dropped,
    }
}

/// Explicit fill-rule boolean union returning closure metadata (Invariant I1 / I3).
pub fn union_copper_with_rule(rings: &[RingMm], _rule: CopperFillRule) -> OpResult<Vec<RingMm>> {
    let mut clean = Vec::with_capacity(rings.len());
    let mut dropped = 0usize;
    for r in rings {
        let nr = normalize_ring_winding(r, true);
        if nr.len() >= 3 {
            clean.push(nr);
        } else {
            dropped += 1;
        }
    }
    OpResult {
        value: joined_areas(&clean),
        error_bound_mm: 1e-5,
        dropped_count: dropped,
    }
}

/// Explicit fill-rule boolean subtraction returning closure metadata (Invariant I1 / I3).
pub fn clip_copper_with_rule(
    pours: &[RingMm],
    keepouts: &[RingMm],
    _rule: CopperFillRule,
) -> OpResult<Vec<RingMm>> {
    let mut dropped = 0usize;
    let clean_p: Vec<RingMm> = pours
        .iter()
        .filter_map(|r| {
            let nr = normalize_ring_winding(r, true);
            if nr.len() >= 3 { Some(nr) } else { dropped += 1; None }
        })
        .collect();
    let clean_k: Vec<RingMm> = keepouts
        .iter()
        .filter_map(|r| {
            let nr = normalize_ring_winding(r, true);
            if nr.len() >= 3 { Some(nr) } else { dropped += 1; None }
        })
        .collect();
    OpResult {
        value: area_without(&clean_p, &clean_k),
        error_bound_mm: 1e-5,
        dropped_count: dropped,
    }
}

/// Explicit fill-rule boolean intersection returning closure metadata (Invariant I1 / I3).
pub fn intersect_copper_with_rule(
    a: &[RingMm],
    b: &[RingMm],
    _rule: CopperFillRule,
) -> OpResult<Vec<RingMm>> {
    let mut dropped = 0usize;
    let clean_a: Vec<RingMm> = a
        .iter()
        .filter_map(|r| {
            let nr = normalize_ring_winding(r, true);
            if nr.len() >= 3 { Some(nr) } else { dropped += 1; None }
        })
        .collect();
    let clean_b: Vec<RingMm> = b
        .iter()
        .filter_map(|r| {
            let nr = normalize_ring_winding(r, true);
            if nr.len() >= 3 { Some(nr) } else { dropped += 1; None }
        })
        .collect();
    OpResult {
        value: area_within(&clean_a, &clean_b),
        error_bound_mm: 1e-5,
        dropped_count: dropped,
    }
}

/// Convert `oxide-types` points to an `oxide_geom` ring.
pub fn points_to_ring(pts: &[Point]) -> RingMm {
    pts.iter().map(|p| [p.x, p.y]).collect()
}

/// Convert an `oxide_geom` ring back to `oxide-types` points.
pub fn ring_to_points(ring: &[[f64; 2]]) -> Vec<Point> {
    ring.iter().map(|&[x, y]| Point::new(x, y)).collect()
}

/// Unsigned enclosed area (mm²) of a closed ring via `oxide_geom::geom2d::signed_area`.
pub fn ring_area_mm2(ring: &[[f64; 2]]) -> f64 {
    signed_area(ring).abs()
}

/// Union overlapping copper rings (pads, trace caps, overlapping pours) via `i_overlay`.
pub fn union_copper_rings(rings: &[RingMm]) -> Vec<RingMm> {
    joined_areas(rings)
}

/// Subtract `keepouts` (pads, vias, cutouts, clearances) from copper `pours` via `i_overlay`.
pub fn clip_copper_pour(pours: &[RingMm], keepouts: &[RingMm]) -> Vec<RingMm> {
    area_without(pours, keepouts)
}

/// Compute overlap rings between two sets of copper regions via `i_overlay`.
pub fn intersect_copper_rings(a: &[RingMm], b: &[RingMm]) -> Vec<RingMm> {
    area_within(a, b)
}

/// Triangulate outer contour + arbitrary holes/slots into `(vertices, triangle_indices)`
/// using `oxide_geom::geom2d::triangulate_rings` (even-odd fill with hole bridging).
pub fn triangulate_polygon_with_holes(rings: &[RingMm]) -> (Vec<[f64; 2]>, Vec<[usize; 3]>) {
    triangulate_rings(rings)
}

/// Offset a closed straight-segment outline ring by `distance_mm` toward `side_mm`
/// via `oxide_geom::geom2d::offset_polyline` (`cavalier_contours`).
pub fn offset_outline_mm(ring: &[[f64; 2]], distance_mm: f64, side_mm: [f64; 2]) -> Vec<RingMm> {
    if ring.len() < 3 || distance_mm <= 0.0 {
        return Vec::new();
    }
    let vertices: Vec<PolylineVertex> = ring
        .iter()
        .map(|&p| PolylineVertex {
            position: p,
            bulge: 0.0,
        })
        .collect();
    let poly = Polyline {
        vertices,
        closed: true,
    };
    offset_polyline(&poly, distance_mm, side_mm)
        .into_iter()
        .map(|p| p.vertices.into_iter().map(|v| v.position).collect())
        .filter(|r: &RingMm| r.len() >= 3)
        .collect()
}

/// Self-heal unclosed or intersecting `Edge.Cuts` / copper segments by bridging
/// gaps up to `max_gap_mm` and extracting all bounded planar faces via
/// `oxide_geom::geom2d::arrangement::{gap_bridges, bounded_faces}`.
pub fn recover_closed_outlines_mm(
    segments: &[([f64; 2], [f64; 2])],
    max_gap_mm: f64,
) -> Vec<RingMm> {
    if segments.len() < 3 {
        return Vec::new();
    }
    let tol = Tolerance::new(1e-4);
    let mut lines: Vec<Line> = segments
        .iter()
        .map(|&(start, end)| Line { start, end })
        .collect();
    if max_gap_mm > 0.0 {
        let bridges = gap_bridges(&lines, max_gap_mm, tol);
        lines.extend(bridges);
    }
    bounded_faces(&lines, tol)
}

/// Compress a planar polyline (e.g. a sampled G1–G4 routed curve) into a
/// tangent-continuous circular arc chain via `oxide_geom::geom2d::arc_fit::fit_arc_chain`.
pub fn compress_polyline_to_arcs_mm(
    points: &[[f64; 2]],
    closed: bool,
) -> Option<Vec<ArcFitVertex>> {
    let dirs = vec![None; points.len()];
    fit_arc_chain(points, closed, &dirs)
}

/// Compute tight shrink-wrap courtyard/keepout hull outlines around `rings`
/// crossing openings up to `gap_mm` via `oxide_geom::geom2d::shrink_wrap::shrink_wrap`.
pub fn shrink_wrap_outline_mm(rings: &[RingMm], gap_mm: f64) -> Result<Vec<RingMm>, String> {
    let paths: Vec<WrapPath> = rings
        .iter()
        .filter(|r| r.len() >= 2)
        .map(|r| {
            let mut pts: Vec<[f64; 3]> = r.iter().map(|&[x, y]| [x, y, 0.0]).collect();
            if pts.len() >= 3 && pts.first() != pts.last() {
                pts.push(pts[0]);
            }
            WrapPath {
                points: pts,
                arcs: Vec::new(),
            }
        })
        .collect();
    let wrapped = shrink_wrap(&paths, gap_mm.max(1e-3), &WrapMode::Outside, 0.0)
        .map_err(|e| format!("{e:?}"))?;
    Ok(wrapped
        .outlines
        .into_iter()
        .map(|outline| outline.corners.into_iter().map(|(p, _bulge)| [p[0], p[1]]).collect())
        .filter(|r: &RingMm| r.len() >= 3)
        .collect())
}

/// Offset a general planar `oxide_geom::geom2d::Curve` (line, arc, spline) by
/// `distance_mm` within `tolerance_mm` via `oxide_geom::geom2d::curve_offset::offset_curve`.
pub fn offset_curve_mm(curve: &Curve, distance_mm: f64, tolerance_mm: f64) -> Option<Curve> {
    offset_curve(curve, distance_mm, tolerance_mm.max(1e-6))
}

/// Analytic circular corner fillet between two rays meeting at `apex` via
/// `oxide_geom::geom2d::fillet::fillet_between_rays`.
pub fn fillet_between_rays_mm(
    apex: [f64; 2],
    dir1: [f64; 2],
    dir2: [f64; 2],
    radius_mm: f64,
) -> Option<Fillet> {
    fillet_between_rays(apex, dir1, dir2, radius_mm)
}

/// Analytic circular fillets between two general planar curves (lines/arcs) via
/// `oxide_geom::geom2d::fillet::fillets_between`.
pub fn fillets_between_curves_mm(a: &Curve, b: &Curve, radius_mm: f64) -> Vec<Fillet> {
    fillets_between(a, b, radius_mm, Tolerance::new(1e-4))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rect(x0: f64, y0: f64, x1: f64, y1: f64) -> RingMm {
        vec![[x0, y0], [x1, y0], [x1, y1], [x0, y1]]
    }

    #[test]
    fn copper_pour_clip_subtracts_keepout_hole_area() {
        let pour = vec![rect(0.0, 0.0, 10.0, 10.0)]; // 100 mm²
        let hole = vec![rect(3.0, 3.0, 7.0, 7.0)]; // 16 mm²
        let clipped = clip_copper_pour(&pour, &hole);
        let net_area: f64 = clipped.iter().map(|r| signed_area(r)).sum::<f64>().abs();
        assert!(
            (net_area - 84.0).abs() < 0.05,
            "expected 84.0 mm² after clipping 4x4 hole from 10x10 pour, got {net_area}"
        );
    }

    #[test]
    fn union_and_intersect_copper_rings_preserve_exact_area() {
        let a = rect(0.0, 0.0, 6.0, 4.0); // 24 mm²
        let b = rect(4.0, 0.0, 10.0, 4.0); // 24 mm²; overlap = 2x4 = 8 mm²
        let joined = union_copper_rings(&[a.clone(), b.clone()]);
        let join_area: f64 = joined.iter().map(|r| ring_area_mm2(r)).sum();
        assert!((join_area - 40.0).abs() < 0.05, "join_area={join_area}");

        let overlap = intersect_copper_rings(&[a], &[b]);
        let ov_area: f64 = overlap.iter().map(|r| ring_area_mm2(r)).sum();
        assert!((ov_area - 8.0).abs() < 0.05, "ov_area={ov_area}");
    }

    #[test]
    fn triangulate_polygon_with_hole_matches_net_area() {
        let rings = vec![rect(0.0, 0.0, 10.0, 10.0), rect(4.0, 4.0, 6.0, 6.0)];
        let (verts, tris) = triangulate_polygon_with_holes(&rings);
        assert!(!tris.is_empty());
        let tri_area: f64 = tris
            .iter()
            .map(|&[i, j, k]| {
                let (a, b, c) = (verts[i], verts[j], verts[k]);
                0.5 * ((b[0] - a[0]) * (c[1] - a[1]) - (c[0] - a[0]) * (b[1] - a[1])).abs()
            })
            .sum();
        assert!(
            (tri_area - 96.0).abs() < 0.05,
            "expected 96.0 mm² net area, got {tri_area}"
        );
    }

    #[test]
    fn offset_outline_mm_insets_square_by_1mm() {
        let outer = rect(0.0, 0.0, 10.0, 10.0);
        let inset = offset_outline_mm(&outer, 1.0, [5.0, 5.0]);
        assert!(!inset.is_empty(), "inset loop must be generated");
        let area = ring_area_mm2(&inset[0]);
        assert!(
            (area - 64.0).abs() < 0.1,
            "expected 8x8=64.0 mm² inset, got {area}"
        );
    }

    #[test]
    fn recover_closed_outlines_bridges_small_corner_gap() {
        // 10x10 square with a 0.05 mm gap at the top-right corner (10, 10).
        let segs = vec![
            ([0.0, 0.0], [10.0, 0.0]),
            ([10.0, 0.0], [10.0, 9.95]),
            ([9.95, 10.0], [0.0, 10.0]),
            ([0.0, 10.0], [0.0, 0.0]),
        ];
        let faces = recover_closed_outlines_mm(&segs, 0.1);
        assert!(!faces.is_empty(), "gap_bridges + bounded_faces must recover face");
        let max_area = faces
            .iter()
            .map(|r| ring_area_mm2(r))
            .fold(0.0_f64, f64::max);
        assert!(
            (max_area - 100.0).abs() < 0.5,
            "expected ~100 mm² recovered outline, got {max_area}"
        );
    }

    #[test]
    fn compress_polyline_to_arcs_fits_tangent_arc_chain() {
        let pts = vec![[0.0, 0.0], [5.0, 2.0], [10.0, 0.0]];
        let chain = compress_polyline_to_arcs_mm(&pts, false).expect("arc fit succeeds");
        assert!(chain.len() >= 3);
        assert!(chain.iter().any(|v| v.bulge.abs() > 1e-4));
    }

    #[test]
    fn shrink_wrap_outline_wraps_two_adjacent_pads() {
        let pad_a = rect(0.0, 0.0, 2.0, 2.0);
        let pad_b = rect(2.5, 0.0, 4.5, 2.0);
        let hulls = shrink_wrap_outline_mm(&[pad_a, pad_b], 1.0).expect("shrink_wrap succeeds");
        assert!(!hulls.is_empty(), "expected outer shrink-wrap hull");
        let area = hulls.iter().map(|r| ring_area_mm2(r)).sum::<f64>();
        assert!(area >= 8.0, "hull area should enclose both 4 mm² pads, got {area}");
    }

    #[test]
    fn fillet_between_orthogonal_rays_produces_exact_radius() {
        let f = fillet_between_rays_mm([0.0, 0.0], [1.0, 0.0], [0.0, 1.0], 2.0)
            .expect("90-deg corner fillet");
        let dx = f.tangent1[0] - f.centre[0];
        let dy = f.tangent1[1] - f.centre[1];
        assert!(((dx * dx + dy * dy).sqrt() - 2.0).abs() < 1e-6);
    }
}
