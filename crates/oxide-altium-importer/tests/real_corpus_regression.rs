//! Regression tests against real Altium binary corpus files (when present locally).

use std::path::Path;

#[test]
fn fpga3_pcbdoc_outline_vias_and_texts() {
    let path = Path::new(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../examples/corpus/by-category/09_altium_binary_corpus/S5/fpga1394v3/FPGA3.PcbDoc"
    ));
    if !path.exists() {
        eprintln!("skipping fpga3_pcbdoc_outline_vias_and_texts: corpus file absent");
        return;
    }
    let bytes = std::fs::read(path).expect("read FPGA3.PcbDoc");
    let board = oxide_altium_importer::pcb_importer::import_pcbdoc_bytes(&bytes)
        .expect("import FPGA3.PcbDoc");

    let (min_x, max_x, min_y, max_y) = board.outline.iter().fold(
        (
            f64::INFINITY,
            f64::NEG_INFINITY,
            f64::INFINITY,
            f64::NEG_INFINITY,
        ),
        |(ax, bx, ay, by), p| (ax.min(p.x), bx.max(p.x), ay.min(p.y), by.max(p.y)),
    );
    let extent_w = max_x - min_x;
    let extent_h = max_y - min_y;
    eprintln!(
        "FPGA3.PcbDoc: outline={} ({:.2}x{:.2} mm), vias={}, texts={}, comps={}, segments={}",
        board.outline.len(),
        extent_w,
        extent_h,
        board.vias.len(),
        board.texts.len(),
        board.footprints.len(),
        board.segments.len()
    );

    assert!(
        board.vias.len() >= 1200,
        "expected >=1200 vias, got {}",
        board.vias.len()
    );
    assert!(
        board.outline.len() >= 4,
        "expected >=4 outline verts, got {}",
        board.outline.len()
    );
    assert!(
        extent_w < 150.0 && extent_h < 150.0,
        "outline extent too large: {extent_w:.2}x{extent_h:.2} mm"
    );
    assert!(
        board.texts.len() >= 900,
        "expected >=900 texts, got {}",
        board.texts.len()
    );
}

#[test]
fn s03_schdoc_no_hanging_owner_rects() {
    let path = Path::new(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../realworld-test/altium/fpga1394v3/S03.SchDoc"
    ));
    if !path.exists() {
        eprintln!("skipping s03_schdoc_no_hanging_owner_rects: corpus file absent");
        return;
    }
    let bytes = std::fs::read(path).expect("read S03.SchDoc");
    let sheet = oxide_altium_importer::sch_importer::import_schdoc_bytes(&bytes)
        .expect("import S03.SchDoc");

    let rects: Vec<_> = sheet
        .drawings
        .iter()
        .filter(|d| matches!(d, oxide_types::schematic::SchDrawing::Rect { .. }))
        .collect();
    let rect_drawings = rects.len();
    for r in &rects {
        eprintln!("  orphan rect: {r:?}");
    }
    eprintln!(
        "S03.SchDoc: symbols={}, wires={}, drawings={} (rects={})",
        sheet.symbols.len(),
        sheet.wires.len(),
        sheet.drawings.len(),
        rect_drawings
    );
    assert_eq!(
        rect_drawings, 0,
        "expected 0 orphan Rect drawings on S03.SchDoc (all RECORD=14 owned by components), got {rect_drawings}"
    );
}
