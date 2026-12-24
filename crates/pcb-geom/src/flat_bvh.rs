//! Cache-aligned 32-byte flat BVH over `i64`-nm AABBs with incremental leaf refit.
//!
//! At `N = 200,000` primitives, `~400,000` nodes * `32 B` = `12.8 MB`, fitting
//! entirely inside a modern desktop L3 cache (`32 MiB` on Ryzen 7 7745HX).

use crate::soa_arena::SoaArena;

/// Compact 32-byte BVH node stored in a flat contiguous array.
/// Coordinates are stored in `i32` micrometers (saturating outward) for tight cache density;
/// exact `i64`-nm checks always run at the leaf via [`SoaArena`].
#[repr(C, align(32))]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct FlatBvhNode {
    pub min_x_um: i32,
    pub min_y_um: i32,
    pub max_x_um: i32,
    pub max_y_um: i32,
    /// Left child index (internal) or primitive slot index (leaf).
    pub left_or_slot: u32,
    /// Right child index (internal) or `u32::MAX` (leaf marker).
    pub right_or_leaf: u32,
    pub parent: u32,
    pub layer_lo: u32,
}

const _: () = assert!(core::mem::size_of::<FlatBvhNode>() == 32);
const LEAF_MARKER: u32 = u32::MAX;
const NO_PARENT: u32 = u32::MAX;

#[inline]
fn nm_to_um_floor(nm: i64) -> i32 {
    nm.div_euclid(1000).clamp(i32::MIN as i64, i32::MAX as i64) as i32
}

#[inline]
fn nm_to_um_ceil(nm: i64) -> i32 {
    let q = nm.div_euclid(1000);
    let r = nm.rem_euclid(1000);
    let v = if r == 0 { q } else { q.saturating_add(1) };
    v.clamp(i32::MIN as i64, i32::MAX as i64) as i32
}

#[inline]
fn intersects(a: &FlatBvhNode, min_x: i32, min_y: i32, max_x: i32, max_y: i32) -> bool {
    a.min_x_um <= max_x && a.max_x_um >= min_x && a.min_y_um <= max_y && a.max_y_um >= min_y
}

#[derive(Debug, Default, Clone)]
pub struct FlatBvh {
    nodes: Vec<FlatBvhNode>,
    root: u32,
    slot_to_leaf: Vec<u32>,
}

impl FlatBvh {
    pub fn build(arena: &SoaArena, halo_nm: i64) -> Self {
        let mut items: Vec<(u32, i32, i32, i32, i32, i64, i64)> = Vec::new();
        for slot in 0..arena.len() {
            if let Some(p) = arena.get(slot as u32) {
                let (x0, y0, x1, y1) = p.aabb_expanded(halo_nm);
                let cx = (x0 + x1) / 2;
                let cy = (y0 + y1) / 2;
                items.push((
                    slot as u32,
                    nm_to_um_floor(x0),
                    nm_to_um_floor(y0),
                    nm_to_um_ceil(x1),
                    nm_to_um_ceil(y1),
                    cx,
                    cy,
                ));
            }
        }
        if items.is_empty() {
            return Self::default();
        }
        let mut bvh = Self {
            nodes: Vec::with_capacity(items.len() * 2),
            root: 0,
            slot_to_leaf: vec![u32::MAX; arena.len()],
        };
        let n = items.len();
        bvh.root = bvh.build_recursive(&mut items[..n], NO_PARENT);
        bvh
    }

    fn build_recursive(
        &mut self,
        items: &mut [(u32, i32, i32, i32, i32, i64, i64)],
        parent: u32,
    ) -> u32 {
        if items.len() == 1 {
            let (slot, x0, y0, x1, y1, _, _) = items[0];
            let idx = self.nodes.len() as u32;
            self.nodes.push(FlatBvhNode {
                min_x_um: x0,
                min_y_um: y0,
                max_x_um: x1,
                max_y_um: y1,
                left_or_slot: slot,
                right_or_leaf: LEAF_MARKER,
                parent,
                layer_lo: 0,
            });
            if (slot as usize) < self.slot_to_leaf.len() {
                self.slot_to_leaf[slot as usize] = idx;
            }
            return idx;
        }

        let (mut min_cx, mut max_cx) = (i64::MAX, i64::MIN);
        let (mut min_cy, mut max_cy) = (i64::MAX, i64::MIN);
        for it in items.iter() {
            min_cx = min_cx.min(it.5);
            max_cx = max_cx.max(it.5);
            min_cy = min_cy.min(it.6);
            max_cy = max_cy.max(it.6);
        }
        let split_x = (max_cx - min_cx) >= (max_cy - min_cy);
        let mid = items.len() / 2;
        items.select_nth_unstable_by_key(mid, |it| if split_x { it.5 } else { it.6 });

        let my_idx = self.nodes.len() as u32;
        self.nodes.push(FlatBvhNode::default());

        let (left_slice, right_slice) = items.split_at_mut(mid);
        let left = self.build_recursive(left_slice, my_idx);
        let right = self.build_recursive(right_slice, my_idx);
        let ln = self.nodes[left as usize];
        let rn = self.nodes[right as usize];
        self.nodes[my_idx as usize] = FlatBvhNode {
            min_x_um: ln.min_x_um.min(rn.min_x_um),
            min_y_um: ln.min_y_um.min(rn.min_y_um),
            max_x_um: ln.max_x_um.max(rn.max_x_um),
            max_y_um: ln.max_y_um.max(rn.max_y_um),
            left_or_slot: left,
            right_or_leaf: right,
            parent,
            layer_lo: 0,
        };
        my_idx
    }

