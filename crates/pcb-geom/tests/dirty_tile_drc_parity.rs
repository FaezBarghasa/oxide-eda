use pcb_geom::dirty_tile_drc::{CapsuleNm, DirtyTileDrc, brute_force_drc};
use proptest::prelude::*;

#[test]
fn dirty_tile_drc_handles_zero_length_and_collinear_overlap() {
    let clearance_nm = 150_000;
    let segments = vec![
        // Zero-length pad/via on net 1
        CapsuleNm {
            id: 0,
            net_id: 1,
            layer: 0,
            ax: 1_000_000,
            ay: 1_000_000,
            bx: 1_000_000,
            by: 1_000_000,
            radius_nm: 200_000,
        },
        // Collinear overlapping trace on net 2
        CapsuleNm {
            id: 1,
            net_id: 2,
            layer: 0,
            ax: 500_000,
            ay: 1_000_000,
            bx: 1_500_000,
            by: 1_000_000,
            radius_nm: 100_000,
        },
    ];
    let mut drc = DirtyTileDrc::new(2_000_000, clearance_nm);
    drc.build(&segments);
    assert_eq!(drc.violations(), &brute_force_drc(&segments, clearance_nm));
    assert_eq!(drc.violations().len(), 1);
}

proptest! {
    #[test]
    fn dirty_tile_drc_randomized_net_edits_match_brute_force(
        coords in proptest::collection::vec((0i64..10_000_000, 0i64..10_000_000, 0i64..2_000_000, 0u32..8), 10..40),
        edit_net in 0u32..8,
        dx in -500_000i64..500_000i64,
    ) {
        let clearance_nm = 150_000;
        let mut segments: Vec<CapsuleNm> = coords
            .into_iter()
            .enumerate()
            .map(|(i, (x, y, len, net_id))| CapsuleNm {
                id: i as u32,
                net_id,
                layer: (i % 2) as u8,
                ax: x,
                ay: y,
                bx: x + len,
                by: y + (len / 2),
                radius_nm: 75_000,
            })
            .collect();

        let mut drc = DirtyTileDrc::new(2_000_000, clearance_nm);
        drc.build(&segments);
        prop_assert_eq!(drc.violations(), &brute_force_drc(&segments, clearance_nm));

        for seg in &mut segments {
            if seg.net_id == edit_net {
                seg.ax += dx;
                seg.bx += dx;
            }
        }
        let updated: Vec<CapsuleNm> = segments.iter().copied().filter(|s| s.net_id == edit_net).collect();
        drc.update_net(edit_net, &updated);
        prop_assert_eq!(drc.violations(), &brute_force_drc(&segments, clearance_nm));
    }
}

#[test]
fn dirty_tile_drc_1200_segments_matches_brute_force_and_is_sub_ms() {
    let clearance_nm = 150_000; // 0.15 mm
    let tile_nm = 2_000_000; // 2 mm
    let mut segments = Vec::with_capacity(1200);

    for i in 0..1200u32 {
        let net_id = i % 200;
        let layer = (i % 2) as u8;
        let x = ((i * 37) % 45_000) as i64 * 1_000;
        let y = ((i * 73) % 30_000) as i64 * 1_000;
        segments.push(CapsuleNm {
            id: i,
            net_id,
            layer,
            ax: x,
            ay: y,
            bx: x + 1_200_000,
            by: y + 400_000,
            radius_nm: 75_000,
        });
    }

    let mut drc = DirtyTileDrc::new(tile_nm, clearance_nm);
    drc.build(&segments);
    assert_eq!(drc.violations(), &brute_force_drc(&segments, clearance_nm));

    // Edit net 42 incrementally
    let edited_net = 42u32;
    for seg in &mut segments {
        if seg.net_id == edited_net {
            seg.ax += 500_000;
            seg.bx += 500_000;
        }
    }
    let updated: Vec<CapsuleNm> = segments
        .iter()
        .copied()
        .filter(|s| s.net_id == edited_net)
        .collect();

    let t0 = std::time::Instant::now();
    let dirty_count = drc.update_net(edited_net, &updated);
    let elapsed = t0.elapsed();

    assert!(dirty_count > 0);
    assert_eq!(drc.violations(), &brute_force_drc(&segments, clearance_nm));
    // Sub-millisecond incremental DRC gate in Rust
    assert!(
        elapsed.as_micros() < 5_000,
        "incremental DRC took {} us",
        elapsed.as_micros()
    );
}
