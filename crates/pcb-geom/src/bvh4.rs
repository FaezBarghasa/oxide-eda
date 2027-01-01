//! Cache-aligned 128-byte (2-cache-line) 4-wide SoA AABB BVH (`Bvh4` / `BvhNode4`).
//!
//! Ported from `wrong-nebula/sculta` v0.6.0 (`crates/oxide-cad-core/src/bvh4.rs`, MIT License).
//!
//! Each [`BvhNode4`] packs 4 child AABBs in `[f32; 4]` SoA layout with IEEE-754 outward
//! rounding (`min` rounded toward `-inf`, `max` rounded toward `+inf`) so broad-phase
//! pruning can never produce a false negative relative to exact `f64` leaf bounds.

/// Sentinel child index marking an unused lane in [`BvhNode4`].
pub const EMPTY_CHILD: u32 = u32::MAX;

/// Maximum primitives grouped inline in a single leaf lane before splitting.
const MAX_LEAF_SIZE: usize = 4;

/// 128-byte (2-cache-line) 4-wide Structure-of-Arrays BVH node.
#[repr(C, align(64))]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BvhNode4 {
    pub min_x: [f32; 4],
    pub max_x: [f32; 4],
    pub min_y: [f32; 4],
    pub max_y: [f32; 4],
    pub min_z: [f32; 4],
    pub max_z: [f32; 4],
    /// For lane `k`:
    /// - `count[k] > 0`: leaf slice `indices[child[k] .. child[k] + count[k]]`.
    /// - `count[k] == 0 && child[k] != EMPTY_CHILD`: internal child `nodes[child[k]]`.
    /// - `count[k] == 0 && child[k] == EMPTY_CHILD`: empty lane.
    pub child: [u32; 4],
    pub count: [u32; 4],
}

const _: () = assert!(core::mem::size_of::<BvhNode4>() == 128);

impl BvhNode4 {
    pub const EMPTY: Self = Self {
        min_x: [f32::INFINITY; 4],
        max_x: [f32::NEG_INFINITY; 4],
        min_y: [f32::INFINITY; 4],
        max_y: [f32::NEG_INFINITY; 4],
        min_z: [f32::INFINITY; 4],
        max_z: [f32::NEG_INFINITY; 4],
        child: [EMPTY_CHILD; 4],
        count: [0; 4],
    };

    /// Branchless 4-lane AABB overlap mask (bit `k` set when lane `k` overlaps `query`).
    /// Hardware-accelerated 4-lane AABB overlap mask (`x86_64` SSE2 `__m128` 128-bit SIMD,
    /// scalar fallback on other targets). Bit `k` is set when lane `k` overlaps `[qmin, qmax]`.
    #[inline(always)]
    pub fn overlap_mask(&self, qmin: [f32; 3], qmax: [f32; 3]) -> u32 {
        #[cfg(target_arch = "x86_64")]
        unsafe {
            use core::arch::x86_64::{
                _mm_and_ps, _mm_cmpge_ps, _mm_cmple_ps, _mm_load_ps, _mm_movemask_ps, _mm_set1_ps,
            };
            let min_x = _mm_load_ps(self.min_x.as_ptr());
            let max_x = _mm_load_ps(self.max_x.as_ptr());
            let min_y = _mm_load_ps(self.min_y.as_ptr());
            let max_y = _mm_load_ps(self.max_y.as_ptr());
            let min_z = _mm_load_ps(self.min_z.as_ptr());
            let max_z = _mm_load_ps(self.max_z.as_ptr());

            let qx0 = _mm_set1_ps(qmin[0]);
            let qx1 = _mm_set1_ps(qmax[0]);
            let qy0 = _mm_set1_ps(qmin[1]);
            let qy1 = _mm_set1_ps(qmax[1]);
            let qz0 = _mm_set1_ps(qmin[2]);
            let qz1 = _mm_set1_ps(qmax[2]);

            let hx = _mm_and_ps(_mm_cmple_ps(min_x, qx1), _mm_cmpge_ps(max_x, qx0));
            let hy = _mm_and_ps(_mm_cmple_ps(min_y, qy1), _mm_cmpge_ps(max_y, qy0));
            let hz = _mm_and_ps(_mm_cmple_ps(min_z, qz1), _mm_cmpge_ps(max_z, qz0));
            _mm_movemask_ps(_mm_and_ps(_mm_and_ps(hx, hy), hz)) as u32
        }
        #[cfg(not(target_arch = "x86_64"))]
        {
            let mut mask = 0u32;
            for k in 0..4 {
                let hit = self.min_x[k] <= qmax[0]
                    && self.max_x[k] >= qmin[0]
                    && self.min_y[k] <= qmax[1]
                    && self.max_y[k] >= qmin[1]
                    && self.min_z[k] <= qmax[2]
                    && self.max_z[k] >= qmin[2];
                mask |= (hit as u32) << k;
            }
            mask
        }
    }
}

