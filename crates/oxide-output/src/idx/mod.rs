//! OrCAD IDX exchange export (H2H-PLAN B4 — `Manage Bends (IDX V6)`
//! parity).
//!
//! IDX is OrCAD's mechanical interchange format: the rigid-flex bend
//! workflow (`Manage Bends`) and the trace→shape RF conversion both
//! exchange through it (`reference/INV-ORCAD.md` §26.1). OrCAD's own
//! spec is not in the reference mirror, so this is Oxide's documented
//! **V6 interpretation**: a line-oriented text format whose sections
//! mirror the OrCAD workflow — `BOARD` (outline + thickness),
//! `FOOTPRINT` (placement), `BEND` (flex substacks with IPC-2223 bend
//! parameters), `NOTE` (flex fabrication notes). The bend solver is
//! `oxide_physics::kinematics`; the fold renderer is
//! `oxide_renderer::rigid_flex`; the consolidated command is the
//! catalog's `manage_bends`.
//!
//! When OrCAD's authoritative IDX spec lands, the writer changes here
//! only — the CLI op and MCP tool stay.

use oxide_types::pcb::PcbBoard;
/// Errors from the IDX exporter.
#[derive(Debug, thiserror::Error)]
pub enum IdxError {
    /// Board outline is empty — IDX `BOARD` needs an extent.
    #[error("board has no outline — IDX BOARD section needs an extent")]
    EmptyOutline,
    /// Writer failure (io passthrough).
    #[error("IDX writer error: {0}")]
    Io(#[from] std::io::Error),
}

/// OrCAD IDX V6 exporter.
#[derive(Debug, Clone, Default)]
pub struct IdxExporter;

impl IdxExporter {
    pub fn new() -> Self {
        Self
    }

    /// Export a board as IDX V6 text.
    ///
    /// Sections: `*IDX6` banner, `*BOARD` (bounding extent + thickness,
    /// mm), one `*FOOTPRINT` per footprint (reference, position,
    /// rotation, layer), one `*BEND` per flex substack (name, bend
    /// radius, static/dynamic, layers), one `*NOTE` per flex
    /// fabrication note.
    pub fn export_board(&self, board: &PcbBoard) -> Result<String, IdxError> {
        let mut out = String::new();
        out.push_str("*IDX6 OXIDE-EDA\n");

        // BOARD section — the outline's bounding extent.
        let (min_x, min_y, max_x, max_y) =
            board_outline_bounds(board).ok_or(IdxError::EmptyOutline)?;
        let w = max_x - min_x;
        let h = max_y - min_y;
        out.push_str(&format!(
            "*BOARD {:.3} {:.3} {:.3} {:.3}\n",
            min_x, min_y, w, h
        ));
        out.push_str(&format!("*THICKNESS {:.3}\n", board.thickness));

        // FOOTPRINT sections — placement for the mechanical exchange.
        for fp in &board.footprints {
            out.push_str(&format!(
                "*FOOTPRINT {} {:.3} {:.3} {:.3} {}\n",
                fp.reference, fp.position.x, fp.position.y, fp.rotation, fp.layer
            ));
        }

        // BEND sections — rigid-flex substacks (Manage Bends data).
        for sub in &board.flex_substacks {
            let mode = if sub.is_dynamic { "dynamic" } else { "static" };
            out.push_str(&format!(
                "*BEND {} {:.3} {} {}\n",
                sub.name,
                sub.min_bend_radius_mm,
                mode,
                sub.layers.join(" ")
            ));
        }

        // NOTE sections — flex fabrication notes.
        for note in &board.flex_notes {
            out.push_str(&format!("*NOTE {note}\n"));
        }

        Ok(out)
    }
}

/// Bounding extent of the board outline, `(min_x, min_y, max_x,
/// max_y)` in mm.
fn board_outline_bounds(board: &PcbBoard) -> Option<(f64, f64, f64, f64)> {
    let outline = &board.outline;
    if outline.is_empty() {
        return None;
    }
    let mut min_x = f64::MAX;
    let mut min_y = f64::MAX;
    let mut max_x = f64::MIN;
    let mut max_y = f64::MIN;
    for p in outline {
        min_x = min_x.min(p.x);
        min_y = min_y.min(p.y);
        max_x = max_x.max(p.x);
        max_y = max_y.max(p.y);
    }
    Some((min_x, min_y, max_x, max_y))
}

#[cfg(test)]
mod tests {
    use super::*;
    use oxide_types::pcb::{FlexSubstack, Footprint, LayerDef, Pad, PadShape, PadType, Point};
    use uuid::Uuid;

    fn test_board() -> PcbBoard {
        let mut board = PcbBoard {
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
        };
        board.footprints.push(Footprint {
            uuid: Uuid::new_v4(),
            reference: "U1".to_string(),
            value: "MCU".to_string(),
            footprint_id: "QFP:LQFP-32".to_string(),
            position: Point::new(20.0, 15.0),
            rotation: 90.0,
            layer: "Top Layer".to_string(),
            locked: false,
            properties: Vec::new(),
            pads: vec![Pad {
                uuid: Uuid::new_v4(),
                number: "1".to_string(),
                pad_type: PadType::Smd,
                shape: PadShape::Rect,
                position: Point::new(0.0, 0.0),
                size: Point::new(1.0, 1.0),
                drill: None,
                layers: vec!["Top Layer".to_string()],
                net: None,
                roundrect_ratio: 0.0,
                testpoint: Default::default(),
            }],
            graphics: Vec::new(),
            bodies: Vec::new(),
            cavity: None,
        });
        board.flex_substacks.push(FlexSubstack {
            name: "Hinge A".to_string(),
            layers: vec!["F.Cu".to_string(), "B.Cu".to_string()],
            min_bend_radius_mm: 1.2,
            is_dynamic: true,
        });
        board.flex_notes.push("Adhesive tail required".to_string());
        board
    }

    #[test]
    fn idx_export_carries_board_footprint_bend_and_note() {
        let idx = IdxExporter::new().export_board(&test_board()).unwrap();
        assert!(idx.starts_with("*IDX6 OXIDE-EDA\n"), "banner");
        assert!(
            idx.contains("*BOARD 0.000 0.000 100.000 80.000\n"),
            "board extent: {idx}"
        );
        assert!(idx.contains("*THICKNESS 1.600\n"), "thickness");
        assert!(
            idx.contains("*FOOTPRINT U1 20.000 15.000 90.000 Top Layer\n"),
            "footprint placement: {idx}"
        );
        assert!(
            idx.contains("*BEND Hinge A 1.200 dynamic F.Cu B.Cu\n"),
            "bend section: {idx}"
        );
        assert!(
            idx.contains("*NOTE Adhesive tail required\n"),
            "flex fab note: {idx}"
        );
    }

    #[test]
    fn idx_export_rejects_outlineless_board() {
        let board = PcbBoard::default(); // no outline
        let err = IdxExporter::new().export_board(&board).unwrap_err();
        assert!(
            matches!(err, IdxError::EmptyOutline),
            "outlineless board must fail with EmptyOutline, got {err:?}"
        );
    }
}
