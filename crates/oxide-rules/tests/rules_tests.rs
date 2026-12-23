use oxide_rules::{
    ClearanceRule, ConstraintManager, DesignRule, HighSpeedRule, RuleScope, RuleViolationType,
    WidthRule,
};

#[test]
fn test_trace_width_violation_0_10mm_violates_0_15mm_min_rule() {
    // 1. Setup constraint manager with standard 0.15mm (150 µm) minimum rule
    let cm = ConstraintManager::standard_default();

    // 2. Validate a valid 0.20mm (200 µm) trace -> PASS
    let valid_result = cm.validate_trace_width("NET_SIG1", None, None, 200);
    assert!(
        valid_result.is_ok(),
        "200µm trace should satisfy 150µm min rule"
    );

    // 3. Validate a 0.10mm (100 µm) trace -> FAIL with exact violation details
    let invalid_result = cm.validate_trace_width("NET_SIG1", None, None, 100);
    assert!(
        invalid_result.is_err(),
        "100µm trace must violate 150µm min rule"
    );

    let violation = invalid_result.unwrap_err();
    assert_eq!(violation.violation_type, RuleViolationType::WidthTooSmall);
    assert_eq!(violation.scope, RuleScope::Global);
    assert_eq!(violation.required_value, "0.150mm");
    assert_eq!(violation.actual_value, "0.100mm");
    assert!(
        violation.message.contains("trace width is 0.100mm (100µm)"),
        "Message should report actual measurement: {}",
        violation.message
    );
    assert!(
        violation.message.contains("minimum 0.150mm (150µm)"),
        "Message should report required measurement: {}",
        violation.message
    );
}

#[test]
fn test_hierarchical_net_class_override() {
    let mut cm = ConstraintManager::standard_default();

    // Add NetClass rule: "Power" nets require minimum 500 µm (0.5mm)
    cm.add_rule(DesignRule::Width(WidthRule::new(
        RuleScope::NetClass("Power".into()),
        500,
        750,
        3000,
    )));

    // A 300 µm trace on normal signal passes global 150 µm
    assert!(cm.validate_trace_width("SPI_CLK", None, None, 300).is_ok());

    // A 300 µm trace on a "Power" net class violates the 500 µm netclass rule
    let power_res = cm.validate_trace_width("+5V", Some("Power"), None, 300);
    assert!(power_res.is_err());
    let err = power_res.unwrap_err();
    assert_eq!(err.scope, RuleScope::NetClass("Power".into()));
    assert_eq!(err.required_value, "0.500mm");
}

#[test]
fn test_hierarchical_net_specific_override() {
    let mut cm = ConstraintManager::standard_default();

    // 1. NetClass "Power" -> min 500 µm
    cm.add_rule(DesignRule::Width(WidthRule::new(
        RuleScope::NetClass("Power".into()),
        500,
        750,
        3000,
    )));

    // 2. Net-specific override: "VBUS" -> min 1000 µm (1.0mm)
    cm.add_rule(DesignRule::Width(WidthRule::new(
        RuleScope::Net("VBUS".into()),
        1000,
        1500,
        4000,
    )));

    // 600 µm passes normal Power (500 µm min), but fails VBUS net-specific override (1000 µm min)
    let vbus_res = cm.validate_trace_width("VBUS", Some("Power"), None, 600);
    assert!(vbus_res.is_err());
    let err = vbus_res.unwrap_err();
    assert_eq!(err.scope, RuleScope::Net("VBUS".into()));
    assert_eq!(err.required_value, "1.000mm");
    assert_eq!(err.actual_value, "0.600mm");

    // 1200 µm passes VBUS
    assert!(
        cm.validate_trace_width("VBUS", Some("Power"), None, 1200)
            .is_ok()
    );
}

#[test]
fn test_clearance_matrix_evaluation() {
    let mut cm = ConstraintManager::standard_default();

    // High-Voltage NetClass (e.g. 230V Mains) requires 2.0mm (2000 µm) clearance to everything
    cm.add_rule(DesignRule::Clearance(ClearanceRule::new(
        RuleScope::NetClass("HV_Mains".into()),
        2000,
    )));

    // Normal signal to signal at 200 µm distance -> PASS (> 150 µm global)
    assert!(
        cm.validate_clearance("SIG_A", None, "SIG_B", None, None, 200)
            .is_ok()
    );

    // Normal signal to signal at 100 µm distance -> FAIL (< 150 µm global)
    assert!(
        cm.validate_clearance("SIG_A", None, "SIG_B", None, None, 100)
            .is_err()
    );

    // HV net to GND at 1000 µm (1.0mm) -> FAIL (< 2000 µm HV rule)
    let hv_res = cm.validate_clearance("MAINS_L", Some("HV_Mains"), "GND", None, None, 1000);
    assert!(hv_res.is_err());
    let err = hv_res.unwrap_err();
    assert_eq!(err.scope, RuleScope::NetClass("HV_Mains".into()));
    assert_eq!(err.required_value, "2.000mm");
    assert_eq!(err.actual_value, "1.000mm");
}

#[test]
fn test_high_speed_differential_rule_lookup() {
    let mut cm = ConstraintManager::new();
    cm.add_rule(DesignRule::HighSpeed(HighSpeedRule::new_diff_pair(
        "USB90", 90.0,
    )));

    let rule = cm
        .resolve_high_speed_rule("USB90")
        .expect("USB90 rule should exist");
    assert_eq!(rule.impedance_target, 90.0);
    assert_eq!(rule.length_tolerance, 50); // 50 µm
}

