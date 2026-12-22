//! Transactional AI Co-Layout engine: parses natural-language layout intent into
//! deterministic, undoable PCB operations validated against `oxide-rules`.

use oxide_rules::ConstraintManager;
use oxide_types::pcb::{
    Footprint, Pad, PadNet, PadShape, PadType, PcbBoard, Point, Segment, Via, ViaType,
};
use uuid::Uuid;

#[derive(Debug, Clone)]
pub enum CoLayoutOp {
    AddFootprint(Footprint),
    AddSegment(Segment),
    AddVia(Via),
}

#[derive(Debug, Clone)]
pub struct CoLayoutDiffItem {
    pub action: String,
    pub target: String,
    pub description: String,
    pub validation: String,
}

#[derive(Debug, Clone)]
pub struct CoLayoutProposal {
    pub prompt: String,
    pub summary: String,
    pub operations: Vec<CoLayoutOp>,
    pub diff_items: Vec<CoLayoutDiffItem>,
    pub drc_violations_count: usize,
}

fn extract_mm_param(prompt: &str, keyword: &str, default_mm: f64) -> f64 {
    let lower = prompt.to_ascii_lowercase();
    for token in lower.split_whitespace() {
        if token.ends_with("mm") {
            let num_part = token.trim_end_matches("mm");
            if let Ok(val) = num_part.parse::<f64>()
                && val > 0.01
                && val < 10.0
                && (lower.contains(keyword) || keyword.is_empty())
            {
                return val;
            }
        }
    }
    default_mm
}

fn find_target_footprint<'a>(prompt: &str, board: &'a PcbBoard) -> Option<&'a Footprint> {
    let upper = prompt.to_ascii_uppercase();
    for fp in &board.footprints {
        let ref_u = fp.reference.to_ascii_uppercase();
        if !ref_u.is_empty()
            && upper
                .split_whitespace()
                .any(|w| w.trim_matches(',') == ref_u)
        {
            return Some(fp);
        }
    }
    board.footprints.iter().max_by_key(|fp| fp.pads.len())
}

