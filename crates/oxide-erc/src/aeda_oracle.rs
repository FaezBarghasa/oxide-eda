use std::collections::{HashMap, HashSet};

use oxide_aeda::{AedaDocument, PinRole};
use serde::{Deserialize, Serialize};

/// Circuit-weaver & 5-layer PCBSchemaGen invariant codes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum InvariantCode {
    L1GhostPinOrPart,
    L1bRoleConflict,
    L2MissingDecouplingOrPullup,
    IdentitySimilarMpnSuspect,
    IdentityDiffPairSwapped,
    IdentityExposedPadMismatch,
    PwrSourceContention,
    PwrBatteryDropout,
    PassiveIncompatibleNetwork,
    UnitMismatch,
    UnsatisfiableConstraint,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OracleFinding {
    pub code: InvariantCode,
    pub target: String,
    pub message: String,
    pub penalty_weight: u8,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct OracleReport {
    /// Continuous monotone reward in `[0.0, 1.0]`.
    pub reward: f64,
    pub findings: Vec<OracleFinding>,
}

/// SI dimensional unit check + interval arithmetic for `@C` constraints.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SiInterval {
    pub min: f64,
    pub max: f64,
    pub unit: &'static str,
}

impl SiInterval {
    pub fn intersect(self, other: Self) -> Result<Self, InvariantCode> {
        if self.unit != other.unit {
            return Err(InvariantCode::UnitMismatch);
        }
        let lo = self.min.max(other.min);
        let hi = self.max.min(other.max);
        if lo > hi {
            return Err(InvariantCode::UnsatisfiableConstraint);
        }
        Ok(Self {
            min: lo,
            max: hi,
            unit: self.unit,
        })
    }
}

/// Check battery dropout invariant: $V_{\text{bat,min}} - V_{\text{dropout}} \ge V_{\text{rail,min}}$.
pub fn check_battery_dropout(v_bat_min: f64, v_dropout: f64, v_rail_min: f64) -> bool {
    (v_bat_min - v_dropout) >= v_rail_min
}

/// Evaluate the 5-layer schematic oracle + circuit-weaver invariants on an [`AedaDocument`].
pub fn evaluate_aeda_oracle(doc: &AedaDocument) -> OracleReport {
    let mut findings = Vec::new();
    let part_map: HashMap<&str, &oxide_aeda::PartEntry> =
        doc.parts.iter().map(|p| (p.id.as_str(), p)).collect();
    let fp_map: HashMap<&str, &oxide_aeda::FootprintOntology> =
        doc.footprints.iter().map(|f| (f.id.as_str(), f)).collect();

    // L1: Duplicate refdes & L4: Exposed pad check
    let mut seen_ids = HashSet::new();
    for p in &doc.parts {
        if !seen_ids.insert(p.id.as_str()) {
            findings.push(OracleFinding {
                code: InvariantCode::L1GhostPinOrPart,
                target: p.id.clone(),
                message: format!("duplicate reference designator `{}`", p.id),
                penalty_weight: 25,
            });
        }
        if let Some(fp) = fp_map.get(p.fp.as_str()) {
            let has_epad = fp.pins.values().any(|r| *r == PinRole::EpadGnd);
            if has_epad {
                let epad_connected_to_gnd = doc.nets.iter().any(|n| {
                    n.net.eq_ignore_ascii_case("GND")
                        && n.pins
                            .iter()
                            .any(|pr| pr.starts_with(&format!("{}.", p.id)))
                });
                if !epad_connected_to_gnd {
                    findings.push(OracleFinding {
                        code: InvariantCode::IdentityExposedPadMismatch,
                        target: p.id.clone(),
                        message: format!("QFN/DFN exposed pad on `{}` not tied to GND", p.id),
                        penalty_weight: 20,
                    });
                }
            }
        }
    }

    // L1b + Identity Diff Pair + Power Source Contention
    for net in &doc.nets {
        let mut roles_on_net: Vec<(&str, PinRole)> = Vec::new();
        for pin_ref in &net.pins {
            if let Some((refdes, pin_name)) = pin_ref.split_once('.') {
                let Some(part) = part_map.get(refdes) else {
                    findings.push(OracleFinding {
                        code: InvariantCode::L1GhostPinOrPart,
                        target: pin_ref.clone(),
                        message: format!("ghost part reference `{refdes}` in net `{}`", net.net),
                        penalty_weight: 30,
                    });
                    continue;
                };
                if let Some(fp) = fp_map.get(part.fp.as_str())
                    && let Some(role) = fp.pins.get(pin_name)
                {
                    roles_on_net.push((pin_ref.as_str(), role.clone()));
                }

                // IDENTITY_DIFF_PAIR_SWAPPED: DP net connected to DM/DN pin or vice versa
                let net_upper = net.net.to_ascii_uppercase();
                let pin_upper = pin_name.to_ascii_uppercase();
                if (net_upper.ends_with("_DP") || net_upper.ends_with("D_P"))
                    && (pin_upper.contains("DM") || pin_upper.ends_with("D_N"))
                {
                    findings.push(OracleFinding {
                        code: InvariantCode::IdentityDiffPairSwapped,
                        target: pin_ref.clone(),
                        message: format!(
                            "differential polarity swap: `{pin_ref}` on `{}`",
                            net.net
                        ),
                        penalty_weight: 35,
                    });
                }
                if (net_upper.ends_with("_DM") || net_upper.ends_with("D_N"))
                    && (pin_upper.contains("DP") || pin_upper.ends_with("D_P"))
                {
                    findings.push(OracleFinding {
                        code: InvariantCode::IdentityDiffPairSwapped,
                        target: pin_ref.clone(),
                        message: format!(
                            "differential polarity swap: `{pin_ref}` on `{}`",
                            net.net
                        ),
                        penalty_weight: 35,
                    });
                }
            }
        }

        // L1b: Ground-to-power short
        let has_gnd = roles_on_net
            .iter()
            .any(|(_, r)| matches!(r, PinRole::Gnd | PinRole::EpadGnd));
        let has_pwr_out = roles_on_net
            .iter()
            .any(|(_, r)| matches!(r, PinRole::Vout | PinRole::Vin));
        if has_gnd && has_pwr_out {
            findings.push(OracleFinding {
                code: InvariantCode::L1bRoleConflict,
                target: net.net.clone(),
                message: format!("power/ground role conflict on net `{}`", net.net),
                penalty_weight: 40,
            });
        }

        // PWR_SOURCE_CONTENTION: >=2 Vout drivers on same rail
        let vout_count = roles_on_net
            .iter()
            .filter(|(_, r)| *r == PinRole::Vout)
            .count();
        if vout_count > 1 {
            findings.push(OracleFinding {
                code: InvariantCode::PwrSourceContention,
                target: net.net.clone(),
                message: format!(
                    "{vout_count} active Vout sources driving `{}` without ORing",
                    net.net
                ),
                penalty_weight: 35,
            });
        }
    }

    let total_penalty: u32 = findings.iter().map(|f| f.penalty_weight as u32).sum();
    let reward = (1.0 - (total_penalty as f64 / 100.0)).clamp(0.0, 1.0);
    OracleReport { reward, findings }
}
