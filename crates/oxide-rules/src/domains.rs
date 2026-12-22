//! OrCAD Constraint Manager object model (H2H-PLAN D2) + Altium
//! design-rule categories (D9).
//!
//! OrCAD organises physical design in **11 constraint domains** —
//! Physical, Spacing, DiffPair, Electrical, LayerSet, MatchedGroup,
//! PropagationDelay, Region, ReturnPath, DFM, and (Altium AD26's
//! wire-bonding domain, D5) WireBonding. Every [`DesignRule`] maps
//! to exactly one domain; [`domain_index`] is the hierarchical
//! store's domain snapshot (the D2 outside judge), shared by the
//! schematic and layout rule surfaces.
//!
//! D9: each domain also maps to Altium's 10 design-rule categories
//! ([`RuleCategory`]) — plane / placement / testpoint / electrical /
//! manufacturing / mask / high-speed / SMT / routing /
//! signal-integrity — so a rule reads the same in both taxonomies.

use std::collections::BTreeMap;

use oxide_types::rules_constraints::RuleCategory;

use crate::rules::DesignRule;

/// The 11 OrCAD/Altium constraint domains.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ConstraintDomain {
    Physical,
    Spacing,
    DiffPair,
    Electrical,
    LayerSet,
    MatchedGroup,
    PropagationDelay,
    Region,
    ReturnPath,
    Dfm,
    WireBonding,
}

impl ConstraintDomain {
    /// All domains in display (declaration) order.
    pub const ALL: [ConstraintDomain; 11] = [
        ConstraintDomain::Physical,
        ConstraintDomain::Spacing,
        ConstraintDomain::DiffPair,
        ConstraintDomain::Electrical,
        ConstraintDomain::LayerSet,
        ConstraintDomain::MatchedGroup,
        ConstraintDomain::PropagationDelay,
        ConstraintDomain::Region,
        ConstraintDomain::ReturnPath,
        ConstraintDomain::Dfm,
        ConstraintDomain::WireBonding,
    ];

    /// OrCAD Constraint Manager domain label.
    pub fn label(self) -> &'static str {
        match self {
            Self::Physical => "Physical",
            Self::Spacing => "Spacing",
            Self::DiffPair => "Diff Pair",
            Self::Electrical => "Electrical",
            Self::LayerSet => "Layer Set",
            Self::MatchedGroup => "Matched Group",
            Self::PropagationDelay => "Propagation Delay",
            Self::Region => "Region",
            Self::ReturnPath => "Return Path",
            Self::Dfm => "DFM",
            Self::WireBonding => "Wire Bonding",
        }
    }
}

/// The OrCAD domain a design rule belongs to.
pub fn domain_of(rule: &DesignRule) -> ConstraintDomain {
    match rule {
        DesignRule::Width(_) => ConstraintDomain::Physical,
        DesignRule::Clearance(_)
        | DesignRule::CreepageClearance(_)
        | DesignRule::ComponentClearance(_) => ConstraintDomain::Spacing,
        DesignRule::DiffPairPhase(_) => ConstraintDomain::DiffPair,
        DesignRule::HighSpeed(_) => ConstraintDomain::Electrical,
        DesignRule::RoutingLayer(_) => ConstraintDomain::LayerSet,
        DesignRule::RoomPlacement(_) => ConstraintDomain::Region,
        DesignRule::ReturnPath(_) => ConstraintDomain::ReturnPath,
        DesignRule::WireBonding(_) => ConstraintDomain::WireBonding,
        // DFM-shaped fabrication rules.
        DesignRule::ViaStyle(_)
        | DesignRule::AnnularRing(_)
        | DesignRule::SolderMask(_)
        | DesignRule::Silkscreen(_)
        | DesignRule::HoleToHole(_)
        | DesignRule::AcidTrap(_)
        | DesignRule::CopperSliver(_)
        | DesignRule::PolygonConnect(_)
        | DesignRule::NetAntenna(_)
        | DesignRule::ViaInPad(_) => ConstraintDomain::Dfm,
    }
}

