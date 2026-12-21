//! Phase D integration tests (H2H-PLAN §D outside judge):
//! D1 `.kicad_dru` golden corpus + mutation-fuzz (zero panics),
//! D3 Net Override vs Rule Set resolution, D5 wire-bonding domain,
//! D6 RunQuery parser/evaluator.

use oxide_rules::dru::{DruFile, DruItem};
use oxide_rules::query_dsl::{PrimitiveEvaluationContext, QueryParser, QueryTargetType};
use oxide_rules::rules::{BondBallType, ClearanceRule, WidthRule, WireBondingRule};
use oxide_rules::{ConstraintManager, DesignRule, ResolutionMode, RuleScope};

const GOLDEN_POWER: &str = include_str!("dru_corpus/golden_power.dru");
const GOLDEN_DIFFPAIR: &str = include_str!("dru_corpus/golden_diffpair.dru");

fn item(netclass: &str, layer: &str) -> DruItem {
    DruItem {
        item_type: "track".to_string(),
        net: "USB_P".to_string(),
        netclasses: vec![netclass.to_string()],
        layer: layer.to_string(),
        reference: String::new(),
        x_mm: 0.0,
        y_mm: 0.0,
        in_diff_pair: false,
        via_type: String::new(),
    }
}

#[test]
fn dru_golden_corpus_parses_and_evaluates() {
    let power = DruFile::parse(GOLDEN_POWER).expect("corpus golden_power.dru parses");
    assert_eq!(power.rules.len(), 2);
    assert!(power.rules[0].applies(&item("Power", "F.Cu"), None));
    assert!(
        !power.rules[0].applies(&item("Power", "B.Cu"), None),
        "layer-scoped"
    );
    assert!(power.rules[1].applies(&item("Signal", "B.Cu"), None));

    let dp = DruFile::parse(GOLDEN_DIFFPAIR).expect("corpus golden_diffpair.dru parses");
    let mut usb = item("HS", "F.Cu");
    usb.in_diff_pair = true;
    usb.net = "USB_P".to_string();
    assert!(dp.rules[0].applies(&usb, None));
    assert!(dp.rules[1].disallow);
}

#[test]
fn dru_mutation_fuzz_never_panics() {
    // Deterministic LCG byte mutations of both corpus files: the
    // parser is total — every input is Ok or Err, never a panic
    // (hard invariant: expression parser fuzzed, corpus in repo).
    let mut state: u64 = 0x853c_49e6_748f_ea9b;
    let mut next = move || {
        state = state
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        (state >> 33) as u32
    };
    let mut ok_count = 0usize;
    for src in [GOLDEN_POWER, GOLDEN_DIFFPAIR] {
        for _ in 0..400 {
            let mut bytes = src.as_bytes().to_vec();
            let mutations = 1 + (next() % 5) as usize;
            for _ in 0..mutations {
                if bytes.is_empty() {
                    break;
                }
                let idx = (next() as usize) % bytes.len();
                bytes[idx] = (next() % 128) as u8;
            }
            // Lossy UTF-8 exercises the same paths a damaged file hits.
            let mangled = String::from_utf8_lossy(&bytes);
            if DruFile::parse(&mangled).is_ok() {
                ok_count += 1;
            }
        }
    }
    // Sanity: fuzzing ran (both outcomes occurred across 800 cases is
    // NOT asserted — parsers may legitimately reject nearly all
    // mutations; what matters is zero panics above).
    let _ = ok_count;
}

#[test]
fn resolution_modes_differ_on_netclass_shadowing() {
    let mut cm = ConstraintManager::new();
    cm.add_rule(DesignRule::Clearance(ClearanceRule::new(
        RuleScope::Global,
        150,
    )));
    cm.add_rule(DesignRule::Clearance(ClearanceRule::new(
        RuleScope::NetClass("Power".to_string()),
        500,
    )));

    // RuleSet (default): NetClass specificity wins over Global.
    let resolved = cm
        .resolve_clearance_rule("VBUS", Some("Power"), None)
        .unwrap();
    assert_eq!(resolved.min_distance, 500);

    // NetOverride: net-class rules are shadowed; Global baseline.
    cm.set_resolution_mode(ResolutionMode::NetOverride);
    let resolved = cm
        .resolve_clearance_rule("VBUS", Some("Power"), None)
        .unwrap();
    assert_eq!(
        resolved.min_distance, 150,
        "NetOverride must shadow the NetClass rule"
    );

    // A net-scoped override still wins under NetOverride.
    cm.add_rule(DesignRule::Clearance(ClearanceRule::new(
        RuleScope::Net("VBUS".to_string()),
        800,
    )));
    let resolved = cm
        .resolve_clearance_rule("VBUS", Some("Power"), None)
        .unwrap();
    assert_eq!(resolved.min_distance, 800);
}

