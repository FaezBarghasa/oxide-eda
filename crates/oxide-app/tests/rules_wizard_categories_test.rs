//! Rules & Constraints Wizard widget test (H2H-PLAN D9 + D2).
//!
//! D9: the wizard must mount all ten Altium AD26 rule categories
//! (plane / placement / testpoint / electrical / manufacturing /
//! mask / high-speed / SMT / routing / signal-integrity) as its
//! category strip. D2's domain snapshot itself is engine-tested in
//! `oxide-rules::domains`.

use iced_test::simulator;
use oxide_app::app::Oxide;
use oxide_app::panels::rules_wizard::view_rules_wizard;
use oxide_types::rules_constraints::{DesignRule, DirectionSpherePreset, RuleCategory};

#[test]
fn test_rules_wizard_mounts_all_ten_altium_categories() {
    let (app, _) = Oxide::new();
    let ctx = &app.document_state.panel_ctx;
    let rules = vec![DesignRule {
        name: "Clearance".to_string(),
        category: RuleCategory::Electrical,
        priority: 1,
        scope_query: "All".to_string(),
        min_value_mm: 0.15,
        enabled: true,
    }];
    let view = view_rules_wizard(ctx, &rules, DirectionSpherePreset::Iso);
    let mut sim = simulator(view);
    let _snap = sim.snapshot(&iced::Theme::Dark);

    for cat in [
        "Electrical",
        "Routing",
        "HighSpeed",
        "Manufacturing",
        "Plane",
        "Placement",
        "Testpoint",
        "Mask",
        "Smt",
        "SignalIntegrity",
    ] {
        assert!(
            sim.find(cat).is_ok(),
            "the wizard category strip must mount {cat}"
        );
    }
    assert!(sim.find("Clearance").is_ok(), "the rule row must render");
}
