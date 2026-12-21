use std::collections::BTreeMap;

use oxide_aeda::{AedaDocument, FootprintOntology, NetEntry, PartEntry, PinRole};
use oxide_erc::aeda_oracle::{
    InvariantCode, SiInterval, check_battery_dropout, evaluate_aeda_oracle,
};

#[test]
fn oracle_catches_diff_pair_swap_and_source_contention() {
    let mut u1_pins = BTreeMap::new();
    u1_pins.insert("OUT".into(), PinRole::Vout);
    let mut u2_pins = BTreeMap::new();
    u2_pins.insert("OUT".into(), PinRole::Vout);

    let doc = AedaDocument {
        footprints: vec![FootprintOntology {
            id: "SOT23-5".into(),
            pins: u1_pins,
        }],
        parts: vec![
            PartEntry {
                id: "U1".into(),
                fp: "SOT23-5".into(),
                val: "3.3V".into(),
                mpn: "AP2112K-3.3".into(),
                spec: "-".into(),
                grp: "PWR".into(),
            },
            PartEntry {
                id: "U2".into(),
                fp: "SOT23-5".into(),
                val: "3.3V".into(),
                mpn: "AP2112K-3.3".into(),
                spec: "-".into(),
                grp: "PWR".into(),
            },
        ],
        nets: vec![
            NetEntry {
                net: "V3V3".into(),
                class: "pwr".into(),
                pins: vec!["U1.OUT".into(), "U2.OUT".into()],
            },
            NetEntry {
                net: "USB_DP".into(),
                class: "diff".into(),
                pins: vec!["U1.DM".into()],
            },
        ],
        ..Default::default()
    };

    let report = evaluate_aeda_oracle(&doc);
    assert!(report.reward < 1.0);
    assert!(
        report
            .findings
            .iter()
            .any(|f| f.code == InvariantCode::PwrSourceContention)
    );
    assert!(
        report
            .findings
            .iter()
            .any(|f| f.code == InvariantCode::IdentityDiffPairSwapped)
    );
}

#[test]
fn si_interval_and_battery_dropout_checks() {
    let a = SiInterval {
        min: 3.15,
        max: 3.45,
        unit: "V",
    };
    let b = SiInterval {
        min: 3.20,
        max: 3.30,
        unit: "V",
    };
    let c = a.intersect(b).unwrap();
    assert!((c.min - 3.20).abs() < 1e-9 && (c.max - 3.30).abs() < 1e-9);

    let bad_unit = SiInterval {
        min: 0.0,
        max: 1.0,
        unit: "A",
    };
    assert_eq!(a.intersect(bad_unit).unwrap_err(), InvariantCode::UnitMismatch);

    assert!(check_battery_dropout(3.6, 0.25, 3.3));
    assert!(!check_battery_dropout(3.4, 0.25, 3.3));
}