/// The Altium rule-category taxonomy (D9: the 10 AD26 categories).
pub fn category_of(rule: &DesignRule) -> RuleCategory {
    match rule {
        DesignRule::Clearance(_) | DesignRule::CreepageClearance(_) => RuleCategory::Electrical,
        DesignRule::Width(_) | DesignRule::RoutingLayer(_) => RuleCategory::Routing,
        DesignRule::HighSpeed(_) | DesignRule::DiffPairPhase(_) => RuleCategory::HighSpeed,
        DesignRule::ReturnPath(_) | DesignRule::NetAntenna(_) => RuleCategory::SignalIntegrity,
        DesignRule::PolygonConnect(_) => RuleCategory::Plane,
        DesignRule::SolderMask(_) | DesignRule::Silkscreen(_) => RuleCategory::Mask,
        DesignRule::ComponentClearance(_) | DesignRule::RoomPlacement(_) => RuleCategory::Placement,
        DesignRule::ViaStyle(_)
        | DesignRule::AnnularRing(_)
        | DesignRule::HoleToHole(_)
        | DesignRule::AcidTrap(_)
        | DesignRule::CopperSliver(_)
        | DesignRule::ViaInPad(_) => RuleCategory::Manufacturing,
        DesignRule::WireBonding(_) => RuleCategory::Routing,
    }
}

/// Stable variant name for a design rule (snapshot / index keys).
pub fn rule_kind_name(rule: &DesignRule) -> &'static str {
    match rule {
        DesignRule::Clearance(_) => "clearance",
        DesignRule::Width(_) => "width",
        DesignRule::HighSpeed(_) => "high_speed",
        DesignRule::ViaStyle(_) => "via_style",
        DesignRule::PolygonConnect(_) => "polygon_connect",
        DesignRule::SolderMask(_) => "solder_mask",
        DesignRule::Silkscreen(_) => "silkscreen",
        DesignRule::NetAntenna(_) => "net_antenna",
        DesignRule::ReturnPath(_) => "return_path",
        DesignRule::ComponentClearance(_) => "component_clearance",
        DesignRule::RoutingLayer(_) => "routing_layer",
        DesignRule::DiffPairPhase(_) => "diff_pair_phase",
        DesignRule::AnnularRing(_) => "annular_ring",
        DesignRule::CreepageClearance(_) => "creepage_clearance",
        DesignRule::HoleToHole(_) => "hole_to_hole",
        DesignRule::RoomPlacement(_) => "room_placement",
        DesignRule::AcidTrap(_) => "acid_trap",
        DesignRule::CopperSliver(_) => "copper_sliver",
        DesignRule::WireBonding(_) => "wire_bonding",
        DesignRule::ViaInPad(_) => "via_in_pad",
    }
}

