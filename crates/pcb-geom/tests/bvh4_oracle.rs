use pcb_geom::bvh4::{Aabb3d, Bvh4, BvhNode4, f64_to_f32_down, f64_to_f32_up};
use std::collections::BTreeSet;

#[test]
fn bvh4_node_is_exact_128_bytes_and_outward_rounding_is_conservative() {
    assert_eq!(std::mem::size_of::<BvhNode4>(), 128);
    assert_eq!(std::mem::align_of::<BvhNode4>(), 64);

    let vals = [0.1_f64, -0.1, 1.0 + 1e-12, -1.0 - 1e-12, 12345.6789012345];
    for v in vals {
        assert!((f64_to_f32_down(v) as f64) <= v);
        assert!((f64_to_f32_up(v) as f64) >= v);
    }
}

#[test]
fn bvh4_matches_brute_force_exact_hit_set_zero_false_negatives() {
    let mut state = 0x9E37_79B9_7F4A_7C15_u64;
    let mut next_f64 = || -> f64 {
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1);
        ((state >> 11) as f64) / ((1u64 << 53) as f64)
    };

    let mut aabbs = Vec::with_capacity(512);
    for _ in 0..512 {
        let x0 = next_f64() * 200.0;
        let y0 = next_f64() * 200.0;
        let z0 = next_f64() * 10.0;
        let dx = next_f64() * 8.0;
        let dy = next_f64() * 8.0;
        let dz = next_f64() * 2.0;
        aabbs.push(Aabb3d {
            min: [x0, y0, z0],
            max: [x0 + dx, y0 + dy, z0 + dz],
        });
    }

    let bvh = Bvh4::build(&aabbs);
    let mut bvh_hits = Vec::new();
    for _ in 0..100 {
        let qx = next_f64() * 190.0;
        let qy = next_f64() * 190.0;
        let qz = next_f64() * 9.0;
        let query = Aabb3d {
            min: [qx, qy, qz],
            max: [qx + 12.0, qy + 12.0, qz + 1.5],
        };
        bvh_hits.clear();
        bvh.query_aabb(query, &mut bvh_hits);
        let bvh_set: BTreeSet<u32> = bvh_hits.iter().copied().collect();
        let brute_set: BTreeSet<u32> = (0..aabbs.len() as u32)
            .filter(|&i| aabbs[i as usize].overlaps(query))
            .collect();
        assert_eq!(bvh_set, brute_set, "hit-set mismatch on query {query:?}");
    }
}
