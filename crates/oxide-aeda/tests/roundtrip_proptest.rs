use oxide_aeda::{
    AedaDocument, AedaError, AspectBlock, AspectKind, BoardHeader, ContractOp, GridScalar,
    InvariantRule, ModuleDef, NetEntry, OxideFileKind, ParametricGeom, PartEntry, PinRole,
    PlacementEntry, ProvenanceEvent, RouteEntry, ShardDelta, ShardDeltaOp, Sid, SimEntry,
    Tier0Index, append_ledger_event, apply_delta_batch, apply_shard_delta, canonicalize,
    check_tier_a, deterministic_uuid_v5, emit_aeda, expand_modules, expand_parametric_primitives,
    parse_aeda_bytes, parse_delta_text, patch_param_literal_in_text, read_ledger_events,
    render_design_log_md, shard_document, write_aeda_atomic,
};
use proptest::prelude::*;

fn sample_board_doc() -> AedaDocument {
    let mut doc = AedaDocument {
        version: 2,
        unit_um: 100,
        board: BoardHeader {
            name: "iot-gateway-v2".into(),
            revision: "2.0".into(),
            layers: 4,
            size_u: "450x300".into(),
            corner_radius: "r15".into(),
            thickness: "th16".into(),
            stackup: "F:35/110:4.2/In1:GND:18/1200:4.4/In2:V3V3:18/110:4.2/B:35".into(),
        },
        parts: vec![
            PartEntry {
                id: "U1".into(),
                fp: "SOT23-5".into(),
                val: "3.3V".into(),
                mpn: "AP2112K-3.3TRG1".into(),
                spec: "600mA/6Vmax/250mVdo".into(),
                grp: "PWR".into(),
            },
            PartEntry {
                id: "D_ESD".into(),
                fp: "SOT23-6".into(),
                val: "USBLC6-2SC6".into(),
                mpn: "USBLC6-2SC6".into(),
                spec: "5V/ESD".into(),
                grp: "MCU".into(),
            },
        ],
        nets: vec![NetEntry {
            net: "USB_DP".into(),
            class: "diff:90ohm:w15:s15".into(),
            pins: vec!["D_ESD.IO1".into(), "J1.DP".into()],
        }],
        sim: vec![SimEntry {
            kind: "tb".into(),
            target: "tran_step".into(),
            expr: "I_V3V3=step(10m,250m,10u) -> V(V3V3)in[3.15,3.45]".into(),
        }],
        placement: vec![PlacementEntry {
            id: "U1".into(),
            x: "165".into(),
            y: "220".into(),
            rot: 0,
            side: "F".into(),
            locked: false,
        }],
        routes: vec![RouteEntry {
            net: "USB_DP".into(),
            width: "1.5".into(),
            path: "F:J1.DP h50 D_ESD.IO1".into(),
        }],
        ..Default::default()
    };
    canonicalize(&mut doc);
    doc
}

#[test]
fn extension_unification_maps_ox_aeda_and_legacy() {
    assert_eq!(
        OxideFileKind::from_extension("aeda"),
        Some(OxideFileKind::Aeda)
    );
    assert_eq!(
        OxideFileKind::from_extension(".oxprj"),
        Some(OxideFileKind::Project)
    );
    assert_eq!(
        OxideFileKind::from_extension("snxprj"),
        Some(OxideFileKind::Project)
    );
    assert_eq!(
        OxideFileKind::from_extension("docsch"),
        Some(OxideFileKind::Schematic)
    );
    assert_eq!(OxideFileKind::Project.extension(), "oxprj");
    assert!(OxideFileKind::is_legacy_extension("snxpcb"));
    assert!(OxideFileKind::is_legacy_extension(".docpcb"));
    assert!(!OxideFileKind::is_legacy_extension("oxpcb"));
}

#[test]
fn delta_batch_enforces_merkle_root_and_updates_atomically() {
    let mut doc = sample_board_doc();
    let base = doc.hashes.root.clone();

    let delta_txt = format!(
        "@H base={base}\n~P U1 mpn=TPS7A2033PDBVR val=3.3V\n~N USB_DP pins-=J1.DP pins+=U2.DP\n"
    );
    let batch = parse_delta_text(&delta_txt).unwrap();
    let new_root = apply_delta_batch(&mut doc, &batch).unwrap();
    assert_ne!(new_root, base);
    assert_eq!(
        doc.parts.iter().find(|p| p.id == "U1").unwrap().mpn,
        "TPS7A2033PDBVR"
    );

    // Replaying with stale base_root must fail cleanly with MerkleMismatch
    let err = apply_delta_batch(&mut doc, &batch).unwrap_err();
    assert!(matches!(err, AedaError::MerkleMismatch { .. }));
}

