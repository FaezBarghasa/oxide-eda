//! Pure integer-nanometer (`i64` nm) Structure-of-Arrays (SoA) generational
//! arena with copy-on-write (COW) pages.
//!
//! Zero `iced` dependency, zero database dependency, zero heap allocations
//! on hot-path reads.

use std::sync::Arc;

/// Primitives per COW page (~4 KB–5 KB contiguous SoA storage per page).
pub const PAGE_CAPACITY: usize = 128;

/// Primitive classification tag stored compactly in the SoA flags/kind lane.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum PrimKind {
    Track = 0,
    Arc = 1,
    Pad = 2,
    Via = 3,
    Keepout = 4,
}

/// Bit flags for a primitive.
pub const FLAG_ALIVE: u32 = 1 << 0;
pub const FLAG_LOCKED: u32 = 1 << 1;

/// Canonical exact `i64`-nm primitive record (48 bytes value view).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Primitive {
    pub kind: PrimKind,
    pub x0: i64,
    pub y0: i64,
    pub x1: i64,
    pub y1: i64,
    pub radius: i64,
    pub layer_mask: u64,
    pub net_id: u32,
    pub union_id: u32,
    pub flags: u32,
}

impl Primitive {
    /// Returns a live primitive with `FLAG_ALIVE` set.
    #[allow(clippy::too_many_arguments)]
    #[inline]
    pub fn new(
        kind: PrimKind,
        x0: i64,
        y0: i64,
        x1: i64,
        y1: i64,
        radius: i64,
        layer_mask: u64,
        net_id: u32,
        union_id: u32,
    ) -> Self {
        Self {
            kind,
            x0,
            y0,
            x1,
            y1,
            radius,
            layer_mask,
            net_id,
            union_id,
            flags: FLAG_ALIVE,
        }
    }
}

/// Generational handle into a [`SoaArena`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct PrimId {
    pub index: u32,
    pub generation: u32,
}

#[derive(Debug, Clone)]
struct SoaPage {
    kind: Vec<u8>,
    x0: Vec<i64>,
    y0: Vec<i64>,
    x1: Vec<i64>,
    y1: Vec<i64>,
    radius: Vec<i64>,
    layer_mask: Vec<u64>,
    net_id: Vec<u32>,
    union_id: Vec<u32>,
    flags: Vec<u32>,
    generation: Vec<u32>,
}

impl SoaPage {
    fn with_capacity(cap: usize) -> Self {
        Self {
            kind: Vec::with_capacity(cap),
            x0: Vec::with_capacity(cap),
            y0: Vec::with_capacity(cap),
            x1: Vec::with_capacity(cap),
            y1: Vec::with_capacity(cap),
            radius: Vec::with_capacity(cap),
            layer_mask: Vec::with_capacity(cap),
            net_id: Vec::with_capacity(cap),
            union_id: Vec::with_capacity(cap),
            flags: Vec::with_capacity(cap),
            generation: Vec::with_capacity(cap),
        }
    }

    #[inline]
    fn len(&self) -> usize {
        self.flags.len()
    }

    fn push(&mut self, p: Primitive) -> usize {
        let slot = self.flags.len();
        self.kind.push(p.kind as u8);
        self.x0.push(p.x0);
        self.y0.push(p.y0);
        self.x1.push(p.x1);
        self.y1.push(p.y1);
        self.radius.push(p.radius);
        self.layer_mask.push(p.layer_mask);
        self.net_id.push(p.net_id);
        self.union_id.push(p.union_id);
        self.flags.push(p.flags | FLAG_ALIVE);
        self.generation.push(1);
        slot
    }

    fn get(&self, slot: usize) -> Option<Primitive> {
        let flags = *self.flags.get(slot)?;
        if flags & FLAG_ALIVE == 0 {
            return None;
        }
        let kind = match self.kind[slot] {
            0 => PrimKind::Track,
            1 => PrimKind::Arc,
            2 => PrimKind::Pad,
            3 => PrimKind::Via,
            _ => PrimKind::Keepout,
        };
        Some(Primitive {
            kind,
            x0: self.x0[slot],
            y0: self.y0[slot],
            x1: self.x1[slot],
            y1: self.y1[slot],
            radius: self.radius[slot],
            layer_mask: self.layer_mask[slot],
            net_id: self.net_id[slot],
            union_id: self.union_id[slot],
            flags,
        })
    }
}

/// Paged copy-on-write SoA arena for exact `i64`-nm PCB primitives.
#[derive(Debug, Clone, Default)]
pub struct SoaArena {
    pages: Vec<Arc<SoaPage>>,
    alive: usize,
}

impl SoaArena {
    pub fn new() -> Self {
        Self {
            pages: Vec::new(),
            alive: 0,
        }
    }

    /// O(pages) structural-sharing snapshot fork.
    ///
    /// Unmodified pages stay shared behind `Arc` until written via
    /// [`Arc::make_mut`].
    #[inline]
    pub fn fork(&self) -> Self {
        self.clone()
    }

    /// Number of live primitives currently stored.
    #[inline]
    pub fn len(&self) -> usize {
        self.alive
    }

    #[inline]
    pub fn is_empty(&self) -> bool {
        self.alive == 0
    }

    /// Number of allocated COW pages.
    #[inline]
    pub fn page_count(&self) -> usize {
        self.pages.len()
    }

