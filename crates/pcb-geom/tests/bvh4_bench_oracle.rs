use pcb_geom::bvh4::{Aabb3d, Bvh4};
use pcb_geom::flat_bvh::FlatBvh;
use pcb_geom::soa_arena::{FLAG_ALIVE, PrimNm, SoaArena};
use std::collections::BTreeSet;
use std::time::Instant;

#[test]
fn bvh4_vs_flat_bvh_apples_to_apples_and_zero_false_negatives() {
    let mut state = 0xD1B5_4A32_D192_ED03_u64;
    let mut next_f64 = || -> f64 {
        state = state
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        ((state >> 11) as f64) / ((1u64 << 53) as f64)
    };

    let n = 2048usize;
    let mut aabbs = Vec::with_capacity(n);
    let mut arena = SoaArena::new();
    for i in 0..n {
        let x0 = next_f64() * 500.0;
        let y0 = next_f64() * 500.0;
        let dx = next_f64() * 6.0;
        let dy = next_f64() * 6.0;
        aabbs.push(Aabb3d {
            min: [x0, y0, 0.0],
            max: [x0 + dx, y0 + dy, 1.6],
        });
        arena.insert(PrimNm {
            x0: (x0 * 1_000_000.0) as i64,
            y0: (y0 * 1_000_000.0) as i64,
            x1: ((x0 + dx) * 1_000_000.0) as i64,
            y1: ((y0 + dy) * 1_000_000.0) as i64,
            radius_nm: 0,
            z_min_nm: 0,
            z_max_nm: 1_600_000,
            layer_mask: 1,
            net_id: i as u32,
            net_class: 0,
            flags: FLAG_ALIVE,
        });
    }

    let queries: Vec<Aabb3d> = (0..500)
        .map(|_| {
            let x = next_f64() * 485.0;
            let y = next_f64() * 485.0;
            Aabb3d {
                min: [x, y, 0.0],
                max: [x + 15.0, y + 15.0, 1.6],
            }
        })
        .collect();

    let bvh4 = Bvh4::build(&aabbs);
    let flat = FlatBvh::build(&arena, 0);

    let mut bvh_hits = Vec::new();
    let t_bvh4 = Instant::now();
    for &q in &queries {
        bvh_hits.clear();
        bvh4.query_aabb(q, &mut bvh_hits);
    }
    let bvh4_us = t_bvh4.elapsed().as_secs_f64() * 1e6 / queries.len() as f64;

    let mut flat_hits = Vec::new();
    let t_flat = Instant::now();
    for &q in &queries {
        flat_hits.clear();
        flat.query_nm(
            (q.min[0] * 1_000_000.0) as i64,
            (q.min[1] * 1_000_000.0) as i64,
            (q.max[0] * 1_000_000.0) as i64,
            (q.max[1] * 1_000_000.0) as i64,
            &mut flat_hits,
        );
    }
    let flat_us = t_flat.elapsed().as_secs_f64() * 1e6 / queries.len() as f64;

    eprintln!(
        "[bvh4_vs_flat] N={n} Q={} bvh4={bvh4_us:.2}us/q flat_bvh={flat_us:.2}us/q ratio={:.2}x",
        queries.len(),
        flat_us / bvh4_us.max(1e-6)
    );

    for &q in queries.iter().take(50) {
        bvh_hits.clear();
        bvh4.query_aabb(q, &mut bvh_hits);
        let bvh_set: BTreeSet<u32> = bvh_hits.iter().copied().collect();
        let bf_set: BTreeSet<u32> = (0..aabbs.len() as u32)
            .filter(|&i| aabbs[i as usize].overlaps(q))
            .collect();
        assert_eq!(bvh_set, bf_set, "hit-set mismatch on {q:?}");
    }
}
