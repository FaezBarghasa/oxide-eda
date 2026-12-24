//! Generational Structure-of-Arrays (SoA) arena with 4 KiB copy-on-write (COW) pages.
//!
//! Stores canonical PCB copper primitives in exact `i64` nanometers (`±10 m = ±10^10 nm`)
//! so DRC, BVH queries, and GPU uploads share one deterministic representation.
//! `fork()` is O(page_count) refcount bumps (`Arc`), zero primitive copies.

use std::sync::Arc;

/// Page capacity tuned so the hot `i64` coordinate page is exactly 4 KiB (`512 * 8 B`).
pub const PAGE_CAP: usize = 512;
const _: () = assert!(PAGE_CAP * core::mem::size_of::<i64>() == 4096);

/// Primitive kind tag stored packed in `flags`.
pub const FLAG_ALIVE: u32 = 1 << 0;
pub const FLAG_ARC: u32 = 1 << 1;
pub const FLAG_PAD_RECT: u32 = 1 << 2;
pub const FLAG_VIA: u32 = 1 << 3;
pub const FLAG_KEEPOUT: u32 = 1 << 4;

/// Maximum board coordinate magnitude (`±10 m` in nm) guaranteeing overflow-free `i128` math.
pub const MAX_COORD_NM: i64 = 10_000_000_000;

/// Single canonical primitive view materialized from SoA lanes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PrimNm {
    pub x0: i64,
    pub y0: i64,
    pub x1: i64,
    pub y1: i64,
    pub radius_nm: i64,
    pub z_min_nm: i64,
    pub z_max_nm: i64,
    pub layer_mask: u64,
    pub net_id: u32,
    pub net_class: u16,
    pub flags: u32,
}

impl PrimNm {
    #[inline]
    pub fn aabb_expanded(&self, halo_nm: i64) -> (i64, i64, i64, i64) {
        let r = self.radius_nm.saturating_add(halo_nm);
        (
            self.x0.min(self.x1).saturating_sub(r),
            self.y0.min(self.y1).saturating_sub(r),
            self.x0.max(self.x1).saturating_add(r),
            self.y0.max(self.y1).saturating_add(r),
        )
    }

    #[inline]
    pub fn is_alive(&self) -> bool {
        (self.flags & FLAG_ALIVE) != 0
    }

    #[inline]
    pub fn z_overlaps(&self, other: &Self) -> bool {
        self.z_min_nm <= other.z_max_nm && self.z_max_nm >= other.z_min_nm
    }
}

/// 4 KiB COW page of `i64` values.
#[derive(Clone)]
struct PageI64(Arc<[i64; PAGE_CAP]>);

impl PageI64 {
    fn zeroed() -> Self {
        Self(Arc::new([0; PAGE_CAP]))
    }

    #[inline]
    fn get(&self, slot: usize) -> i64 {
        self.0[slot]
    }

    #[inline]
    fn set(&mut self, slot: usize, val: i64) {
        Arc::make_mut(&mut self.0)[slot] = val;
    }
}

#[derive(Clone)]
struct PageU64(Arc<[u64; PAGE_CAP]>);

impl PageU64 {
    fn zeroed() -> Self {
        Self(Arc::new([0; PAGE_CAP]))
    }

    #[inline]
    fn get(&self, slot: usize) -> u64 {
        self.0[slot]
    }

    #[inline]
    fn set(&mut self, slot: usize, val: u64) {
        Arc::make_mut(&mut self.0)[slot] = val;
    }
}

#[derive(Clone)]
struct PageU32(Arc<[u32; PAGE_CAP]>);

impl PageU32 {
    fn zeroed() -> Self {
        Self(Arc::new([0; PAGE_CAP]))
    }

    #[inline]
    fn get(&self, slot: usize) -> u32 {
        self.0[slot]
    }

    #[inline]
    fn set(&mut self, slot: usize, val: u32) {
        Arc::make_mut(&mut self.0)[slot] = val;
    }
}

#[derive(Clone)]
struct PageU16(Arc<[u16; PAGE_CAP]>);

impl PageU16 {
    fn zeroed() -> Self {
        Self(Arc::new([0; PAGE_CAP]))
    }

    #[inline]
    fn get(&self, slot: usize) -> u16 {
        self.0[slot]
    }

    #[inline]
    fn set(&mut self, slot: usize, val: u16) {
        Arc::make_mut(&mut self.0)[slot] = val;
    }
}

/// Generational SoA primitive arena backed by 4 KiB COW pages.
#[derive(Clone, Default)]
pub struct SoaArena {
    len: usize,
    x0: Vec<PageI64>,
    y0: Vec<PageI64>,
    x1: Vec<PageI64>,
    y1: Vec<PageI64>,
    radius_nm: Vec<PageI64>,
    z_min_nm: Vec<PageI64>,
    z_max_nm: Vec<PageI64>,
    layer_mask: Vec<PageU64>,
    net_id: Vec<PageU32>,
    net_class: Vec<PageU16>,
    flags: Vec<PageU32>,
    generations: Vec<PageU32>,
    free_list: Vec<u32>,
    dirty_slots: Vec<u32>,
}

