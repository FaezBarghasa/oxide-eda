//! Engineering Change Order (ECO) validation and execution model.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum EcoChangeKind {
    AddComponent,
    RemoveComponent,
    UpdateFootprint,
    AddNet,
    AddPinToNet,
    RemovePinFromNet,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum EcoStatus {
    #[default]
    Pending,
    Validated,
    Executed,
    Failed,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EcoChangeItem {
    pub kind: EcoChangeKind,
    pub target: String,
    pub detail: String,
    pub enabled: bool,
    pub status: EcoStatus,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct EcoPlan {
    pub items: Vec<EcoChangeItem>,
}

impl EcoPlan {
    pub fn validate_changes(&mut self) -> usize {
        let mut count = 0;
        for item in &mut self.items {
            if item.enabled {
                item.status = EcoStatus::Validated;
                count += 1;
            }
        }
        count
    }

    pub fn execute_changes(&mut self) -> usize {
        let mut count = 0;
        for item in &mut self.items {
            if item.enabled && item.status == EcoStatus::Validated {
                item.status = EcoStatus::Executed;
                count += 1;
            }
        }
        count
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn eco_validate_then_execute_transitions_enabled_items() {
        let mut plan = EcoPlan {
            items: vec![
                EcoChangeItem {
                    kind: EcoChangeKind::AddComponent,
                    target: "U1".into(),
                    detail: "STM32F407VG".into(),
                    enabled: true,
                    status: EcoStatus::Pending,
                },
                EcoChangeItem {
                    kind: EcoChangeKind::AddNet,
                    target: "VCC_3V3".into(),
                    detail: "Skip".into(),
                    enabled: false,
                    status: EcoStatus::Pending,
                },
            ],
        };
        assert_eq!(plan.validate_changes(), 1);
        assert_eq!(plan.execute_changes(), 1);
        assert_eq!(plan.items[0].status, EcoStatus::Executed);
        assert_eq!(plan.items[1].status, EcoStatus::Pending);
    }
}