#[test]
fn deterministic_uuid_v5_is_stable() {
    let a = deterministic_uuid_v5("iot-gateway-v2", "part", "U1");
    let b = deterministic_uuid_v5("iot-gateway-v2", "part", "U1");
    let c = deterministic_uuid_v5("iot-gateway-v2", "part", "U2");
    assert_eq!(a, b);
    assert_ne!(a, c);
}

#[test]
fn provenance_ledger_and_atomic_write_round_trip() {
    let dir = tempfile::tempdir().unwrap();
    let board_path = dir.path().join("board.aeda");
    let ledger_path = dir.path().join("provenance.jsonl");

    let doc = sample_board_doc();
    write_aeda_atomic(&board_path, &doc).unwrap();
    let loaded = oxide_aeda::mmap_load_aeda(&board_path).unwrap();
    assert_eq!(loaded, doc);

    let ev = ProvenanceEvent {
        timestamp: "2026-12-21T13:55:00Z".into(),
        event_id: "evt-1".into(),
        actor: "agent".into(),
        action_type: "swap_ldo".into(),
        rationale: "Lower quiescent current".into(),
        requirement_id: Some("REQ-PWR-1".into()),
        base_root: "00000000".into(),
        new_root: doc.hashes.root.clone(),
        delta: "~P U1 mpn=TPS7A2033PDBVR".into(),
        validation_status: "PASS".into(),
        datasheet_sha256: Some("abc123".into()),
        override_flag: false,
    };
    append_ledger_event(&ledger_path, &ev).unwrap();
    let events = read_ledger_events(&ledger_path).unwrap();
    assert_eq!(events, vec![ev]);
    let md = render_design_log_md(&events);
    assert!(md.contains("swap_ldo"));
}

#[test]
fn pin_role_ontology_round_trip() {
    for role in [
        "vin", "vout", "gnd", "epad_gnd", "usb_dp", "i2c_sda", "rst_n", "esd_io",
    ] {
        assert_eq!(PinRole::parse(role).as_str(), role);
    }
}

#[test]
fn module_array_expansion_generates_concrete_channels() {
    let doc = AedaDocument {
        modules: vec![ModuleDef {
            name: "led_ch".into(),
            ports: vec!["IN".into(), "GND".into()],
            body_lines: vec![
                "P: R|R0603|1k|RC0603|1%| ; D|LED0603|GRN|LTST|2Vf".into(),
                "N: A|sig|R.2 D.A".into(),
                "L: R|0,0,0,F ; D|40,0,0,F".into(),
            ],
        }],
        parts: vec![PartEntry {
            id: "L[0..3]".into(),
            fp: "@M:led_ch".into(),
            val: "-".into(),
            mpn: "4ch".into(),
            spec: "dy=35".into(),
            grp: "LED".into(),
        }],
        placement: vec![PlacementEntry {
            id: "L[0..3]".into(),
            x: "350".into(),
            y: "70+35i".into(),
            rot: 0,
            side: "F".into(),
            locked: false,
        }],
        ..Default::default()
    };

    let expanded = expand_modules(&doc);
    assert_eq!(expanded.parts.len(), 8);
    assert_eq!(expanded.nets.len(), 4);
    assert_eq!(expanded.placement.len(), 8);
    assert!(expanded.parts.iter().any(|p| p.id == "L3_D"));
    assert_eq!(
        expanded
            .placement
            .iter()
            .find(|l| l.id == "L3_D")
            .unwrap()
            .x,
        "390"
    );
    assert_eq!(
        expanded
            .placement
            .iter()
            .find(|l| l.id == "L3_D")
            .unwrap()
            .y,
        "175"
    );
}

