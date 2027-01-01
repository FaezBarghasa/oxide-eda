//! Hot/cold triangle layout and `Bvh4`-localized CSG partitioner (zero `HashMap`).
//!
//! Adapted from `wrong-nebula/sculta` v0.6.0 (`crates/oxide-cad-core/src/boolean.rs`, MIT License).
//!
//! Splits operand A against operand B's `Bvh4` into:
//! - `a_hit`: triangles whose AABB overlaps at least one triangle AABB in B (must split/clip).
//! - `a_far`: guaranteed non-intersecting triangles (classified once via winding/ray parity).

use crate::bvh4::{Aabb3d, Bvh4};

/// Hot triangle geometry kept tight for BVH build and overlap passes.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TriHot {
    pub v: [[f64; 3]; 3],
    pub aabb: Aabb3d,
}

impl TriHot {
    pub fn new(v0: [f64; 3], v1: [f64; 3], v2: [f64; 3]) -> Self {
        let aabb = Aabb3d {
            min: [
                v0[0].min(v1[0]).min(v2[0]),
                v0[1].min(v1[1]).min(v2[1]),
                v0[2].min(v1[2]).min(v2[2]),
            ],
            max: [
                v0[0].max(v1[0]).max(v2[0]),
                v0[1].max(v1[1]).max(v2[1]),
                v0[2].max(v1[2]).max(v2[2]),
            ],
        };
        Self {
            v: [v0, v1, v2],
            aabb,
        }
    }
}

/// Cold per-triangle provenance touched only when emitting final kept fragments.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct TriMeta {
    pub tag_id: u32,
    pub mat_id: u16,
    pub surface_id: u32,
}

/// Result of `Bvh4`-localized overlap partitioning between two triangle operands.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LocalizedPartition {
    /// Indices into operand A that overlap at least one triangle AABB in operand B.
    pub a_hit: Vec<u32>,
    /// Indices into operand A guaranteed disjoint from operand B.
    pub a_far: Vec<u32>,
    /// Candidate overlapping triangle indices in B for each hit in `a_hit` (parallel index).
    pub b_candidates: Vec<Vec<u32>>,
}

/// Partition operand `a` into `a_hit` vs `a_far` against operand `b` using a 128 B `Bvh4`.
pub fn partition_localized(a: &[TriHot], b: &[TriHot]) -> LocalizedPartition {
    let b_aabbs: Vec<Aabb3d> = b.iter().map(|t| t.aabb).collect();
    let bvh_b = Bvh4::build(&b_aabbs);

    let mut out = LocalizedPartition::default();
    let mut hits = Vec::new();
    for (ai, ta) in a.iter().enumerate() {
        hits.clear();
        bvh_b.query_aabb(ta.aabb, &mut hits);
        if hits.is_empty() {
            out.a_far.push(ai as u32);
        } else {
            out.a_hit.push(ai as u32);
            out.b_candidates.push(hits.clone());
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn localized_partition_separates_hit_and_far_triangles() {
        let a = vec![
            TriHot::new([0.0, 0.0, 0.0], [2.0, 0.0, 0.0], [0.0, 2.0, 0.0]),
            TriHot::new([50.0, 50.0, 0.0], [52.0, 50.0, 0.0], [50.0, 52.0, 0.0]),
        ];
        let b = vec![TriHot::new(
            [0.5, 0.5, -1.0],
            [2.5, 0.5, -1.0],
            [0.5, 2.5, 1.0],
        )];

        let p = partition_localized(&a, &b);
        assert_eq!(p.a_hit, vec![0]);
        assert_eq!(p.a_far, vec![1]);
        assert_eq!(p.b_candidates, vec![vec![0]]);
    }
}
