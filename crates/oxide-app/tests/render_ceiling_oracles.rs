//! Real behavioral oracles for `oxide_eda_daily_driver_plan.md` (zero
//! existence-only checks).

use std::path::Path;

fn repo_path(rel: &str) -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join(rel)
}

#[test]
fn altium_a3_sheets_report_a3_paper_size() {
    for rel in [
        "realworld-test/altium/fpga1394v3/S03.SchDoc",
        "examples/General_LCD(faez)/LcdKey2V1.SchDoc",
    ] {
        let p = repo_path(rel);
        if !p.exists() {
            eprintln!("skipping {rel}: corpus absent");
            continue;
        }
        let bytes = std::fs::read(&p).expect("read SchDoc");
        let sheet =
            oxide_altium_importer::sch_importer::import_schdoc_bytes(&bytes).expect("import");
        assert_eq!(
            sheet.paper_size, "A3",
            "{rel} should import with paper_size == A3"
        );
    }
}

/// P2 regression: binary SchDoc records NUL-terminate their final
/// value, so the last point of every RECORD=27 wire failed to parse
/// and a fabricated diagonal fallback wire appeared on the sheet.
#[test]
fn lcdkey2v1_import_has_no_diagonal_wires() {
    let p = repo_path("examples/General_LCD(faez)/LcdKey2V1.SchDoc");
    if !p.exists() {
        eprintln!("skipping lcdkey2v1_import_has_no_diagonal_wires: corpus absent");
        return;
    }
    let bytes = std::fs::read(&p).expect("read SchDoc");
    let sheet = oxide_altium_importer::sch_importer::import_schdoc_bytes(&bytes).expect("import");
    let diagonal: Vec<_> = sheet
        .wires
        .iter()
        .filter(|w| w.start.x != w.end.x && w.start.y != w.end.y)
        .collect();
    assert!(
        diagonal.is_empty(),
        "expected only orthogonal wires, found {} diagonal: {:?}",
        diagonal.len(),
        diagonal.first()
    );
    assert!(
        sheet.wires.len() >= 50,
        "expected the real wire set, got {}",
        sheet.wires.len()
    );
}

#[test]
fn fpga3_textured_slab_triangle_budget() {
    let pcb_path = repo_path("realworld-test/altium/fpga1394v3/FPGA3.PcbDoc");
    if !pcb_path.exists() {
        eprintln!("skipping fpga3_textured_slab_triangle_budget: corpus absent");
        return;
    }
    let bytes = std::fs::read(&pcb_path).expect("read FPGA3.PcbDoc");
    let board = oxide_altium_importer::pcb_importer::import_pcbdoc_bytes(&bytes)
        .expect("import FPGA3.PcbDoc");
    let slab = oxide_renderer::pcb3d::surface_atlas::build_textured_slab_mesh(&board)
        .expect("build textured slab mesh");
    let tris = slab.indices.len() / 3;
    assert!(
        tris > 0 && tris < 500,
        "expected minimal textured slab (< 500 tris) on {}-track FPGA3, got {tris}",
        board.segments.len()
    );
}

#[test]
fn easyduino_surface_atlas_has_mask_pads_and_drills() {
    let pcb_path = repo_path("realworld-test/kicad/easyduino/ESP32/Easyduino_ESP32.kicad_pcb");
    if !pcb_path.exists() {
        eprintln!("skipping easyduino_surface_atlas_has_mask_pads_and_drills: corpus absent");
        return;
    }
    let text = std::fs::read_to_string(&pcb_path).expect("read Easyduino PCB");
    let board = oxide_sexpr_importer::parse_sexpr_pcb(&text).expect("parse Easyduino PCB");
    let atlas = oxide_renderer::pcb3d::surface_atlas::BoardSurfaceAtlas::bake(
        &board,
        oxide_renderer::pcb3d::surface_atlas::BoardFace::Top,
        512,
    )
    .expect("bake Easyduino top atlas");

    let mut mask_px = 0usize;
    let mut metallic_pad_px = 0usize;
    let mut drill_cutout_px = 0usize;
    for (albedo, mr) in atlas
        .rgba
        .chunks_exact(4)
        .zip(atlas.mr_rgba.chunks_exact(4))
    {
        if albedo[3] == 0 {
            drill_cutout_px += 1;
        } else if mr[2] >= 200 {
            metallic_pad_px += 1;
        } else if mr[1] == 140 && mr[2] == 0 {
            mask_px += 1;
        }
    }
    assert!(
        mask_px > 1_000,
        "expected matte solder mask pixels, got {mask_px}"
    );
    assert!(
        metallic_pad_px > 20,
        "expected metallic ENIG pad pixels, got {metallic_pad_px}"
    );
    assert!(
        drill_cutout_px > 10,
        "expected alpha=0 drill cutout pixels, got {drill_cutout_px}"
    );
}
