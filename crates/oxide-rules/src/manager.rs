//! Hierarchical Constraint Manager and DRC rule evaluation engine.

use serde::{Deserialize, Serialize};

use oxide_physics::Microns;

use crate::rules::{
    AcidTrapRule, AnnularRingRule, ClearanceRule, ComponentClearanceRule, CopperSliverRule,
    CreepageClearanceRule, DesignRule, DiffPairPhaseRule, HighSpeedRule, HoleToHoleRule,
    NetAntennaRule, PolygonConnectRule, ReturnPathRule, RoutingLayerRule, SilkscreenRule,
    SolderMaskRule, ViaInPadPolicy, ViaInPadRule, ViaStyleRule, WidthRule, WireBondingRule,
};
use crate::scope::RuleScope;
use crate::violation::RuleViolation;

/// Central constraint repository that resolves design rules hierarchically.
///
/// Rules are evaluated in strict order of specificity:
/// `Net` (4) > `NetClass` (3) > `Room` (2) > `Global` (1).
/// OrCAD X 26.1 resolution mode (H2H-PLAN D3): how scoped rules
/// compete for a net.
///
/// * `RuleSet` (default, pre-D3 behaviour): the most specific
///   matching scope wins — `Net` > `NetClass` > `Room` > `Global`.
/// * `NetOverride`: per-net direct constraints win; when no
///   net-scoped rule matches, only the `Global` baseline applies
///   (net-class and room rules are *shadowed*, not inherited) —
///   OrCAD's Net Override review semantics.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ResolutionMode {
    #[default]
    RuleSet,
    NetOverride,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ConstraintManager {
    pub rules: Vec<DesignRule>,
    /// Resolution mode (H2H-PLAN D3). `#[serde(default)]` keeps
    /// pre-D3 stores loading as `RuleSet` (the old behaviour).
    #[serde(default)]
    pub resolution_mode: ResolutionMode,
}

impl ConstraintManager {
    pub fn new() -> Self {
        Self {
            rules: Vec::new(),
            resolution_mode: ResolutionMode::default(),
        }
    }

    /// Switch the resolution mode (OrCAD Net Override vs Rule Set).
    pub fn set_resolution_mode(&mut self, mode: ResolutionMode) {
        self.resolution_mode = mode;
    }

    /// Whether `scope` may contribute under the active resolution
    /// mode (D3): NetOverride admits only Net/Global scopes.
    fn scope_admitted(&self, scope: &RuleScope) -> bool {
        match self.resolution_mode {
            ResolutionMode::RuleSet => true,
            ResolutionMode::NetOverride => matches!(scope, RuleScope::Net(_) | RuleScope::Global),
        }
    }

    /// Add a design rule to the manager.
    pub fn add_rule(&mut self, rule: DesignRule) {
        self.rules.push(rule);
    }

    /// Standard baseline rules for typical 2-layer or 4-layer PCB fabrication
    /// (0.15mm min trace/space, 0.3mm drill / 0.6mm via pad, 50µm mask expansion, 100µm mask sliver).
    pub fn standard_default() -> Self {
        let mut cm = Self::new();
        // Global 0.15mm (150 µm) minimum trace width, 0.25mm preferred, 2.0mm max
        cm.add_rule(DesignRule::Width(WidthRule::new(
            RuleScope::Global,
            150,
            250,
            2000,
        )));
        // Global 0.15mm (150 µm) minimum electrical clearance
        cm.add_rule(DesignRule::Clearance(ClearanceRule::new(
            RuleScope::Global,
            150,
        )));
        // Global standard via style (0.20mm min drill, 0.45mm min diameter; matches JLCPCB/PCBWay 2/4-layer fab)
        cm.add_rule(DesignRule::ViaStyle(ViaStyleRule {
            scope: RuleScope::Global,
            min_drill: 200,
            min_diameter: 450,
            preferred_drill: 250,
            preferred_diameter: 500,
        }));
        // P20 — via-in-pad allowed as-is (the permissive default;
        // designs requiring VIPPO flip the policy to RequireFilled).
        cm.add_rule(DesignRule::ViaInPad(ViaInPadRule {
            scope: RuleScope::Global,
            policy: ViaInPadPolicy::Allowed,
        }));
        // Global standard solder mask (50µm expansion, 100µm min sliver)
        cm.add_rule(DesignRule::SolderMask(SolderMaskRule {
            scope: RuleScope::Global,
            expansion: 50,
            min_sliver: 100,
        }));
        // Global standard silkscreen (150µm min clearance to mask, 150µm silk to silk, 150µm line width)
        cm.add_rule(DesignRule::Silkscreen(SilkscreenRule {
            scope: RuleScope::Global,
            min_clearance_to_mask: 150,
            min_clearance_to_silk: 150,
            min_line_width: 150,
        }));
        // Global net antenna limit (0 stub allowed)
        cm.add_rule(DesignRule::NetAntenna(NetAntennaRule {
            scope: RuleScope::Global,
            max_stub_length: 0,
        }));
        cm
    }

    /// HDI (High Density Interconnect) Any-Layer microvia and fine-pitch stackup rules
    /// (0.10mm min trace/space, 0.15mm laser microvia drill / 0.35mm pad, 50µm mask expansion).
    pub fn hdi_advanced_default() -> Self {
        let mut cm = Self::new();
        // Global 0.10mm (100 µm) minimum trace width, 0.15mm preferred, 2.0mm max
        cm.add_rule(DesignRule::Width(WidthRule::new(
            RuleScope::Global,
            100,
            150,
            2000,
        )));
        // Global 0.10mm (100 µm) minimum electrical clearance
        cm.add_rule(DesignRule::Clearance(ClearanceRule::new(
            RuleScope::Global,
            100,
        )));
        // Global microvia and fine via style (0.15mm drill, 0.35mm diameter)
        cm.add_rule(DesignRule::ViaStyle(ViaStyleRule {
            scope: RuleScope::Global,
            min_drill: 150,
            min_diameter: 350,
            preferred_drill: 200,
            preferred_diameter: 450,
        }));
        // P20 — HDI boards require filled VIPPO vias inside pads
        // (microvia technology; through/blind/buried are flagged).
        cm.add_rule(DesignRule::ViaInPad(ViaInPadRule {
            scope: RuleScope::Global,
            policy: ViaInPadPolicy::RequireFilled,
        }));
        // Global solder mask (30µm expansion, 70µm min sliver)
        cm.add_rule(DesignRule::SolderMask(SolderMaskRule {
            scope: RuleScope::Global,
            expansion: 30,
            min_sliver: 70,
        }));
        // Global silkscreen
        cm.add_rule(DesignRule::Silkscreen(SilkscreenRule {
            scope: RuleScope::Global,
            min_clearance_to_mask: 100,
            min_clearance_to_silk: 100,
            min_line_width: 100,
        }));
        cm
    }

