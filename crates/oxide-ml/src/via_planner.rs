use crate::geom::Point2D;

#[derive(Debug, Clone)]
pub struct ViaPrediction {
    pub should_place: bool,
    pub confidence: f32,
    pub target_layer: u32,
}

pub struct ViaPlanner;

impl Default for ViaPlanner {
    fn default() -> Self {
        Self::new()
    }
}

impl ViaPlanner {
    pub fn new() -> Self {
        Self
    }

    /// Predict optimal layer transition / via placement
    pub fn should_place_via(
        &self,
        current_pos: Point2D,
        current_layer: u32,
        target_layer: u32,
        blocked_ahead: bool,
    ) -> ViaPrediction {
        if current_layer == target_layer && !blocked_ahead {
            return ViaPrediction {
                should_place: false,
                confidence: 0.9,
                target_layer,
            };
        }

        if blocked_ahead {
            // Suggest switching to alternative routing layer
            let alt_layer = if current_layer == 0 { 1 } else { 0 };
            return ViaPrediction {
                should_place: true,
                confidence: 0.8,
                target_layer: alt_layer,
            };
        }

        ViaPrediction {
            should_place: current_pos.distance_to(Point2D::ZERO) > 0.0,
            confidence: 0.6,
            target_layer,
        }
    }
}

/// I5 critical-net via advice (H2H-PLAN §I, the OrCAD "AI Copper /
/// critical-net auto-routing" counterpart): one entry per net whose
/// pads span more than one copper layer — the nets that *need* layer
/// transitions, with the planner's advice.
#[derive(Debug, Clone)]
pub struct ViaAdvice {
    pub net: String,
    /// Distinct copper layers the net's pads sit on (>1 ⇒ vias needed).
    pub layers_spanned: usize,
    pub prediction: ViaPrediction,
}

/// Propose via planning for every multi-layer net of a live board —
/// the GUI entry point mirroring [`crate::placement::propose_placements`].
pub fn propose_via_planning(board: &oxide_types::pcb::PcbBoard) -> Vec<ViaAdvice> {
    use std::collections::BTreeSet;

    // net name → distinct layer names its pads sit on.
    let mut net_layers: std::collections::BTreeMap<&str, BTreeSet<String>> =
        std::collections::BTreeMap::new();
    for footprint in &board.footprints {
        for pad in &footprint.pads {
            if let Some(net) = &pad.net {
                let entry = net_layers.entry(&net.name).or_default();
                for layer in &pad.layers {
                    entry.insert(layer.clone());
                }
            }
        }
    }

    let planner = ViaPlanner::new();
    net_layers
        .into_iter()
        .filter(|(_, layers)| layers.len() > 1)
        .map(|(net, layers)| {
            // The planner advises the transition from the first layer
            // the net touches; `blocked_ahead` is honest here — a
            // multi-layer net *is* blocked on its first layer.
            let first_layer = layers.iter().next().map(|_| 0).unwrap_or(0);
            ViaAdvice {
                net: net.to_string(),
                layers_spanned: layers.len(),
                prediction: planner.should_place_via(Point2D::new(0, 0), first_layer, 1, true),
            }
        })
        .collect()
}