proptest! {
    #[test]
    fn grid_scalar_half_grid_round_trip(tenths in -50_000i64..50_000i64) {
        let g = GridScalar { tenths };
        let formatted = g.format_grid();
        let parsed = GridScalar::parse_grid(&formatted).unwrap();
        prop_assert_eq!(parsed, g);
    }

    #[test]
    fn aeda_canonical_round_trip(
        id in "[A-Z][0-9]{1,3}",
        val in "[0-9]{1,3}[kmuV]",
        x in 0i64..999,
        y in 0i64..999,
    ) {
        let mut doc = sample_board_doc();
        doc.parts.push(PartEntry {
            id: id.clone(),
            fp: "R0603".into(),
            val,
            mpn: "RC0603".into(),
            spec: "1%".into(),
            grp: "SENS".into(),
        });
        doc.placement.push(PlacementEntry {
            id,
            x: x.to_string(),
            y: y.to_string(),
            rot: 90,
            side: "F".into(),
            locked: false,
        });
        canonicalize(&mut doc);
        let text = emit_aeda(&doc);
        let parsed = parse_aeda_bytes(text.as_bytes()).unwrap();
        prop_assert_eq!(parsed, doc);
    }
}

#[test]
#[ignore]
fn print_sample_emit_for_docs() {
    println!("{}", emit_aeda(&sample_board_doc()));
}

#[test]
fn aspect_block_roundtrip_expand_and_literal_patch() {
    let mut doc = AedaDocument::default();
    let mut params = std::collections::BTreeMap::new();
    params.insert("target_z0".to_string(), "50 Ohm".to_string());
    params.insert("width".to_string(), "0.2 mm".to_string());
    doc.aspects.push(AspectBlock {
        kind: AspectKind::PcbGeometry,
        target: Sid("module.buck_5v.pcb".into()),
        params,
        geometry: vec![
            ParametricGeom::ViaArray {
                id: "vth".into(),
                rows: 2,
                cols: 3,
                pitch_mm: "0.8".into(),
                drill_mm: "0.3".into(),
                pad_mm: "0.6".into(),
            },
            ParametricGeom::Extrude {
                id: "body".into(),
                w_mm: "4.0".into(),
                h_mm: "4.0".into(),
                height_mm: "1.2".into(),
                offset_z_mm: "0.0".into(),
                material: "emc".into(),
            },
            ParametricGeom::DieRegion {
                id: "die".into(),
                w_mm: "1.2".into(),
                h_mm: "1.0".into(),
                thickness_mm: "0.2".into(),
                power_expr: "0.8 W".into(),
            },
        ],
        rules: vec![InvariantRule {
            op: ContractOp::Require,
            expr: "loop_area <= 12 mm2".into(),
        }],
        body_lines: Vec::new(),
        span: Default::default(),
    });
    canonicalize(&mut doc);
    let emitted = emit_aeda(&doc);
    let parsed = parse_aeda_bytes(emitted.as_bytes()).expect("parse aspect doc");
    assert_eq!(parsed.aspects.len(), 1);
    assert_eq!(parsed.aspects[0].target.0, "module.buck_5v.pcb");
    assert_eq!(
        parsed.aspects[0].params.get("width").map(String::as_str),
        Some("0.2 mm")
    );
    assert_eq!(parsed.aspects[0].geometry.len(), 3);
    assert_eq!(parsed.aspects[0].rules.len(), 1);

    let expanded = expand_parametric_primitives(&parsed.aspects[0]);
    assert_eq!(expanded.primitives_2d.len(), 6);
    assert_eq!(expanded.solids_3d.len(), 2);

    // Comment-preserving in-place literal patch
    let with_comment = format!("# keep this comment\n{emitted}");
    let patched =
        patch_param_literal_in_text(&with_comment, "module.buck_5v.pcb", "width", "0.45 mm")
            .expect("patch param");
    assert!(patched.starts_with("# keep this comment\n"));
    assert!(patched.contains("width = 0.45 mm"));

    // AST-level ShardDelta patch
    let mut d = parsed.clone();
    let delta = ShardDelta {
        shard_path: "modules/buck_5v/buck_5v.oxpcb".into(),
        base_hash: d.hashes.root.clone(),
        target_sid: Sid("module.buck_5v.pcb".into()),
        op: ShardDeltaOp::SetParam {
            key: "width".into(),
            value: "0.5 mm".into(),
        },
    };
    let new_root = apply_shard_delta(&mut d, &delta).expect("shard delta");
    assert_ne!(new_root, parsed.hashes.root);
    assert!(check_tier_a(&d, "buck_5v.oxpcb").is_empty());
}

