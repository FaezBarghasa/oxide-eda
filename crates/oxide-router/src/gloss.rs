//! Route glossing pass: removes collinear intermediate vertices without increasing bends (P2.4).

use crate::homotopy::{HomotopyPath, PointNm};

#[inline]
fn collinear_i128(a: PointNm, b: PointNm, c: PointNm) -> bool {
    let cross = ((b.x - a.x) as i128) * ((c.y - a.y) as i128)
        - ((b.y - a.y) as i128) * ((c.x - a.x) as i128);
    cross == 0
}

/// Strip duplicate and exact-collinear intermediate vertices in canonical `i64` nm.
/// Guarantees `out.vertices.len() <= path.vertices.len()` and exact length preservation.
pub fn gloss_collinear(path: &HomotopyPath) -> HomotopyPath {
    if path.vertices.len() <= 2 {
        return path.clone();
    }
    let mut out: Vec<PointNm> = Vec::with_capacity(path.vertices.len());
    for &pt in &path.vertices {
        if out.last() == Some(&pt) {
            continue;
        }
        while out.len() >= 2 && collinear_i128(out[out.len() - 2], out[out.len() - 1], pt) {
            out.pop();
        }
        out.push(pt);
    }
    HomotopyPath {
        layer: path.layer,
        net_id: path.net_id,
        width_nm: path.width_nm,
        vertices: out,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn removes_collinear_vertices_and_preserves_length() {
        let p = HomotopyPath {
            layer: 0,
            net_id: 1,
            width_nm: 150_000,
            vertices: vec![
                PointNm::new(0, 0),
                PointNm::new(1_000_000, 0),
                PointNm::new(2_000_000, 0),
                PointNm::new(2_000_000, 0),
                PointNm::new(2_000_000, 1_000_000),
            ],
        };
        let g = gloss_collinear(&p);
        assert_eq!(g.vertices.len(), 3);
        assert!((g.length_mm() - p.length_mm()).abs() < 1e-9);
        assert_eq!(g.acid_trap_count(), 0);
    }
}
