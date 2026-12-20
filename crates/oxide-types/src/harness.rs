//! Harness design model (H2H-PLAN Phase F1): the Altium harness
//! editor's data side — wiring-diagram entries connecting harness
//! connectors over signals, with wire gauge, twist and shield
//! attributes. The GUI counterpart is `oxide_app::panels::harness`.

use serde::{Deserialize, Serialize};

/// One wiring-diagram entry: a signal routed through a harness
/// connector, with its physical wire attributes.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct HarnessEntry {
    /// Harness connector designator (e.g. `J1`, `P2`).
    pub connector: String,
    /// Signal name carried by the entry (e.g. `CAN_H`).
    pub signal: String,
    /// Conductor cross-section in mm² (Altium wire-gauge model).
    pub wire_gauge_mm2: f64,
    /// Paired with a sibling signal (twisted pair — CAN, RS-485).
    pub twist_pair: bool,
    /// Individually shielded conductor.
    pub shielded: bool,
}

/// A harness design: the ordered entry list of one wiring diagram.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct HarnessDesign {
    pub entries: Vec<HarnessEntry>,
}

/// Why an entry is invalid — surfaced verbatim in the panel so the
/// user fixes the design, never a silent drop.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum HarnessViolation {
    EmptyConnector {
        index: usize,
    },
    EmptySignal {
        index: usize,
    },
    NonPositiveGauge {
        index: usize,
    },
    DuplicateConnectorSignal {
        index: usize,
        connector: String,
        signal: String,
    },
}

impl HarnessViolation {
    pub fn describe(&self) -> String {
        match self {
            Self::EmptyConnector { index } => {
                format!("entry {index}: connector designator is empty")
            }
            Self::EmptySignal { index } => {
                format!("entry {index}: signal name is empty")
            }
            Self::NonPositiveGauge { index } => {
                format!("entry {index}: wire gauge must be > 0 mm²")
            }
            Self::DuplicateConnectorSignal {
                index,
                connector,
                signal,
            } => {
                format!("entry {index}: {connector}/{signal} appears twice")
            }
        }
    }
}

impl HarnessDesign {
    /// Validate the design: empty designators/signals, non-positive
    /// gauges, and duplicate connector+signal pairs are violations.
    /// Pure — the panel renders the list verbatim.
    pub fn validate(&self) -> Vec<HarnessViolation> {
        let mut violations = Vec::new();
        let mut seen: Vec<(&str, &str)> = Vec::with_capacity(self.entries.len());
        for (index, entry) in self.entries.iter().enumerate() {
            if entry.connector.trim().is_empty() {
                violations.push(HarnessViolation::EmptyConnector { index });
            }
            if entry.signal.trim().is_empty() {
                violations.push(HarnessViolation::EmptySignal { index });
            }
            if entry.wire_gauge_mm2 <= 0.0 || entry.wire_gauge_mm2.is_nan() {
                violations.push(HarnessViolation::NonPositiveGauge { index });
            }
            let key = (entry.connector.trim(), entry.signal.trim());
            if seen.contains(&key) && !entry.connector.trim().is_empty() {
                violations.push(HarnessViolation::DuplicateConnectorSignal {
                    index,
                    connector: entry.connector.clone(),
                    signal: entry.signal.clone(),
                });
            } else {
                seen.push(key);
            }
        }
        violations
    }

    /// Total conductor count per gauge bucket — the manufacturing
    /// summary a harness drawing needs (cut list).
    pub fn cut_list(&self) -> Vec<(String, u32)> {
        let mut buckets: Vec<(String, u32)> = Vec::new();
        for entry in &self.entries {
            let key = format!("{:.2} mm²", entry.wire_gauge_mm2);
            match buckets.iter_mut().find(|(k, _)| *k == key) {
                Some((_, count)) => *count += 1,
                None => buckets.push((key, 1)),
            }
        }
        buckets.sort();
        buckets
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(connector: &str, signal: &str, gauge: f64) -> HarnessEntry {
        HarnessEntry {
            connector: connector.to_string(),
            signal: signal.to_string(),
            wire_gauge_mm2: gauge,
            twist_pair: false,
            shielded: false,
        }
    }

    #[test]
    fn valid_design_has_no_violations() {
        let design = HarnessDesign {
            entries: vec![
                entry("J1", "CAN_H", 0.35),
                entry("J1", "CAN_L", 0.35),
                entry("J2", "RS485_A", 0.5),
            ],
        };
        assert!(design.validate().is_empty());
    }

    #[test]
    fn empty_fields_and_zero_gauge_are_violations() {
        let design = HarnessDesign {
            entries: vec![
                entry("", "SIG", 0.35),
                entry("J1", "", 0.35),
                entry("J1", "ZERO", 0.0),
            ],
        };
        let violations = design.validate();
        assert_eq!(violations.len(), 3, "{violations:?}");
        assert!(
            violations
                .iter()
                .any(|v| matches!(v, HarnessViolation::EmptyConnector { index: 0 }))
        );
        assert!(
            violations
                .iter()
                .any(|v| matches!(v, HarnessViolation::EmptySignal { index: 1 }))
        );
        assert!(
            violations
                .iter()
                .any(|v| matches!(v, HarnessViolation::NonPositiveGauge { index: 2 }))
        );
    }

    #[test]
    fn duplicate_connector_signal_pairs_are_flagged_per_occurrence() {
        let design = HarnessDesign {
            entries: vec![
                entry("J1", "CAN_H", 0.35),
                entry("J1", "CAN_H", 0.35),
                entry("J1", "CAN_H", 0.35),
            ],
        };
        let violations = design.validate();
        // Every repeat of a seen pair is a violation: entries 1 and 2.
        assert_eq!(violations.len(), 2, "{violations:?}");
        assert!(matches!(
            &violations[0],
            HarnessViolation::DuplicateConnectorSignal { index: 1, .. }
        ));
        assert!(matches!(
            &violations[1],
            HarnessViolation::DuplicateConnectorSignal { index: 2, .. }
        ));
    }

    #[test]
    fn cut_list_groups_by_gauge() {
        let design = HarnessDesign {
            entries: vec![
                entry("J1", "A", 0.35),
                entry("J1", "B", 0.35),
                entry("J2", "C", 0.5),
            ],
        };
        let cut = design.cut_list();
        assert_eq!(cut.len(), 2);
        assert_eq!(cut[0], ("0.35 mm²".to_string(), 2));
        assert_eq!(cut[1], ("0.50 mm²".to_string(), 1));
    }
}
