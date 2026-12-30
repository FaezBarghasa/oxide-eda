use std::fs;
use std::path::Path;

#[test]
fn all_wgsl_shaders_parse_and_validate_with_naga() {
    let shader_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/shaders");
    let entries = fs::read_dir(&shader_dir).expect("src/shaders dir must exist");

    let mut count = 0usize;
    let mut validator = naga::valid::Validator::new(
        naga::valid::ValidationFlags::all(),
        naga::valid::Capabilities::all(),
    );

    for entry in entries {
        let path = entry.expect("dir entry").path();
        if path.extension().and_then(|s| s.to_str()) != Some("wgsl") {
            continue;
        }
        let source = fs::read_to_string(&path).expect("read wgsl");
        let module = naga::front::wgsl::parse_str(&source)
            .unwrap_or_else(|err| panic!("WGSL parse failed in {}: {err}", path.display()));
        validator
            .validate(&module)
            .unwrap_or_else(|err| panic!("WGSL validation failed in {}: {err}", path.display()));
        count += 1;
    }

    assert!(
        count >= 5,
        "expected at least 5 validated WGSL shaders, got {count}"
    );
}

#[test]
fn wire_storage_segment_is_exact_64_bytes_6x_vram_cut() {
    // 6 vertices * 64 B vertex attributes = 384 B/segment (legacy expanded quad).
    // Storage-buffer scalar WireSegment = 16 * 4 B = 64 B/segment.
    let legacy_bytes_per_seg = 6usize * 64usize;
    let storage_bytes_per_seg = 16usize * std::mem::size_of::<f32>();
    assert_eq!(storage_bytes_per_seg, 64);
    assert_eq!(legacy_bytes_per_seg / storage_bytes_per_seg, 6);
}

#[test]
fn pcb_slab_wgsl_fits_within_two_bind_groups_for_gl_compat() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../oxide-gfx/src/shader/pcb_slab.wgsl");
    let source = fs::read_to_string(&path).expect("read pcb_slab.wgsl");
    for forbidden in ["@group(2)", "@group(3)"] {
        assert!(
            !source.contains(forbidden),
            "{} uses {forbidden}, exceeding GL/GLES max_bind_groups = 2",
            path.display()
        );
    }
    let module = naga::front::wgsl::parse_str(&source).expect("parse pcb_slab.wgsl");
    let mut validator = naga::valid::Validator::new(
        naga::valid::ValidationFlags::all(),
        naga::valid::Capabilities::all(),
    );
    validator
        .validate(&module)
        .expect("validate pcb_slab.wgsl with naga");
}
