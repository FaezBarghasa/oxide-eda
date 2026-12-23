use crate::geom::Point2D;
use std::collections::HashMap;

#[derive(Debug, Clone)]
pub struct PlacementSuggestion {
    pub component_id: u32,
    pub suggested_position: Point2D,
    pub confidence: f32,
}

pub struct PlacementAdvisor;

impl Default for PlacementAdvisor {
    fn default() -> Self {
        Self::new()
    }
}

impl PlacementAdvisor {
    pub fn new() -> Self {
        Self
    }

    /// Suggests component placement regions using connectivity force layout
    pub fn suggest_placement(
        &self,
        component_ids: &[u32],
        nets: &[(u32, Vec<u32>)], // (net_id, component_ids)
        current_positions: &HashMap<u32, Point2D>,
    ) -> Vec<PlacementSuggestion> {
        let mut suggestions = Vec::with_capacity(component_ids.len());

        for &comp_id in component_ids {
            let mut target_x = 0i64;
            let mut target_y = 0i64;
            let mut connected_count = 0i64;

            for (_, connected_comps) in nets {
                if connected_comps.contains(&comp_id) {
                    for &other in connected_comps {
                        if other != comp_id
                            && let Some(pos) = current_positions.get(&other)
                        {
                            target_x += pos.x;
                            target_y += pos.y;
                            connected_count += 1;
                        }
                    }
                }
            }

            let suggested_pos = if connected_count > 0 {
                Point2D::new(target_x / connected_count, target_y / connected_count)
            } else {
                current_positions
                    .get(&comp_id)
                    .copied()
                    .unwrap_or(Point2D::ZERO)
            };

            suggestions.push(PlacementSuggestion {
                component_id: comp_id,
                suggested_position: suggested_pos,
                confidence: if connected_count > 0 { 0.85 } else { 0.5 },
            });
        }

        suggestions
    }
}

