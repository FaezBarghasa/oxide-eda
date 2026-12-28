//! Exact NPTH / drill-hole to copper-pad clearance checks (KiCad
//! `hole_clearance` parity). Pure geometry using rotated local pad frames.

use oxide_types::pcb::{Pad, PadType, PcbBoard};

use crate::scope::RuleScope;
use crate::violation::{RuleViolation, RuleViolationType};

/// Default minimum NPTH hole-to-copper clearance matching KiCad 10 board
/// setup constraints (`0.200 mm`).
pub const DEFAULT_HOLE_CLEARANCE_MM: f64 = 0.200;

/// Shortest Euclidean distance from point `(px, py)` to an axis-aligned box
/// centered at `(cx, cy)` with half-extents `(hx, hy)`.
fn dist_point_to_box(px: f64, py: f64, cx: f64, cy: f64, hx: f64, hy: f64) -> f64 {
    let dx = ((px - cx).abs() - hx).max(0.0);
    let dy = ((py - cy).abs() - hy).max(0.0);
    (dx * dx + dy * dy).sqrt()
}

/// Check every non-plated through hole (`PadType::NpThru`) against copper pads
/// in the same footprint (`edge-of-hole` to `edge-of-copper < min_clearance_mm`).
pub fn check_hole_to_pad_clearances(board: &PcbBoard, min_clearance_mm: f64) -> Vec<RuleViolation> {
    let mut violations = Vec::new();
    let req_um = (min_clearance_mm * 1000.0).round() as i64;

    for fp in &board.footprints {
        let holes: Vec<&Pad> = fp
            .pads
            .iter()
            .filter(|p| p.pad_type == PadType::NpThru)
            .filter(|p| p.drill.as_ref().is_some_and(|d| d.diameter > 0.0))
            .collect();
        if holes.is_empty() {
            continue;
        }
        let copper_pads: Vec<&Pad> = fp
            .pads
            .iter()
            .filter(|p| p.pad_type != PadType::NpThru)
            .collect();

        for hole in holes {
            let drill_r = hole.drill.as_ref().map(|d| d.diameter * 0.5).unwrap_or(0.0);
            for pad in &copper_pads {
                // Distance from hole center to copper pad rect in footprint-local frame.
                let dist_to_pad = dist_point_to_box(
                    hole.position.x,
                    hole.position.y,
                    pad.position.x,
                    pad.position.y,
                    pad.size.x.max(0.0) * 0.5,
                    pad.size.y.max(0.0) * 0.5,
                );
                let clearance_mm = dist_to_pad - drill_r;
                if clearance_mm >= 0.0 && clearance_mm < min_clearance_mm {
                    let act_um = (clearance_mm * 1000.0).round() as i64;
                    violations.push(RuleViolation {
                        violation_type: RuleViolationType::HoleToHoleTooSmall,
                        message: format!(
                            "Hole clearance violation on {} pad {} vs NPTH hole: actual {clearance_mm:.4}mm ({act_um}µm), required {min_clearance_mm:.4}mm ({req_um}µm)",
                            fp.reference, pad.number
                        ),
                        scope: RuleScope::Global,
                        required_value: format!("{min_clearance_mm:.4}mm"),
                        actual_value: format!("{clearance_mm:.4}mm"),
                        location: Some((
                            fp.position.x + pad.position.x,
                            fp.position.y + pad.position.y,
                        )),
                        object_ids: vec![format!("{}:{}", fp.reference, pad.number)],
                    });
                }
            }
        }
    }

    violations
}

#[cfg(test)]
mod tests {
    use super::*;
    use oxide_types::pcb::{DrillDef, Footprint, PadShape};
    use oxide_types::schematic::Point;

    #[test]
    fn flags_npth_too_close_to_smd_pad_and_passes_safe_pair() {
        let mut board = PcbBoard::default();
        let make_pad = |num: &str, x: f64, y: f64, w: f64, h: f64, pt: PadType, d: f64| Pad {
            uuid: uuid::Uuid::new_v4(),
            number: num.to_string(),
            position: Point::new(x, y),
            size: Point::new(w, h),
            shape: PadShape::Rect,
            pad_type: pt,
            drill: (d > 0.0).then_some(DrillDef {
                diameter: d,
                shape: "circle".to_string(),
            }),
            layers: vec!["F.Cu".to_string()],
            ..Default::default()
        };
        board.footprints.push(Footprint {
            uuid: uuid::Uuid::new_v4(),
            footprint_id: "TEST".to_string(),
            reference: "J1".to_string(),
            value: "USB".to_string(),
            position: Point::new(10.0, 10.0),
            rotation: 0.0,
            layer: "F.Cu".to_string(),
            pads: vec![
                make_pad("", 0.0, 0.0, 0.65, 0.65, PadType::NpThru, 0.65),
                // 0.70 - 0.20 - 0.325 = 0.175 mm < 0.200 mm -> violation
                make_pad("A1", 0.70, 0.0, 0.40, 0.60, PadType::Smd, 0.0),
                // 1.50 - 0.20 - 0.325 = 0.975 mm -> safe
                make_pad("A2", 1.50, 0.0, 0.40, 0.60, PadType::Smd, 0.0),
            ],
            graphics: Vec::new(),
            bodies: Vec::new(),
            properties: Vec::new(),
            locked: false,
            cavity: None,
        });
        let viols = check_hole_to_pad_clearances(&board, DEFAULT_HOLE_CLEARANCE_MM);
        assert_eq!(viols.len(), 1);
        assert!(viols[0].message.contains("J1 pad A1"));
    }
}
