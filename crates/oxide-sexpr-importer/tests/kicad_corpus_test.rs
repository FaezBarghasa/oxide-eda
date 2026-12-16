//! KiCad demo-corpus import bench (PLAN Phase 0.7, `KICAD-REVERSE.md` §4).
//!
//! `jetson-agx-thor-baseboard` is the extreme-scale import bench: 84.8 MB,
//! 1,125 footprints, 19,835 segments, 3,269 vias, 10 copper layers. Ground
//! truth counted from the file itself (KiCad 10.0.9 demo corpus).
//! Skips gracefully when KiCad isn't installed on the host.

use oxide_sexpr_importer::parse_sexpr_pcb;

const JETSON_DEMO: &str =
    "/usr/share/kicad/demos/jetson-agx-thor-baseboard/jetson-agx-thor-baseboard.kicad_pcb";

#[test]
fn parses_kicad_demo_jetson_agx_thor_baseboard() {
    let Ok(src) = std::fs::read_to_string(JETSON_DEMO) else {
        eprintln!("KiCad demo corpus absent at {JETSON_DEMO} — skipping");
        return;
    };

    let t0 = std::time::Instant::now();
    let board = parse_sexpr_pcb(&src).expect("parse jetson-agx-thor baseboard");
    let elapsed = t0.elapsed();

    // Ground truth (counted from the file; KiCad 10.0.9 demo corpus).
    assert_eq!(
        board.footprints.len(),
        1125,
        "jetson board must import all 1,125 footprints"
    );
    assert!(
        board.segments.len() >= 19_000,
        "jetson board must import ~19,835 track segments (found {})",
        board.segments.len()
    );
    assert_eq!(
        board.vias.len(),
        3235,
        "jetson board must import all 3,235 free vias (3,269 `(via` lines \
         minus 34 `(vias allowed)` keepout lines)"
    );

    // 10 copper layers (F.Cu, In1..In8, B.Cu) + user layers.
    let copper = board
        .layers
        .iter()
        .filter(|l| l.layer_type == "signal" || l.layer_type == "jumper")
        .count();
    assert!(
        copper >= 10,
        "jetson board must expose its 10-layer stackup (found {copper})"
    );
    assert!(
        (board.thickness - 1.711).abs() < 1e-6,
        "board thickness must round-trip (found {})",
        board.thickness
    );

    // Perf note: the headless Altium importer does a 13.6 MB .PcbDoc in
    // 10 ms; this 84.8 MB s-expr parse must stay in the same order of
    // magnitude, not minutes. Fail loudly if it degrades past 30 s.
    assert!(
        elapsed.as_secs() < 30,
        "jetson parse degraded: {} ms",
        elapsed.as_millis()
    );
    println!(
        "[KiCad Corpus] jetson-agx-thor: {} footprints, {} segments, {} vias, \
         {} layers, {:.1} MB parsed in {} ms",
        board.footprints.len(),
        board.segments.len(),
        board.vias.len(),
        board.layers.len(),
        src.len() as f64 / 1e6,
        elapsed.as_millis()
    );
}

#[test]
fn parses_kicad_demo_complex_hierarchy() {
    let path = "/usr/share/kicad/demos/complex_hierarchy/complex_hierarchy.kicad_sch";
    let Ok(src) = std::fs::read_to_string(path) else {
        eprintln!("KiCad demo corpus absent at {path} — skipping");
        return;
    };
    let sheet =
        oxide_sexpr_importer::parse_sexpr_schematic(&src).expect("parse complex_hierarchy sheet");
    assert!(
        !sheet.symbols.is_empty(),
        "hierarchy demo must import symbols"
    );
    println!(
        "[KiCad Corpus] complex_hierarchy: {} symbols imported",
        sheet.symbols.len()
    );
}
