//! Native `oxide-3d-model-importer` STEP AP203/AP214/AP242 B-Rep import/export API.

use crate::sculta_bridge::step_import::{self, StepImportedScene};
use sculta_core::export::write_step_bytes;
use sculta_core::primitives::make_box;

/// Summary of an imported STEP assembly/solid returned to `oxide-eda` callers.
#[derive(Debug, Clone)]
pub struct NativeStepSummary {
    pub schema: String,
    pub unit: String,
    pub part_names: Vec<String>,
    pub entity_count: usize,
    pub is_watertight: bool,
    pub defect_summary: Option<String>,
}

/// Export any watertight `sculta_core::PolyMesh` as an ISO 10303-21 analytic B-Rep STEP payload.
pub fn export_mesh_step(mesh: &sculta_core::PolyMesh) -> Result<Vec<u8>, String> {
    write_step_bytes(mesh)
}

/// Export a rectangular PCB substrate as an ISO 10303-21 analytic B-Rep STEP payload.
pub fn export_pcb_substrate_step(
    width_mm: f64,
    length_mm: f64,
    thickness_mm: f64,
) -> Result<Vec<u8>, String> {
    let mesh = make_box(width_mm, length_mm, thickness_mm, 1);
    export_mesh_step(&mesh)
}

/// Import STEP bytes and return both the full reconstructed scene and a typed summary.
pub fn import_step_native(bytes: &[u8]) -> Result<(NativeStepSummary, StepImportedScene), String> {
    let imported = step_import::import_step_bytes(bytes).map_err(|e| e.to_string())?;
    let summary = NativeStepSummary {
        schema: imported.summary.schema.clone(),
        unit: imported.summary.unit.clone(),
        part_names: imported.scene.part_names(),
        entity_count: imported.summary.entity_count,
        is_watertight: imported.is_watertight(),
        defect_summary: imported.defect_summary(),
    };
    Ok((summary, imported))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn native_step_export_and_import_round_trip() {
        let bytes = export_pcb_substrate_step(80.0, 50.0, 1.6).expect("export STEP");
        let (summary, _scene) = import_step_native(&bytes).expect("import STEP");
        assert!(
            summary.is_watertight,
            "defects={:?}",
            summary.defect_summary
        );
        assert!(!summary.part_names.is_empty());
        assert!(summary.entity_count > 10);
    }
}
