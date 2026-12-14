//! Multi-Board Assembly, Harness Design, and Bidirectional ECAD-MCAD Sync models.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BoardMate {
    pub board_id: String,
    pub offset_mm: [f64; 3],
    pub rotation_deg: [f64; 3],
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct MultiBoardAssembly {
    pub name: String,
    pub boards: Vec<BoardMate>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HarnessConnection {
    pub wire_id: String,
    pub from_connector: String,
    pub from_pin: String,
    pub to_connector: String,
    pub to_pin: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct McadSyncEnvelope {
    pub step_path: String,
    pub board_outline_mm: [f64; 2],
    pub max_component_height_mm: f64,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn multiboard_and_harness_models_round_trip() {
        let asm = MultiBoardAssembly {
            name: "MainController".into(),
            boards: vec![BoardMate {
                board_id: "LcdKey2V1".into(),
                offset_mm: [0.0, 0.0, 12.5],
                rotation_deg: [0.0, 0.0, 0.0],
            }],
        };
        let json = serde_json::to_string(&asm).unwrap();
        let decoded: MultiBoardAssembly = serde_json::from_str(&json).unwrap();
        assert_eq!(decoded.boards[0].offset_mm[2], 12.5);
    }
}