#[test]
fn test_toml_schema_deserialization_and_evaluation() {
    let toml_doc = r#"
version = "1.0"
profile_name = "IPC-2221-Class2-4Layer-Standard"

[[rules]]
rule_type = "clearance"
scope = { type = "global" }
min_distance = 150
object_types = ["track", "via", "pad", "polygon"]

[[rules]]
rule_type = "clearance"
scope = { type = "net_class", name = "POWER_48V" }
min_distance = 800
object_types = ["track", "via", "pad", "polygon", "hole"]

[[rules]]
rule_type = "width"
scope = { type = "global" }
min_width = 150
preferred_width = 200
max_width = 500

[[rules]]
rule_type = "width"
scope = { type = "net_class", name = "POWER_RAILS" }
min_width = 500
preferred_width = 1000
max_width = 3000

[[rules]]
rule_type = "high_speed"
net_class = "DIFF_USB2_90R"
impedance_target = 90.0
length_tolerance = 50
max_uncoupled_length = 500

[[rules]]
rule_type = "via_style"
scope = { type = "global" }
min_drill = 300
min_diameter = 600
preferred_drill = 300
preferred_diameter = 600

[[rules]]
rule_type = "polygon_connect"
scope = { type = "global" }
direct_connect = false
spoke_count = 4
min_spoke_width = 250
air_gap = 200
"#;

    let cm = ConstraintManager::from_toml_str(toml_doc).expect("Failed to parse TOML");
    assert_eq!(cm.rules.len(), 7);

    // Test clearance validation
    assert!(
        cm.validate_clearance("SIG1", None, "SIG2", None, None, 180)
            .is_ok()
    );
    assert!(
        cm.validate_clearance("SIG1", None, "SIG2", None, None, 120)
            .is_err()
    );
    assert!(
        cm.validate_clearance("V_IN", Some("POWER_48V"), "GND", None, None, 500)
            .is_err()
    );
    assert!(
        cm.validate_clearance("V_IN", Some("POWER_48V"), "GND", None, None, 900)
            .is_ok()
    );

    // Test width validation
    assert!(cm.validate_trace_width("SIG1", None, None, 200).is_ok());
    assert!(
        cm.validate_trace_width("+12V", Some("POWER_RAILS"), None, 400)
            .is_err()
    );
    assert!(
        cm.validate_trace_width("+12V", Some("POWER_RAILS"), None, 600)
            .is_ok()
    );

    // Test high speed rule resolution
    let hs = cm
        .resolve_high_speed_rule("DIFF_USB2_90R")
        .expect("DIFF_USB2_90R rule should exist");
    assert_eq!(hs.impedance_target, 90.0);

    // Test via style and polygon connect resolution
    let via = cm
        .resolve_via_style_rule("NET1", None, None)
        .expect("Via rule should exist");
    assert_eq!(via.min_drill, 300);

    let poly = cm
        .resolve_polygon_connect_rule("GND", None, None)
        .expect("Poly connect rule should exist");
    assert_eq!(poly.spoke_count, 4);
}

#[test]
fn test_toml_roundtrip_serialization() {
    let cm = ConstraintManager::standard_default();
    let toml_str = cm.to_toml_string().expect("Failed to serialize to TOML");
    assert!(toml_str.contains("rule_type = \"width\""));
    assert!(toml_str.contains("rule_type = \"clearance\""));
    assert!(toml_str.contains("rule_type = \"via_style\""));
    assert!(toml_str.contains("rule_type = \"solder_mask\""));
    assert!(toml_str.contains("rule_type = \"silkscreen\""));
    assert!(toml_str.contains("rule_type = \"net_antenna\""));

    let deserialized =
        ConstraintManager::from_toml_str(&toml_str).expect("Failed to deserialize from TOML");
    assert_eq!(deserialized.rules.len(), cm.rules.len());
}

#[test]
fn test_solder_mask_sliver_validation() {
    let cm = ConstraintManager::standard_default();

    // 120µm bridge passes 100µm standard min sliver
    assert!(
        cm.validate_solder_mask_sliver("PAD_U1_1_TO_2", "NET1", None, None, 120)
            .is_ok()
    );

    // 80µm bridge fails 100µm min sliver
    let err = cm
        .validate_solder_mask_sliver("PAD_U1_1_TO_2", "NET1", None, None, 80)
        .unwrap_err();
    assert_eq!(
        err.violation_type,
        RuleViolationType::SolderMaskSliverTooSmall
    );
    assert_eq!(err.required_value, "0.100mm");
    assert_eq!(err.actual_value, "0.080mm");
}

#[test]
fn test_silkscreen_clearance_validation() {
    let cm = ConstraintManager::standard_default();

    // 200µm distance to solder mask opening passes 150µm standard min
    assert!(
        cm.validate_silkscreen_clearance("SILK_TEXT_R1", "PAD_R1_1", "NET_R1", None, None, 200)
            .is_ok()
    );

    // 100µm distance fails
    let err = cm
        .validate_silkscreen_clearance("SILK_TEXT_R1", "PAD_R1_1", "NET_R1", None, None, 100)
        .unwrap_err();
    assert_eq!(
        err.violation_type,
        RuleViolationType::SilkscreenClearanceViolation
    );
    assert_eq!(err.required_value, "0.150mm");
    assert_eq!(err.actual_value, "0.100mm");
}

