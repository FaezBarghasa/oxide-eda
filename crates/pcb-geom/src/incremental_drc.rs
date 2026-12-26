//! Compiled Constraint Manager rule matrix & incremental exact `i64`/`i128` DRC engine.
//!
//! Guarantees `incremental_drc(dirty_slots) == full_drc(arena)` on every edit,
//! including 3D Z-axis span overlap checks and overflow-free `i128` math across `±10 m`.

use std::collections::BTreeSet;

use crate::dirty_tile_drc::{CapsuleNm, DrcViolationPair, capsules_violate_clearance};
use crate::flat_bvh::FlatBvh;
use crate::soa_arena::{PrimNm, SoaArena};

/// Flat compiled net-class × net-class clearance dispatch matrix (nanometers).
#[derive(Debug, Clone)]
pub struct RuleMatrix {
    pub class_count: usize,
    clearances_nm: Vec<i64>,
    pub default_clearance_nm: i64,
    pub max_clearance_nm: i64,
}

impl RuleMatrix {
    pub fn uniform(default_clearance_nm: i64) -> Self {
        Self {
            class_count: 1,
            clearances_nm: vec![default_clearance_nm],
            default_clearance_nm,
            max_clearance_nm: default_clearance_nm,
        }
    }

    pub fn with_classes(class_count: usize, default_clearance_nm: i64) -> Self {
        Self {
            class_count: class_count.max(1),
            clearances_nm: vec![default_clearance_nm; class_count.max(1) * class_count.max(1)],
            default_clearance_nm,
            max_clearance_nm: default_clearance_nm,
        }
    }

    pub fn set_clearance(&mut self, class_a: u16, class_b: u16, clearance_nm: i64) {
        let a = class_a as usize;
        let b = class_b as usize;
        if a < self.class_count && b < self.class_count {
            self.clearances_nm[a * self.class_count + b] = clearance_nm;
            self.clearances_nm[b * self.class_count + a] = clearance_nm;
            self.max_clearance_nm = self.max_clearance_nm.max(clearance_nm);
        }
    }

    #[inline]
    pub fn clearance_for(&self, class_a: u16, class_b: u16) -> i64 {
        let a = class_a as usize;
        let b = class_b as usize;
        if a < self.class_count && b < self.class_count {
            self.clearances_nm[a * self.class_count + b]
        } else {
            self.default_clearance_nm
        }
    }
}

#[inline]
fn prim_to_capsule(id: u32, p: &PrimNm, layer: u8) -> CapsuleNm {
    CapsuleNm {
        id,
        net_id: p.net_id,
        layer,
        ax: p.x0,
        ay: p.y0,
        bx: p.x1,
        by: p.y1,
        radius_nm: p.radius_nm,
    }
}

/// Exact 3D-aware clearance check between two canonical `PrimNm` primitives.
#[inline]
pub fn prims_violate_clearance(
    id_a: u32,
    a: &PrimNm,
    id_b: u32,
    b: &PrimNm,
    rules: &RuleMatrix,
) -> bool {
    if id_a == id_b || a.net_id == b.net_id {
        return false;
    }
    if !a.z_overlaps(b) {
        return false;
    }
    let shared_layers = a.layer_mask & b.layer_mask;
    if shared_layers == 0 {
        return false;
    }
    let layer = shared_layers.trailing_zeros() as u8;
    let clearance = rules.clearance_for(a.net_class, b.net_class);
    let ca = prim_to_capsule(id_a, a, layer);
    let cb = prim_to_capsule(id_b, b, layer);
    capsules_violate_clearance(&ca, &cb, clearance)
}

/// Full-board exact DRC oracle over `SoaArena` + `FlatBvh`.
pub fn full_drc(arena: &SoaArena, bvh: &FlatBvh, rules: &RuleMatrix) -> BTreeSet<DrcViolationPair> {
    let mut violations = BTreeSet::new();
    let mut candidates = Vec::with_capacity(64);
    for a_id in 0..arena.len() as u32 {
        let Some(a) = arena.get(a_id) else { continue };
        let (x0, y0, x1, y1) = a.aabb_expanded(rules.max_clearance_nm);
        candidates.clear();
        bvh.query_nm(x0, y0, x1, y1, &mut candidates);
        for &b_id in &candidates {
            if b_id <= a_id {
                continue;
            }
            if let Some(b) = arena.get(b_id)
                && prims_violate_clearance(a_id, &a, b_id, &b, rules)
            {
                violations.insert(DrcViolationPair::ordered(a_id, b_id));
            }
        }
    }
    violations
}