#[test]
fn legacy_toml_fixtures_are_detected_cleanly() {
    let manifest_dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let root = manifest_dir.parent().unwrap().parent().unwrap();
    let r0805 = std::fs::read(root.join("assets/stock-library/footprints/R0805.oxfpt")).unwrap();
    let err = parse_aeda_bytes(&r0805).unwrap_err();
    assert!(matches!(err, AedaError::LegacyTomlFormat(_)));

    let rules = std::fs::read(root.join("assets/default.oxrul")).unwrap();
    let err = parse_aeda_bytes(&rules).unwrap_err();
    assert!(matches!(err, AedaError::LegacyTomlFormat(_)));
}

#[test]
fn sharded_index_cold_and_incremental_update() {
    let dir = tempfile::tempdir().unwrap();
    let mut doc = AedaDocument {
        board: BoardHeader {
            name: "buck_5v".into(),
            ..Default::default()
        },
        ..Default::default()
    };
    doc.aspects.push(AspectBlock {
        kind: AspectKind::PcbGeometry,
        target: Sid("module.buck_5v.pcb".into()),
        params: [("width".into(), "0.35 mm".into())].into_iter().collect(),
        geometry: Vec::new(),
        rules: Vec::new(),
        body_lines: Vec::new(),
        span: Default::default(),
    });
    doc.aspects.push(AspectBlock {
        kind: AspectKind::Thermal,
        target: Sid("module.buck_5v.therm".into()),
        params: [("i_rms".into(), "2.0 A".into())].into_iter().collect(),
        geometry: Vec::new(),
        rules: Vec::new(),
        body_lines: Vec::new(),
        span: Default::default(),
    });
    let written = shard_document(&doc, dir.path(), 0).expect("shard doc");
    assert_eq!(written.len(), 2);

    let (mut idx, mut ledger) = Tier0Index::build_cold(dir.path()).expect("cold index");
    assert_eq!(idx.shards.len(), 2);
    assert!(idx.estimated_tokens() < 600);
    let idx_path = idx.save(dir.path(), &ledger).expect("save index");
    assert!(idx_path.ends_with(".oxide/eda/index.json"));

    let hits = idx.query(Some("buck_5v"), Some(AspectKind::Thermal));
    assert_eq!(hits.len(), 1);

    let old_root = idx.root_hash.clone();
    std::fs::write(
        dir.path().join("buck_5v.oxpcb"),
        "#!aeda/2 u=100um\naspect pcb for module.buck_5v.pcb {\n  width = 0.6 mm\n}\n",
    )
    .unwrap();
    idx.update_shard(&mut ledger, dir.path(), "buck_5v.oxpcb")
        .expect("incremental update");
    assert_ne!(idx.root_hash, old_root);
}

#[test]
fn literal_patch_preserves_inline_comments_and_nested_braces() {
    let src = "\
#!aeda/2 u=100um
aspect pcb for module.buck.sw {
  meta {
    note = keep
  }
  width = 0.20 mm # switching node
}
";
    let patched = patch_param_literal_in_text(src, "module.buck.sw", "width", "0.45 mm")
        .expect("patch with nested braces and comment");
    assert!(patched.contains("width = 0.45 mm # switching node"));
    assert!(patched.contains("note = keep"));
}

#[test]
fn units_catch_compact_mismatch_without_spaces() {
    let mut doc = AedaDocument::default();
    doc.aspects.push(AspectBlock {
        kind: AspectKind::Contracts,
        target: Sid("module.bad.units".into()),
        params: [("bad".into(), "10mm+5V".into())].into_iter().collect(),
        geometry: Vec::new(),
        rules: Vec::new(),
        body_lines: Vec::new(),
        span: Default::default(),
    });
    let diags = check_tier_a(&doc, "bad.oxrul");
    assert!(diags.iter().any(|d| d.contract == "dimensional_units"));
}

