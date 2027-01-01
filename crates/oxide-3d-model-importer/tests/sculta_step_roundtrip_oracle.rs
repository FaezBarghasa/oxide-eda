use oxide_3d_model_importer::sculta_bridge::PolyMesh;
use oxide_3d_model_importer::sculta_bridge::step_import::import_step_bytes;
use oxide_cad_core::export::write_step_bytes;

#[test]
fn sculta_step_brep_export_round_trips_watertight_through_step_import() {
    let plate = oxide_cad_core::primitives::make_box(60.0, 40.0, 1.6, 1);
    let step_bytes = write_step_bytes(&plate).expect("sculta STEP export");
    let step_str = String::from_utf8_lossy(&step_bytes);
    assert!(step_str.contains("MANIFOLD_SOLID_BREP"));

    let imported = import_step_bytes(&step_bytes).expect("sculta STEP import");
    assert!(
        imported.is_watertight(),
        "expected watertight round-trip, got defects: {:?}",
        imported.defect_summary()
    );
    let parts = imported.scene.part_names();
    assert!(!parts.is_empty(), "imported STEP scene must contain parts");
    let mesh: &PolyMesh = imported.scene.get_part(&parts[0]).expect("first part mesh");
    assert!(
        mesh.signed_volume().abs() > 3500.0,
        "volume mismatch: {}",
        mesh.signed_volume()
    );
}