    /// Resolve the most specific [`WidthRule`] that applies to a given net, net class, and room.
    pub fn resolve_width_rule(
        &self,
        net: &str,
        net_class: Option<&str>,
        room: Option<&str>,
    ) -> Option<&WidthRule> {
        let mut candidates: Vec<&WidthRule> = self
            .rules
            .iter()
            .filter_map(|r| match r {
                DesignRule::Width(w)
                    if self.scope_admitted(&w.scope) && w.scope.matches(net, net_class, room) =>
                {
                    Some(w)
                }
                _ => None,
            })
            .collect();

        // Sort descending by scope specificity (highest specificity first)
        candidates.sort_by_key(|w| std::cmp::Reverse(w.scope.specificity()));
        candidates.first().copied()
    }

    /// Resolve the most specific [`ClearanceRule`] for a given net, net class, and room.
    pub fn resolve_clearance_rule(
        &self,
        net: &str,
        net_class: Option<&str>,
        room: Option<&str>,
    ) -> Option<&ClearanceRule> {
        let mut candidates: Vec<&ClearanceRule> = self
            .rules
            .iter()
            .filter_map(|r| match r {
                DesignRule::Clearance(c)
                    if self.scope_admitted(&c.scope) && c.scope.matches(net, net_class, room) =>
                {
                    Some(c)
                }
                _ => None,
            })
            .collect();

        candidates.sort_by_key(|c| std::cmp::Reverse(c.scope.specificity()));
        candidates.first().copied()
    }

    /// Resolve high-speed routing rule for a given net class.
    pub fn resolve_high_speed_rule(&self, net_class: &str) -> Option<&HighSpeedRule> {
        self.rules.iter().find_map(|r| match r {
            DesignRule::HighSpeed(hs) if hs.net_class == net_class => Some(hs),
            _ => None,
        })
    }

    /// Validate that a routed trace width conforms to the hierarchical width rule.
    #[allow(clippy::result_large_err)]
    pub fn validate_trace_width(
        &self,
        net: &str,
        net_class: Option<&str>,
        room: Option<&str>,
        actual_width: Microns,
    ) -> Result<(), RuleViolation> {
        if let Some(rule) = self.resolve_width_rule(net, net_class, room)
            && actual_width < rule.min_width
        {
            return Err(RuleViolation::width_too_small(
                net,
                rule.scope.clone(),
                rule.min_width,
                actual_width,
            ));
        }
        Ok(())
    }

    /// Validate electrical clearance distance between two nets or objects.
    #[allow(clippy::result_large_err)]
    pub fn validate_clearance(
        &self,
        net_a: &str,
        class_a: Option<&str>,
        net_b: &str,
        class_b: Option<&str>,
        room: Option<&str>,
        actual_distance: Microns,
    ) -> Result<(), RuleViolation> {
        // Evaluate rules for both net_a and net_b, choosing the stricter (larger) requirement
        let rule_a = self.resolve_clearance_rule(net_a, class_a, room);
        let rule_b = self.resolve_clearance_rule(net_b, class_b, room);

        let required_clearance = match (rule_a, rule_b) {
            (Some(a), Some(b)) => {
                if a.min_distance >= b.min_distance {
                    (a.min_distance, a.scope.clone())
                } else {
                    (b.min_distance, b.scope.clone())
                }
            }
            (Some(a), None) => (a.min_distance, a.scope.clone()),
            (None, Some(b)) => (b.min_distance, b.scope.clone()),
            (None, None) => return Ok(()),
        };

        if actual_distance < required_clearance.0 {
            return Err(RuleViolation::clearance_violation(
                net_a,
                net_b,
                required_clearance.1,
                required_clearance.0,
                actual_distance,
            ));
        }

        Ok(())
    }

    /// Resolve the most specific [`ViaStyleRule`] for a given net, net class, and room.
    pub fn resolve_via_style_rule(
        &self,
        net: &str,
        net_class: Option<&str>,
        room: Option<&str>,
    ) -> Option<&ViaStyleRule> {
        let mut candidates: Vec<&ViaStyleRule> = self
            .rules
            .iter()
            .filter_map(|r| match r {
                DesignRule::ViaStyle(v) if v.scope.matches(net, net_class, room) => Some(v),
                _ => None,
            })
            .collect();

        candidates.sort_by_key(|v| std::cmp::Reverse(v.scope.specificity()));
        candidates.first().copied()
    }

    /// Resolve the most specific [`ViaInPadRule`] (P20 via-in-pad /
    /// VIPPO policy) for a given net, net class, and room.
    pub fn resolve_via_in_pad_rule(
        &self,
        net: &str,
        net_class: Option<&str>,
        room: Option<&str>,
    ) -> Option<&ViaInPadRule> {
        let mut candidates: Vec<&ViaInPadRule> = self
            .rules
            .iter()
            .filter_map(|r| match r {
                DesignRule::ViaInPad(v) if v.scope.matches(net, net_class, room) => Some(v),
                _ => None,
            })
            .collect();

        candidates.sort_by_key(|v| std::cmp::Reverse(v.scope.specificity()));
        candidates.first().copied()
    }

    /// Resolve the most specific [`PolygonConnectRule`] for a given net, net class, and room.
    pub fn resolve_polygon_connect_rule(
        &self,
        net: &str,
        net_class: Option<&str>,
        room: Option<&str>,
    ) -> Option<&PolygonConnectRule> {
        let mut candidates: Vec<&PolygonConnectRule> = self
            .rules
            .iter()
            .filter_map(|r| match r {
                DesignRule::PolygonConnect(p) if p.scope.matches(net, net_class, room) => Some(p),
                _ => None,
            })
            .collect();

        candidates.sort_by_key(|p| std::cmp::Reverse(p.scope.specificity()));
        candidates.first().copied()
    }

