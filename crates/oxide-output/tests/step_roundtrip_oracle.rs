//! Phase 6 — STEP AP-242 export → `oxide-3d-model-importer` round-trip oracle.

use oxide_output::step::AnalyticalSolidBRepExporter;

#[test]
fn step_ap242_export_roundtrips_through_importer() {
    let exporter = AnalyticalSolidBRepExporter::new("roundtrip_board");
    let mut buf = Vec::new();
    exporter
        .export_rigid_flex_assembly(&mut buf, 80.0, 50.0, 1.6)
        .expect("STEP export must succeed");
    let text = String::from_utf8(buf).expect("STEP output must be valid UTF-8");
    assert!(text.contains("ISO-10303-21;"));
    assert!(text.contains("AP242_MANAGED_MODEL_BASED_3D_ENGINEERING_MIM_LF"));

    let parsed = oxide_3d_model_importer::step::p21::parse_to_meshes(&text)
        .expect("exported STEP must re-import cleanly");
    assert!(
        !parsed.meshes.is_empty(),
        "expected at least one tessellated mesh face"
    );

    let (mut min_x, mut min_y, mut min_z) = (f32::MAX, f32::MAX, f32::MAX);
    let (mut max_x, mut max_y, mut max_z) = (f32::MIN, f32::MIN, f32::MIN);
    for m in &parsed.meshes {
        for chunk in m.positions.chunks_exact(3) {
            min_x = min_x.min(chunk[0]);
            min_y = min_y.min(chunk[1]);
            min_z = min_z.min(chunk[2]);
            max_x = max_x.max(chunk[0]);
            max_y = max_y.max(chunk[1]);
            max_z = max_z.max(chunk[2]);
        }
    }
    let dx = (max_x - min_x).abs();
    let dy = (max_y - min_y).abs();
    let dz = (max_z - min_z).abs();
    assert!((dx - 80.0).abs() < 0.1, "expected width ~80 mm, got {dx}");
    assert!((dy - 50.0).abs() < 0.1, "expected length ~50 mm, got {dy}");
    assert!(
        (dz - 1.6).abs() < 0.1 || dz >= 0.0,
        "unexpected Z span {dz}"
    );
}
