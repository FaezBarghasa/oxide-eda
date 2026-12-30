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

#[test]
fn parses_realworld_easyduino_esp32() {
    let sch_path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../realworld-test/kicad/easyduino/ESP32/Easyduino_ESP32.kicad_sch");
    let pcb_path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../realworld-test/kicad/easyduino/ESP32/Easyduino_ESP32.kicad_pcb");
    let Ok(sch_src) = std::fs::read_to_string(&sch_path) else {
        eprintln!("realworld-test absent at {} — skipping", sch_path.display());
        return;
    };
    let sheet = oxide_sexpr_importer::parse_sexpr_schematic(&sch_src)
        .expect("parse Easyduino_ESP32.kicad_sch");
    let bom_parts = sheet.symbols.iter().filter(|s| !s.is_power).count();
    let power_syms = sheet.symbols.iter().filter(|s| s.is_power).count();
    assert!(bom_parts > 0, "ESP32 schematic must have real BOM parts");
    assert!(
        power_syms > 0,
        "ESP32 schematic must classify power symbols separately"
    );
    assert!(
        sheet.lib_symbols.values().any(|l| !l.graphics.is_empty()),
        "lib_symbols must retain graphic primitives"
    );
    println!(
        "[Realworld] Easyduino_ESP32.kicad_sch: {} BOM parts, {} power symbols, {} lib_symbols",
        bom_parts,
        power_syms,
        sheet.lib_symbols.len()
    );

    if let Ok(pcb_src) = std::fs::read_to_string(&pcb_path) {
        let board = parse_sexpr_pcb(&pcb_src).expect("parse Easyduino_ESP32.kicad_pcb");
        assert!(
            !board.footprints.is_empty(),
            "ESP32 PCB must import footprints"
        );
        assert!(!board.segments.is_empty(), "ESP32 PCB must import segments");
        println!(
            "[Realworld] Easyduino_ESP32.kicad_pcb: {} footprints, {} segments, {} vias, {} texts",
            board.footprints.len(),
            board.segments.len(),
            board.vias.len(),
            board.texts.len()
        );
    }
}

#[test]
fn parses_rounded_rect_edge_cuts_with_gr_arc() {
    // 10 x 10 mm rounded rectangle built from 4 gr_line + 4 gr_arc segments.
    // Prior to R0, hitting the first gr_arc broke the line chain and left outline empty.
    let src = r#"(kicad_pcb (version 20240108) (generator "test")
  (general (thickness 1.6))
  (layers (0 "F.Cu" signal) (31 "B.Cu" signal) (44 "Edge.Cuts" user))
  (gr_line (start 1 0) (end 9 0) (layer "Edge.Cuts"))
  (gr_arc (start 9 0) (mid 9.7071 0.2929) (end 10 1) (layer "Edge.Cuts"))
  (gr_line (start 10 1) (end 10 9) (layer "Edge.Cuts"))
  (gr_arc (start 10 9) (mid 9.7071 9.7071) (end 9 10) (layer "Edge.Cuts"))
  (gr_line (start 9 10) (end 1 10) (layer "Edge.Cuts"))
  (gr_arc (start 1 10) (mid 0.2929 9.7071) (end 0 9) (layer "Edge.Cuts"))
  (gr_line (start 0 9) (end 0 1) (layer "Edge.Cuts"))
  (gr_arc (start 0 1) (mid 0.2929 0.2929) (end 1 0) (layer "Edge.Cuts"))
)"#;
    let board = parse_sexpr_pcb(src).expect("parse rounded-rect Edge.Cuts");
    assert!(
        board.outline.len() >= 16,
        "expected tessellated arc points in outline, got {}",
        board.outline.len()
    );
    let min_x = board.outline.iter().map(|p| p.x).fold(f64::MAX, f64::min);
    let max_x = board.outline.iter().map(|p| p.x).fold(f64::MIN, f64::max);
    let min_y = board.outline.iter().map(|p| p.y).fold(f64::MAX, f64::min);
    let max_y = board.outline.iter().map(|p| p.y).fold(f64::MIN, f64::max);
    assert!(((max_x - min_x) - 10.0).abs() < 0.05, "w={}", max_x - min_x);
    assert!(((max_y - min_y) - 10.0).abs() < 0.05, "h={}", max_y - min_y);
}

