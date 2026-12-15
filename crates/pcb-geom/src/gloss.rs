//! Pure-Rust post-route polyline glossing (collinear & zero-length segment reduction).

use oxide_types::schematic::Point;

/// Removes redundant collinear and near-duplicate vertices from a routed polyline.
pub fn gloss_polyline(pts: &[Point]) -> Vec<Point> {
    if pts.len() <= 2 {
        return pts.to_vec();
    }
    let mut out = Vec::with_capacity(pts.len());
    out.push(pts[0]);
    for &p in &pts[1..] {
        let last = *out.last().unwrap();
        if (p.x - last.x).abs() < 1e-6 && (p.y - last.y).abs() < 1e-6 {
            continue;
        }
        if out.len() >= 2 {
            let a = out[out.len() - 2];
            let b = out[out.len() - 1];
            let cross = (b.x - a.x) * (p.y - b.y) - (b.y - a.y) * (p.x - b.x);
            if cross.abs() < 1e-6 {
                out.pop();
            }
        }
        out.push(p);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gloss_removes_collinear_and_duplicate_vertices() {
        let raw = vec![
            Point::new(0.0, 0.0),
            Point::new(5.0, 0.0),
            Point::new(5.0, 0.0),
            Point::new(10.0, 0.0),
            Point::new(10.0, 5.0),
        ];
        let glossed = gloss_polyline(&raw);
        assert_eq!(
            glossed,
            vec![
                Point::new(0.0, 0.0),
                Point::new(10.0, 0.0),
                Point::new(10.0, 5.0),
            ]
        );
    }
}
