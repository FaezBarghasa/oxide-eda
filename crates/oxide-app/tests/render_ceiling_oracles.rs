//! Track 0 failing-first oracles for `oxide_eda_ceiling_breaker_plan.md`.
//!
//! Each test locks a core ceiling-breaker invariant and is intentionally RED
//! until its corresponding Track (1–5) lands.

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

#[test]
fn pcb_slab_gpu_pipeline_and_instanced_mesh_exist() {
    assert!(
        repo_path("crates/oxide-gfx/src/shader/pcb_slab.wgsl").exists(),
        "Track 1 missing: crates/oxide-gfx/src/shader/pcb_slab.wgsl"
    );
    assert!(
        repo_path("crates/oxide-gfx/src/pipeline/pcb_slab.rs").exists(),
        "Track 1 missing: crates/oxide-gfx/src/pipeline/pcb_slab.rs"
    );
    assert!(
        repo_path("crates/oxide-gfx/src/pipeline/instanced_mesh.rs").exists(),
        "Track 1 missing: crates/oxide-gfx/src/pipeline/instanced_mesh.rs"
    );
}

#[test]
fn os_accessibility_bridge_crate_exists() {
    assert!(
        repo_path("crates/oxide-a11y/Cargo.toml").exists(),
        "Track 5 missing: crates/oxide-a11y AT-SPI2 D-Bus bridge crate"
    );
}