    /// Resolve the most specific [`SolderMaskRule`] for a given net, net class, and room.
    pub fn resolve_solder_mask_rule(
        &self,
        net: &str,
        net_class: Option<&str>,
        room: Option<&str>,
    ) -> Option<&SolderMaskRule> {
        let mut candidates: Vec<&SolderMaskRule> = self
            .rules
            .iter()
            .filter_map(|r| match r {
                DesignRule::SolderMask(s) if s.scope.matches(net, net_class, room) => Some(s),
                _ => None,
            })
            .collect();

        candidates.sort_by_key(|s| std::cmp::Reverse(s.scope.specificity()));
        candidates.first().copied()
    }

    /// Resolve the most specific [`SilkscreenRule`] for a given net, net class, and room.
    pub fn resolve_silkscreen_rule(
        &self,
        net: &str,
        net_class: Option<&str>,
        room: Option<&str>,
    ) -> Option<&SilkscreenRule> {
        let mut candidates: Vec<&SilkscreenRule> = self
            .rules
            .iter()
            .filter_map(|r| match r {
                DesignRule::Silkscreen(s) if s.scope.matches(net, net_class, room) => Some(s),
                _ => None,
            })
            .collect();

        candidates.sort_by_key(|s| std::cmp::Reverse(s.scope.specificity()));
        candidates.first().copied()
    }

    /// Resolve the most specific [`NetAntennaRule`] for a given net, net class, and room.
    pub fn resolve_net_antenna_rule(
        &self,
        net: &str,
        net_class: Option<&str>,
        room: Option<&str>,
    ) -> Option<&NetAntennaRule> {
        let mut candidates: Vec<&NetAntennaRule> = self
            .rules
            .iter()
            .filter_map(|r| match r {
                DesignRule::NetAntenna(a) if a.scope.matches(net, net_class, room) => Some(a),
                _ => None,
            })
            .collect();

        candidates.sort_by_key(|a| std::cmp::Reverse(a.scope.specificity()));
        candidates.first().copied()
    }

    /// Resolve [`ReturnPathRule`] for a given net class.
    pub fn resolve_return_path_rule(&self, net_class: &str) -> Option<&ReturnPathRule> {
        self.rules.iter().find_map(|r| match r {
            DesignRule::ReturnPath(rp) if rp.net_class == net_class => Some(rp),
            _ => None,
        })
    }

    /// Validate that a solder mask bridge/sliver meets the minimum width requirement.
    #[allow(clippy::result_large_err)]
    pub fn validate_solder_mask_sliver(
        &self,
        object_id: &str,
        net: &str,
        net_class: Option<&str>,
        room: Option<&str>,
        actual_sliver: Microns,
    ) -> Result<(), RuleViolation> {
        if let Some(rule) = self.resolve_solder_mask_rule(net, net_class, room)
            && actual_sliver < rule.min_sliver
        {
            return Err(RuleViolation::solder_mask_sliver_too_small(
                object_id,
                rule.scope.clone(),
                rule.min_sliver,
                actual_sliver,
            ));
        }
        Ok(())
    }

    /// Validate silkscreen clearance to solder mask or adjacent silkscreen.
    #[allow(clippy::result_large_err)]
    pub fn validate_silkscreen_clearance(
        &self,
        object_a: &str,
        object_b: &str,
        net: &str,
        net_class: Option<&str>,
        room: Option<&str>,
        actual_distance: Microns,
    ) -> Result<(), RuleViolation> {
        if let Some(rule) = self.resolve_silkscreen_rule(net, net_class, room)
            && actual_distance < rule.min_clearance_to_mask
        {
            return Err(RuleViolation::silkscreen_clearance_violation(
                object_a,
                object_b,
                rule.scope.clone(),
                rule.min_clearance_to_mask,
                actual_distance,
            ));
        }
        Ok(())
    }

    /// Validate that a net's dangling trace stub length does not exceed antenna threshold.
    #[allow(clippy::result_large_err)]
    pub fn validate_antenna_length(
        &self,
        net: &str,
        net_class: Option<&str>,
        room: Option<&str>,
        actual_stub_length: Microns,
    ) -> Result<(), RuleViolation> {
        if let Some(rule) = self.resolve_net_antenna_rule(net, net_class, room)
            && actual_stub_length > rule.max_stub_length
        {
            return Err(RuleViolation::net_antenna_exceeded(
                net,
                rule.scope.clone(),
                rule.max_stub_length,
                actual_stub_length,
            ));
        }
        Ok(())
    }

    /// Validate unbroken reference return path for high-speed net.
    #[allow(clippy::result_large_err)]
    pub fn validate_return_path(
        &self,
        net: &str,
        net_class: &str,
        plane_net: &str,
        crosses_split: bool,
        location: Option<(f64, f64)>,
    ) -> Result<(), RuleViolation> {
        if let Some(rule) = self.resolve_return_path_rule(net_class)
            && rule.forbid_split_crossing
            && crosses_split
        {
            return Err(RuleViolation::return_path_split_crossing(
                net, net_class, plane_net, location,
            ));
        }
        Ok(())
    }

    /// Resolve the most specific [`ComponentClearanceRule`] for a given component/room.
    pub fn resolve_component_clearance_rule(
        &self,
        component_id: &str,
        room: Option<&str>,
    ) -> Option<&ComponentClearanceRule> {
        let mut candidates: Vec<&ComponentClearanceRule> = self
            .rules
            .iter()
            .filter_map(|r| match r {
                DesignRule::ComponentClearance(c) if c.scope.matches(component_id, None, room) => {
                    Some(c)
                }
                _ => None,
            })
            .collect();

        candidates.sort_by_key(|c| std::cmp::Reverse(c.scope.specificity()));
        candidates.first().copied()
    }

    /// Resolve the most specific [`RoutingLayerRule`] for a given net, net class, and room.
    pub fn resolve_routing_layer_rule(
        &self,
        net: &str,
        net_class: Option<&str>,
        room: Option<&str>,
    ) -> Option<&RoutingLayerRule> {
        let mut candidates: Vec<&RoutingLayerRule> = self
            .rules
            .iter()
            .filter_map(|r| match r {
                DesignRule::RoutingLayer(l) if l.scope.matches(net, net_class, room) => Some(l),
                _ => None,
            })
            .collect();

        candidates.sort_by_key(|l| std::cmp::Reverse(l.scope.specificity()));
        candidates.first().copied()
    }

