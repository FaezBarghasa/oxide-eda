//! Pure-Rust Minimum Spanning Tree (Prim's MST) ratsnest solver for PCB nets.

use oxide_types::schematic::Point;

/// Computes Euclidean MST edges `(u, v, distance_mm)` over `pads`.
pub fn compute_ratsnest_mst(pads: &[Point]) -> Vec<(usize, usize, f64)> {
    let n = pads.len();
    if n < 2 {
        return Vec::new();
    }
    let mut in_mst = vec![false; n];
    let mut min_dist = vec![f64::INFINITY; n];
    let mut parent = vec![0usize; n];
    min_dist[0] = 0.0;

    let mut edges = Vec::with_capacity(n - 1);
    for _ in 0..n {
        let mut u = None;
        let mut best = f64::INFINITY;
        for i in 0..n {
            if !in_mst[i] && min_dist[i] < best {
                best = min_dist[i];
                u = Some(i);
            }
        }
        let Some(u) = u else { break };
        in_mst[u] = true;
        if u != 0 {
            edges.push((parent[u], u, best));
        }
        for v in 0..n {
            if !in_mst[v] {
                let d = ((pads[u].x - pads[v].x).powi(2) + (pads[u].y - pads[v].y).powi(2)).sqrt();
                if d < min_dist[v] {
                    min_dist[v] = d;
                    parent[v] = u;
                }
            }
        }
    }
    edges
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ratsnest_mst_connects_collinear_pads_with_minimal_length() {
        let pads = vec![
            Point::new(0.0, 0.0),
            Point::new(10.0, 0.0),
            Point::new(3.0, 0.0),
        ];
        let edges = compute_ratsnest_mst(&pads);
        assert_eq!(edges.len(), 2);
        let total_len: f64 = edges.iter().map(|e| e.2).sum();
        assert!((total_len - 10.0).abs() < 1e-9);
    }
}
