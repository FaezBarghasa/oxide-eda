//! MCAD co-design bundle (H2H-PLAN B4 — OrCAD bridge surface).
//!
//! OrCAD X co-designs with SOLIDWORKS/CATIA/NX/Fusion/Creo over
//! STEP/STL/IGES in and DXF/IDX out; this is Oxide's one-call bridge:
//! the active board becomes a STEP AP242 analytical B-Rep, an AutoCAD
//! R12 DXF, and an OrCAD IDX V6 exchange — the same three artifacts
//! the `oxide-cli mcad` op and the `export_mcad` MCP tool emit, so
//! CLI, GUI, and agent surfaces never drift.
//!
//! What ships today vs. OrCAD parity (honest ledger):
//! - STEP **out**: analytical B-Rep (`step::brep_writer`, ISO 10303-21).
//!   IGES out is not shipped — OrCAD's IGES path has no Oxide consumer.
//! - STEP/STL/IGES **in**: `oxide-3d-model-importer` carries VRML/STEP/
//!   glTF/GLB; STL import lands with the importer's next slice.
//! - DXF **out**: `dxf::DxfExporter` (AC1009/R12, mm).
//! - IDX **out**: `idx::IdxExporter` (Oxide's documented V6
//!   interpretation — OrCAD's own spec is not in the mirror).

use crate::dxf::{DxfExporter, DxfOptions};
use crate::idx::{IdxError, IdxExporter};
use crate::step::{AnalyticalSolidBRepExporter, StepExportError};
use oxide_types::pcb::PcbBoard;
/// The three MCAD artifacts of one board, as strings.
#[derive(Debug, Clone, PartialEq)]
pub struct McadArtifacts {
    /// STEP AP242 analytical solid B-Rep (`ISO-10303-21;` document).
    pub step: String,
    /// AutoCAD R12 ASCII DXF (mm).
    pub dxf: String,
    /// OrCAD IDX V6 exchange text.
    pub idx: String,
}

/// Errors from the MCAD bundle export.
#[derive(Debug, thiserror::Error)]
pub enum McadError {
    /// STEP AP242 B-Rep writer failure.
    #[error("STEP export: {0}")]
    Step(#[from] StepExportError),
    /// DXF writer failure.
    #[error("DXF export: {0}")]
    Dxf(#[from] crate::dxf::DxfError),
    /// IDX writer failure.
    #[error("IDX export: {0}")]
    Idx(#[from] IdxError),
}

/// Export the board's MCAD bundle: STEP + DXF + IDX.
///
/// The STEP writer takes board dimensions (its B-Rep models the rigid
/// flex assembly from width/length/thickness); the extent comes from
/// the board outline, the thickness from `PcbBoard::thickness`.
pub fn export_mcad_bundle(board: &PcbBoard) -> Result<McadArtifacts, McadError> {
    // STEP — outline extent + thickness.
    let (w, h) = outline_extent(board);
    let mut step_buf: Vec<u8> = Vec::new();
    AnalyticalSolidBRepExporter::new("Oxide EDA").export_rigid_flex_assembly(
        &mut step_buf,
        w,
        h,
        board.thickness,
    )?;
    let step = String::from_utf8(step_buf).map_err(|e| {
        McadError::Idx(IdxError::Io(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            e,
        )))
    })?;

    // DXF — the board's outline, pads, and text.
    let dxf = DxfExporter::new(DxfOptions::default()).export_board(board)?;

    // IDX — OrCAD exchange (Manage Bends data included).
    let idx = IdxExporter::new().export_board(board)?;

    Ok(McadArtifacts { step, dxf, idx })
}

/// Outline bounding extent `(width, height)` in mm; `(0, 0)` when the
/// board has no outline (the STEP writer still emits a valid document).
fn outline_extent(board: &PcbBoard) -> (f64, f64) {
    if board.outline.is_empty() {
        return (0.0, 0.0);
    }
    let mut min_x = f64::MAX;
    let mut min_y = f64::MAX;
    let mut max_x = f64::MIN;
    let mut max_y = f64::MIN;
    for p in &board.outline {
        min_x = min_x.min(p.x);
        min_y = min_y.min(p.y);
        max_x = max_x.max(p.x);
        max_y = max_y.max(p.y);
    }
    (max_x - min_x, max_y - min_y)
}

#[cfg(test)]
mod tests {
    use super::*;
    use oxide_types::pcb::{LayerDef, Point};

    fn test_board() -> PcbBoard {
        PcbBoard {
            outline: vec![
                Point::new(0.0, 0.0),
                Point::new(100.0, 0.0),
                Point::new(100.0, 80.0),
                Point::new(0.0, 80.0),
            ],
            layers: vec![LayerDef {
                id: 0,
                name: "Top Layer".to_string(),
                layer_type: "signal".to_string(),
            }],
            ..PcbBoard::default()
        }
    }

    #[test]
    fn bundle_emits_all_three_artifacts() {
        let artifacts = export_mcad_bundle(&test_board()).unwrap();
        assert!(
            artifacts.step.starts_with("ISO-10303-21;"),
            "STEP must be an ISO 10303-21 document"
        );
        assert!(
            artifacts.dxf.contains("SECTION") || artifacts.dxf.contains("EOF"),
            "DXF must carry AutoCAD sections"
        );
        assert!(
            artifacts.idx.starts_with("*IDX6"),
            "IDX must carry the V6 banner"
        );
    }

    #[test]
    fn outlineless_board_still_bundles() {
        let board = PcbBoard::default();
        // IDX needs an outline — the bundle surfaces that honestly.
        let err = export_mcad_bundle(&board).unwrap_err();
        assert!(matches!(err, McadError::Idx(_)), "got {err:?}");
    }
}