#[test]
fn test_net_antenna_and_return_path_validation() {
    let mut cm = ConstraintManager::standard_default();
    cm.add_rule(DesignRule::ReturnPath(oxide_rules::ReturnPathRule {
        net_class: "PCIE_GEN4".to_string(),
        max_plane_distance_microns: 150,
        forbid_split_crossing: true,
    }));

    // Net antenna: 0 stub allowed by standard default, 50µm stub fails
    let antenna_err = cm
        .validate_antenna_length("NET_CLK", None, None, 50)
        .unwrap_err();
    assert_eq!(
        antenna_err.violation_type,
        RuleViolationType::NetAntennaExceeded
    );

    // Return path: crossing plane split fails
    let rp_err = cm
        .validate_return_path(
            "PCIE_TX0_P",
            "PCIE_GEN4",
            "GND_SPLIT",
            true,
            Some((12.5, 45.0)),
        )
        .unwrap_err();
    assert_eq!(
        rp_err.violation_type,
        RuleViolationType::ReturnPathSplitCrossing
    );
    assert_eq!(rp_err.location, Some((12.5, 45.0)));
}

#[test]
fn test_component_clearance_and_routing_layer_and_phase_skew_validation() {
    let mut cm = ConstraintManager::standard_default();

    // 1. Component clearance rule (500µm horizontal, 1000µm vertical)
    cm.add_rule(DesignRule::ComponentClearance(
        oxide_rules::ComponentClearanceRule {
            scope: RuleScope::Global,
            min_horizontal_clearance: 500,
            min_vertical_clearance: 1000,
            min_height: None,
            max_height: None,
        },
    ));

    // 2. Routing layer rule for RF class (only Inner1 allowed)
    cm.add_rule(DesignRule::RoutingLayer(oxide_rules::RoutingLayerRule {
        scope: RuleScope::NetClass("RF_50R".into()),
        permitted_layers: vec!["Inner1".to_string()],
        topology: "shortest".to_string(),
    }));

    // 3. Diff pair phase skew rule (25µm intra-pair, 100µm inter-pair)
    cm.add_rule(DesignRule::DiffPairPhase(oxide_rules::DiffPairPhaseRule {
        net_class: "DDR4_DQ".to_string(),
        max_intra_pair_skew: 25,
        max_inter_pair_skew: 100,
    }));

    // Horizontal component clearance: 300µm fails 500µm
    let comp_err = cm
        .validate_component_clearance("U1", "C1", None, 300, false)
        .unwrap_err();
    assert_eq!(
        comp_err.violation_type,
        RuleViolationType::ComponentClearanceViolation
    );

    // Routing layer: routing RF trace on TopLayer fails (only Inner1 permitted)
    let layer_err = cm
        .validate_routing_layer("RF_ANT", Some("RF_50R"), None, "TopLayer")
        .unwrap_err();
    assert_eq!(
        layer_err.violation_type,
        RuleViolationType::UnpermittedRoutingLayer
    );

    // Diff pair phase: 40µm intra-pair skew fails 25µm max tolerance
    let phase_err = cm
        .validate_diff_pair_phase("DDR4_DQ", "DDR4_DQS0", 40, true)
        .unwrap_err();
    assert_eq!(
        phase_err.violation_type,
        RuleViolationType::PhaseSkewViolation
    );
}

#[test]
fn test_advanced_industrial_drc_rules() {
    let mut cm = ConstraintManager::standard_default();

    // 1. Annular Ring rule: minimum 150µm
    cm.add_rule(DesignRule::AnnularRing(oxide_rules::AnnularRingRule {
        scope: RuleScope::Global,
        min_annular_ring: 150,
    }));

    // Pad 600µm with 400µm drill -> annular ring = (600 - 400)/2 = 100µm < 150µm (FAIL)
    let ar_err = cm
        .validate_annular_ring("VIA_NET1", "NET1", None, None, 600, 400)
        .unwrap_err();
    assert_eq!(
        ar_err.violation_type,
        RuleViolationType::AnnularRingTooSmall
    );

    // Pad 700µm with 300µm drill -> annular ring = (700 - 300)/2 = 200µm >= 150µm (PASS)
    assert!(
        cm.validate_annular_ring("VIA_NET2", "NET2", None, None, 700, 300)
            .is_ok()
    );

    // 2. High-Voltage Creepage: 230V mains requires 2500µm (2.5mm)
    cm.add_rule(DesignRule::CreepageClearance(
        oxide_rules::CreepageClearanceRule {
            scope: RuleScope::NetClass("HV_MAINS".into()),
            working_voltage_v: 230.0,
            min_clearance_microns: 2000,
            min_creepage_microns: 2500,
        },
    ));

    // 1800µm distance fails 2500µm creepage
    let creep_err = cm
        .validate_creepage("MAINS_L", Some("HV_MAINS"), "GND", None, None, 1800)
        .unwrap_err();
    assert_eq!(
        creep_err.violation_type,
        RuleViolationType::CreepageViolation
    );

    // 3. Hole-to-Hole spacing: minimum 300µm edge-to-edge
    cm.add_rule(DesignRule::HoleToHole(oxide_rules::HoleToHoleRule {
        scope: RuleScope::Global,
        min_hole_spacing: 300,
    }));

    // 200µm edge distance fails 300µm requirement
    let hole_err = cm
        .validate_hole_to_hole("HOLE_1", "GND", "HOLE_2", "GND", None, 200)
        .unwrap_err();
    assert_eq!(
        hole_err.violation_type,
        RuleViolationType::HoleToHoleTooSmall
    );

    // 4. Room Containment: U1_CH1 must be in Room_CH1
    cm.add_rule(DesignRule::RoomPlacement(oxide_rules::RoomPlacementRule {
        room_name: "Room_CH1".into(),
        component_designators: vec!["U1_CH1".into(), "R1_CH1".into()],
    }));

    // Placing U1_CH1 in Room_CH2 or None fails
    let room_err = cm
        .validate_room_containment("U1_CH1", Some("Room_CH2"))
        .unwrap_err();
    assert_eq!(
        room_err.violation_type,
        RuleViolationType::RoomPlacementViolation
    );

    // Correct placement passes
    assert!(
        cm.validate_room_containment("U1_CH1", Some("Room_CH1"))
            .is_ok()
    );
}

