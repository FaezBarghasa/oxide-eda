//! Real-world mega-board scale benchmark: 20 copper layers, 50,000 pads, 25,000 segments.
//! Run with:
//!   cargo test --offline --release -p pcb-geom --test mega_board_stress -- --nocapture

use pcb_geom::flat_bvh::FlatBvh;
use pcb_geom::soa_arena::{LayerId, NetId, SoaArena};
use std::time::Instant;

#[test]
fn mega_board_20_layers_50k_pads_25k_segments() {
    let layers: u32 = 20;
    let n_pads: usize = 50_000;
    let n_segs: usize = 25_000;

    let t_insert = Instant::now();
    let mut arena = SoaArena::new();
    for i in 0..n_pads {
        let col = (i % 250) as i64;
        let row = (i / 250) as i64;
        let cx = col * 1_200_000; // 1.2 mm pitch
        let cy = row * 1_200_000;
        let net = NetId((i % 2000) as u32);
        let layer = LayerId((i as u32) % layers);
        arena.push_pad(cx, cy, 400_000, 400_000, net, layer);
    }
    for i in 0..n_segs {
        let x0 = ((i % 250) as i64) * 1_200_000;
        let y0 = ((i / 250) as i64) * 1_200_000;
        let net = NetId((i % 2000) as u32);
        let layer = LayerId((i as u32) % layers);
        arena.push_track(x0, y0, x0 + 900_000, y0 + 250_000, 150_000, net, layer);
    }
    let insert_ms = t_insert.elapsed().as_secs_f64() * 1e3;

    let t_bvh = Instant::now();
    let bvh = FlatBvh::build(&arena);
    let bvh_ms = t_bvh.elapsed().as_secs_f64() * 1e3;

    let n_queries = 1_000usize;
    let t_q = Instant::now();
    let mut hits = 0usize;
    for q in 0..n_queries {
        let qx = ((q * 37) % 240) as i64 * 1_200_000;
        let qy = ((q * 19) % 190) as i64 * 1_200_000;
        hits += bvh
            .query_bbox([qx, qy, qx + 5_000_000, qy + 5_000_000])
            .len();
    }
    let q_us = t_q.elapsed().as_secs_f64() * 1e6 / n_queries as f64;

    let total_entities = arena.len();
    println!(
        "[MEGA-BOARD] layers={layers} pads={n_pads} segs={n_segs} total={total_entities} | insert={insert_ms:.2}ms | bvh_build={bvh_ms:.2}ms | avg_query={q_us:.2}us | total_hits={hits}"
    );
    assert_eq!(total_entities, n_pads + n_segs);
    assert!(hits > 0);
}