#[test]
fn width_resolution_respects_net_override_too() {
    let mut cm = ConstraintManager::new();
    cm.add_rule(DesignRule::Width(WidthRule::new(
        RuleScope::Global,
        150,
        250,
        2000,
    )));
    cm.add_rule(DesignRule::Width(WidthRule::new(
        RuleScope::NetClass("Power".to_string()),
        500,
        600,
        2000,
    )));
    cm.set_resolution_mode(ResolutionMode::NetOverride);
    let w = cm.resolve_width_rule("VBUS", Some("Power"), None).unwrap();
    assert_eq!(w.min_width, 150);
}

#[test]
fn wire_bonding_domain_validates_length_and_pitch() {
    let mut cm = ConstraintManager::new();
    cm.add_rule(DesignRule::WireBonding(WireBondingRule {
        scope: RuleScope::Global,
        ball_type: BondBallType::Spherical,
        min_length_um: 500,
        max_length_um: 3000,
        min_pitch_um: 100,
    }));

    // In-window spherical bond passes.
    assert!(
        cm.validate_wire_bond("RF_IN", None, None, 1200, 150)
            .is_ok()
    );
    // Too short fails.
    let err = cm
        .validate_wire_bond("RF_IN", None, None, 300, 150)
        .unwrap_err();
    assert_eq!(
        err.violation_type,
        oxide_rules::RuleViolationType::WireBondLengthOutOfRange
    );
    assert!(
        err.message.contains("spherical"),
        "message names the ball type: {}",
        err.message
    );
    // Too long / too tight pitch fail.
    assert!(
        cm.validate_wire_bond("RF_IN", None, None, 4000, 150)
            .is_err()
    );
    assert!(
        cm.validate_wire_bond("RF_IN", None, None, 1200, 50)
            .is_err()
    );

    // Resolution respects specificity under RuleSet.
    cm.add_rule(DesignRule::WireBonding(WireBondingRule {
        scope: RuleScope::Net("RF_IN".to_string()),
        ball_type: BondBallType::Wedge,
        min_length_um: 800,
        max_length_um: 2000,
        min_pitch_um: 120,
    }));
    let resolved = cm.resolve_wire_bonding_rule("RF_IN", None, None).unwrap();
    assert_eq!(resolved.ball_type, BondBallType::Wedge);
}

#[test]
fn runquery_parses_and_evaluates_documented_syntax() {
    // The documented example shape: type + net glob + layer + numeric.
    let pred = QueryParser::parse("IsTrack AND Net = 'DDR4*' AND Layer = 'Top' AND Width >= 0.2")
        .expect("documented RunQuery example parses");
    let ctx = PrimitiveEvaluationContext {
        object_type: Some(QueryTargetType::Track),
        net_name: Some("DDR4_DQ3"),
        layer_name: Some("Top"),
        reference: None,
        value: None,
        footprint_id: None,
        width_mm: Some(0.25),
        drill_mm: None,
        diameter_mm: None,
        is_locked: false,
    };
    assert!(pred.evaluate(&ctx));

    let narrow = PrimitiveEvaluationContext {
        width_mm: Some(0.1),
        ..ctx.clone()
    };
    assert!(!pred.evaluate(&narrow), "Width >= 0.2 must reject 0.1mm");

    // IN membership + NOT + OR.
    let pred2 = QueryParser::parse("NOT IsVia AND Net IN ('GND', 'VCC*') OR Layer LIKE 'Inner*'")
        .expect("IN/NOT/OR query parses");
    let gnd = PrimitiveEvaluationContext {
        object_type: Some(QueryTargetType::Pad),
        net_name: Some("GND"),
        layer_name: Some("F.Cu"),
        ..ctx.clone()
    };
    assert!(pred2.evaluate(&gnd));
    let inner = PrimitiveEvaluationContext {
        object_type: Some(QueryTargetType::Via),
        net_name: Some("CLK"),
        layer_name: Some("Inner2"),
        ..ctx.clone()
    };
    assert!(pred2.evaluate(&inner), "OR Layer LIKE branch must match");

    // Malformed queries error, never panic.
    for bad in [
        "",
        "IsTrack AND",
        "Net === 'x'",
        "Foo Bar",
        "Net IN ('a'",
        "IsTrack AND (Net = 'x'",
    ] {
        assert!(
            QueryParser::parse(bad).is_err(),
            "query {bad:?} must be rejected"
        );
    }
}