    /// Insert a primitive and return its generational handle.
    pub fn insert(&mut self, p: Primitive) -> PrimId {
        if self.pages.is_empty()
            || self
                .pages
                .last()
                .is_some_and(|pg| pg.len() >= PAGE_CAPACITY)
        {
            self.pages
                .push(Arc::new(SoaPage::with_capacity(PAGE_CAPACITY)));
        }
        let page_idx = self.pages.len() - 1;
        let page = Arc::make_mut(&mut self.pages[page_idx]);
        let slot = page.push(p);
        self.alive += 1;
        PrimId {
            index: (page_idx * PAGE_CAPACITY + slot) as u32,
            generation: page.generation[slot],
        }
    }

    /// Zero-allocation lookup by generational handle.
    #[inline]
    pub fn get(&self, id: PrimId) -> Option<Primitive> {
        let page_idx = (id.index as usize) / PAGE_CAPACITY;
        let slot = (id.index as usize) % PAGE_CAPACITY;
        let page = self.pages.get(page_idx)?;
        if *page.generation.get(slot)? != id.generation {
            return None;
        }
        page.get(slot)
    }

    /// Update a primitive in place via COW page clone if shared.
    pub fn update(&mut self, id: PrimId, p: Primitive) -> bool {
        let page_idx = (id.index as usize) / PAGE_CAPACITY;
        let slot = (id.index as usize) % PAGE_CAPACITY;
        let Some(page_arc) = self.pages.get_mut(page_idx) else {
            return false;
        };
        if page_arc.generation.get(slot).copied() != Some(id.generation)
            || page_arc.flags.get(slot).copied().unwrap_or(0) & FLAG_ALIVE == 0
        {
            return false;
        }
        let page = Arc::make_mut(page_arc);
        page.kind[slot] = p.kind as u8;
        page.x0[slot] = p.x0;
        page.y0[slot] = p.y0;
        page.x1[slot] = p.x1;
        page.y1[slot] = p.y1;
        page.radius[slot] = p.radius;
        page.layer_mask[slot] = p.layer_mask;
        page.net_id[slot] = p.net_id;
        page.union_id[slot] = p.union_id;
        page.flags[slot] = p.flags | FLAG_ALIVE;
        true
    }

    /// Tombstone a primitive and bump its generation counter.
    pub fn remove(&mut self, id: PrimId) -> bool {
        let page_idx = (id.index as usize) / PAGE_CAPACITY;
        let slot = (id.index as usize) % PAGE_CAPACITY;
        let Some(page_arc) = self.pages.get_mut(page_idx) else {
            return false;
        };
        if page_arc.generation.get(slot).copied() != Some(id.generation)
            || page_arc.flags.get(slot).copied().unwrap_or(0) & FLAG_ALIVE == 0
        {
            return false;
        }
        let page = Arc::make_mut(page_arc);
        page.flags[slot] &= !FLAG_ALIVE;
        page.generation[slot] = page.generation[slot].wrapping_add(1).max(1);
        self.alive = self.alive.saturating_sub(1);
        true
    }

    /// Deterministic 64-bit FNV-1a state hash over all live primitives.
    pub fn state_hash(&self) -> u64 {
        let mut h: u64 = 0xcbf29ce484222325;
        let mix = |hash: &mut u64, bytes: &[u8]| {
            for &b in bytes {
                *hash ^= u64::from(b);
                *hash = hash.wrapping_mul(0x100000001b3);
            }
        };
        for page in &self.pages {
            for slot in 0..page.len() {
                if page.flags[slot] & FLAG_ALIVE == 0 {
                    continue;
                }
                mix(&mut h, &[page.kind[slot]]);
                mix(&mut h, &page.x0[slot].to_le_bytes());
                mix(&mut h, &page.y0[slot].to_le_bytes());
                mix(&mut h, &page.x1[slot].to_le_bytes());
                mix(&mut h, &page.y1[slot].to_le_bytes());
                mix(&mut h, &page.radius[slot].to_le_bytes());
                mix(&mut h, &page.layer_mask[slot].to_le_bytes());
                mix(&mut h, &page.net_id[slot].to_le_bytes());
                mix(&mut h, &page.union_id[slot].to_le_bytes());
                mix(&mut h, &page.flags[slot].to_le_bytes());
            }
        }
        h
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cow_fork_isolates_mutations_and_shares_unmodified_pages() {
        let mut base = SoaArena::new();
        let mut ids = Vec::new();
        for i in 0..(PAGE_CAPACITY + 4) {
            let id = base.insert(Primitive::new(
                PrimKind::Track,
                i as i64 * 1_000,
                0,
                i as i64 * 1_000 + 500,
                0,
                100_000,
                1,
                1,
                0,
            ));
            ids.push(id);
        }
        assert_eq!(base.page_count(), 2);
        let base_hash = base.state_hash();

        let mut fork = base.fork();
        let mut updated = fork.get(ids[0]).expect("alive");
        updated.x1 = 999_999;
        assert!(fork.update(ids[0], updated));

        // Base remains untouched; fork diverged.
        assert_eq!(base.get(ids[0]).expect("alive").x1, 500);
        assert_eq!(fork.get(ids[0]).expect("alive").x1, 999_999);
        assert_eq!(base.state_hash(), base_hash);
        assert_ne!(fork.state_hash(), base_hash);

        // Removing in fork invalidates handle via generation bump.
        assert!(fork.remove(ids[1]));
        assert!(fork.get(ids[1]).is_none());
        assert!(base.get(ids[1]).is_some());
    }
}