#[test]
fn test_batch_drc_evaluation() {
    let cm = ConstraintManager::standard_default();
    let mut board = oxide_types::pcb::PcbBoard::default();

    // Add a narrow trace that violates min 0.15mm (150µm) rule
    board.segments.push(oxide_types::pcb::Segment {
        uuid: uuid::Uuid::new_v4(),
        start: oxide_types::pcb::Point::new(0.0, 0.0),
        end: oxide_types::pcb::Point::new(10.0, 0.0),
        width: 0.10, // 100µm < 150µm
        layer: "Top Layer".into(),
        net: 1,
    });

    // Add 2 vias that violate hole-to-hole spacing (0.3mm drill, placed 0.4mm apart -> edge dist = 0.1mm = 100µm < 254µm)
    board.vias.push(oxide_types::pcb::Via {
        uuid: uuid::Uuid::new_v4(),
        position: oxide_types::pcb::Point::new(20.0, 20.0),
        diameter: 0.6,
        drill: 0.3,
        layers: vec!["Top Layer".into(), "Bottom Layer".into()],
        net: 1,
        via_type: oxide_types::pcb::ViaType::Through,
        via_span: None,
        back_drill_depth_um: None,
    });
    board.vias.push(oxide_types::pcb::Via {
        uuid: uuid::Uuid::new_v4(),
        position: oxide_types::pcb::Point::new(20.4, 20.0),
        diameter: 0.6,
        drill: 0.3,
        layers: vec!["Top Layer".into(), "Bottom Layer".into()],
        net: 2,
        via_type: oxide_types::pcb::ViaType::Through,
        via_span: None,
        back_drill_depth_um: None,
    });

    let violations = cm.run_drc(&board);
    assert!(
        !violations.is_empty(),
        "DRC must detect violations on board"
    );
    assert!(
        violations
            .iter()
            .any(|v| v.violation_type == RuleViolationType::WidthTooSmall),
        "Must flag trace width violation"
    );
}

#[test]
fn test_drc_reports_real_net_names_not_generic_fallbacks() {
    let cm = ConstraintManager::standard_default();
    let mut board = oxide_types::pcb::PcbBoard {
        nets: vec![oxide_types::pcb::NetDef {
            number: 42,
            name: "DDR5_CLK_P".to_string(),
        }],
        ..Default::default()
    };

    // Narrow trace violating 150µm min rule on net 42
    board.segments.push(oxide_types::pcb::Segment {
        uuid: uuid::Uuid::new_v4(),
        start: oxide_types::pcb::Point::new(0.0, 0.0),
        end: oxide_types::pcb::Point::new(10.0, 0.0),
        width: 0.10, // 100µm < 150µm
        layer: "Top Layer".into(),
        net: 42,
    });

    let violations = cm.run_drc(&board);
    let width_violation = violations
        .iter()
        .find(|v| v.violation_type == RuleViolationType::WidthTooSmall)
        .expect("must flag trace width violation");

    assert!(
        width_violation.message.contains("net 'DDR5_CLK_P'"),
        "DRC must report real net name 'DDR5_CLK_P' in message: {}",
        width_violation.message
    );
    assert_eq!(
        width_violation.object_ids,
        vec!["DDR5_CLK_P".to_string()],
        "DRC object_ids must contain 'DDR5_CLK_P', not 'NET_42'"
    );
}

#[test]
fn test_acid_trap_and_copper_sliver_validation() {
    use oxide_rules::{AcidTrapRule, CopperSliverRule};

    let mut cm = ConstraintManager::standard_default();
    // Enforce 45.0° min acute corner angle globally
    cm.add_rule(DesignRule::AcidTrap(AcidTrapRule::new(
        RuleScope::Global,
        45.0,
    )));
    // Enforce 100 µm min copper sliver width globally
    cm.add_rule(DesignRule::CopperSliver(CopperSliverRule::new(
        RuleScope::Global,
        100,
    )));

    // 1. Acid Trap checks:
    // 90.0° corner passes
    assert!(
        cm.validate_acid_trap(
            "SIG",
            None,
            None,
            90.0,
            None,
            vec!["T1".into(), "T2".into()]
        )
        .is_ok()
    );
    // 45.0° corner passes
    assert!(
        cm.validate_acid_trap(
            "SIG",
            None,
            None,
            45.0,
            None,
            vec!["T1".into(), "T2".into()]
        )
        .is_ok()
    );
    // 30.0° corner violates acute angle constraint
    let acid_err = cm.validate_acid_trap(
        "SIG",
        None,
        None,
        30.0,
        Some((10.0, 20.0)),
        vec!["T1".into(), "T2".into()],
    );
    assert!(acid_err.is_err());
    let viol = acid_err.unwrap_err();
    assert_eq!(viol.violation_type, RuleViolationType::AcidTrapViolation);
    assert_eq!(viol.required_value, "45.0°");
    assert_eq!(viol.actual_value, "30.0°");

    // 2. Copper Sliver checks:
    // 150 µm copper width passes
    assert!(
        cm.validate_copper_sliver("GND", None, None, 150, None, vec!["Poly1".into()])
            .is_ok()
    );
    // 50 µm copper sliver violates 100 µm minimum
    let sliver_err = cm.validate_copper_sliver(
        "GND",
        None,
        None,
        50,
        Some((5.0, 15.0)),
        vec!["Poly1".into()],
    );
    assert!(sliver_err.is_err());
    let viol2 = sliver_err.unwrap_err();
    assert_eq!(
        viol2.violation_type,
        RuleViolationType::CopperSliverViolation
    );
    assert_eq!(viol2.required_value, "0.100mm");
    assert_eq!(viol2.actual_value, "0.050mm");
}