/// Stable generational handle into [`SoaArena`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct PrimHandle {
    pub index: u32,
    pub generation: u32,
}

/// Reversible atomic delta matching `AedaDelta` semantics for speculative search & undo.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArenaDelta {
    Insert {
        slot: u32,
        prim: PrimNm,
    },
    Delete {
        slot: u32,
        prev: PrimNm,
    },
    Update {
        slot: u32,
        prev: PrimNm,
        next: PrimNm,
    },
}

impl ArenaDelta {
    #[inline]
    pub fn inverse(self) -> Self {
        match self {
            Self::Insert { slot, prim } => Self::Delete { slot, prev: prim },
            Self::Delete { slot, prev } => Self::Insert { slot, prim: prev },
            Self::Update { slot, prev, next } => Self::Update {
                slot,
                prev: next,
                next: prev,
            },
        }
    }

    #[inline]
    pub fn slot(self) -> u32 {
        match self {
            Self::Insert { slot, .. } | Self::Delete { slot, .. } | Self::Update { slot, .. } => {
                slot
            }
        }
    }
}

impl SoaArena {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_capacity_pages(pages: usize) -> Self {
        Self {
            len: 0,
            x0: Vec::with_capacity(pages),
            y0: Vec::with_capacity(pages),
            x1: Vec::with_capacity(pages),
            y1: Vec::with_capacity(pages),
            radius_nm: Vec::with_capacity(pages),
            z_min_nm: Vec::with_capacity(pages),
            z_max_nm: Vec::with_capacity(pages),
            layer_mask: Vec::with_capacity(pages),
            net_id: Vec::with_capacity(pages),
            net_class: Vec::with_capacity(pages),
            flags: Vec::with_capacity(pages),
            generations: Vec::with_capacity(pages),
            free_list: Vec::new(),
            dirty_slots: Vec::new(),
        }
    }

    /// O(page_count) COW snapshot fork — shares all untouched 4 KiB pages via `Arc`.
    #[inline]
    pub fn fork(&self) -> Self {
        self.clone()
    }

    #[inline]
    pub fn len(&self) -> usize {
        self.len
    }

    #[inline]
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// Drain mutated slot indices since last GPU/BVH sync.
    pub fn drain_dirty_slots(&mut self) -> Vec<u32> {
        core::mem::take(&mut self.dirty_slots)
    }

    fn ensure_slot(&mut self, slot: usize) {
        while slot >= self.x0.len() * PAGE_CAP {
            self.x0.push(PageI64::zeroed());
            self.y0.push(PageI64::zeroed());
            self.x1.push(PageI64::zeroed());
            self.y1.push(PageI64::zeroed());
            self.radius_nm.push(PageI64::zeroed());
            self.z_min_nm.push(PageI64::zeroed());
            self.z_max_nm.push(PageI64::zeroed());
            self.layer_mask.push(PageU64::zeroed());
            self.net_id.push(PageU32::zeroed());
            self.net_class.push(PageU16::zeroed());
            self.flags.push(PageU32::zeroed());
            self.generations.push(PageU32::zeroed());
        }
        if slot >= self.len {
            self.len = slot + 1;
        }
    }

    pub fn insert(&mut self, mut prim: PrimNm) -> PrimHandle {
        prim.flags |= FLAG_ALIVE;
        let idx = if let Some(reused) = self.free_list.pop() {
            reused as usize
        } else {
            self.len
        };
        self.ensure_slot(idx);
        let (p, o) = (idx / PAGE_CAP, idx % PAGE_CAP);
        let generation = self.generations[p].get(o).wrapping_add(1);
        self.generations[p].set(o, generation);
        self.write_raw(idx, prim);
        self.dirty_slots.push(idx as u32);
        PrimHandle {
            index: idx as u32,
            generation,
        }
    }

    fn write_raw(&mut self, idx: usize, prim: PrimNm) {
        let (p, o) = (idx / PAGE_CAP, idx % PAGE_CAP);
        self.x0[p].set(o, prim.x0);
        self.y0[p].set(o, prim.y0);
        self.x1[p].set(o, prim.x1);
        self.y1[p].set(o, prim.y1);
        self.radius_nm[p].set(o, prim.radius_nm);
        self.z_min_nm[p].set(o, prim.z_min_nm);
        self.z_max_nm[p].set(o, prim.z_max_nm);
        self.layer_mask[p].set(o, prim.layer_mask);
        self.net_id[p].set(o, prim.net_id);
        self.net_class[p].set(o, prim.net_class);
        self.flags[p].set(o, prim.flags);
    }