#[test]
fn dru_condition_eval_stays_under_1ms_per_rule() {
    // Hard invariant (undriven by wall-clock scheduling on loaded
    // machines, hence the generous aggregate bound): 20k condition
    // evaluations of the corpus rules must complete in < 1 s total,
    // i.e. < 0.05 ms per evaluation on average — two orders inside
    // the 1 ms rule-eval budget.
    let file = DruFile::parse(GOLDEN_POWER).unwrap();
    let a = item("Power", "F.Cu");
    let t0 = std::time::Instant::now();
    let mut hits = 0usize;
    for _ in 0..20_000 {
        for rule in &file.rules {
            if rule.applies(&a, None) {
                hits += 1;
            }
        }
    }
    let elapsed = t0.elapsed();
    assert!(hits > 0);
    assert!(
        elapsed.as_secs_f64() < 1.0,
        "20k×{} evals took {elapsed:?} — over the eval budget",
        file.rules.len()
    );
}

/// B12 judge (niche capabilities): the shipped
/// `assets/rules.default.toml` carries the wire-bonding domain, and the
/// DRC validates bonds against it — a fixture exercises the capability
/// end-to-end, so the rule is proven, not just declared.
#[test]
fn shipped_default_rules_validate_wire_bonds() {
    const SHIPPED_RULES: &str = include_str!("../../../assets/rules.default.toml");
    let cm = ConstraintManager::from_toml_str(SHIPPED_RULES)
        .expect("assets/rules.default.toml must parse as a RuleSet");

    // The wire-bonding domain ships: a global spherical window resolves.
    let global = cm
        .resolve_wire_bonding_rule("BOND_1", None, None)
        .expect("global wire-bonding rule must resolve");
    assert_eq!(global.ball_type, BondBallType::Spherical);

    // The RF net-class override resolves and narrows the window.
    let rf = cm
        .resolve_wire_bonding_rule("RF_IN", Some("RF"), None)
        .expect("RF net-class rule must resolve");
    assert_eq!(
        rf.max_length_um, 1500,
        "RF override narrows max loop length"
    );

    // In-window bond passes DRC.
    assert!(
        cm.validate_wire_bond("BOND_1", None, None, 1200, 150)
            .is_ok(),
        "in-window bond passes"
    );
    // Too short / too long fail.
    assert!(
        cm.validate_wire_bond("BOND_1", None, None, 300, 150)
            .is_err(),
        "short bond fails"
    );
    assert!(
        cm.validate_wire_bond("BOND_1", None, None, 4000, 150)
            .is_err(),
        "long bond fails"
    );
    // Pitch below the floor fails.
    assert!(
        cm.validate_wire_bond("BOND_1", None, None, 1200, 50)
            .is_err(),
        "tight pitch fails"
    );
    // The global window honours 2000 µm:
    assert!(
        cm.validate_wire_bond("BOND_1", None, None, 2000, 200)
            .is_ok(),
        "2000 µm fits the global window"
    );
    // …but the same bond is too long for the RF class window:
    assert!(
        cm.validate_wire_bond("RF_IN", Some("RF"), None, 2000, 200)
            .is_err(),
        "2000 µm exceeds the RF window"
    );
    // …and RF's tighter pitch floor rejects a 100 µm pitch:
    assert!(
        cm.validate_wire_bond("RF_IN", Some("RF"), None, 1200, 100)
            .is_err(),
        "100 µm pitch is below the RF floor"
    );
}