#[test]
fn test_drc_3d_component_and_enclosure_clearance() {
    let mut cm = ConstraintManager::default();
    cm.add_rule(DesignRule::ComponentClearance(
        oxide_rules::rules::ComponentClearanceRule {
            scope: oxide_rules::scope::RuleScope::Global,
            min_horizontal_clearance: 500, // 0.5mm
            min_vertical_clearance: 500,
            min_height: None,
            max_height: Some(3000), // 3.0mm max enclosure ceiling
        },
    ));

    let mut board = oxide_types::pcb::PcbBoard::default();
    board.footprints.push(oxide_types::pcb::Footprint {
        uuid: uuid::Uuid::new_v4(),
        reference: "U1".into(),
        value: "MCU".into(),
        footprint_id: "QFN-32".into(),
        position: oxide_types::pcb::Point::new(10.0, 10.0),
        rotation: 0.0,
        layer: "Top Layer".into(),
        locked: false,
        pads: vec![],
        graphics: vec![],
        properties: vec![oxide_types::property::PcbProperty {
            key: "height".into(),
            value: "4.5".into(), // Exceeds 3.0mm enclosure ceiling!
            ..Default::default()
        }],
        bodies: Vec::new(),
        cavity: None,
    });
    board.footprints.push(oxide_types::pcb::Footprint {
        uuid: uuid::Uuid::new_v4(),
        reference: "C1".into(),
        value: "100nF".into(),
        footprint_id: "0402".into(),
        position: oxide_types::pcb::Point::new(10.2, 10.0), // Collides with U1!
        rotation: 0.0,
        layer: "Top Layer".into(),
        locked: false,
        pads: vec![],
        graphics: vec![],
        properties: vec![],
        bodies: Vec::new(),
        cavity: None,
    });

    let violations = cm.run_drc(&board);
    assert!(!violations.is_empty());
    assert!(
        violations
            .iter()
            .any(|v| v.violation_type == RuleViolationType::ComponentClearanceViolation),
        "Must flag 3D component clearance / collision violation"
    );
}

#[test]
fn test_d9_net_tie_exempts_tied_nets_from_clearance_violations() {
    let cm = ConstraintManager::standard_default();
    let mut board = oxide_types::pcb::PcbBoard {
        nets: vec![
            oxide_types::pcb::NetDef {
                number: 1,
                name: "AGND".into(),
            },
            oxide_types::pcb::NetDef {
                number: 2,
                name: "DGND".into(),
            },
        ],
        ..Default::default()
    };

    // Two segments very close (0.05mm apart < 0.254mm default clearance rule)
    board.segments.push(oxide_types::pcb::Segment {
        uuid: uuid::Uuid::new_v4(),
        start: oxide_types::pcb::Point::new(10.0, 10.0),
        end: oxide_types::pcb::Point::new(20.0, 10.0),
        width: 0.25,
        layer: "Top Layer".into(),
        net: 1, // AGND
    });
    board.segments.push(oxide_types::pcb::Segment {
        uuid: uuid::Uuid::new_v4(),
        start: oxide_types::pcb::Point::new(10.0, 10.05),
        end: oxide_types::pcb::Point::new(20.0, 10.05),
        width: 0.25,
        layer: "Top Layer".into(),
        net: 2, // DGND
    });

    // Without Net-Tie: must report a clearance violation between AGND and DGND
    let violations = cm.run_drc(&board);
    assert_eq!(
        violations.len(),
        1,
        "Without Net-Tie, close tracks of different nets must fail DRC"
    );
    assert_eq!(
        violations[0].violation_type,
        RuleViolationType::ClearanceViolation
    );

    // Now add a Net-Tie component NT1 tying AGND and DGND together at a star ground point
    board.footprints.push(oxide_types::pcb::Footprint {
        uuid: uuid::Uuid::new_v4(),
        reference: "NT1".into(),
        value: "NetTie_SMD".into(),
        footprint_id: "NetTie-2_SMD_Pad0.5mm".into(),
        position: oxide_types::pcb::Point::new(15.0, 10.0),
        rotation: 0.0,
        layer: "Top Layer".into(),
        locked: false,
        pads: vec![
            oxide_types::pcb::Pad {
                uuid: uuid::Uuid::new_v4(),
                number: "1".into(),
                position: oxide_types::pcb::Point::new(-0.25, 0.0),
                size: oxide_types::pcb::Point::new(0.5, 0.5),
                pad_type: oxide_types::pcb::PadType::Smd,
                shape: oxide_types::pcb::PadShape::Rect,
                drill: None,
                layers: vec!["Top Layer".into()],
                net: Some(oxide_types::pcb::PadNet {
                    number: 1,
                    name: "AGND".into(),
                }),
                roundrect_ratio: 0.0,
                testpoint: oxide_types::pcb::TestpointKind::None,
            },
            oxide_types::pcb::Pad {
                uuid: uuid::Uuid::new_v4(),
                number: "2".into(),
                position: oxide_types::pcb::Point::new(0.25, 0.0),
                size: oxide_types::pcb::Point::new(0.5, 0.5),
                pad_type: oxide_types::pcb::PadType::Smd,
                shape: oxide_types::pcb::PadShape::Rect,
                drill: None,
                layers: vec!["Top Layer".into()],
                net: Some(oxide_types::pcb::PadNet {
                    number: 2,
                    name: "DGND".into(),
                }),
                roundrect_ratio: 0.0,
                testpoint: oxide_types::pcb::TestpointKind::None,
            },
        ],
        graphics: vec![],
        properties: vec![],
        bodies: Vec::new(),
        cavity: None,
    });

    // With Net-Tie: must be exempted! Zero violations
    let violations_with_tie = cm.run_drc(&board);
    assert!(
        violations_with_tie.is_empty(),
        "Net-Tie NT1 must exempt AGND and DGND from clearance violations, got: {violations_with_tie:?}"
    );
}

