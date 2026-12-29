//! Phase 7 — Gerber export → `oxide-gerber-import` round-trip parity oracle.

use oxide_gerber_import::{default_layer_template, parse_gerber};
use oxide_output::gerber::{GerberExporter, GerberOptions};
use oxide_types::pcb::{
    Footprint, Pad, PadNet, PadShape, PadType, PcbBoard, Point, Segment, Via, ViaType,
};
use uuid::Uuid;

fn sample_board() -> PcbBoard {
    let mut board = PcbBoard::default();
    board.thickness = 1.6;
    // Two F.Cu tracks + one B.Cu track + one via.
    board.segments.push(Segment {
        uuid: Uuid::now_v7(),
        start: Point::new(5.0, 5.0),
        end: Point::new(20.0, 5.0),
        width: 0.25,
        layer: "F.Cu".into(),
        net: 1,
    });
    board.segments.push(Segment {
        uuid: Uuid::now_v7(),
        start: Point::new(20.0, 5.0),
        end: Point::new(30.0, 15.0),
        width: 0.25,
        layer: "F.Cu".into(),
        net: 1,
    });
    board.segments.push(Segment {
        uuid: Uuid::now_v7(),
        start: Point::new(10.0, 18.0),
        end: Point::new(32.0, 18.0),
        width: 0.35,
        layer: "B.Cu".into(),
        net: 2,
    });
    board.vias.push(Via {
        uuid: Uuid::now_v7(),
        position: Point::new(20.0, 5.0),
        diameter: 0.6,
        drill: 0.3,
        layers: vec!["F.Cu".into(), "B.Cu".into()],
        net: 1,
        via_type: ViaType::Through,
        via_span: None,
        back_drill_depth_um: None,
    });
    // Footprint with 2 SMD pads on F.Cu.
    board.footprints.push(Footprint {
        uuid: Uuid::now_v7(),
        reference: "R1".into(),
        value: "10k".into(),
        footprint_id: "R_0603".into(),
        position: Point::new(10.0, 10.0),
        rotation: 0.0,
        layer: "F.Cu".into(),
        pads: vec![
            Pad {
                uuid: Uuid::now_v7(),
                number: "1".into(),
                pad_type: PadType::Smd,
                shape: PadShape::Rect,
                position: Point::new(-0.8, 0.0),
                size: Point::new(0.9, 0.95),
                drill: None,
                layers: vec!["F.Cu".into()],
                net: Some(PadNet {
                    number: 1,
                    name: "NET1".into(),
                }),
                ..Default::default()
            },
            Pad {
                uuid: Uuid::now_v7(),
                number: "2".into(),
                pad_type: PadType::Smd,
                shape: PadShape::Rect,
                position: Point::new(0.8, 0.0),
                size: Point::new(0.9, 0.95),
                drill: None,
                layers: vec!["F.Cu".into()],
                net: Some(PadNet {
                    number: 2,
                    name: "NET2".into(),
                }),
                ..Default::default()
            },
        ],
        ..Default::default()
    });
    board
}

#[test]
fn gerber_export_roundtrips_through_oxide_gerber_import() {
    let board = sample_board();
    let exporter = GerberExporter::new(GerberOptions::default());
    let layers = exporter
        .export_board(&board)
        .expect("Gerber export must succeed");
    assert!(!layers.is_empty(), "expected at least one Gerber layer");

    let template = default_layer_template();
    let mut saw_fcu = false;
    let mut saw_bcu = false;
    let mut fcu_segs = 0usize;
    let mut fcu_flashes = 0usize;
    let mut bcu_segs = 0usize;

    for out in &layers {
        let filename = format!("board.{}", out.layer.file_extension());
        let parsed = parse_gerber(&filename, &out.content, &template)
            .unwrap_or_else(|e| panic!("failed to re-import {filename}: {e}"));
        for seg in &parsed.segments {
            assert!(
                seg.start.0.is_finite()
                    && seg.start.1.is_finite()
                    && seg.end.0.is_finite()
                    && seg.end.1.is_finite(),
                "{filename}: non-finite segment coordinate"
            );
        }
        for fl in &parsed.flashes {
            assert!(
                fl.position.0.is_finite() && fl.position.1.is_finite(),
                "{filename}: non-finite flash coordinate"
            );
        }
        match out.layer.file_extension() {
            "gtl" => {
                saw_fcu = true;
                fcu_segs = parsed.segments.len();
                fcu_flashes = parsed.flashes.len();
            }
            "gbl" => {
                saw_bcu = true;
                bcu_segs = parsed.segments.len();
            }
            _ => {}
        }
    }

    assert!(saw_fcu, "missing top copper (.gtl) layer");
    assert!(saw_bcu, "missing bottom copper (.gbl) layer");
    assert!(
        fcu_segs >= 2,
        "expected >= 2 F.Cu segments after round-trip, got {fcu_segs}"
    );
    assert!(
        fcu_flashes >= 2,
        "expected >= 2 F.Cu pad/via flashes after round-trip, got {fcu_flashes}"
    );
    assert!(
        bcu_segs >= 1,
        "expected >= 1 B.Cu segment after round-trip, got {bcu_segs}"
    );
}