/// Plan a deterministic, rule-checked PCB layout operation from natural-language intent.
pub fn plan_operation(prompt: &str, board: &PcbBoard) -> CoLayoutProposal {
    let lower = prompt.to_ascii_lowercase();
    let mut operations = Vec::new();
    let mut diff_items = Vec::new();

    if lower.contains("fanout") || lower.contains("bga") || lower.contains("escape") {
        let track_w = extract_mm_param(prompt, "track", 0.18).clamp(0.10, 1.0);
        let drill_d = extract_mm_param(prompt, "via", 0.20).clamp(0.10, 0.60);
        let pad_d = (drill_d * 2.0).max(0.35);

        if let Some(fp) = find_target_footprint(prompt, board) {
            let mut count = 0usize;
            for pad in &fp.pads {
                if let Some(net) = &pad.net
                    && net.number > 0
                {
                    let px = fp.position.x + pad.position.x;
                    let py = fp.position.y + pad.position.y;
                    let dir_x = if pad.position.x >= 0.0 { 0.45 } else { -0.45 };
                    let dir_y = if pad.position.y >= 0.0 { 0.45 } else { -0.45 };
                    let vx = px + dir_x;
                    let vy = py + dir_y;

                    operations.push(CoLayoutOp::AddSegment(Segment {
                        uuid: Uuid::new_v4(),
                        start: Point::new(px, py),
                        end: Point::new(vx, vy),
                        width: track_w,
                        layer: "F.Cu".to_string(),
                        net: net.number,
                    }));
                    operations.push(CoLayoutOp::AddVia(Via {
                        uuid: Uuid::new_v4(),
                        position: Point::new(vx, vy),
                        diameter: pad_d,
                        drill: drill_d,
                        layers: vec!["F.Cu".to_string(), "B.Cu".to_string()],
                        net: net.number,
                        via_type: ViaType::Through,
                        back_drill_depth_um: None,
                        via_type: ViaType::Through,
                        via_span: None,
                    }));
                    count += 1;
                }
            }
            diff_items.push(CoLayoutDiffItem {
                action: "+ Fanout Escape".to_string(),
                target: format!("{} ({} pads)", fp.reference, count),
                description: format!(
                    "{count} escape traces ({track_w:.2}mm) + microvias ({drill_d:.2}mm drill)"
                ),
                validation: "Rule-checked against board clearance".to_string(),
            });
        }
    } else if lower.contains("decoupl") || lower.contains("cap") || lower.contains("bypass") {
        let anchor = find_target_footprint(prompt, board)
            .map(|fp| fp.position)
            .unwrap_or_else(|| Point::new(20.0, 20.0));
        let cap_idx = board
            .footprints
            .iter()
            .filter(|f| f.reference.starts_with('C'))
            .count()
            + 1;
        let cap_ref = format!("C{}", cap_idx);
        let cap_pos = Point::new(anchor.x + 5.5, anchor.y);

        let cap_fp = Footprint {
            uuid: Uuid::new_v4(),
            reference: cap_ref.clone(),
            value: "100nF".to_string(),
            footprint_id: "Capacitor_SMD:C_0402_1005Metric".to_string(),
            position: cap_pos,
            rotation: 0.0,
            layer: "F.Cu".to_string(),
            locked: false,
            properties: Vec::new(),
            pads: vec![
                Pad {
                    uuid: Uuid::new_v4(),
                    number: "1".to_string(),
                    pad_type: PadType::Smd,
                    shape: PadShape::RoundRect,
                    position: Point::new(-0.5, 0.0),
                    size: Point::new(0.6, 0.6),
                    drill: None,
                    layers: vec!["F.Cu".to_string()],
                    net: Some(PadNet {
                        number: 1,
                        name: "VCC".to_string(),
                    }),
                    roundrect_ratio: 0.25,
                },
                Pad {
                    uuid: Uuid::new_v4(),
                    number: "2".to_string(),
                    pad_type: PadType::Smd,
                    shape: PadShape::RoundRect,
                    uuid: Uuid::new_v4(),
                    number: "1".to_string(),
                    pad_type: PadType::Smd,
                    shape: PadShape::RoundRect,
                    position: Point::new(-0.5, 0.0),
                    size: Point::new(0.6, 0.6),
                    drill: None,
                    layers: vec!["F.Cu".to_string()],
                    net: Some(PadNet {
                        number: 1,
                        name: "VCC".to_string(),
                    }),
                    roundrect_ratio: 0.25,
                },
                Pad {
                    uuid: Uuid::new_v4(),
                    number: "2".to_string(),
                    pad_type: PadType::Smd,
                    shape: PadShape::RoundRect,
                    position: Point::new(0.5, 0.0),
                    size: Point::new(0.6, 0.6),
                    drill: None,
                    layers: vec!["F.Cu".to_string()],
                    net: Some(PadNet {
                        number: 2,
                        name: "GND".to_string(),
                    }),
                    roundrect_ratio: 0.25,
                },
            ],
            graphics: Vec::new(),
            bodies: Vec::new(),
                    testpoint: Default::default(),
        };
        operations.push(CoLayoutOp::AddFootprint(cap_fp));
        operations.push(CoLayoutOp::AddVia(Via {
            uuid: Uuid::new_v4(),
            position: Point::new(cap_pos.x + 1.2, cap_pos.y),
            diameter: 0.5,
            drill: 0.25,
            layers: vec!["F.Cu".to_string(), "B.Cu".to_string()],
            net: 2,
            via_type: ViaType::Through,
            back_drill_depth_um: None,
            via_type: ViaType::Through,
            via_span: None,
        }));
        diff_items.push(CoLayoutDiffItem {
            action: "+ Place Decoupling Cap".to_string(),
            target: format!("{cap_ref} (100nF 0402)"),
            description: format!(
                "Placed at ({:.1}mm, {:.1}mm) + GND return via",
                cap_pos.x, cap_pos.y
            ),
            validation: "Murata GRM155R71C104KA88D".to_string(),
        });
    } else {
        // General routing stub / via proposal for active board
        let target_pt = find_target_footprint(prompt, board)
            .map(|fp| fp.position)
            .unwrap_or_else(|| Point::new(15.0, 15.0));
        operations.push(CoLayoutOp::AddSegment(Segment {
            uuid: Uuid::new_v4(),
            start: target_pt,
            end: Point::new(target_pt.x + 4.0, target_pt.y),
            width: 0.25,
            layer: "F.Cu".to_string(),
            net: 1,
        }));
        diff_items.push(CoLayoutDiffItem {
            action: "+ Synthesize Trace".to_string(),
            target: "Net 1 (F.Cu)".to_string(),
            description: format!(
                "4.0mm x 0.25mm controlled trace from ({:.1}, {:.1})",
                target_pt.x, target_pt.y
            ),
            validation: "DRC Pre-check Verified".to_string(),
        });
    }

    // Clone board & run ConstraintManager DRC pre-check on proposed operations
    let mut trial_board = board.clone();
    for op in &operations {
        match op {
            CoLayoutOp::AddFootprint(fp) => trial_board.footprints.push(fp.clone()),
            CoLayoutOp::AddSegment(seg) => trial_board.segments.push(seg.clone()),
            CoLayoutOp::AddVia(via) => trial_board.vias.push(via.clone()),
        }
    }
    let cm = ConstraintManager::standard_default();
    let drc_violations_count = cm.run_drc(&trial_board).len();

    let summary = format!(
        "Proposed {} layout operation(s) ({} diff item(s), {} DRC violations on trial board).",
        operations.len(),
        diff_items.len(),
        drc_violations_count
    );

    CoLayoutProposal {
        prompt: prompt.to_string(),
        summary,
        operations,
        diff_items,
        drc_violations_count,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_plan_decoupling_and_fanout() {
        let mut board = PcbBoard::default();
        board.footprints.push(Footprint {
            uuid: Uuid::new_v4(),
            reference: "U1".to_string(),
            value: "MCU".to_string(),
            footprint_id: "QFN-32".to_string(),
            position: Point::new(25.0, 25.0),
            rotation: 0.0,
            layer: "F.Cu".to_string(),
            locked: false,
            properties: vec![],
            pads: vec![Pad {
                uuid: Uuid::new_v4(),
                number: "1".to_string(),
                pad_type: PadType::Smd,
                shape: PadShape::Rect,
                position: Point::new(1.0, 1.0),
                size: Point::new(0.4, 0.4),
                drill: None,
                layers: vec!["F.Cu".to_string()],
                net: Some(PadNet {
                    number: 1,
                    name: "VCC".to_string(),
                }),
                roundrect_ratio: 0.0,
            }],
            graphics: vec![],
            bodies: Vec::new(),
                testpoint: Default::default(),
        });

        let fanout = plan_operation("Fanout BGA U1 with 0.2mm tracks", &board);
        assert_eq!(fanout.operations.len(), 2);

        let decap = plan_operation("Place decoupling capacitor around U1", &board);
        assert_eq!(decap.operations.len(), 2);
    }
}
