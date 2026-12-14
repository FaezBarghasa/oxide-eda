//! Hardware/Firmware Pinmux Cross-Verification & Admission-Gated AI Transactions.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PinmuxAssignment {
    pub mcu_pin: String,
    pub schematic_net: String,
    pub af_function: String,
}

/// Detects conflicting MCU pinmux assignments (same `mcu_pin` mapped to different `af_function` or nets).
pub fn verify_pinmux_conflicts(assignments: &[PinmuxAssignment]) -> Vec<String> {
    let mut seen: HashMap<&str, (&str, &str)> = HashMap::new();
    let mut conflicts = Vec::new();
    for a in assignments {
        if let Some((prev_net, prev_af)) = seen.get(a.mcu_pin.as_str()) {
            if *prev_net != a.schematic_net || *prev_af != a.af_function {
                conflicts.push(format!(
                    "Pin {} conflict: ({}, {}) vs ({}, {})",
                    a.mcu_pin, prev_net, prev_af, a.schematic_net, a.af_function
                ));
            }
        } else {
            seen.insert(&a.mcu_pin, (&a.schematic_net, &a.af_function));
        }
    }
    conflicts
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum AgentAdmissionState {
    #[default]
    Proposed,
    Approved,
    Rejected,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pinmux_conflict_detector_flags_duplicate_pin_use() {
        let ok = vec![PinmuxAssignment {
            mcu_pin: "PA9".into(),
            schematic_net: "UART1_TX".into(),
            af_function: "USART1_TX".into(),
        }];
        assert!(verify_pinmux_conflicts(&ok).is_empty());

        let bad = vec![
            PinmuxAssignment {
                mcu_pin: "PA9".into(),
                schematic_net: "UART1_TX".into(),
                af_function: "USART1_TX".into(),
            },
            PinmuxAssignment {
                mcu_pin: "PA9".into(),
                schematic_net: "I2C1_SCL".into(),
                af_function: "I2C1_SCL".into(),
            },
        ];
        assert_eq!(verify_pinmux_conflicts(&bad).len(), 1);
    }
}
