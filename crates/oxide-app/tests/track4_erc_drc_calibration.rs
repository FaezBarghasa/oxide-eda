//! Track 4 calibration & companion negative tests for Easyduino_ESP32 vs KiCad 10.0.9.

use std::path::Path;

#[test]
fn easyduino_esp32_erc_and_drc_calibration() {
    let sch_path = Path::new(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../realworld-test/kicad/easyduino/ESP32/Easyduino_ESP32.kicad_sch"
    ));
    let pcb_path = Path::new(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../realworld-test/kicad/easyduino/ESP32/Easyduino_ESP32.kicad_pcb"
    ));
    if !sch_path.exists() || !pcb_path.exists() {
        eprintln!("skipping easyduino_esp32_erc_and_drc_calibration: corpus absent");
        return;
    }

    // 1. ERC breakdown on Easyduino_ESP32.kicad_sch
    let sch_text = std::fs::read_to_string(sch_path).expect("read sch");
    let sheet = oxide_sexpr_importer::parse_sexpr_schematic(&sch_text).expect("parse sch");
    let erc_viols = oxide_erc::run(&sheet);
    let mut erc_by_kind = std::collections::BTreeMap::<String, usize>::new();
    for v in &erc_viols {
        *erc_by_kind.entry(format!("{:?}", v.rule)).or_default() += 1;
    }
    eprintln!(
        "Easyduino_ESP32 ERC total={}: {:?}",
        erc_viols.len(),
        erc_by_kind
    );
    for v in erc_viols.iter().take(25) {
        eprintln!("  {:?}: {}", v.rule, v.message);
    }

    // 2. DRC breakdown on Easyduino_ESP32.kicad_pcb
    let pcb_text = std::fs::read_to_string(pcb_path).expect("read pcb");
    let board = oxide_sexpr_importer::parse_sexpr_pcb(&pcb_text).expect("parse pcb");
    let cm = oxide_rules::ConstraintManager::standard_default();
    let drc_viols = cm.run_drc(&board);
    let mut drc_by_kind = std::collections::BTreeMap::<String, usize>::new();
    for v in &drc_viols {
        *drc_by_kind
            .entry(format!("{:?}", v.violation_type))
            .or_default() += 1;
    }
    eprintln!(
        "Easyduino_ESP32 2D DRC total={}: {:?}",
        drc_viols.len(),
        drc_by_kind
    );

    // 3D pad-derived AABB check (mirroring panel_controls/mod.rs)
    use oxide_physics::clearance_3d::{Aabb3d, Body3d, ClearanceEngine3d, Vec3};
    let bodies: Vec<Body3d> = oxide_renderer::pcb3d::drc_body_bounds_for_board(&board)
        .into_iter()
        .map(|(id, reference, lo, hi)| Body3d {
            id,
            reference,
            height_mm: hi[2] - lo[2],
            mesh: None,
            bvh: None,
            aabb: Aabb3d {
                min: Vec3::new(lo[0], lo[1], lo[2]),
                max: Vec3::new(hi[0], hi[1], hi[2]),
            },
        })
        .collect();
    let v3d_025 = ClearanceEngine3d::check_clearances(&bodies, 0.25, Some(10.0));
    let v3d_000 = ClearanceEngine3d::check_clearances(&bodies, 0.0, Some(10.0));
    eprintln!(
        "Easyduino_ESP32 3D clearance: @0.25mm={} @0.00mm={}",
        v3d_025.len(),
        v3d_000.len()
    );
    for v in v3d_000.iter().take(10) {
        eprintln!(
            "  overlap: {} vs {} ({:.2}mm)",
            v.item_a, v.item_b, v.actual_clearance_mm
        );
    }

    assert!(
        erc_viols.len() <= 15,
        "ERC expected <=15, got {}: {:?}",
        erc_viols.len(),
        erc_by_kind
    );
    assert!(
        drc_viols.len() + v3d_000.len() <= 12,
        "DRC expected <=12, got 2D={} + 3D={}",
        drc_viols.len(),
        v3d_000.len()
    );
}

#[test]
fn negative_rules_still_catch_real_shorts_width_and_overlap() {
    // 1. Trace width violation (0.10 mm < 0.15 mm standard default)
    let cm = oxide_rules::ConstraintManager::standard_default();
    assert!(
        cm.validate_trace_width("SIG", None, None, 100).is_err(),
        "0.10 mm trace must still trigger width violation"
    );

    // 2. Electrical clearance violation (0.05 mm < 0.15 mm standard default)
    assert!(
        cm.validate_clearance("NET_A", None, "NET_B", None, None, 50)
            .is_err(),
        "0.05 mm clearance must still trigger clearance violation"
    );

    // 3. Real overlapping 3D footprints must still fire at required = 0.0 mm
    use oxide_physics::clearance_3d::{Aabb3d, Body3d, ClearanceEngine3d, Vec3};
    let a = Body3d {
        id: "U1".into(),
        reference: "U1".into(),
        height_mm: 1.5,
        mesh: None,
        bvh: None,
        aabb: Aabb3d {
            min: Vec3::new(0.0, 0.0, 0.0),
            max: Vec3::new(5.0, 5.0, 1.5),
        },
    };
    let b = Body3d {
        id: "U2".into(),
        reference: "U2".into(),
        height_mm: 1.5,
        mesh: None,
        bvh: None,
        aabb: Aabb3d {
            min: Vec3::new(2.0, 2.0, 0.0),
            max: Vec3::new(7.0, 7.0, 1.5),
        },
    };
    let hits = ClearanceEngine3d::check_clearances(&[a, b], 0.0, Some(10.0));
    assert_eq!(hits.len(), 1, "overlapping 3D bodies must still fire");
}
