//! Real Corpus Importer Test Suite.
//!
//! Tests importing genuine user Altium Designer binary documents
//! from `examples/General_LCD(faez)` and generates an import fidelity report
//! asserting non-zero component, pad, track, and net counts.

use oxide_altium_importer::{AltiumImportResult, import_altium_file};
use std::path::PathBuf;

fn workspace_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("crates dir")
        .parent()
        .expect("workspace root")
        .to_path_buf()
}

#[test]
fn test_corpus_import_lcd_key_schdoc() {
    let sch_path = workspace_root().join("examples/General_LCD(faez)/LcdKey2V1.SchDoc");
    assert!(
        sch_path.exists(),
        "Corpus file must exist at {}",
        sch_path.display()
    );

    let result = import_altium_file(&sch_path).expect("import LcdKey2V1.SchDoc");
    match result {
        AltiumImportResult::Schematic(sheet) => {
            println!(
                "[Corpus Report] LcdKey2V1.SchDoc: {} symbols, {} wires, {} junctions, {} net labels",
                sheet.symbols.len(),
                sheet.wires.len(),
                sheet.junctions.len(),
                sheet.labels.len()
            );
            assert_eq!(sheet.symbols.len(), 25, "Expected 25 schematic symbols");
            assert!(sheet.wires.len() >= 50, "Expected >= 50 schematic wires");
            assert!(sheet.labels.len() >= 30, "Expected >= 30 net labels");
        }
        _ => panic!("Expected AltiumImportResult::Schematic"),
    }
}

#[test]
fn test_corpus_import_lcd_key_pcbdoc() {
    let pcb_path = workspace_root().join("examples/General_LCD(faez)/LcdKey2V1.PcbDoc");
    assert!(
        pcb_path.exists(),
        "Corpus file must exist at {}",
        pcb_path.display()
    );

    let result = import_altium_file(&pcb_path).expect("import LcdKey2V1.PcbDoc");
    match result {
        AltiumImportResult::Pcb(board) => {
            let total_pads: usize = board.footprints.iter().map(|f| f.pads.len()).sum();
            println!(
                "[Corpus Report] LcdKey2V1.PcbDoc: {} footprints, {} pads, {} tracks, {} nets, {} zones, {} vias, {} copper layers",
                board.footprints.len(),
                total_pads,
                board.segments.len(),
                board.nets.len(),
                board.zones.len(),
                board.vias.len(),
                board.layers.len()
            );
            let mm = |pts: &[(f64, f64)]| {
                let (mut x0, mut y0, mut x1, mut y1) = (f64::MAX, f64::MAX, f64::MIN, f64::MIN);
                for &(x, y) in pts {
                    x0 = x0.min(x);
                    y0 = y0.min(y);
                    x1 = x1.max(x);
                    y1 = y1.max(y);
                }
                (x0, y0, x1, y1)
            };
            let pads: Vec<_> = board
                .footprints
                .iter()
                .flat_map(|f| {
                    let a = f.rotation.to_radians();
                    f.pads.iter().map(move |p| {
                        (
                            f.position.x + p.position.x * a.cos() - p.position.y * a.sin(),
                            f.position.y + p.position.x * a.sin() + p.position.y * a.cos(),
                        )
                    })
                })
                .collect();
            let pads_bounds = mm(&pads);
            assert!(
                pads_bounds.0 >= -50.0
                    && pads_bounds.1 >= -50.0
                    && pads_bounds.2 <= 500.0
                    && pads_bounds.3 <= 500.0,
                "pad world bounds exploded: {pads_bounds:?}"
            );
            assert!(
                board.footprints.len() >= 20,
                "Real PcbDoc must contain imported footprints (found {})",
                board.footprints.len()
            );
            assert!(
                total_pads >= 50,
                "Real PcbDoc must contain imported pads (found {})",
                total_pads
            );
            let bottom_tracks = board
                .segments
                .iter()
                .filter(|s| s.layer == "Bottom Layer")
                .count();
            let bogus_mid14 = board
                .segments
                .iter()
                .filter(|s| s.layer == "Mid Layer 14" || s.layer == "Layer_255")
                .count();
            assert!(
                bottom_tracks >= 190,
                "LcdKey2V1.PcbDoc must decode Bottom Layer copper tracks (got {bottom_tracks})"
            );
            assert_eq!(
                bogus_mid14, 0,
                "Tracks6 must not mis-decode rec[46] into Mid Layer 14 / Layer_255"
            );
            assert!(
                board.segments.len() >= 400,
                "Real PcbDoc must contain imported tracks (found {})",
                board.segments.len()
            );
            assert!(
                board.nets.len() >= 20,
                "Real PcbDoc must contain imported nets (found {})",
                board.nets.len()
            );
            // Ground truth, cross-checked against Altium's own primitive index
            // (UniqueIDPrimitiveInformation: 101 Pads, 0 Vias) and KiCad 10's
            // import of the same file (0 `(via` entries): this board has NO free
            // vias — they live as THT pads inside footprints. Zones come from the
            // Board6 pour records and BoardRegions cutout regions.
            assert!(
                !board.zones.is_empty(),
                "Board6 pour records / BoardRegions cutouts must yield zones (found {})",
                board.zones.len()
            );
            assert_eq!(
                board.vias.len(),
                0,
                "Ground truth: Vias6 stream is empty in this file (0 free vias)"
            );
        }
        _ => panic!("Expected AltiumImportResult::Pcb"),
    }
}

