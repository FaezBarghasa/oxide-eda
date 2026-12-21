//! Pure-Rust CAMtastic-grade Gerber / Excellon / ODB++ / IPC-D-356
//! reverse-engineering crate (zero `iced` dependency).

pub mod excellon;
pub mod gerber;
pub mod ipc_d356;
pub mod odbpp;

use oxide_types::{CamLayerType, CoordinatePrecision};
use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum CamReError {
    #[error("parse error in {format} at line {line}: {message}")]
    Parse {
        format: &'static str,
        line: usize,
        message: String,
    },
    #[error("unassigned layer type for '{0}'")]
    UnassignedLayer(String),
    #[error("nested split-plane islands are not supported on layer '{0}'")]
    NestedSplitPlane(String),
}

/// Detected or user-assigned CAM layer metadata.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CamLayer {
    pub name: String,
    pub layer_type: CamLayerType,
    pub precision: CoordinatePrecision,
    pub order: usize,
}

/// Auto-detect layer type from filename fragments/extensions (skipped for ODB++).
pub fn detect_layer_type(filename: &str) -> CamLayerType {
    let lower = filename.to_ascii_lowercase();
    if lower.ends_with(".drl")
        || lower.ends_with(".rou")
        || lower.ends_with(".rte")
        || lower.contains(".nc")
        || lower.contains(".tx")
    {
        CamLayerType::Drill
    } else if lower.contains("outline")
        || lower.contains("border")
        || lower.ends_with(".gm1")
        || lower.ends_with(".gko")
    {
        CamLayerType::Border
    } else if lower.contains("gnd") || lower.contains("pwr") || lower.contains("plane") {
        CamLayerType::NegativePlane
    } else if lower.contains("mech") || lower.contains("fab") || lower.contains("assy") {
        CamLayerType::TemporaryMechanical
    } else {
        CamLayerType::Signal
    }
}

/// Extracted net summary with total trace length in nanometers (`i64`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExtractedNet {
    pub name: String,
    pub total_length_nm: i64,
    pub node_count: usize,
    pub single_pin: bool,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn layer_detection_matches_camtastic_rules() {
        assert_eq!(detect_layer_type("board.drl"), CamLayerType::Drill);
        assert_eq!(detect_layer_type("board_outline.gko"), CamLayerType::Border);
        assert_eq!(
            detect_layer_type("L2_GND_plane.gbr"),
            CamLayerType::NegativePlane
        );
        assert_eq!(detect_layer_type("F_Cu.gtl"), CamLayerType::Signal);
    }
}