#[test]
fn test_hdi_via_style_and_aspect_ratio_rules() {
    use oxide_rules::ViaStyleRule;
    use oxide_types::pcb::{PcbBoard, Via, ViaType};
    use uuid::Uuid;

    let mut cm = ConstraintManager::new();
    // HDI rules: min drill 150µm, min diameter 350µm
    cm.add_rule(DesignRule::ViaStyle(ViaStyleRule {
        scope: RuleScope::Global,
        min_drill: 150,
        min_diameter: 350,
        preferred_drill: 200,
        preferred_diameter: 450,
    }));

    let mut board = PcbBoard::default();
    // Sub-standard microvia: 100µm drill, 250µm pad -> violates HDI rules
    board.vias.push(Via {
        uuid: Uuid::new_v4(),
        position: oxide_types::pcb::Point::new(10.0, 10.0),
        diameter: 0.25,
        drill: 0.10,
        layers: vec!["Top Layer".into(), "In1.GND".into()],
        net: 1,
        via_type: ViaType::Micro,
        via_span: None,
        back_drill_depth_um: None,
    });

    let violations = cm.run_drc(&board);
    assert!(
        violations
            .iter()
            .any(|v| v.violation_type == RuleViolationType::ViaDrillTooSmall),
        "Must flag ViaDrillTooSmall for 0.10mm drill with 0.15mm min rule"
    );
    assert!(
        violations
            .iter()
            .any(|v| v.violation_type == RuleViolationType::ViaDiameterTooSmall),
        "Must flag ViaDiameterTooSmall for 0.25mm diameter with 0.35mm min rule"
    );
}

#[test]
fn test_incremental_dirty_region_drc_equivalence_and_speed() {
    use oxide_rules::{DrcAabb, IncrementalDrcEngine};
    use oxide_types::pcb::{PcbBoard, Point, Segment};
    use std::time::Instant;
    use uuid::Uuid;

    let cm = ConstraintManager::standard_default();
    let mut board = PcbBoard::default();

    // Generate 100 parallel traces spaced 0.30mm apart (clearance-clean)
    for i in 0..100 {
        let y = 10.0 + i as f64 * 0.30;
        board.segments.push(Segment {
            uuid: Uuid::new_v4(),
            start: Point::new(10.0, y),
            end: Point::new(40.0, y),
            width: 0.15,
            layer: "Top Layer".into(),
            net: (i + 1) as u32,
        });
    }

    // Build spatial R-Tree
    let engine = IncrementalDrcEngine::build(&board);

    // Initial board must have zero violations
    let dirty_all = DrcAabb::new(0, 0, 100_000, 100_000);
    let initial_violations = engine.check_dirty_region(&cm, &board, &dirty_all, 500);
    assert!(
        initial_violations.is_empty(),
        "Initial board must have 0 violations"
    );

    // Introduce an edit on segment 50 that causes a clearance violation (shift segment 50 towards 49)
    let bad_seg_idx = 50;
    let target_y = 10.0 + 49.0 * 0.30 + 0.05; // 50µm distance from net 49 (violates 150µm min rule)
    board.segments[bad_seg_idx].start.y = target_y;
    board.segments[bad_seg_idx].end.y = target_y;

    // Incremental DRC over just the dirty bounding box of the edited segment + 500µm halo
    let edited_seg = &board.segments[bad_seg_idx];
    let dirty_edit = DrcAabb::from_mm_points(edited_seg.start, edited_seg.end, 0.50);

    let t0 = Instant::now();
    let re_engine = IncrementalDrcEngine::build(&board);
    let delta_violations = re_engine.check_dirty_region(&cm, &board, &dirty_edit, 500);
    let incremental_elapsed = t0.elapsed();

    assert_eq!(
        delta_violations.len(),
        1,
        "Incremental DRC must catch exactly the clearance violation on the edited segment"
    );
    assert_eq!(
        delta_violations[0].violation_type,
        RuleViolationType::ClearanceViolation
    );
    assert!(
        incremental_elapsed.as_millis() < 5,
        "Incremental DRC must complete in sub-5ms (took {:?})",
        incremental_elapsed
    );
}