    /// Resolve [`DiffPairPhaseRule`] for a given net class.
    pub fn resolve_diff_pair_phase_rule(&self, net_class: &str) -> Option<&DiffPairPhaseRule> {
        self.rules.iter().find_map(|r| match r {
            DesignRule::DiffPairPhase(dp) if dp.net_class == net_class => Some(dp),
            _ => None,
        })
    }

    /// Validate 3D component horizontal (X/Y) or vertical (Z) clearance.
    #[allow(clippy::result_large_err)]
    pub fn validate_component_clearance(
        &self,
        designator_a: &str,
        designator_b: &str,
        room: Option<&str>,
        actual_distance: Microns,
        is_vertical: bool,
    ) -> Result<(), RuleViolation> {
        let rule_a = self.resolve_component_clearance_rule(designator_a, room);
        let rule_b = self.resolve_component_clearance_rule(designator_b, room);

        let required_clearance = match (rule_a, rule_b) {
            (Some(a), Some(b)) => {
                let req_a = if is_vertical {
                    a.min_vertical_clearance
                } else {
                    a.min_horizontal_clearance
                };
                let req_b = if is_vertical {
                    b.min_vertical_clearance
                } else {
                    b.min_horizontal_clearance
                };
                if req_a >= req_b {
                    (req_a, a.scope.clone())
                } else {
                    (req_b, b.scope.clone())
                }
            }
            (Some(a), None) => {
                let req = if is_vertical {
                    a.min_vertical_clearance
                } else {
                    a.min_horizontal_clearance
                };
                (req, a.scope.clone())
            }
            (None, Some(b)) => {
                let req = if is_vertical {
                    b.min_vertical_clearance
                } else {
                    b.min_horizontal_clearance
                };
                (req, b.scope.clone())
            }
            (None, None) => return Ok(()),
        };

        if actual_distance < required_clearance.0 {
            return Err(RuleViolation::component_clearance_violation(
                designator_a,
                designator_b,
                required_clearance.1,
                required_clearance.0,
                actual_distance,
                is_vertical,
            ));
        }
        Ok(())
    }

    /// Validate that a routed trace is placed on an authorized copper layer.
    #[allow(clippy::result_large_err)]
    pub fn validate_routing_layer(
        &self,
        net: &str,
        net_class: Option<&str>,
        room: Option<&str>,
        layer: &str,
    ) -> Result<(), RuleViolation> {
        if let Some(rule) = self.resolve_routing_layer_rule(net, net_class, room)
            && !rule.permitted_layers.iter().any(|l| l == layer)
        {
            return Err(RuleViolation::unpermitted_routing_layer(
                net,
                rule.scope.clone(),
                layer,
                &rule.permitted_layers,
            ));
        }
        Ok(())
    }

    /// Validate differential pair intra-pair phase skew or inter-pair bus skew.
    #[allow(clippy::result_large_err)]
    pub fn validate_diff_pair_phase(
        &self,
        net_class: &str,
        pair_or_bus: &str,
        actual_skew: Microns,
        is_intra_pair: bool,
    ) -> Result<(), RuleViolation> {
        if let Some(rule) = self.resolve_diff_pair_phase_rule(net_class) {
            let max_skew = if is_intra_pair {
                rule.max_intra_pair_skew
            } else {
                rule.max_inter_pair_skew
            };
            if actual_skew.abs() > max_skew {
                return Err(RuleViolation::phase_skew_violation(
                    net_class,
                    pair_or_bus,
                    max_skew,
                    actual_skew,
                    is_intra_pair,
                ));
            }
        }
        Ok(())
    }

    /// Resolve the most specific [`WireBondingRule`] (D5).
    pub fn resolve_wire_bonding_rule(
        &self,
        net: &str,
        net_class: Option<&str>,
        room: Option<&str>,
    ) -> Option<&WireBondingRule> {
        let mut candidates: Vec<&WireBondingRule> = self
            .rules
            .iter()
            .filter_map(|r| match r {
                DesignRule::WireBonding(w)
                    if self.scope_admitted(&w.scope) && w.scope.matches(net, net_class, room) =>
                {
                    Some(w)
                }
                _ => None,
            })
            .collect();
        candidates.sort_by_key(|w| std::cmp::Reverse(w.scope.specificity()));
        candidates.first().copied()
    }

    /// Validate a bond-wire length against the resolved wire-bonding
    /// rule (D5): length must lie in [min, max] and pitch at/above
    /// the floor is checked by the caller-supplied `pitch_um`.
    #[allow(clippy::result_large_err)]
    pub fn validate_wire_bond(
        &self,
        net: &str,
        net_class: Option<&str>,
        room: Option<&str>,
        length_um: Microns,
        pitch_um: Microns,
    ) -> Result<(), RuleViolation> {
        if let Some(rule) = self.resolve_wire_bonding_rule(net, net_class, room)
            && (length_um < rule.min_length_um
                || length_um > rule.max_length_um
                || pitch_um < rule.min_pitch_um)
        {
            return Err(RuleViolation::wire_bond_length_violation(
                net,
                rule.scope.clone(),
                match rule.ball_type {
                    crate::rules::BondBallType::Spherical => "spherical",
                    crate::rules::BondBallType::Wedge => "wedge",
                    crate::rules::BondBallType::StudBump => "stud_bump",
                },
                rule.min_length_um,
                rule.max_length_um,
                length_um,
            ));
        }
        Ok(())
    }

    /// Resolve the most specific [`AnnularRingRule`] for a given net, net class, and room.
    pub fn resolve_annular_ring_rule(
        &self,
        net: &str,
        net_class: Option<&str>,
        room: Option<&str>,
    ) -> Option<&AnnularRingRule> {
        let mut candidates: Vec<&AnnularRingRule> = self
            .rules
            .iter()
            .filter_map(|r| match r {
                DesignRule::AnnularRing(a) if a.scope.matches(net, net_class, room) => Some(a),
                _ => None,
            })
            .collect();

        candidates.sort_by_key(|a| std::cmp::Reverse(a.scope.specificity()));
        candidates.first().copied()
    }

    /// Validate that a via or pad annular ring meets the minimum requirement.
    #[allow(clippy::result_large_err)]
    pub fn validate_annular_ring(
        &self,
        object_id: &str,
        net: &str,
        net_class: Option<&str>,
        room: Option<&str>,
        pad_diameter: Microns,
        drill_diameter: Microns,
    ) -> Result<(), RuleViolation> {
        let actual_annular_ring = (pad_diameter.saturating_sub(drill_diameter)) / 2;
        if let Some(rule) = self.resolve_annular_ring_rule(net, net_class, room)
            && actual_annular_ring < rule.min_annular_ring
        {
            return Err(RuleViolation::annular_ring_too_small(
                object_id,
                rule.scope.clone(),
                rule.min_annular_ring,
                actual_annular_ring,
            ));
        }
        Ok(())
    }

