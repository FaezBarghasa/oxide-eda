//! P1 data-integrity gates: 100-step undo/redo round-trip and
//! foreign-format save refusal (original file byte-identical).

use oxide_engine::{Command, Engine};
use oxide_types::schematic::{Point, SchematicSheet, Wire};

fn sheet() -> SchematicSheet {
    SchematicSheet {
        uuid: uuid::Uuid::new_v4(),
        version: 0,
        generator: String::new(),
        generator_version: String::new(),
        paper_size: "A4".to_string(),
        root_sheet_page: "1".to_string(),
        symbols: Vec::new(),
        wires: Vec::new(),
        junctions: Vec::new(),
        labels: Vec::new(),
        child_sheets: Vec::new(),
        no_connects: Vec::new(),
        text_notes: Vec::new(),
        buses: Vec::new(),
        bus_entries: Vec::new(),
        drawings: Vec::new(),
        no_erc_directives: Vec::new(),
        title_block: std::collections::HashMap::new(),
        lib_symbols: std::collections::HashMap::new(),
    }
}

fn serialise(engine: &Engine) -> String {
    oxide_types::format::SnxSchematic::new(engine.document().clone())
        .write_string()
        .expect("serialise sheet")
}

#[test]
fn hundred_step_undo_redo_round_trip() {
    let mut engine = Engine::new(sheet()).expect("engine");
    let initial = serialise(&engine);

    for i in 0..100 {
        let x = i as f64;
        let result = engine
            .execute(Command::PlaceWireSegment {
                wire: Wire {
                    uuid: uuid::Uuid::new_v4(),
                    start: Point::new(x, 0.0),
                    end: Point::new(x + 5.0, 5.0),
                    stroke_width: 0.0,
                },
            })
            .expect("place wire");
        assert!(result.changed, "wire {i} must be a real edit");
    }
    let after_edits = serialise(&engine);
    assert_ne!(initial, after_edits);
    assert_eq!(engine.document().wires.len(), 100);

    for step in 0..100 {
        assert!(engine.can_undo(), "undo {step} must be available");
        engine.undo().expect("undo");
    }
    assert!(!engine.can_undo(), "history exhausted after 100 undos");
    assert_eq!(
        serialise(&engine),
        initial,
        "100 undos restore initial state"
    );

    for step in 0..100 {
        assert!(engine.can_redo(), "redo {step} must be available");
        engine.redo().expect("redo");
    }
    assert!(!engine.can_redo(), "redo stack exhausted after 100 redos");
    assert_eq!(
        serialise(&engine),
        after_edits,
        "100 redos restore edited state"
    );
    assert_eq!(engine.document().wires.len(), 100);
}

#[test]
fn save_refuses_to_overwrite_foreign_schematic_in_place() {
    let dir = std::env::temp_dir().join(format!(
        "oxide-p1-foreign-{}-{}",
        std::process::id(),
        uuid::Uuid::new_v4()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    for name in ["board.kicad_sch", "sheet.SchDoc"] {
        let foreign = dir.join(name);
        std::fs::write(&foreign, b"FOREIGN-ORIGINAL").unwrap();
        let mut engine = Engine::new(sheet()).expect("engine");
        let err = engine
            .save_as(&foreign)
            .expect_err("foreign save must refuse");
        assert!(
            err.to_string().contains("foreign"),
            "error names the refusal: {err}"
        );
        assert_eq!(
            std::fs::read(&foreign).unwrap(),
            b"FOREIGN-ORIGINAL",
            "{name} byte-identical after refused save"
        );
    }
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn save_as_native_oxsch_still_works() {
    let dir = std::env::temp_dir().join(format!(
        "oxide-p1-native-{}-{}",
        std::process::id(),
        uuid::Uuid::new_v4()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    let target = dir.join("sheet.oxsch");
    let mut engine = Engine::new(sheet()).expect("engine");
    engine.save_as(&target).expect("native save");
    let text = std::fs::read_to_string(&target).unwrap();
    assert!(
        text.contains("sheet") || !text.is_empty(),
        "native file written"
    );
    let _ = std::fs::remove_dir_all(&dir);
}
