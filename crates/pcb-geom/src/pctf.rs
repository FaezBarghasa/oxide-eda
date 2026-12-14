//! Clean-room polygon tessellation & hole subtraction matching AD26 `PCTF.dll` observable semantics.

use oxide_types::schematic::Point;

/// Signed shoelace area of a simple polygon.
pub fn signed_area(poly: &[Point]) -> f64 {
    if poly.len() < 3 {
        return 0.0;
    }
    let mut sum = 0.0;
    for i in 0..poly.len() {
        let a = poly[i];
        let b = poly[(i + 1) % poly.len()];
        sum += a.x * b.y - b.x * a.y;
    }
    0.5 * sum
}

/// Net area of `outer` polygon minus `holes` (AD26 `PCTF` area conservation invariant).
pub fn polygon_with_holes_area(outer: &[Point], holes: &[&[Point]]) -> f64 {
    if outer.len() < 3 {
        return 0.0;
    }
    let outer_area = signed_area(outer).abs();
    let hole_area: f64 = holes.iter().map(|h| signed_area(h).abs()).sum();
    (outer_area - hole_area).max(0.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pctf_square_minus_hole_conserves_area() {
        let outer = vec![
            Point::new(0.0, 0.0),
            Point::new(10.0, 0.0),
            Point::new(10.0, 10.0),
            Point::new(0.0, 10.0),
        ];
        let hole = vec![
            Point::new(3.0, 3.0),
            Point::new(7.0, 3.0),
            Point::new(7.0, 7.0),
            Point::new(3.0, 7.0),
        ];
        let area = polygon_with_holes_area(&outer, &[&hole]);
        assert!((area - 84.0).abs() < 1e-9);
        assert_eq!(polygon_with_holes_area(&[], &[&hole]), 0.0);
    }
}