    /// Resolve the most specific [`CreepageClearanceRule`] for a given net, net class, and room.
    pub fn resolve_creepage_rule(
        &self,
        net: &str,
        net_class: Option<&str>,
        room: Option<&str>,
    ) -> Option<&CreepageClearanceRule> {
        let mut candidates: Vec<&CreepageClearanceRule> = self
            .rules
            .iter()
            .filter_map(|r| match r {
                DesignRule::CreepageClearance(c) if c.scope.matches(net, net_class, room) => {
                    Some(c)
                }
                _ => None,
            })
            .collect();

        candidates.sort_by_key(|c| std::cmp::Reverse(c.scope.specificity()));
        candidates.first().copied()
    }

    /// Validate high-voltage creepage and air clearance between two nets.
    #[allow(clippy::result_large_err)]
    pub fn validate_creepage(
        &self,
        net_a: &str,
        class_a: Option<&str>,
        net_b: &str,
        class_b: Option<&str>,
        room: Option<&str>,
        actual_distance: Microns,
    ) -> Result<(), RuleViolation> {
        let rule_a = self.resolve_creepage_rule(net_a, class_a, room);
        let rule_b = self.resolve_creepage_rule(net_b, class_b, room);

        let required = match (rule_a, rule_b) {
            (Some(a), Some(b)) => {
                if a.min_creepage_microns >= b.min_creepage_microns {
                    (a.min_creepage_microns, a.working_voltage_v, a.scope.clone())
                } else {
                    (b.min_creepage_microns, b.working_voltage_v, b.scope.clone())
                }
            }
            (Some(a), None) => (a.min_creepage_microns, a.working_voltage_v, a.scope.clone()),
            (None, Some(b)) => (b.min_creepage_microns, b.working_voltage_v, b.scope.clone()),
            (None, None) => return Ok(()),
        };

        if actual_distance < required.0 {
            return Err(RuleViolation::creepage_violation(
                net_a,
                net_b,
                required.2,
                required.0,
                actual_distance,
                required.1,
            ));
        }

        Ok(())
    }

    /// Resolve the most specific [`HoleToHoleRule`].
    pub fn resolve_hole_to_hole_rule(
        &self,
        net: &str,
        net_class: Option<&str>,
        room: Option<&str>,
    ) -> Option<&HoleToHoleRule> {
        let mut candidates: Vec<&HoleToHoleRule> = self
            .rules
            .iter()
            .filter_map(|r| match r {
                DesignRule::HoleToHole(h) if h.scope.matches(net, net_class, room) => Some(h),
                _ => None,
            })
            .collect();

        candidates.sort_by_key(|h| std::cmp::Reverse(h.scope.specificity()));
        candidates.first().copied()
    }

    /// Validate hole-to-hole edge clearance to prevent drill breakout.
    #[allow(clippy::result_large_err)]
    pub fn validate_hole_to_hole(
        &self,
        hole_a: &str,
        net_a: &str,
        hole_b: &str,
        net_b: &str,
        room: Option<&str>,
        actual_edge_distance: Microns,
    ) -> Result<(), RuleViolation> {
        let rule_a = self.resolve_hole_to_hole_rule(net_a, None, room);
        let rule_b = self.resolve_hole_to_hole_rule(net_b, None, room);

        let required = match (rule_a, rule_b) {
            (Some(a), Some(b)) => {
                if a.min_hole_spacing >= b.min_hole_spacing {
                    (a.min_hole_spacing, a.scope.clone())
                } else {
                    (b.min_hole_spacing, b.scope.clone())
                }
            }
            (Some(a), None) => (a.min_hole_spacing, a.scope.clone()),
            (None, Some(b)) => (b.min_hole_spacing, b.scope.clone()),
            (None, None) => return Ok(()),
        };

        if actual_edge_distance < required.0 {
            return Err(RuleViolation::hole_to_hole_too_small(
                hole_a,
                hole_b,
                required.1,
                required.0,
                actual_edge_distance,
            ));
        }

        Ok(())
    }

    /// Validate that a component belongs inside its assigned Room.
    #[allow(clippy::result_large_err)]
    pub fn validate_room_containment(
        &self,
        designator: &str,
        actual_room: Option<&str>,
    ) -> Result<(), RuleViolation> {
        for rule in &self.rules {
            if let DesignRule::RoomPlacement(rp) = rule
                && rp.component_designators.iter().any(|d| d == designator)
                && actual_room != Some(&rp.room_name)
            {
                return Err(RuleViolation::room_placement_violation(
                    designator,
                    &rp.room_name,
                    actual_room,
                ));
            }
        }
        Ok(())
    }

    /// Resolve the most specific [`AcidTrapRule`] for a given net, net class, and room.
    pub fn resolve_acid_trap_rule(
        &self,
        net: &str,
        net_class: Option<&str>,
        room: Option<&str>,
    ) -> Option<&AcidTrapRule> {
        let mut candidates: Vec<&AcidTrapRule> = self
            .rules
            .iter()
            .filter_map(|r| match r {
                DesignRule::AcidTrap(at) if at.scope.matches(net, net_class, room) => Some(at),
                _ => None,
            })
            .collect();

        candidates.sort_by_key(|at| std::cmp::Reverse(at.scope.specificity()));
        candidates.first().copied()
    }

    /// Validate that adjacent track segments do not form an acute acid trap angle (< 45° or min angle).
    #[allow(clippy::result_large_err)]
    pub fn validate_acid_trap(
        &self,
        net: &str,
        net_class: Option<&str>,
        room: Option<&str>,
        actual_angle_deg: f64,
        location: Option<(f64, f64)>,
        track_ids: Vec<String>,
    ) -> Result<(), RuleViolation> {
        if let Some(rule) = self.resolve_acid_trap_rule(net, net_class, room)
            && actual_angle_deg < rule.min_angle_deg
        {
            return Err(RuleViolation::acid_trap_violation(
                net,
                rule.scope.clone(),
                rule.min_angle_deg,
                actual_angle_deg,
                location,
                track_ids,
            ));
        }
        Ok(())
    }

