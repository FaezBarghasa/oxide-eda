//! Pure-Rust Minimum Spanning Tree (Prim's MST) ratsnest solver for PCB nets.
//! Uses `rstar::RTree` lazy-heap Prim (from `alplabai/signex:trunk` #3842) for large nets (`n > 24`).

use std::cmp::Reverse;
use std::collections::BinaryHeap;

use oxide_types::schematic::Point;
use rstar::{AABB, PointDistance, RTree, RTreeObject};

#[derive(Clone, Copy)]
struct PadEntry {
    idx: usize,
    x: f64,
    y: f64,
}

impl RTreeObject for PadEntry {
    type Envelope = AABB<[f64; 2]>;

    fn envelope(&self) -> Self::Envelope {
        AABB::from_point([self.x, self.y])
    }
}

impl PointDistance for PadEntry {
    fn distance_2(&self, point: &[f64; 2]) -> f64 {
        let dx = self.x - point[0];
        let dy = self.y - point[1];
        dx * dx + dy * dy
    }
}

#[derive(Clone, Copy, PartialEq)]
struct HeapEdge {
    dist_sq: f64,
    u: usize,
    v: usize,
}

impl Eq for HeapEdge {}

impl Ord for HeapEdge {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.dist_sq
            .total_cmp(&other.dist_sq)
            .then_with(|| self.u.cmp(&other.u))
            .then_with(|| self.v.cmp(&other.v))
    }
}

impl PartialOrd for HeapEdge {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

/// Computes Euclidean MST edges `(u, v, distance_mm)` over `pads`.
pub fn compute_ratsnest_mst(pads: &[Point]) -> Vec<(usize, usize, f64)> {
    let n = pads.len();
    if n < 2 {
        return Vec::new();
    }
    if n > 24 {
        return compute_ratsnest_mst_rtree(pads);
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

/// Exact Euclidean MST via lazy-heap Prim backed by `rstar::RTree` ($O(N \log N)$).
fn compute_ratsnest_mst_rtree(pads: &[Point]) -> Vec<(usize, usize, f64)> {
    let n = pads.len();
    let entries: Vec<PadEntry> = pads
        .iter()
        .enumerate()
        .skip(1)
        .map(|(idx, p)| PadEntry {
            idx,
            x: p.x,
            y: p.y,
        })
        .collect();
    let mut rtree = RTree::bulk_load(entries);
    let mut in_mst = vec![false; n];
    in_mst[0] = true;

    let mut heap = BinaryHeap::new();
    if let Some(nn) = rtree.nearest_neighbor(&[pads[0].x, pads[0].y]) {
        heap.push(Reverse(HeapEdge {
            dist_sq: nn.distance_2(&[pads[0].x, pads[0].y]),
            u: 0,
            v: nn.idx,
        }));
    }

    let mut edges = Vec::with_capacity(n - 1);
    while edges.len() < n - 1 {
        let Some(Reverse(top)) = heap.pop() else {
            break;
        };
        if in_mst[top.v] {
            if let Some(nn) = rtree.nearest_neighbor(&[pads[top.u].x, pads[top.u].y]) {
                heap.push(Reverse(HeapEdge {
                    dist_sq: nn.distance_2(&[pads[top.u].x, pads[top.u].y]),
                    u: top.u,
                    v: nn.idx,
                }));
            }
            continue;
        }
        in_mst[top.v] = true;
        rtree.remove(&PadEntry {
            idx: top.v,
            x: pads[top.v].x,
            y: pads[top.v].y,
        });
        edges.push((top.u, top.v, top.dist_sq.sqrt()));

        for src in [top.u, top.v] {
            if let Some(nn) = rtree.nearest_neighbor(&[pads[src].x, pads[src].y]) {
                heap.push(Reverse(HeapEdge {
                    dist_sq: nn.distance_2(&[pads[src].x, pads[src].y]),
                    u: src,
                    v: nn.idx,
                }));
            }
        }
    }
    edges
}

impl PartialEq for PadEntry {
    fn eq(&self, other: &Self) -> bool {
        self.idx == other.idx && self.x == other.x && self.y == other.y
    }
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

    #[test]
    fn ratsnest_mst_rtree_handles_large_net() {
        let pads: Vec<Point> = (0..64)
            .map(|i| Point::new((i % 8) as f64 * 2.0, (i / 8) as f64 * 2.0))
            .collect();
        let edges = compute_ratsnest_mst(&pads);
        assert_eq!(edges.len(), 63);
        let total_len: f64 = edges.iter().map(|e| e.2).sum();
        assert!((total_len - 126.0).abs() < 1e-6);
    }
}