/// Incremental DRC update: removes stale pairs touching `dirty_slots` and re-checks only
/// primitives inside each dirty slot's expanded clearance halo.
pub fn incremental_drc(
    existing: &mut BTreeSet<DrcViolationPair>,
    dirty_slots: &[u32],
    arena: &SoaArena,
    bvh: &FlatBvh,
    rules: &RuleMatrix,
) {
    if dirty_slots.is_empty() {
        return;
    }
    let dirty_set: BTreeSet<u32> = dirty_slots.iter().copied().collect();
    existing.retain(|pair| !dirty_set.contains(&pair.a) && !dirty_set.contains(&pair.b));

    let mut candidates = Vec::with_capacity(64);
    for &a_id in &dirty_set {
        let Some(a) = arena.get(a_id) else { continue };
        let (x0, y0, x1, y1) = a.aabb_expanded(rules.max_clearance_nm);
        candidates.clear();
        bvh.query_nm(x0, y0, x1, y1, &mut candidates);
        for &b_id in &candidates {
            if b_id == a_id {
                continue;
            }
            if let Some(b) = arena.get(b_id)
                && prims_violate_clearance(a_id, &a, b_id, &b, rules)
            {
                existing.insert(DrcViolationPair::ordered(a_id, b_id));
            }
        }
    }
}

#[cfg(kani)]
mod kani_proofs {
    use super::*;
    use crate::soa_arena::{FLAG_ALIVE, MAX_COORD_NM};

    #[kani::proof]
    fn clearance_predicate_is_symmetric_and_overflow_free() {
        let ax0: i64 = kani::any();
        let ay0: i64 = kani::any();
        let bx0: i64 = kani::any();
        let by0: i64 = kani::any();
        kani::assume(ax0.abs() <= MAX_COORD_NM && ay0.abs() <= MAX_COORD_NM);
        kani::assume(bx0.abs() <= MAX_COORD_NM && by0.abs() <= MAX_COORD_NM);

        let a = PrimNm {
            x0: ax0,
            y0: ay0,
            x1: ax0,
            y1: ay0,
            radius_nm: 100_000,
            z_min_nm: 0,
            z_max_nm: 35_000,
            layer_mask: 1,
            net_id: 1,
            net_class: 0,
            flags: FLAG_ALIVE,
        };
        let b = PrimNm {
            x0: bx0,
            y0: by0,
            x1: bx0,
            y1: by0,
            radius_nm: 100_000,
            z_min_nm: 0,
            z_max_nm: 35_000,
            layer_mask: 1,
            net_id: 2,
            net_class: 0,
            flags: FLAG_ALIVE,
        };
        let rules = RuleMatrix::uniform(150_000);
        assert_eq!(
            prims_violate_clearance(0, &a, 1, &b, &rules),
            prims_violate_clearance(1, &b, 0, &a, &rules)
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::soa_arena::{ArenaDelta, FLAG_ALIVE};
    use proptest::prelude::*;

    // Test-fixture helper: 8 named coordinates keep call sites readable;
    // the arg count is deliberate, not a data-model smell.
    #[allow(clippy::too_many_arguments)]
    fn mk_prim(
        x0: i64,
        y0: i64,
        x1: i64,
        y1: i64,
        net: u32,
        class: u16,
        z0: i64,
        z1: i64,
    ) -> PrimNm {
        PrimNm {
            x0,
            y0,
            x1,
            y1,
            radius_nm: 100_000,
            z_min_nm: z0,
            z_max_nm: z1,
            layer_mask: 1,
            net_id: net,
            net_class: class,
            flags: FLAG_ALIVE,
        }
    }

    #[test]
    fn z_axis_non_overlap_prevents_false_violation() {
        let mut arena = SoaArena::new();
        arena.insert(mk_prim(0, 0, 1_000_000, 0, 1, 0, 0, 35_000));
        arena.insert(mk_prim(0, 0, 1_000_000, 0, 2, 0, 200_000, 235_000));
        let rules = RuleMatrix::uniform(150_000);
        let bvh = FlatBvh::build(&arena, rules.max_clearance_nm);
        assert!(full_drc(&arena, &bvh, &rules).is_empty());
    }

    proptest! {
        #[test]
        fn incremental_drc_matches_full_drc(
            moves in prop::collection::vec((0u32..16, -2_000_000i64..2_000_000i64, -2_000_000i64..2_000_000i64), 1..30)
        ) {
            let mut rules = RuleMatrix::with_classes(2, 150_000);
            rules.set_clearance(0, 1, 300_000);

            let mut arena = SoaArena::new();
            for i in 0..16u32 {
                arena.insert(mk_prim(
                    (i as i64 % 4) * 800_000,
                    (i as i64 / 4) * 800_000,
                    (i as i64 % 4) * 800_000 + 400_000,
                    (i as i64 / 4) * 800_000,
                    i + 1,
                    (i % 2) as u16,
                    0,
                    35_000,
                ));
            }
            let mut bvh = FlatBvh::build(&arena, rules.max_clearance_nm);
            let mut inc = full_drc(&arena, &bvh, &rules);

            for (slot, nx, ny) in moves {
                let prev = arena.get(slot).unwrap();
                let next = mk_prim(nx, ny, nx + 300_000, ny, prev.net_id, prev.net_class, 0, 35_000);
                arena.apply(ArenaDelta::Update { slot, prev, next });
                assert!(bvh.refit_slot(slot, &arena, rules.max_clearance_nm));
                incremental_drc(&mut inc, &[slot], &arena, &bvh, &rules);
                let oracle = full_drc(&arena, &bvh, &rules);
                prop_assert_eq!(&inc, &oracle);
            }
        }
    }
}