    /// Resolve the most specific [`CopperSliverRule`] for a given net, net class, and room.
    pub fn resolve_copper_sliver_rule(
        &self,
        net: &str,
        net_class: Option<&str>,
        room: Option<&str>,
    ) -> Option<&CopperSliverRule> {
        let mut candidates: Vec<&CopperSliverRule> = self
            .rules
            .iter()
            .filter_map(|r| match r {
                DesignRule::CopperSliver(cs) if cs.scope.matches(net, net_class, room) => Some(cs),
                _ => None,
            })
            .collect();

        candidates.sort_by_key(|cs| std::cmp::Reverse(cs.scope.specificity()));
        candidates.first().copied()
    }

    /// Validate that copper features or islands do not violate minimum copper sliver width.
    #[allow(clippy::result_large_err)]
    pub fn validate_copper_sliver(
        &self,
        net: &str,
        net_class: Option<&str>,
        room: Option<&str>,
        actual_width_microns: Microns,
        location: Option<(f64, f64)>,
        object_ids: Vec<String>,
    ) -> Result<(), RuleViolation> {
        if let Some(rule) = self.resolve_copper_sliver_rule(net, net_class, room)
            && actual_width_microns < rule.min_sliver_width
        {
            return Err(RuleViolation::copper_sliver_violation(
                net,
                rule.scope.clone(),
                rule.min_sliver_width,
                actual_width_microns,
                location,
                object_ids,
            ));
        }
        Ok(())
    }