/// The D2 object-model snapshot: rules grouped by domain, kind
/// names sorted within each domain. Deterministic for a given rule
/// set (the outside-judge golden compares exactly this).
pub fn domain_index(rules: &[DesignRule]) -> Vec<(ConstraintDomain, Vec<&'static str>)> {
    let mut index: BTreeMap<ConstraintDomain, Vec<&'static str>> = BTreeMap::new();
    for rule in rules {
        index
            .entry(domain_of(rule))
            .or_default()
            .push(rule_kind_name(rule));
    }
    for kinds in index.values_mut() {
        kinds.sort_unstable();
        kinds.dedup();
    }
    index.into_iter().collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::manager::ConstraintManager;

    #[test]
    fn standard_default_domain_snapshot() {
        // Golden snapshot of the D2 object model over the standard
        // baseline rule set (outside judge: D2 object-model snapshot).
        let cm = ConstraintManager::standard_default();
        let index = domain_index(&cm.rules);
        let rendered: Vec<String> = index
            .iter()
            .map(|(domain, kinds)| format!("{}: [{}]", domain.label(), kinds.join(", ")))
            .collect();
        assert_eq!(
            rendered,
            vec![
                "Physical: [width]".to_string(),
                "Spacing: [clearance]".to_string(),
                "DFM: [net_antenna, silkscreen, solder_mask, via_in_pad, via_style]".to_string(),
            ]
        );
    }

    #[test]
    fn every_variant_has_domain_and_category() {
        // One representative per DesignRule variant must classify.
        use crate::rules::*;
        use crate::scope::RuleScope;
        let g = RuleScope::Global;
        let rules: Vec<DesignRule> = vec![
            DesignRule::Clearance(ClearanceRule::new(g.clone(), 150)),
            DesignRule::Width(WidthRule::new(g.clone(), 150, 250, 2000)),
            DesignRule::HighSpeed(HighSpeedRule::new_diff_pair("USB", 90.0)),
            DesignRule::ViaStyle(ViaStyleRule {
                scope: g.clone(),
                min_drill: 300,
                min_diameter: 600,
                preferred_drill: 300,
                preferred_diameter: 600,
            }),
            DesignRule::PolygonConnect(PolygonConnectRule {
                scope: g.clone(),
                direct_connect: false,
                spoke_count: 4,
                min_spoke_width: 250,
                air_gap: 250,
            }),
            DesignRule::SolderMask(SolderMaskRule {
                scope: g.clone(),
                expansion: 50,
                min_sliver: 100,
            }),
            DesignRule::Silkscreen(SilkscreenRule {
                scope: g.clone(),
                min_clearance_to_mask: 150,
                min_clearance_to_silk: 150,
                min_line_width: 150,
            }),
            DesignRule::NetAntenna(NetAntennaRule {
                scope: g.clone(),
                max_stub_length: 0,
            }),
            DesignRule::ReturnPath(ReturnPathRule {
                net_class: "USB".to_string(),
                max_plane_distance_microns: 500,
                forbid_split_crossing: true,
            }),
            DesignRule::ComponentClearance(ComponentClearanceRule {
                scope: g.clone(),
                min_horizontal_clearance: 500,
                min_vertical_clearance: 500,
                min_height: None,
                max_height: None,
            }),
            DesignRule::RoutingLayer(RoutingLayerRule {
                scope: g.clone(),
                permitted_layers: vec!["F.Cu".to_string()],
                topology: "buried_vias".to_string(),
            }),
            DesignRule::DiffPairPhase(DiffPairPhaseRule {
                net_class: "USB".to_string(),
                max_intra_pair_skew: 100,
                max_inter_pair_skew: 500,
            }),
            DesignRule::AnnularRing(AnnularRingRule {
                scope: g.clone(),
                min_annular_ring: 125,
            }),
            DesignRule::CreepageClearance(CreepageClearanceRule {
                scope: g.clone(),
                working_voltage_v: 230.0,
                min_clearance_microns: 300,
                min_creepage_microns: 600,
            }),
            DesignRule::HoleToHole(HoleToHoleRule {
                scope: g.clone(),
                min_hole_spacing: 300,
            }),
            DesignRule::RoomPlacement(RoomPlacementRule {
                room_name: "RF".to_string(),
                component_designators: vec!["U1".to_string()],
            }),
            DesignRule::AcidTrap(AcidTrapRule::new(g.clone(), 100.0)),
            DesignRule::CopperSliver(CopperSliverRule::new(g.clone(), 100)),
            DesignRule::WireBonding(WireBondingRule {
                scope: g.clone(),
                ball_type: BondBallType::Spherical,
                min_length_um: 500,
                max_length_um: 3000,
                min_pitch_um: 100,
            }),
            DesignRule::ViaInPad(ViaInPadRule {
                scope: g,
                policy: crate::rules::ViaInPadPolicy::RequireFilled,
            }),
        ];
        assert_eq!(rules.len(), 20, "variant count drift — update this test");
        for rule in &rules {
            let _ = domain_of(rule); // must not panic / miss a variant
            let _ = category_of(rule);
            assert!(!rule_kind_name(rule).is_empty());
        }
        // Spot-check the taxonomy joins.
        let wire = rules
            .iter()
            .find(|r| rule_kind_name(r) == "wire_bonding")
            .expect("wire_bonding representative");
        assert_eq!(domain_of(wire), ConstraintDomain::WireBonding);
        assert_eq!(category_of(wire), RuleCategory::Routing);
        let vippo = rules
            .iter()
            .find(|r| rule_kind_name(r) == "via_in_pad")
            .expect("via_in_pad representative");
        assert_eq!(domain_of(vippo), ConstraintDomain::Dfm);
        assert_eq!(category_of(vippo), RuleCategory::Manufacturing);
        let phase = &rules[11];
        assert_eq!(domain_of(phase), ConstraintDomain::DiffPair);
        assert_eq!(category_of(phase), RuleCategory::HighSpeed);
    }
}