/// Round `f64` toward `-inf` as `f32`, preserving exact values.
#[inline]
pub fn f64_to_f32_down(v: f64) -> f32 {
    -f64_to_f32_up(-v)
}

/// Round `f64` toward `+inf` as `f32`, preserving exact values.
#[inline]
pub fn f64_to_f32_up(v: f64) -> f32 {
    let f = v as f32;
    let bits = f.to_bits();
    let next = if f.is_sign_negative() {
        bits.wrapping_sub(1)
    } else {
        bits.wrapping_add(1)
    };
    f32::from_bits(if (f as f64) < v { next } else { bits })
}

/// Axis-aligned bounding box in exact `f64` precision.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Aabb3d {
    pub min: [f64; 3],
    pub max: [f64; 3],
}

impl Aabb3d {
    pub fn empty() -> Self {
        Self {
            min: [f64::INFINITY; 3],
            max: [f64::NEG_INFINITY; 3],
        }
    }

    pub fn union(self, other: Self) -> Self {
        Self {
            min: [
                self.min[0].min(other.min[0]),
                self.min[1].min(other.min[1]),
                self.min[2].min(other.min[2]),
            ],
            max: [
                self.max[0].max(other.max[0]),
                self.max[1].max(other.max[1]),
                self.max[2].max(other.max[2]),
            ],
        }
    }

    #[inline]
    pub fn center(self, axis: usize) -> f64 {
        0.5 * (self.min[axis] + self.max[axis])
    }

    #[inline]
    pub fn overlaps(self, other: Self) -> bool {
        self.min[0] <= other.max[0]
            && self.max[0] >= other.min[0]
            && self.min[1] <= other.max[1]
            && self.max[1] >= other.min[1]
            && self.min[2] <= other.max[2]
            && self.max[2] >= other.min[2]
    }
}

/// Flat 4-wide BVH over arbitrary indexed 3D AABBs.
#[derive(Clone, Debug, Default)]
pub struct Bvh4 {
    pub nodes: Vec<BvhNode4>,
    pub indices: Vec<u32>,
    prim_aabbs: Vec<Aabb3d>,
}

impl Bvh4 {
    pub fn build(aabbs: &[Aabb3d]) -> Self {
        if aabbs.is_empty() {
            return Self::default();
        }
        let mut order: Vec<u32> = (0..aabbs.len() as u32).collect();
        let mut bvh = Self {
            nodes: Vec::with_capacity((aabbs.len() / 3).max(1)),
            indices: Vec::with_capacity(aabbs.len()),
            prim_aabbs: aabbs.to_vec(),
        };
        let root_idx = bvh.nodes.len();
        bvh.nodes.push(BvhNode4::EMPTY);
        bvh.build_node(root_idx, &mut order);
        bvh
    }