    /// Run full batch Design Rule Check (DRC) on a `PcbBoard` layout.
    pub fn run_drc(&self, board: &oxide_types::pcb::PcbBoard) -> Vec<RuleViolation> {
        let mut violations = Vec::new();

        let net_names: std::collections::HashMap<u32, &str> = board
            .nets
            .iter()
            .map(|n| (n.number, n.name.as_str()))
            .collect();
        let get_net_name = |net: u32| -> String {
            net_names
                .get(&net)
                .copied()
                .map(|s| s.to_string())
                .unwrap_or_else(|| format!("NET_{net}"))
        };

        // Collect Net-Tie exempted net pairs (D9 Parity)
        let mut net_tied_pairs = std::collections::HashSet::new();
        for fp in &board.footprints {
            let is_net_tie = fp.footprint_id.to_ascii_lowercase().contains("nettie")
                || fp.value.to_ascii_lowercase().contains("nettie")
                || fp.reference.starts_with("NT")
                || fp.properties.iter().any(|p| {
                    (p.key.eq_ignore_ascii_case("componentkind")
                        && p.value.eq_ignore_ascii_case("nettie"))
                        || (p.key.eq_ignore_ascii_case("nettie")
                            && (p.value.eq_ignore_ascii_case("true") || p.value == "1"))
                });

            if is_net_tie {
                let nets: Vec<u32> = fp
                    .pads
                    .iter()
                    .filter_map(|p| p.net.as_ref().map(|n| n.number))
                    .collect();
                for i in 0..nets.len() {
                    for j in (i + 1)..nets.len() {
                        let na = nets[i];
                        let nb = nets[j];
                        if na != nb {
                            net_tied_pairs.insert((na.min(nb), na.max(nb)));
                        }
                    }
                }
            }
        }

        // 1. Trace Width Validations
        for seg in &board.segments {
            let width_microns = (seg.width * 1000.0).round() as i64;
            let net_name = get_net_name(seg.net);
            if let Err(mut v) = self.validate_trace_width(&net_name, None, None, width_microns) {
                v.location = Some((seg.start.x, seg.start.y));
                violations.push(v);
            }
        }

        // 2. Via Style & Annular Ring Validations
        for via in &board.vias {
            let drill_microns = (via.drill * 1000.0).round() as i64;
            let pad_microns = (via.diameter * 1000.0).round() as i64;
            let net_name = get_net_name(via.net);
            let obj_id = format!("Via_{}", via.uuid);

            if let Some(rule) = self.resolve_via_style_rule(&net_name, None, None) {
                if drill_microns < rule.min_drill {
                    violations.push(RuleViolation {
                        violation_type: crate::violation::RuleViolationType::ViaDrillTooSmall,
                        message: format!(
                            "Via drill violation on '{obj_id}' (net '{net_name}'): drill is {:.3}mm ({}µm), rule requires minimum {:.3}mm ({}µm)",
                            via.drill, drill_microns, rule.min_drill as f64 / 1000.0, rule.min_drill
                        ),
                        scope: rule.scope.clone(),
                        required_value: format!("{:.3}mm", rule.min_drill as f64 / 1000.0),
                        actual_value: format!("{:.3}mm", via.drill),
                        location: Some((via.position.x, via.position.y)),
                        object_ids: vec![obj_id.clone()],
                    });
                }
                if pad_microns < rule.min_diameter {
                    violations.push(RuleViolation {
                        violation_type: crate::violation::RuleViolationType::ViaDiameterTooSmall,
                        message: format!(
                            "Via diameter violation on '{obj_id}' (net '{net_name}'): diameter is {:.3}mm ({}µm), rule requires minimum {:.3}mm ({}µm)",
                            via.diameter, pad_microns, rule.min_diameter as f64 / 1000.0, rule.min_diameter
                        ),
                        scope: rule.scope.clone(),
                        required_value: format!("{:.3}mm", rule.min_diameter as f64 / 1000.0),
                        actual_value: format!("{:.3}mm", via.diameter),
                        location: Some((via.position.x, via.position.y)),
                        object_ids: vec![obj_id.clone()],
                    });
                }
            }

            if let Err(v) = self.validate_annular_ring(
                &obj_id,
                &net_name,
                None,
                None,
                pad_microns,
                drill_microns,
            ) {
                violations.push(v);
            }
        }

        // 2b. Via-in-pad / VIPPO (P20): a via whose centre falls inside
        // a footprint pad is a via-in-pad. Geometry floor: the test uses
        // the axis-aligned pad bounding box (pad `rotation` ignored).
        // The policy decides: `Allowed` passes, `RequireFilled` needs
        // the VIPPO microvia technology (`ViaType::Micro`), `Refuse`
        // flags any via inside a pad.
        for via in &board.vias {
            let net_name = get_net_name(via.net);
            let obj_id = format!("Via_{}", via.uuid);
            let inside_pad = board.footprints.iter().any(|fp| {
                fp.pads.iter().any(|pad| {
                    (via.position.x - pad.position.x).abs() <= pad.size.x / 2.0
                        && (via.position.y - pad.position.y).abs() <= pad.size.y / 2.0
                })
            });
            if !inside_pad {
                continue;
            }
            if let Some(rule) = self.resolve_via_in_pad_rule(&net_name, None, None) {
                let violation = match rule.policy {
                    ViaInPadPolicy::Allowed => None,
                    ViaInPadPolicy::RequireFilled
                        if via.via_type == oxide_types::pcb::ViaType::Micro =>
                    {
                        None // filled VIPPO via — allowed
                    }
                    ViaInPadPolicy::RequireFilled => Some(format!(
                        "Via-in-pad on '{obj_id}' (net '{net_name}') must be a filled VIPPO via (microvia technology); found {:?} via inside a pad",
                        via.via_type
                    )),
                    ViaInPadPolicy::Refuse => Some(format!(
                        "Via-in-pad on '{obj_id}' (net '{net_name}'): via inside a pad is refused by policy ({:?} via)",
                        via.via_type
                    )),
                };
                if let Some(message) = violation {
                    violations.push(RuleViolation {
                        violation_type: crate::violation::RuleViolationType::ViaInPadViolation,
                        message,
                        scope: rule.scope.clone(),
                        required_value: format!("{:?}", rule.policy),
                        actual_value: format!("{:?}", via.via_type),
                        location: Some((via.position.x, via.position.y)),
                        object_ids: vec![obj_id],
                    });
                }
            }
        }

        // 3. Electrical Clearance Validations (Segments vs Segments)
        for i in 0..board.segments.len() {
            for j in (i + 1)..board.segments.len() {
                let seg_a = &board.segments[i];
                let seg_b = &board.segments[j];

                if seg_a.layer == seg_b.layer && seg_a.net != seg_b.net {
                    let pair = (seg_a.net.min(seg_b.net), seg_a.net.max(seg_b.net));
                    if net_tied_pairs.contains(&pair) {
                        continue; // Exempted by Net-Tie
                    }

                    let d = oxide_types::schematic::point_to_segment_dist(
                        seg_a.start.x,
                        seg_a.start.y,
                        seg_b.start.x,
                        seg_b.start.y,
                        seg_b.end.x,
                        seg_b.end.y,
                    );
                    let dist_microns = (d * 1000.0).round() as i64;
                    let net_a = get_net_name(seg_a.net);
                    let net_b = get_net_name(seg_b.net);

                    if let Err(mut v) =
                        self.validate_clearance(&net_a, None, &net_b, None, None, dist_microns)
                    {
                        v.location = Some((seg_a.start.x, seg_a.start.y));
                        violations.push(v);
                    }
                }
            }
        }

        // 4. Hole-to-Hole Validations (Vias vs Vias)
        for i in 0..board.vias.len() {
            for j in (i + 1)..board.vias.len() {
                let via_a = &board.vias[i];
                let via_b = &board.vias[j];

                let center_dist = ((via_a.position.x - via_b.position.x).powi(2)
                    + (via_a.position.y - via_b.position.y).powi(2))
                .sqrt();
                let edge_dist = center_dist - (via_a.drill / 2.0) - (via_b.drill / 2.0);
                let edge_microns = (edge_dist.max(0.0) * 1000.0).round() as i64;

                let id_a = format!("Via_{}", via_a.uuid);
                let id_b = format!("Via_{}", via_b.uuid);
                let net_a = get_net_name(via_a.net);
                let net_b = get_net_name(via_b.net);

                if let Err(mut v) =
                    self.validate_hole_to_hole(&id_a, &net_a, &id_b, &net_b, None, edge_microns)
                {
                    v.location = Some((via_a.position.x, via_a.position.y));
                    violations.push(v);
                }
            }
        }

        // 5. 3D Component & Enclosure Clearance Validations (Component 7)
        let mut bodies = Vec::new();
        for fp in &board.footprints {
            let a = fp.rotation.to_radians();
            let (cos_a, sin_a) = (a.cos(), a.sin());
            let mut min_x = fp.position.x;
            let mut max_x = fp.position.x;
            let mut min_y = fp.position.y;
            let mut max_y = fp.position.y;
            if !fp.pads.is_empty() {
                min_x = f64::MAX;
                max_x = f64::MIN;
                min_y = f64::MAX;
                max_y = f64::MIN;
            }
            for pad in &fp.pads {
                let wx = fp.position.x + pad.position.x * cos_a - pad.position.y * sin_a;
                let wy = fp.position.y + pad.position.x * sin_a + pad.position.y * cos_a;
                let hx = (pad.size.x * cos_a.abs() + pad.size.y * sin_a.abs()) * 0.5;
                let hy = (pad.size.x * sin_a.abs() + pad.size.y * cos_a.abs()) * 0.5;
                min_x = min_x.min(wx - hx);
                max_x = max_x.max(wx + hx);
                min_y = min_y.min(wy - hy);
                max_y = max_y.max(wy + hy);
            }
            if fp.pads.is_empty() {
                min_x -= 1.0;
                max_x += 1.0;
                min_y -= 1.0;
                max_y += 1.0;
            } else {
                // Skip carrier/socket footprints enclosing >= 2 other parts.
                let enclosed = board
                    .footprints
                    .iter()
                    .filter(|other| {
                        other.uuid != fp.uuid
                            && other.position.x > min_x
                            && other.position.x < max_x
                            && other.position.y > min_y
                            && other.position.y < max_y
                    })
                    .count();
                if enclosed >= 2 {
                    continue;
                }
            }

            let height_mm = fp
                .properties
                .iter()
                .find(|p| p.key.eq_ignore_ascii_case("height"))
                .and_then(|p| p.value.parse::<f64>().ok())
                .unwrap_or(2.0);

            bodies.push(oxide_physics::clearance_3d::Body3d {
                id: fp.uuid.to_string(),
                reference: if fp.reference.is_empty() {
                    fp.footprint_id.clone()
                } else {
                    fp.reference.clone()
                },
                aabb: oxide_physics::clearance_3d::Aabb3d::new(
                    oxide_physics::clearance_3d::Vec3::new(min_x, min_y, 0.0),
                    oxide_physics::clearance_3d::Vec3::new(max_x, max_y, height_mm),
                ),
                height_mm,
                mesh: None,
                bvh: None,
            });
        }

        let enclosure_max_h = self.rules.iter().find_map(|r| {
            if let crate::rules::DesignRule::ComponentClearance(c) = r {
                c.max_height.map(|h| h as f64 / 1000.0)
            } else {
                None
            }
        });

        let comp_violations = oxide_physics::clearance_3d::ClearanceEngine3d::check_clearances(
            &bodies,
            0.0,
            enclosure_max_h,
        );

        for cv in comp_violations {
            violations.push(RuleViolation::component_clearance_violation(
                &cv.item_a,
                &cv.item_b,
                crate::scope::RuleScope::Global,
                (cv.required_clearance_mm * 1000.0).round() as i64,
                (cv.actual_clearance_mm * 1000.0).round() as i64,
                cv.item_b == "Enclosure_Ceiling",
            ));
        }

        violations
    }

