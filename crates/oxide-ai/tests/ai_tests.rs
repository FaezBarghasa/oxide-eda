use oxide_ai::{
    CircuitIntent, ComponentRequest, Distributor, StandardCatalogService, ValidationError,
    generate_circuit_generation_prompt, validate_and_enrich,
};

#[test]
fn test_json_intent_serialization() {
    let mut intent =
        CircuitIntent::new("Create an ESP32-S3 circuit with USB-C and a TP4056 LiPo charger");
    intent.add_component(ComponentRequest::new("ESP32-S3 Microcontroller", "U"));
    intent.add_component(ComponentRequest::new("TP4056 LiPo Charger", "U"));
    intent.add_component(ComponentRequest::new("USB-C Receptacle", "J"));

    intent.add_connection(
        "VBUS",
        ("USB-C Receptacle", "VBUS"),
        ("TP4056 LiPo Charger", "VIN"),
    );
    intent.add_connection(
        "GND",
        ("USB-C Receptacle", "GND"),
        ("TP4056 LiPo Charger", "GND"),
    );

    // Serialize to JSON and parse back
    let json_str = serde_json::to_string_pretty(&intent).expect("Serialization failed");
    let parsed: CircuitIntent = serde_json::from_str(&json_str).expect("Deserialization failed");

    assert_eq!(parsed.components.len(), 3);
    assert_eq!(parsed.connections.len(), 2);
    assert_eq!(parsed.connections[0].net_name, "VBUS");
}

#[test]
fn test_real_part_validator_enrichment() {
    let mut intent = CircuitIntent::new("Minimal ESP32 with USB-C and BMP280");
    intent.add_component(ComponentRequest::new("ESP32-S3", "U"));
    intent.add_component(ComponentRequest::new("BMP280 Sensor", "U"));
    intent.add_component(ComponentRequest::new("USB-C Connector", "J"));

    let catalog = StandardCatalogService::new();
    let result = validate_and_enrich(&mut intent, &catalog);
    assert!(result.is_ok(), "Validation should succeed for known parts");

    assert_eq!(
        intent.components[0].verified_part_number.as_deref(),
        Some("ESP32-S3-WROOM-1-N8R8")
    );
    assert_eq!(
        intent.components[0].preferred_distributor,
        Some(Distributor::Lcsc)
    );
    assert!(intent.components[0].in_stock_quantity.unwrap() > 0);

    assert_eq!(
        intent.components[1].verified_part_number.as_deref(),
        Some("BMP280")
    );
    assert_eq!(
        intent.components[1].preferred_distributor,
        Some(Distributor::DigiKey)
    );

    assert!(intent.is_validated);
}

#[test]
fn test_unmatched_hallucinated_part_fails_validation() {
    let mut intent = CircuitIntent::new("Circuit with non-existent fantasy part");
    intent.add_component(ComponentRequest::new("Quantum_Flux_Super_IC_9999", "U"));

    let catalog = StandardCatalogService::new();
    let result = validate_and_enrich(&mut intent, &catalog);

    assert!(matches!(result, Err(ValidationError::UnmatchedPart { .. })));
    assert!(!intent.is_validated);
}

#[test]
fn test_prompt_generation() {
    let prompt = generate_circuit_generation_prompt("ESP32-S3 USB circuit");
    assert!(prompt.contains("User Request: \"ESP32-S3 USB circuit\""));
    assert!(prompt.contains("Output MUST be a single, valid JSON object"));
}

// ── V7 (Plan-3) — AI write-path gate ─────────────────────────────────────
//
// AI-authored co-layout ops must be (a) rule-checked against
// `oxide-rules` before the user ever sees them, (b) deterministic in
// op kinds, and (c) undoable — the undo-landing half of the gate lives
// in `widget_tree_real_user_test` (Accept & Apply Merge → one labelled
// "Place Footprint" step, undone back to one footprint).
//
// (d) No cloud call in any test is structural: `oxide-ai` declares no
// HTTP client dependency, so every test in this file — and every
// copilot-driven widget-tree test — runs with zero network calls.

#[test]
fn test_co_layout_write_path_is_rule_validated_and_deterministic() {
    use oxide_ai::co_layout::CoLayoutOp;
    use oxide_types::pcb::{Footprint, NetDef, Pad, PadNet, PadShape, PadType, PcbBoard, Point};
    use uuid::Uuid;

    let mut board = PcbBoard::default();
    board.nets.push(NetDef {
        number: 1,
        name: "VCC".to_string(),
    });
    board.nets.push(NetDef {
        number: 2,
        name: "GND".to_string(),
    });
    board.footprints.push(Footprint {
        uuid: Uuid::new_v4(),
        reference: "U1".to_string(),
        value: "MCU".to_string(),
        footprint_id: "Package_QFP:LQFP-32".to_string(),
        position: Point::new(20.0, 20.0),
        rotation: 0.0,
        layer: "F.Cu".to_string(),
        locked: false,
        properties: Vec::new(),
        pads: vec![Pad {
            uuid: Uuid::new_v4(),
            number: "1".to_string(),
            pad_type: PadType::Smd,
            shape: PadShape::Rect,
            position: Point::new(0.0, 0.0),
            size: Point::new(1.0, 1.0),
            drill: None,
            layers: vec!["F.Cu".to_string()],
            net: Some(PadNet {
                number: 1,
                name: "VCC".to_string(),
            }),
            roundrect_ratio: 0.0,
            testpoint: Default::default(),
        }],
        graphics: Vec::new(),
        bodies: Vec::new(),
        cavity: None,
    });

    // (a) Rule check: every diff item carries a validation string, and
    // the proposal's DRC pre-check ran ConstraintManager over the trial
    // board (the ops never reach the engine unchecked).
    let proposal =
        oxide_ai::co_layout::plan_operation("Place decoupling capacitor around U1", &board);
    assert!(
        !proposal.diff_items.is_empty(),
        "the copilot must produce diff items for the user to inspect"
    );
    for item in &proposal.diff_items {
        assert!(
            !item.validation.is_empty(),
            "every AI diff item carries its rule validation: {item:?}"
        );
    }

    // The decoupling intent produces the undoable placement ops the
    // widget-tree gate asserts on (AddFootprint → "Place Footprint").
    assert!(
        proposal
            .operations
            .iter()
            .any(|op| matches!(op, CoLayoutOp::AddFootprint(_))),
        "decoupling prompt must produce an AddFootprint op"
    );

    // (b) Determinism: same prompt + board → same op kinds (UUIDs differ;
    // the kind sequence must not — no wall-clock, no RNG in planning).
    let kinds = |p: &oxide_ai::co_layout::CoLayoutProposal| -> Vec<&'static str> {
        p.operations
            .iter()
            .map(|op| match op {
                CoLayoutOp::AddFootprint(_) => "AddFootprint",
                CoLayoutOp::AddSegment(_) => "AddSegment",
                CoLayoutOp::AddVia(_) => "AddVia",
            })
            .collect()
    };
    let again = oxide_ai::co_layout::plan_operation("Place decoupling capacitor around U1", &board);
    assert_eq!(
        kinds(&proposal),
        kinds(&again),
        "AI co-layout planning must be deterministic in op kinds"
    );
}