#[test]
fn test_rayon_parallel_drc_equivalence_and_speedup() {
    use oxide_rules::ConstraintManager;
    use oxide_types::pcb::{PcbBoard, Point, Segment, Via};
    use std::time::Instant;
    use uuid::Uuid;

    let cm = ConstraintManager::standard_default();
    let mut board = PcbBoard::default();

    // Create a dense board with 500 segments and 100 vias
    for i in 0..500 {
        let y = (i as f64) * 0.40;
        let width = if i % 7 == 0 { 0.10 } else { 0.20 }; // Intentional width violations on i % 7 == 0
        board.segments.push(Segment {
            uuid: Uuid::new_v4(),
            start: Point::new(5.0, y),
            end: Point::new(45.0, y),
            width,
            layer: "Top Layer".into(),
            net: (i + 1) as u32,
        });
    }

    for i in 0..100 {
        let x = 10.0 + (i as f64) * 0.8;
        let y = 10.0 + ((i % 10) as f64) * 5.0;
        board.vias.push(Via {
            uuid: Uuid::new_v4(),
            position: Point::new(x, y),
            drill: 0.20,
            diameter: 0.45,
            net: (i + 501) as u32,
            layers: vec!["Top Layer".into(), "Bottom Layer".into()],
            via_type: oxide_types::pcb::ViaType::Through,
            via_span: None,
            back_drill_depth_um: None,
        });
    }

    // 1. Run sequential DRC
    let t_seq = Instant::now();
    let violations_seq = cm.run_drc(&board);
    let seq_duration = t_seq.elapsed();

    // 2. Run Rayon-parallel DRC
    let t_par = Instant::now();
    let violations_par = cm.run_drc_parallel(&board);
    let par_duration = t_par.elapsed();

    // 3. Equivalence assertion: count and violation types must match exactly
    assert_eq!(
        violations_seq.len(),
        violations_par.len(),
        "Sequential ({}) and Parallel ({}) DRC violation counts must match",
        violations_seq.len(),
        violations_par.len()
    );

    let count_type = |list: &[oxide_rules::RuleViolation], vt: RuleViolationType| {
        list.iter().filter(|v| v.violation_type == vt).count()
    };

    assert_eq!(
        count_type(&violations_seq, RuleViolationType::WidthTooSmall),
        count_type(&violations_par, RuleViolationType::WidthTooSmall),
        "Width violation count must match"
    );

    println!(
        "Dense board DRC benchmark: Sequential = {:?}, Rayon-Parallel = {:?} (Speedup: {:.2}x)",
        seq_duration,
        par_duration,
        seq_duration.as_secs_f64() / par_duration.as_secs_f64().max(0.0001)
    );
}

#[test]
fn test_incremental_vs_full_drc_randomized_property_equivalence() {
    use oxide_rules::{ConstraintManager, DrcAabb, IncrementalDrcEngine};
    use oxide_types::pcb::{PcbBoard, Point, Segment, Via};
    use uuid::Uuid;

    let cm = ConstraintManager::standard_default();
    let mut board = PcbBoard::default();

    // Deterministic LCG pseudo-random generator
    let mut rng_state: u64 = 0xDEADBEEFCAFEBABE;
    let mut next_rand = || -> f64 {
        rng_state = rng_state
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        ((rng_state >> 33) as f64) / ((1u64 << 31) as f64)
    };

    // Baseline grid of 60 segments
    for i in 0..60 {
        let y = 5.0 + (i as f64) * 0.50;
        board.segments.push(Segment {
            uuid: Uuid::new_v4(),
            start: Point::new(10.0, y),
            end: Point::new(50.0, y),
            width: 0.20,
            layer: "Top Layer".into(),
            net: (i + 1) as u32,
        });
    }

    // 20 vias (clean: 0.35mm drill, 0.70mm diameter)
    for i in 0..20 {
        board.vias.push(Via {
            uuid: Uuid::new_v4(),
            position: Point::new(15.0 + (i as f64) * 1.5, 2.0),
            drill: 0.35,
            diameter: 0.70,
            net: (i + 100) as u32,
            layers: vec!["Top Layer".into(), "Bottom Layer".into()],
            via_type: oxide_types::pcb::ViaType::Through,
            via_span: None,
            back_drill_depth_um: None,
        });
    }

    // Run 25 randomized edit mutations
    for iteration in 0..25 {
        let target_seg_idx = (next_rand() * 59.0).floor() as usize;
        let original_y = board.segments[target_seg_idx].start.y;
        let original_width = board.segments[target_seg_idx].width;

        // Mutation: either shift Y into collision with adjacent trace or alter width
        let mut_type = (next_rand() * 2.0).floor() as usize;
        let (dirty_aabb, target_net) = match mut_type {
            0 => {
                // Collide with adjacent trace
                let neighbor_y = if target_seg_idx > 0 {
                    board.segments[target_seg_idx - 1].start.y
                } else {
                    board.segments[target_seg_idx + 1].start.y
                };
                let new_y = neighbor_y + 0.05; // 50µm distance < 150µm min clearance
                board.segments[target_seg_idx].start.y = new_y;
                board.segments[target_seg_idx].end.y = new_y;
                let seg = &board.segments[target_seg_idx];
                (DrcAabb::from_mm_points(seg.start, seg.end, 0.50), seg.net)
            }
            _ => {
                // Violate width
                board.segments[target_seg_idx].width = 0.08; // 80µm < 150µm
                let seg = &board.segments[target_seg_idx];
                (DrcAabb::from_mm_points(seg.start, seg.end, 0.50), seg.net)
            }
        };

        // Incremental DRC
        let engine = IncrementalDrcEngine::build(&board);
        let inc_violations = engine.check_dirty_region(&cm, &board, &dirty_aabb, 500);

        // Full Board DRC
        let full_violations = cm.run_drc_parallel(&board);

        // Every violation touching the target mutated entity in full DRC MUST be in incremental DRC
        let net_marker = format!("'NET_{target_net}'");
        let obj_marker = format!("NET_{target_net}");
        let full_target_violations: Vec<_> = full_violations
            .iter()
            .filter(|v| {
                v.message.contains(&net_marker) || v.object_ids.iter().any(|id| id == &obj_marker)
            })
            .collect();

        for fv in &full_target_violations {
            let matched = inc_violations
                .iter()
                .any(|iv| iv.violation_type == fv.violation_type);
            assert!(
                matched,
                "Iteration {iteration}: Full DRC violation {:?} on net {} must be caught by Incremental DRC",
                fv, target_net
            );
        }

        // Revert mutation for next round
        board.segments[target_seg_idx].start.y = original_y;
        board.segments[target_seg_idx].end.y = original_y;
        board.segments[target_seg_idx].width = original_width;
    }
}

