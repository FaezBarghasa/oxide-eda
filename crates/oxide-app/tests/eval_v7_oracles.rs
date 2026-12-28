//! Phase 0 fail-closed differential oracles derived from `eval_v7`.
//!
//! Each test encodes a real bug reproduced in `oxide_eda_eval_v7_report.md`.
//! Tests skip cleanly only when the external corpus file is absent on disk.
//! Until the corresponding Phase 1–3 fix lands, several of these oracles are
//! **expected to FAIL** — proving they are non-vacuous regression guards.

use std::path::Path;
use std::time::Instant;

use oxide_app::app::command::bridge::message_for_command;
use oxide_app::app::{MenuMessage, Message, UiMsg};

fn repo_path(rel: &str) -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join(rel)
}

#[test]
fn mitayi_pads_inside_board_outline() {
    let pcb_path = repo_path(
        "realworld-test/kicad/pcb-corpus/boards/CIRCUITSTATE__Mitayi-Pico-D1__Mitayi-Pico-D1/board.kicad_pcb",
    );
    if !pcb_path.exists() {
        eprintln!("skipping mitayi_pads_inside_board_outline: corpus absent");
        return;
    }
    let text = std::fs::read_to_string(&pcb_path).expect("read Mitayi board.kicad_pcb");
    let board = oxide_sexpr_importer::parse_sexpr_pcb(&text).expect("parse Mitayi board");
    assert!(
        !board.outline.is_empty(),
        "Mitayi board must have Edge.Cuts outline"
    );

    let (mut ox0, mut oy0, mut ox1, mut oy1) = (
        f64::INFINITY,
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::NEG_INFINITY,
    );
    for pt in &board.outline {
        ox0 = ox0.min(pt.x);
        oy0 = oy0.min(pt.y);
        ox1 = ox1.max(pt.x);
        oy1 = oy1.max(pt.y);
    }

    let margin = 2.5;
    let mut outside = Vec::new();
    for fp in &board.footprints {
        let is_bottom = fp.layer.to_ascii_lowercase().contains("bottom")
            || fp.layer.eq_ignore_ascii_case("b.cu");
        let a = fp.rotation.to_radians();
        let (cos_a, sin_a) = (a.cos(), a.sin());
        for pad in &fp.pads {
            let lx = if is_bottom {
                -pad.position.x
            } else {
                pad.position.x
            };
            let ly = pad.position.y;
            let wx = fp.position.x + lx * cos_a - ly * sin_a;
            let wy = fp.position.y + lx * sin_a + ly * cos_a;
            if wx < ox0 - margin || wx > ox1 + margin || wy < oy0 - margin || wy > oy1 + margin {
                outside.push(format!(
                    "{} pad {} at ({wx:.2}, {wy:.2}) vs outline [{ox0:.2}..{ox1:.2}, {oy0:.2}..{oy1:.2}]",
                    fp.reference, pad.number
                ));
            }
        }
    }

    assert!(
        outside.is_empty(),
        "Mitayi pads outside board outline ({}):\n{}",
        outside.len(),
        outside
            .iter()
            .take(10)
            .cloned()
            .collect::<Vec<_>>()
            .join("\n")
    );
}

#[test]
fn easyduino_drc_catches_hole_clearance() {
    let pcb_path = repo_path("realworld-test/kicad/easyduino/ESP32/Easyduino_ESP32.kicad_pcb");
    if !pcb_path.exists() {
        eprintln!("skipping easyduino_drc_catches_hole_clearance: corpus absent");
        return;
    }
    let text = std::fs::read_to_string(&pcb_path).expect("read Easyduino PCB");
    let board = oxide_sexpr_importer::parse_sexpr_pcb(&text).expect("parse Easyduino PCB");
    let cm = oxide_rules::ConstraintManager::standard_default();
    let viols = cm.run_drc(&board);
    let hole_viols = viols
        .iter()
        .filter(|v| {
            let s = format!("{:?} {}", v.violation_type, v.message).to_ascii_lowercase();
            s.contains("hole")
        })
        .count();
    assert!(
        hole_viols >= 4,
        "KiCad 10.0.9 reports 4 hole_clearance violations on Easyduino_ESP32; Oxide reported {hole_viols} (total DRC={})",
        viols.len()
    );
}

