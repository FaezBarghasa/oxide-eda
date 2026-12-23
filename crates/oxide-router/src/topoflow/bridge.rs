//! D3 — Native integration bridge: shipping [`PcbBoard`] ⇄ TopoFlow-GPU spec.
//!
//! This is the wiring that makes TopoFlow a *native* routing mode of the
//! shipping editor rather than a parallel prototype:
//!
//! - [`board_to_spec`] converts a `PcbBoard` (layers, footprints, pads,
//!   nets) into the TopoFlow [`Board`] the solver consumes.
//! - [`run_topoflow_board`] is the one-call end-to-end path.
//! - [`apply_traces`] writes the inflated traces + vias back onto the
//!   `PcbBoard` so they serialize into `.snxpcb` / `.kicad_pcb`.
//!
//! The bridge reuses the board's own pads/nets — no duplicate geometry, no
//! second source of truth (D3.2 invariant).

use super::TopoFlowResult;
use super::core::{
    BgaSpec, Board, Component, DesignRules, LayerKind, Net, Pad, StackupLayer, TopoFlowError,
};
use super::phase1::Phase1Config;
use oxide_types::pcb::PcbBoard;
use oxide_types::schematic::Point;

/// Convert a shipping [`PcbBoard`] into the TopoFlow [`Board`] spec.
///
/// - Copper layers (`layer_type == "copper"`) become signal layers;
///   `"plane"` layers become plane layers.
/// - Each footprint becomes a [`Component`]; its pads become [`Pad`]s
///   tagged with the footprint's component id.
/// - Nets are grouped from pads by their `net.number`.
pub fn board_to_spec(board: &PcbBoard) -> Result<Board, TopoFlowError> {
    // Board extent from the outline (fallback 100×80).
    let (width_mm, height_mm) = board_outline_size(board);

    // Stackup: map LayerDef → StackupLayer.
    let stackup: Vec<StackupLayer> = board
        .layers
        .iter()
        .enumerate()
        .map(|(i, l)| StackupLayer {
            index: i,
            name: l.name.clone(),
            kind: if l.layer_type.eq_ignore_ascii_case("plane") {
                LayerKind::Plane
            } else {
                LayerKind::Signal
            },
            thickness_mm: 0.035,
            dielectric_er: 4.2,
        })
        .collect();

    // Components + pads.
    let mut components = Vec::new();
    let mut pads = Vec::new();
    for (ci, fp) in board.footprints.iter().enumerate() {
        let is_bga = fp.footprint_id.to_uppercase().contains("BGA");
        let bga_spec = if is_bga && !fp.pads.is_empty() {
            let n = fp.pads.len().isqrt().max(2);
            Some(BgaSpec {
                rows: n,
                cols: n,
                pitch_mm: 0.8,
                pad_diameter_mm: fp
                    .pads
                    .first()
                    .map(|p| p.size.x.max(p.size.y))
                    .unwrap_or(0.4),
                signal_pin_count: fp.pads.len(),
            })
        } else {
            None
        };
        components.push(Component {
            id: ci,
            refdes: fp.reference.clone(),
            x_mm: fp.position.x,
            y_mm: fp.position.y,
            theta_rad: fp.rotation.to_radians(),
            width_mm: 10.0,
            height_mm: 10.0,
            fixed: fp.locked,
            power_w: 1.0,
            bga_spec,
        });
        for pad in &fp.pads {
            pads.push(Pad {
                id: pads.len(),
                component_id: ci,
                net_id: pad.net.as_ref().map(|n| n.number as usize).unwrap_or(0),
                x_mm: pad.position.x,
                y_mm: pad.position.y,
                diameter_mm: pad.size.x.max(pad.size.y),
                layer_mask: 0xFFFF_FFFF,
                swap_bank: None,
            });
        }
    }

    // Nets: group pads by net number; width from the first pad of the net.
    let mut nets = Vec::new();
    for nd in &board.nets {
        let net_pad_ids: Vec<usize> = pads
            .iter()
            .enumerate()
            .filter(|(_, p)| p.net_id == nd.number as usize)
            .map(|(i, _)| i)
            .collect();
        let width_mm = pads
            .iter()
            .find(|p| p.net_id == nd.number as usize)
            .map(|p| p.diameter_mm.max(0.1016))
            .unwrap_or(0.15);
        nets.push(Net {
            id: nd.number as usize,
            name: nd.name.clone(),
            pad_ids: net_pad_ids,
            width_mm,
            clearance_mm: 0.1016,
            diff_pair_partner: None,
            target_length_mm: None,
            high_speed: is_high_speed_name(&nd.name),
        });
    }

    Ok(Board {
        width_mm,
        height_mm,
        stackup,
        rules: DesignRules::default(),
        components,
        pads,
        nets,
    })
}