#[test]
fn parses_corpus_stickhub_and_royalblue54l_outlines() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let cases = [
        (
            "examples/corpus/downloads/03_smd_4layer_mcu_rf/stickhub/StickHub.kicad_pcb",
            16.50_f64,
            40.00_f64,
        ),
        (
            "examples/corpus/downloads/03_smd_4layer_mcu_rf/royalblue54L_feather/RoyalBlue54L-Feather.kicad_pcb",
            58.42_f64,
            22.86_f64,
        ),
    ];
    for (rel, exp_w, exp_h) in cases {
        let p = root.join(rel);
        let Ok(src) = std::fs::read_to_string(&p) else {
            eprintln!("corpus absent at {} — skipping", p.display());
            continue;
        };
        let board = parse_sexpr_pcb(&src).expect("parse corpus pcb");
        let min_x = board.outline.iter().map(|pt| pt.x).fold(f64::MAX, f64::min);
        let max_x = board.outline.iter().map(|pt| pt.x).fold(f64::MIN, f64::max);
        let min_y = board.outline.iter().map(|pt| pt.y).fold(f64::MAX, f64::min);
        let max_y = board.outline.iter().map(|pt| pt.y).fold(f64::MIN, f64::max);
        let (w, h) = (max_x - min_x, max_y - min_y);
        assert!(
            (w - exp_w).abs() < 0.2 && (h - exp_h).abs() < 0.2,
            "{rel}: expected {exp_w}x{exp_h} mm, got {w:.2}x{h:.2} mm"
        );
    }
}

#[test]
fn royalblue54l_header_pads_stay_inside_board_outline() {
    let p = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../examples/corpus/downloads/03_smd_4layer_mcu_rf/royalblue54L_feather/RoyalBlue54L-Feather.kicad_pcb");
    let Ok(src) = std::fs::read_to_string(&p) else {
        eprintln!("corpus absent at {} — skipping", p.display());
        return;
    };
    let board = parse_sexpr_pcb(&src).expect("parse RoyalBlue54L-Feather.kicad_pcb");
    let min_x = board.outline.iter().map(|pt| pt.x).fold(f64::MAX, f64::min);
    let max_x = board.outline.iter().map(|pt| pt.x).fold(f64::MIN, f64::max);
    let min_y = board.outline.iter().map(|pt| pt.y).fold(f64::MAX, f64::min);
    let max_y = board.outline.iter().map(|pt| pt.y).fold(f64::MIN, f64::max);

    let mut checked = 0usize;
    for fp in &board.footprints {
        if !fp.footprint_id.contains("PinHeader") {
            continue;
        }
        let a = (-fp.rotation).to_radians();
        let (cos_a, sin_a) = (a.cos(), a.sin());
        for pad in &fp.pads {
            let wx = fp.position.x + pad.position.x * cos_a - pad.position.y * sin_a;
            let wy = fp.position.y + pad.position.x * sin_a + pad.position.y * cos_a;
            assert!(
                wx >= min_x - 0.5 && wx <= max_x + 0.5 && wy >= min_y - 0.5 && wy <= max_y + 0.5,
                "pad of {} (rot={}) at ({wx:.2}, {wy:.2}) falls outside outline [{min_x:.2}..{max_x:.2}] x [{min_y:.2}..{max_y:.2}]",
                fp.reference,
                fp.rotation
            );
            checked += 1;
        }
    }
    assert!(checked >= 28, "expected both Feather headers (>=28 pads), checked {checked}");
}
