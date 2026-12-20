//! TopoFlow-GPU core data models, stackup rules, and BGA escape feasibility gate.

use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum TopoFlowError {
    #[error("BGA escape infeasible: {0}")]
    Infeasible(#[from] InfeasibilityCertificate),
    #[error("Phase 1 solver failed: {0}")]
    Phase1(String),
    #[error("Topological routing failed: {0}")]
    Topology(String),
    #[error("XPBD inflation failed: {0}")]
    Xpbd(String),
    #[error("DRC verification failed with {0} violations")]
    Drc(usize),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InfeasibilityCertificate {
    pub bga_name: String,
    pub pitch_mm: f64,
    pub pad_diameter_mm: f64,
    pub trace_width_mm: f64,
    pub clearance_mm: f64,
    pub channels_per_gap: usize,
    pub perimeter_channels_per_layer: usize,
    pub required_signal_layers: usize,
    pub available_signal_layers: usize,
}

impl std::fmt::Display for InfeasibilityCertificate {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "BGA '{}' requires {} signal layers (available: {}), {} channels/gap, {} perimeter channels/layer",
            self.bga_name,
            self.required_signal_layers,
            self.available_signal_layers,
            self.channels_per_gap,
            self.perimeter_channels_per_layer
        )
    }
}

impl std::error::Error for InfeasibilityCertificate {}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum LayerKind {
    Signal,
    Plane,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StackupLayer {
    pub index: usize,
    pub name: String,
    pub kind: LayerKind,
    pub thickness_mm: f64,
    pub dielectric_er: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DesignRules {
    pub min_trace_width_mm: f64,
    pub min_clearance_mm: f64,
    pub via_drill_mm: f64,
    pub via_pad_mm: f64,
    pub diff_pair_width_mm: f64,
    pub diff_pair_gap_mm: f64,
    pub max_intra_pair_skew_mm: f64,
}

impl Default for DesignRules {
    fn default() -> Self {
        Self {
            min_trace_width_mm: 0.1016, // 4 mil
            min_clearance_mm: 0.1016,   // 4 mil
            via_drill_mm: 0.2032,       // 8 mil
            via_pad_mm: 0.4064,         // 16 mil
            diff_pair_width_mm: 0.1016,
            diff_pair_gap_mm: 0.127,
            max_intra_pair_skew_mm: 0.127, // 5 mil
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Pad {
    pub id: usize,
    pub component_id: usize,
    pub net_id: usize,
    pub x_mm: f64,
    pub y_mm: f64,
    pub diameter_mm: f64,
    pub layer_mask: u32,
    pub swap_bank: Option<usize>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Component {
    pub id: usize,
    pub refdes: String,
    pub x_mm: f64,
    pub y_mm: f64,
    pub theta_rad: f64,
    pub width_mm: f64,
    pub height_mm: f64,
    pub fixed: bool,
    pub power_w: f64,
    pub bga_spec: Option<BgaSpec>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BgaSpec {
    pub rows: usize,
    pub cols: usize,
    pub pitch_mm: f64,
    pub pad_diameter_mm: f64,
    pub signal_pin_count: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Net {
    pub id: usize,
    pub name: String,
    pub pad_ids: Vec<usize>,
    pub width_mm: f64,
    pub clearance_mm: f64,
    pub diff_pair_partner: Option<usize>,
    pub target_length_mm: Option<f64>,
    pub high_speed: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Board {
    pub width_mm: f64,
    pub height_mm: f64,
    pub stackup: Vec<StackupLayer>,
    pub rules: DesignRules,
    pub components: Vec<Component>,
    pub pads: Vec<Pad>,
    pub nets: Vec<Net>,
}

impl Board {
    pub fn signal_layer_count(&self) -> usize {
        self.stackup
            .iter()
            .filter(|l| l.kind == LayerKind::Signal)
            .count()
    }

    /// Evaluate the exact BGA escape capacity lower bound before Phase 1 starts.
    ///
    /// c_max = floor((p - d_pad - s) / (w + s))
    /// L_sig_req = ceil(N_sig / (4 * (N - 1) * (c_max + 1)))
    pub fn check_bga_feasibility(&self) -> Result<(), InfeasibilityCertificate> {
        let avail = self.signal_layer_count();
        let w = self.rules.min_trace_width_mm;
        let s = self.rules.min_clearance_mm;

        for comp in &self.components {
            let Some(bga) = &comp.bga_spec else {
                continue;
            };
            let n = bga.rows.min(bga.cols).max(2);
            let gap = bga.pitch_mm - bga.pad_diameter_mm - s;
            let c_max = if gap > 0.0 {
                (gap / (w + s)).floor() as usize
            } else {
                0
            };
            let perim_channels = 4 * (n - 1) * (c_max + 1);
            let req_layers = if perim_channels == 0 {
                usize::MAX
            } else {
                bga.signal_pin_count.div_ceil(perim_channels)
            };

            if req_layers > avail {
                return Err(InfeasibilityCertificate {
                    bga_name: comp.refdes.clone(),
                    pitch_mm: bga.pitch_mm,
                    pad_diameter_mm: bga.pad_diameter_mm,
                    trace_width_mm: w,
                    clearance_mm: s,
                    channels_per_gap: c_max,
                    perimeter_channels_per_layer: perim_channels,
                    required_signal_layers: req_layers,
                    available_signal_layers: avail,
                });
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bga_feasibility_catches_underlayered_stackup() {
        let board = Board {
            width_mm: 100.0,
            height_mm: 100.0,
            stackup: vec![
                StackupLayer {
                    index: 0,
                    name: "F.Cu".into(),
                    kind: LayerKind::Signal,
                    thickness_mm: 0.035,
                    dielectric_er: 4.2,
                },
                StackupLayer {
                    index: 1,
                    name: "B.Cu".into(),
                    kind: LayerKind::Signal,
                    thickness_mm: 0.035,
                    dielectric_er: 4.2,
                },
            ],
            rules: DesignRules::default(),
            components: vec![Component {
                id: 0,
                refdes: "U1".into(),
                x_mm: 50.0,
                y_mm: 50.0,
                theta_rad: 0.0,
                width_mm: 35.0,
                height_mm: 35.0,
                fixed: true,
                power_w: 15.0,
                bga_spec: Some(BgaSpec {
                    rows: 39,
                    cols: 39,
                    pitch_mm: 0.8,
                    pad_diameter_mm: 0.4,
                    signal_pin_count: 1000,
                }),
            }],
            pads: vec![],
            nets: vec![],
        };

        let err = board.check_bga_feasibility().unwrap_err();
        assert_eq!(err.bga_name, "U1");
        assert!(err.required_signal_layers > err.available_signal_layers);
    }
}