fn board_outline_size(board: &PcbBoard) -> (f64, f64) {
    if board.outline.is_empty() {
        return (100.0, 80.0);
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
    ((max_x - min_x).max(1.0), (max_y - min_y).max(1.0))
}

/// Heuristic: a net name that smells high-speed (DDR, USB, PCIe, SerDes,
/// clock, differential) gets the plane-mask constraint.
fn is_high_speed_name(name: &str) -> bool {
    let up = name.to_uppercase();
    [
        "DDR", "USB", "PCIE", "SERDES", "LAN", "MII", "RMII", "CLK", "DQ", "DQS", "_P", "_N",
    ]
    .iter()
    .any(|pat| up.contains(pat))
}

/// End-to-end TopoFlow on a shipping board: convert → solve → return.
pub fn run_topoflow_board(
    board: &PcbBoard,
    cfg: &Phase1Config,
) -> Result<TopoFlowResult, TopoFlowError> {
    let spec = board_to_spec(board)?;
    spec.check_bga_feasibility()?;
    let phase1 = super::phase1::run_phase1(&spec, cfg)?;
    let topo = super::topo::extract_and_verify_homotopy(&spec, &phase1)?;
    let traces = super::xpbd::inflate_ribbons(&spec, &topo, 300)?;
    let drc = super::drc::verify_drc(&spec, &traces)?;
    Ok(TopoFlowResult {
        phase1,
        topo,
        traces,
        drc,
    })
}

/// Write TopoFlow's inflated traces back onto the shipping board as
/// [`Segment`](oxide_types::pcb::Segment)s (D3.3 — they then serialize into
/// `.snxpcb`). Vias from Phase 1 become [`Via`](oxide_types::pcb::Via)s.
pub fn apply_traces(board: &mut PcbBoard, result: &TopoFlowResult) -> usize {
    let mut written = 0;
    for trace in &result.traces {
        let layer_name = board
            .layers
            .get(trace.layer)
            .map(|l| l.name.clone())
            .unwrap_or_else(|| format!("L{}", trace.layer));
        for w in trace.points.windows(2) {
            board.segments.push(oxide_types::pcb::Segment {
                uuid: uuid::Uuid::now_v7(),
                start: Point::new(w[0][0], w[0][1]),
                end: Point::new(w[1][0], w[1][1]),
                width: trace.width_mm,
                layer: layer_name.clone(),
                net: trace.net_id as u32,
            });
            written += 1;
        }
    }
    for via in &result.phase1.vias {
        // Map the candidate's layer indices back to board layer names; a
        // via only spans layers that actually exist on the board.
        let from = board
            .layers
            .get(via.from_layer)
            .map(|l| l.name.clone())
            .unwrap_or_else(|| "Top".to_string());
        let to = board
            .layers
            .get(via.to_layer)
            .map(|l| l.name.clone())
            .unwrap_or_else(|| "Bottom".to_string());
        let layers = if from == to {
            vec![from]
        } else {
            vec![from, to]
        };
        board.vias.push(oxide_types::pcb::Via {
            uuid: uuid::Uuid::now_v7(),
            position: Point::new(via.x_mm, via.y_mm),
            diameter: 0.6,
            drill: 0.3,
            layers,
            net: via.net_id as u32,
            via_type: oxide_types::pcb::ViaType::Through,
            via_span: None,
            back_drill_depth_um: None,
        });
    }
    written
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use oxide_types::pcb::{Footprint, LayerDef, NetDef, Pad, PadNet, PadShape, PadType};

    pub(crate) fn mini_board() -> PcbBoard {
        PcbBoard {
            uuid: uuid::Uuid::now_v7(),
            version: 1,
            generator: "bridge-test".to_string(),
            thickness: 1.6,
            outline: vec![
                Point::new(0.0, 0.0),
                Point::new(100.0, 0.0),
                Point::new(100.0, 80.0),
                Point::new(0.0, 80.0),
            ],
            layers: vec![
                LayerDef {
                    id: 0,
                    name: "Top".to_string(),
                    layer_type: "copper".to_string(),
                },
                LayerDef {
                    id: 1,
                    name: "GND".to_string(),
                    layer_type: "plane".to_string(),
                },
                LayerDef {
                    id: 2,
                    name: "Bottom".to_string(),
                    layer_type: "copper".to_string(),
                },
            ],
            nets: vec![
                NetDef {
                    number: 0,
                    name: "GND".to_string(),
                },
                NetDef {
                    number: 1,
                    name: "DDR_DQ0".to_string(),
                },
            ],
            footprints: vec![
                Footprint {
                    uuid: uuid::Uuid::now_v7(),
                    reference: "U1".to_string(),
                    value: "MCU".to_string(),
                    footprint_id: "QFP48".to_string(),
                    position: Point::new(40.0, 40.0),
                    rotation: 0.0,
                    layer: "Top".to_string(),
                    locked: false,
                    pads: vec![
                        Pad {
                            uuid: uuid::Uuid::now_v7(),
                            number: "1".to_string(),
                            pad_type: PadType::Smd,
                            shape: PadShape::Rect,
                            position: Point::new(35.0, 40.0),
                            size: Point::new(0.5, 0.5),
                            drill: None,
                            layers: vec!["Top".to_string()],
                            net: Some(PadNet {
                                number: 1,
                                name: "DDR_DQ0".to_string(),
                            }),
                            roundrect_ratio: 0.0,
                            testpoint: Default::default(),
                        },
                        Pad {
                            uuid: uuid::Uuid::now_v7(),
                            number: "2".to_string(),
                            pad_type: PadType::Smd,
                            shape: PadShape::Rect,
                            position: Point::new(35.0, 30.0),
                            size: Point::new(0.5, 0.5),
                            drill: None,
                            layers: vec!["Top".to_string()],
                            net: Some(PadNet {
                                number: 0,
                                name: "GND".to_string(),
                            }),
                            roundrect_ratio: 0.0,
                            testpoint: Default::default(),
                        },
                    ],
                    graphics: Vec::new(),
                    properties: Vec::new(),
                    bodies: Vec::new(),
                    cavity: None,
                },
                Footprint {
                    uuid: uuid::Uuid::now_v7(),
                    reference: "U2".to_string(),
                    value: "DDR".to_string(),
                    footprint_id: "SOIC8".to_string(),
                    position: Point::new(60.0, 40.0),
                    rotation: 0.0,
                    layer: "Top".to_string(),
                    locked: false,
                    pads: vec![
                        Pad {
                            uuid: uuid::Uuid::now_v7(),
                            number: "1".to_string(),
                            pad_type: PadType::Smd,
                            shape: PadShape::Rect,
                            position: Point::new(65.0, 40.0),
                            size: Point::new(0.5, 0.5),
                            drill: None,
                            layers: vec!["Top".to_string()],
                            net: Some(PadNet {
                                number: 1,
                                name: "DDR_DQ0".to_string(),
                            }),
                            roundrect_ratio: 0.0,
                            testpoint: Default::default(),
                        },
                        Pad {
                            uuid: uuid::Uuid::now_v7(),
                            number: "2".to_string(),
                            pad_type: PadType::Smd,
                            shape: PadShape::Rect,
                            position: Point::new(65.0, 30.0),
                            size: Point::new(0.5, 0.5),
                            drill: None,
                            layers: vec!["Top".to_string()],
                            net: Some(PadNet {
                                number: 0,
                                name: "GND".to_string(),
                            }),
                            roundrect_ratio: 0.0,
                            testpoint: Default::default(),
                        },
                    ],
                    graphics: Vec::new(),
                    properties: Vec::new(),
                    bodies: Vec::new(),
                    cavity: None,
                },
            ],
            segments: Vec::new(),
            vias: Vec::new(),
            zones: Vec::new(),
            graphics: Vec::new(),
            texts: Vec::new(),
            flex_substacks: Vec::new(),
            flex_notes: Vec::new(),
            rooms: Vec::new(),
            xsignals: Vec::new(),
            pad_via_templates: Vec::new(),
            unions: Vec::new(),
            board_insight: Default::default(),
            setup: None,
        }
    }

    #[test]
    fn board_to_spec_converts_layers_pads_nets() {
        let board = mini_board();
        let spec = board_to_spec(&board).expect("convert");
        assert_eq!(spec.stackup.len(), 3);
        assert_eq!(
            spec.stackup
                .iter()
                .filter(|l| l.kind == LayerKind::Plane)
                .count(),
            1,
            "GND plane layer preserved"
        );
        assert_eq!(spec.components.len(), 2);
        assert_eq!(spec.pads.len(), 4);
        // DDR_DQ0 is high-speed by name.
        let dq = spec.nets.iter().find(|n| n.name == "DDR_DQ0").expect("net");
        assert!(dq.high_speed, "DDR_DQ0 must be high-speed");
        assert!(
            !spec
                .nets
                .iter()
                .find(|n| n.name == "GND")
                .unwrap()
                .high_speed
        );
    }

    #[test]
    fn bridge_runs_end_to_end_and_writes_traces() {
        let mut board = mini_board();
        let result = run_topoflow_board(&board, &Phase1Config::default()).expect("topoflow");
        assert_eq!(result.drc.violations, 0, "DRC clean: {:?}", result.drc);
        let written = apply_traces(&mut board, &result);
        assert!(written > 0, "traces written back to the board");
        assert!(!board.segments.is_empty());
        assert!(board.segments.iter().all(|s| s.width > 0.0));
    }

    /// D3.1 judge: TopoFlow is a native routing mode of the shipping
    /// `RoutingEngine` — the engine method converts, solves, and writes
    /// traces back in one call.
    #[test]
    fn routing_engine_exposes_topoflow_as_a_native_mode() {
        let board = mini_board();
        let engine = crate::RoutingEngine::new(
            std::sync::Arc::new(oxide_rules::ConstraintManager::standard_default()),
            &board,
        );
        let mut board_mut = board.clone();
        let written = engine
            .route_topoflow(&mut board_mut, &Phase1Config::default())
            .expect("native topoflow route");
        assert!(written > 0, "engine wrote trace segments");
        assert!(!board_mut.segments.is_empty());
    }
}
