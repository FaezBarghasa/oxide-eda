use pcb_geom::bvh4::{Aabb3d, Bvh4};
use std::collections::BTreeSet;
use std::time::Instant;

#[test]
fn bvh4_2048_primitives_zero_false_negatives_and_measured_latency() {
    let mut state = 0xD1B5_4A32_D192_ED03_u64;
    let mut next_f64 = || -> f64 {
        state = state
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        ((state >> 11) as f64) / ((1u64 << 53) as f64)
    };

    let n = 2048usize;
    let mut aabbs = Vec::with_capacity(n);
    for _ in 0..n {
        let x0 = next_f64() * 500.0;
        let y0 = next_f64() * 500.0;
        let z0 = next_f64() * 20.0;
        aabbs.push(Aabb3d {
            min: [x0, y0, z0],
            max: [
                x0 + next_f64() * 6.0,
                y0 + next_f64() * 6.0,
                z0 + next_f64() * 2.0,
            ],
        });
    }

    let queries: Vec<Aabb3d> = (0..250)
        .map(|_| {
            let x = next_f64() * 485.0;
            let y = next_f64() * 485.0;
            let z = next_f64() * 18.0;
            Aabb3d {
                min: [x, y, z],
                max: [x + 15.0, y + 15.0, z + 2.0],
            }
        })
        .collect();

    let bvh = Bvh4::build(&aabbs);
    let mut hits = Vec::new();

    let t_bvh = Instant::now();
    for &q in &queries {
        hits.clear();
        bvh.query_aabb(q, &mut hits);
    }
    let bvh_us = t_bvh.elapsed().as_secs_f64() * 1e6 / queries.len() as f64;

    let t_bf = Instant::now();
    let mut bf_hits = Vec::new();
    for &q in &queries {
        bf_hits.clear();
        for (i, bb) in aabbs.iter().enumerate() {
            if bb.overlaps(q) {
                bf_hits.push(i as u32);
            }
        }
    }
    let bf_us = t_bf.elapsed().as_secs_f64() * 1e6 / queries.len() as f64;

    eprintln!(
        "[bvh4_bench] N={n} Q={} bvh4={bvh_us:.2}us/q brute={bf_us:.2}us/q speedup={:.2}x",
        queries.len(),
        bf_us / bvh_us.max(1e-6)
    );

    // Differential zero-false-negative check on the first 50 queries.
    for &q in queries.iter().take(50) {
        hits.clear();
        bvh.query_aabb(q, &mut hits);
        let bvh_set: BTreeSet<u32> = hits.iter().copied().collect();
        let bf_set: BTreeSet<u32> = (0..aabbs.len() as u32)
            .filter(|&i| aabbs[i as usize].overlaps(q))
            .collect();
        assert_eq!(bvh_set, bf_set, "hit-set mismatch on {q:?}");
    }
}