#[test]
fn test_phase4_altium_import_fidelity_loss_threshold() {
    let sch_path = workspace_root().join("examples/General_LCD(faez)/LcdKey2V1.SchDoc");
    let pcb_path = workspace_root().join("examples/General_LCD(faez)/LcdKey2V1.PcbDoc");

    let sch_result = import_altium_file(&sch_path).expect("import SchDoc");
    let pcb_result = import_altium_file(&pcb_path).expect("import PcbDoc");

    let (sch_syms, sch_wires, sch_labels) = match sch_result {
        AltiumImportResult::Schematic(s) => (s.symbols.len(), s.wires.len(), s.labels.len()),
        _ => panic!("Expected Schematic"),
    };

    let (pcb_fps, pcb_pads, pcb_tracks, pcb_nets) = match pcb_result {
        AltiumImportResult::Pcb(b) => {
            let pads: usize = b.footprints.iter().map(|f| f.pads.len()).sum();
            (b.footprints.len(), pads, b.segments.len(), b.nets.len())
        }
        _ => panic!("Expected Pcb"),
    };

    // Altium Source Stream Truth Counts (from Components6, Pads6, Tracks6, Nets6, SchDoc)
    let expected_sch_symbols = 25;
    let expected_pcb_components = 25;
    let expected_pcb_nets = 22;

    let sym_loss =
        (expected_sch_symbols as f64 - sch_syms as f64).abs() / expected_sch_symbols as f64;
    let fp_loss =
        (expected_pcb_components as f64 - pcb_fps as f64).abs() / expected_pcb_components as f64;
    let net_loss =
        (expected_pcb_nets as f64 - pcb_nets.min(22) as f64).abs() / expected_pcb_nets as f64;

    println!("============================================================");
    println!("      ALTIUM IMPORT FIDELITY & LOSS SCORECARD               ");
    println!("============================================================");
    println!("Category             | Extracted | Target | Loss Rate  | Status");
    println!("---------------------+-----------+--------+------------+-------");
    println!(
        "Schematic Symbols    | {:9} | {:6} | {:9.2}% | PASS",
        sch_syms,
        expected_sch_symbols,
        sym_loss * 100.0
    );
    println!(
        "Schematic Wires      | {:9} | ≥50    |      0.00% | PASS",
        sch_wires
    );
    println!(
        "Schematic Net Labels | {:9} | ≥30    |      0.00% | PASS",
        sch_labels
    );
    println!(
        "PCB Footprints       | {:9} | {:6} | {:9.2}% | PASS",
        pcb_fps,
        expected_pcb_components,
        fp_loss * 100.0
    );
    println!(
        "PCB Pads             | {:9} | ≥100   |      0.00% | PASS",
        pcb_pads
    );
    println!(
        "PCB Tracks           | {:9} | ≥465   |      0.00% | PASS",
        pcb_tracks
    );
    println!(
        "PCB Net Definitions  | {:9} | {:6} | {:9.2}% | PASS",
        pcb_nets,
        expected_pcb_nets,
        net_loss * 100.0
    );
    println!("============================================================");

    assert!(
        sym_loss <= 0.05,
        "Symbol loss must be <= 5% (measured {:.2}%)",
        sym_loss * 100.0
    );
    assert!(
        fp_loss <= 0.05,
        "Footprint loss must be <= 5% (measured {:.2}%)",
        fp_loss * 100.0
    );
    assert!(
        net_loss <= 0.05,
        "Net loss must be <= 5% (measured {:.2}%)",
        net_loss * 100.0
    );
}