/// P20 judge — via-in-pad / VIPPO: the `ViaInPadRule` policy decides
/// whether a via whose centre falls inside a footprint pad is allowed
/// (default), must be a filled VIPPO microvia (`RequireFilled`, the HDI
/// preset), or refused outright (`Refuse`). A via outside every pad is
/// never flagged. Geometry floor: axis-aligned pad bbox (pad rotation
/// ignored — documented).
#[test]
fn test_via_in_pad_vippo_policy() {
    use oxide_rules::{ViaInPadPolicy, ViaInPadRule};
    use oxide_types::Uuid;
    use oxide_types::pcb::{Footprint, Pad, PadShape, PadType, PcbBoard, Point, Via, ViaType};

    // Board with one via INSIDE pad 1 (10,10 ± 1×1 mm) and one via
    // OUTSIDE every pad (50,50).
    let board_with = |via_type: ViaType| {
        let mut board = PcbBoard::default();
        board.footprints.push(Footprint {
            uuid: Uuid::new_v4(),
            reference: "U1".to_string(),
            value: String::new(),
            footprint_id: "QFP-test".to_string(),
            position: Point::new(10.0, 10.0),
            rotation: 0.0,
            layer: "Top Layer".to_string(),
            locked: false,
            pads: vec![Pad {
                uuid: Uuid::new_v4(),
                number: "1".to_string(),
                pad_type: PadType::Smd,
                shape: PadShape::Rect,
                position: Point::new(10.0, 10.0),
                size: Point::new(2.0, 2.0),
                drill: None,
                layers: vec!["Top Layer".to_string()],
                net: None,
                roundrect_ratio: 0.0,
                testpoint: oxide_types::pcb::TestpointKind::None,
            }],
            graphics: Vec::new(),
            properties: Vec::new(),
            bodies: Vec::new(),
            cavity: None,
        });
        for (x, y) in [(10.0, 10.0), (50.0, 50.0)] {
            board.vias.push(Via {
                uuid: Uuid::new_v4(),
                position: Point::new(x, y),
                diameter: 0.6,
                drill: 0.3,
                layers: vec!["Top Layer".to_string(), "Bottom Layer".to_string()],
                net: 0,
                via_type,
                via_span: None,
                back_drill_depth_um: None,
            });
        }
        board
    };

    let count_vippo = |cm: &ConstraintManager, board: &PcbBoard| {
        cm.run_drc(board)
            .iter()
            .filter(|v| v.violation_type == RuleViolationType::ViaInPadViolation)
            .count()
    };

    // 1. Default (standard_default) policy is Allowed: through vias
    //    inside pads pass — the permissive pre-P20 behaviour.
    let cm = ConstraintManager::standard_default();
    assert_eq!(
        count_vippo(&cm, &board_with(ViaType::Through)),
        0,
        "Allowed policy must not flag via-in-pad"
    );

    // 2. HDI preset (RequireFilled): a Through via inside the pad is
    //    flagged (exactly one — the outside-pad via never is); the
    //    filled VIPPO microvia passes.
    let cm = ConstraintManager::hdi_advanced_default();
    assert_eq!(
        count_vippo(&cm, &board_with(ViaType::Through)),
        1,
        "RequireFilled must flag the through via inside the pad (and only it)"
    );
    assert_eq!(
        count_vippo(&cm, &board_with(ViaType::Micro)),
        0,
        "filled VIPPO (Micro) via must pass RequireFilled"
    );

    // 3. Refuse: any via inside a pad is flagged, any type.
    let mut cm = ConstraintManager::new();
    cm.add_rule(DesignRule::ViaInPad(ViaInPadRule {
        scope: RuleScope::Global,
        policy: ViaInPadPolicy::Refuse,
    }));
    assert_eq!(
        count_vippo(&cm, &board_with(ViaType::Blind)),
        1,
        "Refuse must flag the via inside the pad"
    );

    // 4. Scope resolution: a net-class-scoped Refuse overrides the
    //    global Allowed default for that class only.
    let mut cm = ConstraintManager::new();
    cm.add_rule(DesignRule::ViaInPad(ViaInPadRule {
        scope: RuleScope::Global,
        policy: ViaInPadPolicy::Allowed,
    }));
    cm.add_rule(DesignRule::ViaInPad(ViaInPadRule {
        scope: RuleScope::NetClass("HDI".to_string()),
        policy: ViaInPadPolicy::Refuse,
    }));
    assert_eq!(
        cm.resolve_via_in_pad_rule("SIG", None, None)
            .map(|r| r.policy)
            .unwrap_or(ViaInPadPolicy::Allowed),
        ViaInPadPolicy::Allowed,
        "global default applies to non-HDI nets"
    );
    assert_eq!(
        cm.resolve_via_in_pad_rule("SIG", Some("HDI"), None)
            .map(|r| r.policy),
        Some(ViaInPadPolicy::Refuse),
        "net-class scope overrides for HDI nets"
    );
}