#[test]
fn fpga3_layers_and_open_budget() {
    let pcb_path = repo_path("realworld-test/altium/fpga1394v3/FPGA3.PcbDoc");
    if !pcb_path.exists() {
        eprintln!("skipping fpga3_layers_and_open_budget: corpus absent");
        return;
    }
    let t0 = Instant::now();
    let bytes = std::fs::read(&pcb_path).expect("read FPGA3.PcbDoc");
    let board = oxide_altium_importer::pcb_importer::import_pcbdoc_bytes(&bytes)
        .expect("import FPGA3.PcbDoc");
    let elapsed_ms = t0.elapsed().as_millis();

    let copper_layers = board
        .layers
        .iter()
        .filter(|l| {
            let n = l.name.to_ascii_lowercase();
            n.contains("top layer")
                || n.contains("bottom layer")
                || n.contains("mid layer")
                || n.contains("internal plane")
                || n.ends_with(".cu")
        })
        .count();

    assert!(
        copper_layers > 2,
        "FPGA3.PcbDoc is a multi-layer FPGA board; expected > 2 copper layers, got {copper_layers} ({:?})",
        board.layers.iter().map(|l| &l.name).collect::<Vec<_>>()
    );
    assert!(
        elapsed_ms < 2_000,
        "FPGA3.PcbDoc parse exceeded 2000 ms budget: {elapsed_ms} ms"
    );
}

#[test]
fn rules_modal_and_view_chord_contracts() {
    let rules_msg = message_for_command("open_rules_wizard");
    assert!(
        matches!(rules_msg, Message::Menu(MenuMessage::OpenRulesPanel)),
        "D,R (`open_rules_wizard`) must open rules modal (MenuMessage::OpenRulesPanel), got {rules_msg:?}"
    );

    let view_2d = message_for_command("view_layout_2d");
    assert!(
        !matches!(view_2d, Message::Ui(UiMsg::SetFlythrough(_))),
        "Ctrl+Alt+2 (`view_layout_2d`) must switch to 2D layout, not toggle flythrough: {view_2d:?}"
    );

    let view_3d = message_for_command("view_layout_3d");
    assert!(
        !matches!(view_3d, Message::Ui(UiMsg::SetFlythrough(_))),
        "Ctrl+Alt+3 (`view_layout_3d`) must switch to 3D layout, not toggle flythrough: {view_3d:?}"
    );
}

#[test]
fn altium_library_actually_mounts_in_library_set() {
    let lib_path = repo_path("examples/Connectors.PcbLib");
    if !lib_path.exists() {
        eprintln!("skipping altium_library_actually_mounts_in_library_set: corpus absent");
        return;
    }
    let bytes = std::fs::read(&lib_path).expect("read Connectors.PcbLib");
    let imported = oxide_altium_importer::import_altium_bytes(&lib_path, &bytes)
        .expect("import Connectors.PcbLib");
    let fps = match imported {
        oxide_altium_importer::AltiumImportResult::FootprintLibrary(fps) => fps,
        other => panic!("expected FootprintLibrary, got {other:?}"),
    };
    assert!(
        !fps.is_empty(),
        "Connectors.PcbLib should contain footprints"
    );

    // Verify the app dispatch path does not discard imported payloads into counts.
    let dispatch_src =
        std::fs::read_to_string(repo_path("crates/oxide-app/src/app/dispatch/document.rs"))
            .expect("read dispatch/document.rs");
    assert!(
        !dispatch_src.contains("Mounted Altium library")
            || dispatch_src.contains("library_set.mount"),
        "dispatch/document.rs logs 'Mounted Altium library' without calling library_set.mount"
    );
}