    #[inline]
    pub fn get(&self, slot: u32) -> Option<PrimNm> {
        let idx = slot as usize;
        if idx >= self.len {
            return None;
        }
        let (p, o) = (idx / PAGE_CAP, idx % PAGE_CAP);
        let flags = self.flags[p].get(o);
        if (flags & FLAG_ALIVE) == 0 {
            return None;
        }
        Some(PrimNm {
            x0: self.x0[p].get(o),
            y0: self.y0[p].get(o),
            x1: self.x1[p].get(o),
            y1: self.y1[p].get(o),
            radius_nm: self.radius_nm[p].get(o),
            z_min_nm: self.z_min_nm[p].get(o),
            z_max_nm: self.z_max_nm[p].get(o),
            layer_mask: self.layer_mask[p].get(o),
            net_id: self.net_id[p].get(o),
            net_class: self.net_class[p].get(o),
            flags,
        })
    }

    pub fn apply(&mut self, delta: ArenaDelta) {
        match delta {
            ArenaDelta::Insert { slot, mut prim } => {
                prim.flags |= FLAG_ALIVE;
                self.ensure_slot(slot as usize);
                self.write_raw(slot as usize, prim);
                self.dirty_slots.push(slot);
            }
            ArenaDelta::Delete { slot, .. } => {
                let idx = slot as usize;
                if idx < self.len {
                    let (p, o) = (idx / PAGE_CAP, idx % PAGE_CAP);
                    let next_flags = self.flags[p].get(o) & !FLAG_ALIVE;
                    self.flags[p].set(o, next_flags);
                    self.free_list.push(slot);
                    self.dirty_slots.push(slot);
                }
            }
            ArenaDelta::Update { slot, mut next, .. } => {
                next.flags |= FLAG_ALIVE;
                self.ensure_slot(slot as usize);
                self.write_raw(slot as usize, next);
                self.dirty_slots.push(slot);
            }
        }
    }

    pub fn undo(&mut self, delta: ArenaDelta) {
        self.apply(delta.inverse());
    }

    /// Deterministic 64-bit state hash across all alive primitives for undo/COW proofs.
    /// Uses FNV-1a (fast, dependency-free, identical across Linux/macOS/Windows).
    pub fn state_hash(&self) -> u64 {
        let mut h: u64 = 0xcbf29ce484222325;
        let mix = |h: &mut u64, v: u64| {
            *h ^= v;
            *h = h.wrapping_mul(0x100000001b3);
        };
        for slot in 0..self.len {
            if let Some(p) = self.get(slot as u32) {
                mix(&mut h, slot as u64);
                mix(&mut h, p.x0 as u64);
                mix(&mut h, p.y0 as u64);
                mix(&mut h, p.x1 as u64);
                mix(&mut h, p.y1 as u64);
                mix(&mut h, p.radius_nm as u64);
                mix(&mut h, p.z_min_nm as u64);
                mix(&mut h, p.z_max_nm as u64);
                mix(&mut h, p.layer_mask);
                mix(&mut h, p.net_id as u64);
                mix(&mut h, p.net_class as u64);
                mix(&mut h, p.flags as u64);
            }
        }
        h
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    fn sample_prim(x: i64, y: i64, net: u32) -> PrimNm {
        PrimNm {
            x0: x,
            y0: y,
            x1: x + 100_000,
            y1: y,
            radius_nm: 50_000,
            z_min_nm: 0,
            z_max_nm: 35_000,
            layer_mask: 1,
            net_id: net,
            net_class: 0,
            flags: FLAG_ALIVE,
        }
    }

    #[test]
    fn cow_fork_is_isolated() {
        let mut a = SoaArena::new();
        let h = a.insert(sample_prim(0, 0, 1));
        let h0 = a.state_hash();

        let mut b = a.fork();
        let prev = b.get(h.index).unwrap();
        let mut next = prev;
        next.x0 += 500_000;
        b.apply(ArenaDelta::Update {
            slot: h.index,
            prev,
            next,
        });

        assert_eq!(a.state_hash(), h0);
        assert_ne!(b.state_hash(), h0);
    }

    proptest! {
        #[test]
        fn undo_restores_exact_state_hash(
            ops in prop::collection::vec((0u32..16, -1_000_000i64..1_000_000i64, -1_000_000i64..1_000_000i64, 1u32..8), 1..64)
        ) {
            let mut arena = SoaArena::new();
            for i in 0..8u32 {
                arena.insert(sample_prim(i as i64 * 10_000, 0, i));
            }
            let baseline = arena.state_hash();
            let mut log = Vec::new();
            for (slot, dx, dy, net) in ops {
                let s = slot % 8;
                if let Some(prev) = arena.get(s) {
                    let next = sample_prim(prev.x0 + dx, prev.y0 + dy, net);
                    let d = ArenaDelta::Update { slot: s, prev, next };
                    arena.apply(d);
                    log.push(d);
                }
            }
            for d in log.into_iter().rev() {
                arena.undo(d);
            }
            prop_assert_eq!(arena.state_hash(), baseline);
        }
    }
}
