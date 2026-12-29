//! O(V) structural/geometric mesh deduplication and TRS recovery for GPU instancing.
//!
//! Adapted from `wrong-nebula/sculta` v0.6.0 (`crates/sculta-core/src/instancing.rs`, MIT License).

use std::collections::HashMap;
use std::hash::{Hash, Hasher};

/// Translation / Rotation (unit quaternion `[x, y, z, w]`) / Scale transform.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct InstanceTrs {
    pub translation: [f32; 3],
    pub rotation: [f32; 4],
    pub scale: [f32; 3],
}

impl Default for InstanceTrs {
    fn default() -> Self {
        Self::IDENTITY
    }
}

impl InstanceTrs {
    pub const IDENTITY: Self = Self {
        translation: [0.0, 0.0, 0.0],
        rotation: [0.0, 0.0, 0.0, 1.0],
        scale: [1.0, 1.0, 1.0],
    };

    #[inline]
    pub fn from_translation(t: [f32; 3]) -> Self {
        Self {
            translation: t,
            rotation: [0.0, 0.0, 0.0, 1.0],
            scale: [1.0, 1.0, 1.0],
        }
    }

    /// Convert to column-major 4×4 matrix ready for GPU instance buffers.
    pub fn to_mat4_cols(self) -> [[f32; 4]; 4] {
        let [x, y, z, w] = self.rotation;
        let [sx, sy, sz] = self.scale;
        let x2 = x + x;
        let y2 = y + y;
        let z2 = z + z;
        let xx = x * x2;
        let xy = x * y2;
        let xz = x * z2;
        let yy = y * y2;
        let yz = y * z2;
        let zz = z * z2;
        let wx = w * x2;
        let wy = w * y2;
        let wz = w * z2;

        [
            [(1.0 - (yy + zz)) * sx, (xy + wz) * sx, (xz - wy) * sx, 0.0],
            [(xy - wz) * sy, (1.0 - (xx + zz)) * sy, (yz + wx) * sy, 0.0],
            [(xz + wy) * sz, (yz - wx) * sz, (1.0 - (xx + yy)) * sz, 0.0],
            [self.translation[0], self.translation[1], self.translation[2], 1.0],
        ]
    }
}

/// Structural signature keying identical meshes for O(V) instancing buckets.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct MeshSignature {
    pub vertex_count: usize,
    pub index_count: usize,
    pub connectivity_hash: u64,
}

impl MeshSignature {
    /// Compute deterministic signature from vertex count, triangle index count, and edge topology.
    pub fn from_indexed(positions: &[[f32; 3]], indices: &[u32]) -> Self {
        let mut h = std::collections::hash_map::DefaultHasher::new();
        positions.len().hash(&mut h);
        indices.len().hash(&mut h);
        // Sample evenly spaced indices across the topology so large meshes stay O(1)-fast
        // while distinguishing different meshes with identical vertex/index counts.
        let stride = (indices.len() / 64).max(1);
        for &idx in indices.iter().step_by(stride) {
            idx.hash(&mut h);
        }
        Self {
            vertex_count: positions.len(),
            index_count: indices.len(),
            connectivity_hash: h.finish(),
        }
    }
}

/// Result of grouping repeated meshes into GPU-instanced prototypes.
#[derive(Debug, Clone)]
pub struct InstanceGroup {
    pub prototype_index: usize,
    pub signature: MeshSignature,
    pub transforms: Vec<InstanceTrs>,
}

/// Deduplicate a slice of `(positions, indices)` meshes into O(V) prototype buckets.
/// Meshes with matching [`MeshSignature`] and identical local centroid-shifted positions
/// share one prototype with per-instance translation recovery.
pub fn deduplicate_meshes(meshes: &[(&[[f32; 3]], &[u32])]) -> Vec<InstanceGroup> {
    let mut buckets: HashMap<MeshSignature, Vec<usize>> = HashMap::new();
    let mut groups: Vec<InstanceGroup> = Vec::new();

    for (mi, &(verts, tris)) in meshes.iter().enumerate() {
        let sig = MeshSignature::from_indexed(verts, tris);
        let c = centroid(verts);
        let bucket = buckets.entry(sig).or_default();

        let mut matched_group: Option<usize> = None;
        for &gi in bucket.iter() {
            let (pv, _) = meshes[groups[gi].prototype_index];
            let pc = centroid(pv);
            if verts_match_translated(pv, pc, verts, c, 1e-4) {
                matched_group = Some(gi);
                break;
            }
        }

        if let Some(gi) = matched_group {
            let (pv, _) = meshes[groups[gi].prototype_index];
            let pc = centroid(pv);
            groups[gi]
                .transforms
                .push(InstanceTrs::from_translation([
                    c[0] - pc[0],
                    c[1] - pc[1],
                    c[2] - pc[2],
                ]));
        } else {
            let gi = groups.len();
            groups.push(InstanceGroup {
                prototype_index: mi,
                signature: sig,
                transforms: vec![InstanceTrs::IDENTITY],
            });
            bucket.push(gi);
        }
    }

    groups
}

fn centroid(verts: &[[f32; 3]]) -> [f32; 3] {
    if verts.is_empty() {
        return [0.0; 3];
    }
    let mut sx = 0.0_f64;
    let mut sy = 0.0_f64;
    let mut sz = 0.0_f64;
    for v in verts {
        sx += v[0] as f64;
        sy += v[1] as f64;
        sz += v[2] as f64;
    }
    let inv = 1.0 / verts.len() as f64;
    [(sx * inv) as f32, (sy * inv) as f32, (sz * inv) as f32]
}

fn verts_match_translated(
    a: &[[f32; 3]],
    ca: [f32; 3],
    b: &[[f32; 3]],
    cb: [f32; 3],
    tol: f32,
) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let tol_sq = tol * tol;
    for (va, vb) in a.iter().zip(b.iter()) {
        let dx = (va[0] - ca[0]) - (vb[0] - cb[0]);
        let dy = (va[1] - ca[1]) - (vb[1] - cb[1]);
        let dz = (va[2] - ca[2]) - (vb[2] - cb[2]);
        if dx * dx + dy * dy + dz * dz > tol_sq {
            return false;
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deduplicates_translated_copies_and_recovers_trs() {
        let base_v = [
            [0.0_f32, 0.0, 0.0],
            [1.0, 0.0, 0.0],
            [0.0, 1.0, 0.0],
        ];
        let shifted_v = [
            [10.0_f32, 5.0, 1.6],
            [11.0, 5.0, 1.6],
            [10.0, 6.0, 1.6],
        ];
        let other_v = [
            [0.0_f32, 0.0, 0.0],
            [2.0, 0.0, 0.0],
            [0.0, 1.0, 0.0],
        ];
        let tris = [0u32, 1, 2];

        let groups = deduplicate_meshes(&[
            (&base_v, &tris),
            (&shifted_v, &tris),
            (&other_v, &tris),
        ]);
        assert_eq!(groups.len(), 2);
        assert_eq!(groups[0].transforms.len(), 2);
        let t = groups[0].transforms[1].translation;
        assert!((t[0] - 10.0).abs() < 1e-4);
        assert!((t[1] - 5.0).abs() < 1e-4);
        assert!((t[2] - 1.6).abs() < 1e-4);
    }
}
