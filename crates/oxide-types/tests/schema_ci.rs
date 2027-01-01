//! Schema CI validation of `.snx*` payloads (H2H-PLAN Phase F7 judge).
//!
//! Every schema in `schemas/` must (a) be valid JSON Schema that
//! compiles, (b) accept the real fixture payloads the format loader
//! produces, and (c) reject a deliberately broken payload — proving
//! the schema validates rather than passing vacuously. The hard
//! invariant "library formats stay git-diffable" is what these schemas
//! pin: a format change is a schema diff in review.

use serde_json::{Value, json};

fn schemas_dir() -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("schemas")
}

fn workspace_root() -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn load_schema(name: &str) -> Value {
    let path = schemas_dir().join(name);
    let text =
        std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("schema {name} must exist: {e}"));
    serde_json::from_str(&text).unwrap_or_else(|e| panic!("schema {name} must be valid JSON: {e}"))
}

fn compiled_schema(name: &str) -> jsonschema::Validator {
    jsonschema::validator_for(&load_schema(name))
        .unwrap_or_else(|e| panic!("schema {name} must compile as JSON Schema: {e}"))
}

/// Validate + honest error message: the first few validation errors,
/// rendered, so a CI failure says *what* broke.
fn validate(schema_name: &str, instance: &Value) -> Result<(), String> {
    let validator = compiled_schema(schema_name);
    let all: Vec<String> = validator
        .iter_errors(instance)
        .map(|e| e.to_string())
        .collect();
    if all.is_empty() {
        Ok(())
    } else {
        let shown: Vec<String> = all.iter().take(3).cloned().collect();
        Err(format!(
            "{} (+{} more)",
            shown.join("; "),
            all.len().saturating_sub(3)
        ))
    }
}

#[test]
fn snxsch_fixture_validates_against_schema() {
    let path =
        workspace_root().join("fixtures/high_stress_suite/titan_sbc_12layer_flagship.snxsch");
    let content = std::fs::read_to_string(&path).expect("fixture schematic readable");
    let snx =
        oxide_types::format::SnxSchematic::parse(&content).expect("fixture parses as .snxsch");
    let payload = serde_json::to_value(&snx.sheet).expect("sheet serialises to JSON");
    validate("snxsch.schema.json", &payload)
        .unwrap_or_else(|e| panic!("titan .snxsch payload must validate: {e}"));
}

#[test]
fn snxsch_rejects_symbol_without_position() {
    let broken = json!({
        "uuid": "11111111-1111-1111-1111-111111111111",
        "symbols": [
            { "uuid": "22222222-2222-2222-2222-222222222222", "lib_id": "Device:R", "reference": "R1" }
        ]
    });
    assert!(
        validate("snxsch.schema.json", &broken).is_err(),
        "a symbol without a position must fail the schema"
    );
}

#[test]
fn snxpcb_fixtures_validate_against_schema() {
    let ws = workspace_root();
    for fixture in [
        "fixtures/verifiable/real_analog_synth_2layer.snxpcb",
        "fixtures/high_stress_suite/titan_sbc_12layer_flagship.snxpcb",
    ] {
        let path = ws.join(fixture);
        let content =
            std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{fixture} readable: {e}"));
        let snx = oxide_types::format::SnxPcb::parse(&content)
            .unwrap_or_else(|e| panic!("{fixture} parses as .snxpcb: {e}"));
        let payload = serde_json::to_value(&snx.board).expect("board serialises to JSON");
        validate("snxpcb.schema.json", &payload)
            .unwrap_or_else(|e| panic!("{fixture} payload must validate: {e}"));
    }
}

#[test]
fn snxpcb_rejects_negative_track_width() {
    let broken = json!({
        "uuid": "33333333-3333-3333-3333-333333333333",
        "segments": [
            {
                "start": { "x": 0.0, "y": 0.0 },
                "end": { "x": 1.0, "y": 0.0 },
                "width": -0.25,
                "layer": "F.Cu"
            }
        ]
    });
    assert!(
        validate("snxpcb.schema.json", &broken).is_err(),
        "a negative track width must fail the schema"
    );
}

#[test]
fn snxlib_manifest_payload_validates_and_rejects_bad_mode() {
    // Canonical manifest payload (the git-diffable heart of a
    // local-git library).
    let good = json!({
        "library": {
            "name": "Oxide Stock",
            "library_id": "44444444-4444-4444-4444-444444444444",
            "description": "Canonical manifest shape"
        },
        "mode": { "kind": "local_git" },
        "tables": [
            { "name": "Discrete_Passives", "classes": ["resistor", "capacitor"] }
        ]
    });
    validate("snxlib.schema.json", &good)
        .unwrap_or_else(|e| panic!("canonical manifest payload must validate: {e}"));

    let bad_mode = json!({
        "library": { "name": "X", "library_id": "55555555-5555-5555-5555-555555555555" },
        "mode": { "kind": "ftp_site" }
    });
    assert!(
        validate("snxlib.schema.json", &bad_mode).is_err(),
        "an unknown library mode kind must fail the schema"
    );

    let missing_library = json!({ "mode": { "kind": "local_git" } });
    assert!(
        validate("snxlib.schema.json", &missing_library).is_err(),
        "a manifest without the library block must fail the schema"
    );
}

#[test]
fn mmap_loader_matches_read_to_string() {
    // Phase F niche injection: the mmap + zero-copy slice path must
    // return byte-identical content to the plain read.
    let path = workspace_root().join("fixtures/verifiable/real_analog_synth_2layer.snxpcb");
    let mapped = oxide_types::format::mmap_load_str(&path).expect("mmap load");
    let plain = std::fs::read_to_string(&path).expect("plain read");
    assert_eq!(mapped, plain, "mmap slice must match read_to_string");

    // Zero-copy slicing: parse from the mapped slice directly.
    let file = std::fs::File::open(&path).unwrap();
    // SAFETY: read-only mapping of a fixture file nobody else writes
    // while the mapping is alive; dropped before the next writer.
    let mmap = unsafe { memmap2::Mmap::map(&file) }.unwrap();
    let text: &str = std::str::from_utf8(&mmap).unwrap();
    let snx = oxide_types::format::SnxPcb::parse(text).expect("parse from mapped slice");
    assert!(snx.board.uuid.to_string().len() == 36);
}

/// B8 judge: the signal-harness schema validates a real harness and
/// rejects broken element shapes (a bus missing msb, an unknown variant).
#[test]
fn snxharness_payload_validates_and_rejects_bad_element() {
    let good = json!({
        "name": "DDR5_BYTE0",
        "elements": [
            { "Net": "CLK" },
            { "Bus": { "name": "ADDR", "msb": 15, "lsb": 0 } },
            { "DiffPair": { "pair_name": "TX", "pos_net": "TX_P", "neg_net": "TX_N" } }
        ]
    });
    validate("snxharness.schema.json", &good)
        .unwrap_or_else(|e| panic!("a valid harness must validate: {e}"));

    let broken_bus = json!({
        "name": "BROKEN",
        "elements": [ { "Bus": { "name": "ADDR", "lsb": 0 } } ]
    });
    assert!(
        validate("snxharness.schema.json", &broken_bus).is_err(),
        "a bus without msb must fail the schema"
    );

    let broken_variant = json!({
        "name": "BROKEN2",
        "elements": [ { "Net": "OK" }, { "Unknown": 1 } ]
    });
    assert!(
        validate("snxharness.schema.json", &broken_variant).is_err(),
        "an unknown element variant must fail the schema"
    );
}