#[test]
fn tier0_index_populates_modules_from_interface_aspects() {
    let manifest_dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let fixture_dir = manifest_dir
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .join("fixtures/sharded_buck_5v");
    let (idx, _ledger) = Tier0Index::build_cold(&fixture_dir).expect("cold index fixture");
    assert_eq!(idx.modules.len(), 1);
    assert_eq!(idx.modules[0].sid, "module.buck_5v");
    assert!(idx.modules[0].ports.contains(&"VIN".to_string()));
    assert!(idx.modules[0].shard_paths.len() >= 3);
}

proptest! {
    #[test]
    fn aspect_quantity_param_roundtrip(
        val in 1u32..500u32,
        sid_suffix in "[a-z][a-z0-9_]{1,8}",
    ) {
        let mut doc = AedaDocument::default();
        let sid = format!("module.{sid_suffix}.sw");
        let w = format!("{val} um");
        doc.aspects.push(AspectBlock {
            kind: AspectKind::PcbGeometry,
            target: Sid(sid.clone()),
            params: [("width".into(), w.clone())].into_iter().collect(),
            geometry: Vec::new(),
            rules: Vec::new(),
            body_lines: Vec::new(),
            span: Default::default(),
        });
        canonicalize(&mut doc);
        let text = emit_aeda(&doc);
        let parsed = parse_aeda_bytes(text.as_bytes()).unwrap();
        prop_assert_eq!(parsed.aspects.len(), 1);
        prop_assert_eq!(&parsed.aspects[0].target.0, &sid);
        prop_assert_eq!(parsed.aspects[0].params.get("width"), Some(&w));
    }
}

#[test]
fn cross_thread_structural_merkle_determinism() {
    let build_doc = || {
        let mut doc = AedaDocument::default();
        doc.board.name = "det_board".into();
        doc.aspects.push(AspectBlock {
            kind: AspectKind::Interface,
            target: Sid("module.buck".into()),
            params: [
                ("ports".into(), "VIN,VOUT,GND".into()),
                ("vin_max".into(), "24 V".into()),
            ]
            .into_iter()
            .collect(),
            geometry: Vec::new(),
            rules: Vec::new(),
            body_lines: Vec::new(),
            span: Default::default(),
        });
        doc.aspects.push(AspectBlock {
            kind: AspectKind::PcbGeometry,
            target: Sid("module.buck.sw".into()),
            params: [("width".into(), "0.45 mm".into())].into_iter().collect(),
            geometry: Vec::new(),
            rules: Vec::new(),
            body_lines: Vec::new(),
            span: Default::default(),
        });
        doc.aspects.push(AspectBlock {
            kind: AspectKind::Thermal,
            target: Sid("module.buck.therm".into()),
            params: [
                ("i_rms".into(), "2.5 A".into()),
                ("max_dt".into(), "20.0".into()),
            ]
            .into_iter()
            .collect(),
            geometry: Vec::new(),
            rules: Vec::new(),
            body_lines: Vec::new(),
            span: Default::default(),
        });
        doc
    };

    let results: Vec<(String, String)> = std::thread::scope(|s| {
        (0..4)
            .map(|_| {
                s.spawn(|| {
                    let shard_dir = tempfile::tempdir().expect("shard tempdir");
                    let pack_dir = tempfile::tempdir().expect("pack tempdir");
                    let doc = build_doc();

                    let written = shard_document(&doc, shard_dir.path(), 0).expect("shard");
                    assert_eq!(written.len(), 3);
                    let (idx, _ledger) = Tier0Index::build_cold(shard_dir.path()).expect("index");

                    let packed_path = pack_dir.path().join("packed.oxmod");
                    oxide_aeda::pack_module_inline(shard_dir.path(), &packed_path).expect("pack");
                    let packed_bytes = std::fs::read(&packed_path).expect("read packed");
                    let packed_hash = oxide_aeda::full_sha256_hex(&packed_bytes);

                    (idx.root_hash, packed_hash)
                })
            })
            .collect::<Vec<_>>()
            .into_iter()
            .map(|h| h.join().expect("thread join"))
            .collect()
    });

    let first = &results[0];
    for (i, r) in results.iter().enumerate().skip(1) {
        assert_eq!(
            r.0, first.0,
            "thread {i} shard root_hash differed from thread 0"
        );
        assert_eq!(
            r.1, first.1,
            "thread {i} packed module hash differed from thread 0"
        );
    }
}
