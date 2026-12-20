//! K2 scale bench (H2H-PLAN §K): the 81 MB-class import.
//!
//! The jetson-agx-thor baseboard (84.8 MB s-expression, 1,125
//! footprints, ~19,835 segments, 3,235 free vias) is the extreme-scale
//! import bench; `complex_hierarchy` (168 zones) is the hierarchy one.
//! The plan's target: **81 MB < 1 s**. The corpus test gates the debug
//! parse (< 30 s); this criterion bench gates the bench-profile parse
//! at the real target.

use criterion::{Criterion, criterion_group, criterion_main};
use oxide_sexpr_importer::parse_sexpr_pcb;

const JETSON_DEMO: &str =
    "/usr/share/kicad/demos/jetson-agx-thor-baseboard/jetson-agx-thor-baseboard.kicad_pcb";

fn bench_jetson_import(c: &mut Criterion) {
    let Ok(src) = std::fs::read_to_string(JETSON_DEMO) else {
        eprintln!("jetson demo absent — bench skipped");
        return;
    };
    c.bench_function("jetson_81mb_import", |b| {
        b.iter(|| {
            let board = parse_sexpr_pcb(&src).expect("jetson parse");
            criterion::black_box(board.footprints.len());
        })
    });
}

criterion_group!(benches, bench_jetson_import);
criterion_main!(benches);