    fn build_node(&mut self, node_idx: usize, order: &mut [u32]) {
        if order.len() <= MAX_LEAF_SIZE * 4 {
            let chunk = order.len().div_ceil(4).max(1);
            for (lane, slice) in order.chunks(chunk).take(4).enumerate() {
                let start = self.indices.len() as u32;
                let mut bb = Aabb3d::empty();
                for &id in slice {
                    bb = bb.union(self.prim_aabbs[id as usize]);
                    self.indices.push(id);
                }
                let node = &mut self.nodes[node_idx];
                node.min_x[lane] = f64_to_f32_down(bb.min[0]);
                node.max_x[lane] = f64_to_f32_up(bb.max[0]);
                node.min_y[lane] = f64_to_f32_down(bb.min[1]);
                node.max_y[lane] = f64_to_f32_up(bb.max[1]);
                node.min_z[lane] = f64_to_f32_down(bb.min[2]);
                node.max_z[lane] = f64_to_f32_up(bb.max[2]);
                node.child[lane] = start;
                node.count[lane] = slice.len() as u32;
            }
            return;
        }

        let mid_a = split_slice(&self.prim_aabbs, order).0.len();
        let (left, right) = order.split_at_mut(mid_a);
        let (c0, c1) = split_slice(&self.prim_aabbs, left);
        let (c2, c3) = split_slice(&self.prim_aabbs, right);
        let lens = [c0.len(), c1.len(), c2.len(), c3.len()];

        let mut offset = 0usize;
        for (lane, &len) in lens.iter().enumerate() {
            if len == 0 {
                continue;
            }
            let slice = &mut order[offset..offset + len];
            offset += len;
            let mut bb = Aabb3d::empty();
            for &id in slice.iter() {
                bb = bb.union(self.prim_aabbs[id as usize]);
            }
            if len <= MAX_LEAF_SIZE {
                let start = self.indices.len() as u32;
                self.indices.extend_from_slice(slice);
                let node = &mut self.nodes[node_idx];
                node.min_x[lane] = f64_to_f32_down(bb.min[0]);
                node.max_x[lane] = f64_to_f32_up(bb.max[0]);
                node.min_y[lane] = f64_to_f32_down(bb.min[1]);
                node.max_y[lane] = f64_to_f32_up(bb.max[1]);
                node.min_z[lane] = f64_to_f32_down(bb.min[2]);
                node.max_z[lane] = f64_to_f32_up(bb.max[2]);
                node.child[lane] = start;
                node.count[lane] = len as u32;
            } else {
                let child_idx = self.nodes.len();
                self.nodes.push(BvhNode4::EMPTY);
                {
                    let node = &mut self.nodes[node_idx];
                    node.min_x[lane] = f64_to_f32_down(bb.min[0]);
                    node.max_x[lane] = f64_to_f32_up(bb.max[0]);
                    node.min_y[lane] = f64_to_f32_down(bb.min[1]);
                    node.max_y[lane] = f64_to_f32_up(bb.max[1]);
                    node.min_z[lane] = f64_to_f32_down(bb.min[2]);
                    node.max_z[lane] = f64_to_f32_up(bb.max[2]);
                    node.child[lane] = child_idx as u32;
                    node.count[lane] = 0;
                }
                self.build_node(child_idx, slice);
            }
        }
    }

    /// Collect all primitive indices whose exact `f64` AABB overlaps `query`.
    pub fn query_aabb(&self, query: Aabb3d, out: &mut Vec<u32>) {
        if self.nodes.is_empty() {
            return;
        }
        let qmin = [
            f64_to_f32_down(query.min[0]),
            f64_to_f32_down(query.min[1]),
            f64_to_f32_down(query.min[2]),
        ];
        let qmax = [
            f64_to_f32_up(query.max[0]),
            f64_to_f32_up(query.max[1]),
            f64_to_f32_up(query.max[2]),
        ];
        // Zero-alloc fixed stack-local traversal (eliminates per-query heap Vec allocation).
        let mut stack = [0u32; 64];
        let mut sp = 1usize;
        while sp > 0 {
            sp -= 1;
            let ni = stack[sp];
            let node = &self.nodes[ni as usize];
            let mut mask = node.overlap_mask(qmin, qmax);
            while mask != 0 {
                let lane = mask.trailing_zeros() as usize;
                mask &= mask - 1;
                let count = node.count[lane];
                let child = node.child[lane];
                if count > 0 {
                    let start = child as usize;
                    let end = start + count as usize;
                    for &pid in &self.indices[start..end] {
                        if self.prim_aabbs[pid as usize].overlaps(query) {
                            out.push(pid);
                        }
                    }
                } else if child != EMPTY_CHILD && sp < stack.len() {
                    stack[sp] = child;
                    sp += 1;
                }
            }
        }
    }
}

fn split_slice<'a>(aabbs: &[Aabb3d], order: &'a mut [u32]) -> (&'a mut [u32], &'a mut [u32]) {
    if order.len() <= 1 {
        let len = order.len();
        return order.split_at_mut(len);
    }
    let mut cmin = [f64::INFINITY; 3];
    let mut cmax = [f64::NEG_INFINITY; 3];
    for &id in order.iter() {
        let bb = aabbs[id as usize];
        for axis in 0..3 {
            let c = bb.center(axis);
            cmin[axis] = cmin[axis].min(c);
            cmax[axis] = cmax[axis].max(c);
        }
    }
    let ex = cmax[0] - cmin[0];
    let ey = cmax[1] - cmin[1];
    let ez = cmax[2] - cmin[2];
    let axis = if ex >= ey && ex >= ez {
        0
    } else if ey >= ez {
        1
    } else {
        2
    };
    let mid = order.len() / 2;
    order.select_nth_unstable_by(mid, |&a, &b| {
        aabbs[a as usize]
            .center(axis)
            .total_cmp(&aabbs[b as usize].center(axis))
    });
    order.split_at_mut(mid)
}
