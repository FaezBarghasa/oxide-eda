//! RulesAndConstraints Engine, RuleCategory, and 3D DirectionSphere presets.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum RuleCategory {
    Electrical,
    Routing,
    Smt,
    Mask,
    Plane,
    Testpoint,
    Manufacturing,
    HighSpeed,
    Placement,
    SignalIntegrity,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DesignRule {
    pub name: String,
    pub category: RuleCategory,
    pub priority: u32,
    pub scope_query: String,
    pub min_value_mm: f64,
    pub enabled: bool,
}

/// Resolves the highest-priority (lowest `priority` number) enabled rule matching `net_name`.
pub fn resolve_clearance_rule<'a>(
    rules: &'a [DesignRule],
    net_name: &str,
) -> Option<&'a DesignRule> {
    rules
        .iter()
        .filter(|r| r.enabled && (r.scope_query == "All" || r.scope_query.contains(net_name)))
        .min_by_key(|r| r.priority)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum DirectionSpherePreset {
    #[default]
    Iso,
    Top,
    Bottom,
    Front,
    Back,
    Left,
    Right,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rule_priority_resolves_deterministically() {
        let rules = vec![
            DesignRule {
                name: "Default".into(),
                category: RuleCategory::Electrical,
                priority: 10,
                scope_query: "All".into(),
                min_value_mm: 0.2,
                enabled: true,
            },
            DesignRule {
                name: "HV_Clearance".into(),
                category: RuleCategory::Electrical,
                priority: 1,
                scope_query: "InNet('HV_BUS')".into(),
                min_value_mm: 1.5,
                enabled: true,
            },
        ];
        let matched = resolve_clearance_rule(&rules, "HV_BUS").unwrap();
        assert_eq!(matched.name, "HV_Clearance");
        assert!((matched.min_value_mm - 1.5).abs() < 1e-9);
    }
}