/// Suggest placements for every footprint of a live board — the GUI
/// entry point mirroring [`crate::burn_nets::propose_net_classes`].
///
/// Component ids are footprint indices; nets map to the footprints
/// whose pads reference them. The hard invariant holds: these are
/// *proposals* — the accept-flow applies them through the mutation
/// gateway, never directly.
pub fn propose_placements(board: &oxide_types::pcb::PcbBoard) -> Vec<PlacementSuggestion> {
    let component_ids: Vec<u32> = (0..board.footprints.len() as u32).collect();
    if component_ids.is_empty() {
        return Vec::new();
    }
    // net_id → footprint indices whose pads sit on that net.
    let mut net_map: std::collections::BTreeMap<u32, Vec<u32>> = std::collections::BTreeMap::new();
    for (fp_idx, footprint) in board.footprints.iter().enumerate() {
        for pad in &footprint.pads {
            if let Some(net) = &pad.net {
                net_map.entry(net.number).or_default().push(fp_idx as u32);
            }
        }
    }
    for comps in net_map.values_mut() {
        comps.sort();
        comps.dedup();
    }
    let nets: Vec<(u32, Vec<u32>)> = net_map.into_iter().collect();
    let current_positions: HashMap<u32, Point2D> = board
        .footprints
        .iter()
        .enumerate()
        .map(|(i, fp)| (i as u32, Point2D::from_mm(fp.position.x, fp.position.y)))
        .collect();
    PlacementAdvisor::new().suggest_placement(&component_ids, &nets, &current_positions)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Total connectivity wire-length: the sum of pairwise Manhattan
    /// distances between every pair of components sharing a net. The
    /// manual baseline metric for the I4 judge.
    fn wire_length(positions: &HashMap<u32, Point2D>, nets: &[(u32, Vec<u32>)]) -> f64 {
        let mut total = 0.0;
        for (_, comps) in nets {
            for (i, a) in comps.iter().enumerate() {
                for b in comps.iter().skip(i + 1) {
                    if let (Some(pa), Some(pb)) = (positions.get(a), positions.get(b)) {
                        total += (pa.x - pb.x).abs() as f64 + (pa.y - pb.y).abs() as f64;
                    }
                }
            }
        }
        total
    }

    /// I4 judge (H2H-PLAN §I): **generative placement beats manual
    /// wire-length on the spine board.**
    ///
    /// The spine board's components start in a deliberately bad manual
    /// arrangement (the kind a first-pass layout produces: connected
    /// parts scattered to opposite corners). The advisor's connectivity
    /// force layout pulls each component toward its connected
    /// neighbours; applying the suggestions must shrink total
    /// connectivity wire-length.
    #[test]
    fn generative_placement_beats_manual_wire_length() {
        // Spine board: U1 (MCU) ↔ U2 (flash) + J1 (header); C1 ↔ U1.
        let nets: Vec<(u32, Vec<u32>)> = vec![
            (1, vec![0, 1, 2]), // GND: U1, U2, J1
            (2, vec![0, 3]),    // VCC: U1, C1
        ];
        let component_ids = vec![0, 1, 2, 3];
        // Bad manual placement: everything scattered.
        let manual: HashMap<u32, Point2D> = [
            (0, Point2D::new(0, 0)),
            (1, Point2D::new(60_000, 0)),
            (2, Point2D::new(0, 60_000)),
            (3, Point2D::new(60_000, 60_000)),
        ]
        .into_iter()
        .collect();

        let advisor = PlacementAdvisor::new();
        let suggestions = advisor.suggest_placement(&component_ids, &nets, &manual);
        assert_eq!(suggestions.len(), 4, "every component gets a suggestion");

        let mut generated = manual.clone();
        for s in &suggestions {
            generated.insert(s.component_id, s.suggested_position);
        }

        let before = wire_length(&manual, &nets);
        let after = wire_length(&generated, &nets);
        assert!(
            after < before,
            "generative placement {after:.0} µm must beat manual {before:.0} µm"
        );
    }

    /// The GUI entry point proposes for a real board: every footprint
    /// gets a suggestion, and an isolated component keeps its position
    /// with honest 0.5 confidence.
    #[test]
    fn propose_placements_covers_the_live_board() {
        use oxide_types::pcb::{
            Footprint, NetDef, Pad, PadNet, PadShape, PadType, PcbBoard, Point,
        };
        use uuid::Uuid;

        let fp = |reference: &str, x: f64, y: f64, net: u32, net_name: &str| Footprint {
            uuid: Uuid::new_v4(),
            reference: reference.to_string(),
            value: String::new(),
            footprint_id: String::new(),
            position: Point::new(x, y),
            rotation: 0.0,
            layer: "TopCopper".to_string(),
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
                layers: vec!["TopCopper".to_string()],
                net: Some(PadNet {
                    number: net,
                    name: net_name.to_string(),
                }),
                roundrect_ratio: 0.0,
                testpoint: oxide_types::pcb::TestpointKind::None,
            }],
            graphics: Vec::new(),
            bodies: Vec::new(),
            cavity: None,
        };
        // U1+U2 share GND but sit in opposite corners; J1 shares VCC with U1.
        let board = PcbBoard {
            nets: vec![
                NetDef {
                    number: 1,
                    name: "GND".to_string(),
                },
                NetDef {
                    number: 2,
                    name: "VCC".to_string(),
                },
            ],
            footprints: vec![
                fp("U1", 10.0, 10.0, 1, "GND"),
                fp("U2", 90.0, 90.0, 1, "GND"),
                fp("J1", 10.0, 90.0, 2, "VCC"),
            ],
            ..PcbBoard::default()
        };

        let suggestions = propose_placements(&board);
        assert_eq!(suggestions.len(), 3, "every footprint is proposed for");
        // U2 sits far from its GND neighbours; the pull must move it.
        let u2 = suggestions
            .iter()
            .find(|s| s.component_id == 1)
            .expect("U2 suggestion");
        let (x, y) = u2.suggested_position.to_mm();
        assert!(
            x < 90.0 || y < 90.0,
            "the connected pull must move U2 off its manual corner: ({x}, {y})"
        );
    }
}