    /// Incrementally refit a single leaf and bubble bounds up to the root in O(log N).
    /// Returns `false` if the slot was not previously indexed (caller should rebuild).
    pub fn refit_slot(&mut self, slot: u32, arena: &SoaArena, halo_nm: i64) -> bool {
        let Some(&leaf_idx) = self.slot_to_leaf.get(slot as usize) else {
            return false;
        };
        if leaf_idx == u32::MAX {
            return false;
        }
        let Some(p) = arena.get(slot) else {
            // Deleted slot: collapse box so it stops matching queries.
            let n = &mut self.nodes[leaf_idx as usize];
            n.min_x_um = i32::MAX;
            n.min_y_um = i32::MAX;
            n.max_x_um = i32::MIN;
            n.max_y_um = i32::MIN;
            let parent = n.parent;
            self.bubble_up(parent);
            return true;
        };
        let (x0, y0, x1, y1) = p.aabb_expanded(halo_nm);
        let n = &mut self.nodes[leaf_idx as usize];
        n.min_x_um = nm_to_um_floor(x0);
        n.min_y_um = nm_to_um_floor(y0);
        n.max_x_um = nm_to_um_ceil(x1);
        n.max_y_um = nm_to_um_ceil(y1);
        let parent = n.parent;
        self.bubble_up(parent);
        true
    }

    fn bubble_up(&mut self, mut cur: u32) {
        while cur != NO_PARENT {
            let n = self.nodes[cur as usize];
            let l = self.nodes[n.left_or_slot as usize];
            let r = self.nodes[n.right_or_leaf as usize];
            let next_min_x = l.min_x_um.min(r.min_x_um);
            let next_min_y = l.min_y_um.min(r.min_y_um);
            let next_max_x = l.max_x_um.max(r.max_x_um);
            let next_max_y = l.max_y_um.max(r.max_y_um);
            if next_min_x == n.min_x_um
                && next_min_y == n.min_y_um
                && next_max_x == n.max_x_um
                && next_max_y == n.max_y_um
            {
                break;
            }
            let m = &mut self.nodes[cur as usize];
            m.min_x_um = next_min_x;
            m.min_y_um = next_min_y;
            m.max_x_um = next_max_x;
            m.max_y_um = next_max_y;
            cur = m.parent;
        }
    }

    /// Query all primitive slots whose expanded AABBs overlap `(min_x..max_x, min_y..max_y)` in nm.
    pub fn query_nm(
        &self,
        min_x_nm: i64,
        min_y_nm: i64,
        max_x_nm: i64,
        max_y_nm: i64,
        out: &mut Vec<u32>,
    ) {
        if self.nodes.is_empty() {
            return;
        }
        let qx0 = nm_to_um_floor(min_x_nm);
        let qy0 = nm_to_um_floor(min_y_nm);
        let qx1 = nm_to_um_ceil(max_x_nm);
        let qy1 = nm_to_um_ceil(max_y_nm);

        let mut stack = [0u32; 64];
        let mut sp = 1usize;
        stack[0] = self.root;
        while sp > 0 {
            sp -= 1;
            let idx = stack[sp];
            let n = &self.nodes[idx as usize];
            if !intersects(n, qx0, qy0, qx1, qy1) {
                continue;
            }
            if n.right_or_leaf == LEAF_MARKER {
                out.push(n.left_or_slot);
            } else if sp + 2 <= stack.len() {
                stack[sp] = n.left_or_slot;
                stack[sp + 1] = n.right_or_leaf;
                sp += 2;
            }
        }
    }

    #[inline]
    pub fn node_count(&self) -> usize {
        self.nodes.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::soa_arena::{FLAG_ALIVE, PrimNm};

    fn mk(x: i64, y: i64) -> PrimNm {
        PrimNm {
            x0: x,
            y0: y,
            x1: x + 100_000,
            y1: y,
            radius_nm: 50_000,
            z_min_nm: 0,
            z_max_nm: 35_000,
            layer_mask: 1,
            net_id: 1,
            net_class: 0,
            flags: FLAG_ALIVE,
        }
    }

    #[test]
    fn build_query_and_refit() {
        let mut arena = SoaArena::new();
        for i in 0..100i64 {
            arena.insert(mk(i * 1_000_000, 0));
        }
        let mut bvh = FlatBvh::build(&arena, 100_000);
        let mut hits = Vec::new();
        bvh.query_nm(50_000_000, -200_000, 50_200_000, 200_000, &mut hits);
        assert!(hits.contains(&50));
        assert!(!hits.contains(&0));

        // Move slot 0 near 50 mm and refit incrementally.
        let prev = arena.get(0).unwrap();
        let next = mk(50_050_000, 0);
        arena.apply(crate::soa_arena::ArenaDelta::Update {
            slot: 0,
            prev,
            next,
        });
        assert!(bvh.refit_slot(0, &arena, 100_000));
        hits.clear();
        bvh.query_nm(50_000_000, -200_000, 50_200_000, 200_000, &mut hits);
        assert!(hits.contains(&0));
    }
}
