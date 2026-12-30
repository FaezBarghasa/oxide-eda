//! Typed `oxide-eda` 2D PCB geometry operations backed directly by `ocs_geom`
//! (`i_overlay` polygon booleans, `cavalier_contours` offsetting, and hole-aware
//! ear-clipping triangulation — zero duplicated geometry code).

use ocs_geom::geom2d::{
    area_within, area_without, joined_areas, offset_polyline, signed_area, triangulate_rings,
    Polyline, PolylineVertex,
};
use oxide_types::schematic::Point;

/// Closed 2D ring in millimetres.
pub type RingMm = Vec<[f64; 2]>;

/// Convert `oxide-types` points to an `ocs_geom` ring.
pub fn points_to_ring(pts: &[Point]) -> RingMm {
    pts.iter().map(|p| [p.x, p.y]).collect()
}

/// Convert an `ocs_geom` ring back to `oxide-types` points.
pub fn ring_to_points(ring: &[[f64; 2]]) -> Vec<Point> {
    ring.iter().map(|&[x, y]| Point::new(x, y)).collect()
}

/// Unsigned enclosed area (mm²) of a closed ring via `ocs_geom::geom2d::signed_area`.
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
/// using `ocs_geom::geom2d::triangulate_rings` (even-odd fill with hole bridging).
pub fn triangulate_polygon_with_holes(rings: &[RingMm]) -> (Vec<[f64; 2]>, Vec<[usize; 3]>) {
    triangulate_rings(rings)
}

/// Offset a closed straight-segment outline ring by `distance_mm` toward `side_mm`
/// via `ocs_geom::geom2d::offset_polyline` (`cavalier_contours`).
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
}