    /// Run Rayon-parallel accelerated DRC on a `PcbBoard` layout (Phase 3.2).
    pub fn run_drc_parallel(&self, board: &oxide_types::pcb::PcbBoard) -> Vec<RuleViolation> {
        let engine = crate::incremental::IncrementalDrcEngine::build(board);
        let mut violations = engine.run_drc_parallel(self, board);

        // Include 3D Component & Enclosure Clearance Validations
        let mut bodies = Vec::new();
        for fp in &board.footprints {
            let a = fp.rotation.to_radians();
            let (cos_a, sin_a) = (a.cos(), a.sin());
            let mut min_x = fp.position.x;
            let mut max_x = fp.position.x;
            let mut min_y = fp.position.y;
            let mut max_y = fp.position.y;
            if !fp.pads.is_empty() {
                min_x = f64::MAX;
                max_x = f64::MIN;
                min_y = f64::MAX;
                max_y = f64::MIN;
            }
            for pad in &fp.pads {
                let wx = fp.position.x + pad.position.x * cos_a - pad.position.y * sin_a;
                let wy = fp.position.y + pad.position.x * sin_a + pad.position.y * cos_a;
                let hx = (pad.size.x * cos_a.abs() + pad.size.y * sin_a.abs()) * 0.5;
                let hy = (pad.size.x * sin_a.abs() + pad.size.y * cos_a.abs()) * 0.5;
                min_x = min_x.min(wx - hx);
                max_x = max_x.max(wx + hx);
                min_y = min_y.min(wy - hy);
                max_y = max_y.max(wy + hy);
            }
            if fp.pads.is_empty() {
                min_x -= 1.0;
                max_x += 1.0;
                min_y -= 1.0;
                max_y += 1.0;
            } else {
                // Skip carrier/socket footprints enclosing >= 2 other parts.
                let enclosed = board
                    .footprints
                    .iter()
                    .filter(|other| {
                        other.uuid != fp.uuid
                            && other.position.x > min_x
                            && other.position.x < max_x
                            && other.position.y > min_y
                            && other.position.y < max_y
                    })
                    .count();
                if enclosed >= 2 {
                    continue;
                }
            }

            let height_mm = fp
                .properties
                .iter()
                .find(|p| p.key.eq_ignore_ascii_case("height"))
                .and_then(|p| p.value.parse::<f64>().ok())
                .unwrap_or(2.0);

            bodies.push(oxide_physics::clearance_3d::Body3d {
                id: fp.uuid.to_string(),
                reference: if fp.reference.is_empty() {
                    fp.footprint_id.clone()
                } else {
                    fp.reference.clone()
                },
                aabb: oxide_physics::clearance_3d::Aabb3d::new(
                    oxide_physics::clearance_3d::Vec3::new(min_x, min_y, 0.0),
                    oxide_physics::clearance_3d::Vec3::new(max_x, max_y, height_mm),
                ),
                height_mm,
                mesh: None,
                bvh: None,
            });
        }

        let enclosure_max_h = self.rules.iter().find_map(|r| {
            if let crate::rules::DesignRule::ComponentClearance(c) = r {
                c.max_height.map(|h| h as f64 / 1000.0)
            } else {
                None
            }
        });

        let comp_violations = oxide_physics::clearance_3d::ClearanceEngine3d::check_clearances(
            &bodies,
            0.0,
            enclosure_max_h,
        );

        for cv in comp_violations {
            violations.push(RuleViolation::component_clearance_violation(
                &cv.item_a,
                &cv.item_b,
                crate::scope::RuleScope::Global,
                (cv.required_clearance_mm * 1000.0).round() as i64,
                (cv.actual_clearance_mm * 1000.0).round() as i64,
                cv.item_b == "Enclosure_Ceiling",
            ));
        }

        violations
    }

    /// Parse constraints from a TOML configuration string.
    pub fn from_toml_str(toml_content: &str) -> Result<Self, toml::de::Error> {
        let config: RuleConfigFile = toml::from_str(toml_content)?;
        Ok(Self {
            rules: config.rules,
            resolution_mode: config.resolution_mode,
        })
    }

    /// Serialize constraints to a formatted TOML string.
    pub fn to_toml_string(&self) -> Result<String, toml::ser::Error> {
        let config = RuleConfigFile {
            version: default_version(),
            profile_name: Some("Oxide-Rules-Export".to_string()),
            rules: self.rules.clone(),
            resolution_mode: self.resolution_mode,
        };
        toml::to_string_pretty(&config)
    }

    /// Load constraints from a `rules.toml` file on disk.
    pub fn from_file<P: AsRef<std::path::Path>>(
        path: P,
    ) -> Result<Self, Box<dyn std::error::Error + Send + Sync>> {
        let content = std::fs::read_to_string(path)?;
        let cm = Self::from_toml_str(&content)?;
        Ok(cm)
    }

    /// Save constraints to a `rules.toml` file on disk.
    pub fn save_to_file<P: AsRef<std::path::Path>>(
        &self,
        path: P,
    ) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        let content = self.to_toml_string()?;
        std::fs::write(path, content)?;
        Ok(())
    }
}

/// Top-level schema for `rules.toml` configuration files.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RuleConfigFile {
    #[serde(default = "default_version")]
    pub version: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub profile_name: Option<String>,
    pub rules: Vec<DesignRule>,
    /// D3 resolution mode; toml files written before D3 load as RuleSet.
    #[serde(default)]
    pub resolution_mode: ResolutionMode,
}

fn default_version() -> String {
    "1.0".to_string()
}
