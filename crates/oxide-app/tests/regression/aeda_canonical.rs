//! F1 — AEDA v2.0 (`.ox*` / `.aeda`) is the canonical source of truth.
//!
//! Pins the three app-level halves of the F1 decision:
//!
//!   1. **Seed** — File ▸ New Project writes the blank companion
//!      schematic as `.oxsch` (AEDA v2.0), never `.snxsch`.
//!   2. **Route** — `open_document_path` accepts `.oxsch` / `.docsch` /
//!      `.aeda` schematics and `.oxpcb` boards and spawns the async
//!      read+parse for them (previously bailed with
//!      "unsupported file type").
//!   3. **Parse** — the per-format readers themselves live in
//!      `handlers/document_files/open.rs`'s in-src unit tests
//!      (`read_and_parse_schematic_covers_all_extensions` /
//!      `read_and_parse_pcb_covers_oxpcb_and_legacy`); this module
//!      pins the routing + on-disk seed, which need the dispatcher.

use oxide_app::app::{FileMsg, Message, Oxide};

use std::path::Path;
use tempfile::TempDir;

fn one_symbol_sheet() -> oxide_types::schematic::SchematicSheet {
    let mut sheet = oxide_types::schematic::SchematicSheet {
        uuid: uuid::Uuid::new_v4(),
        version: 1,
        generator: "oxide-test".into(),
        generator_version: "1.0".into(),
        paper_size: "A4".into(),
        root_sheet_page: "1".into(),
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
        title_block: Default::default(),
        lib_symbols: Default::default(),
    };
    let mut sym = oxide_types::schematic::Symbol::empty();
    sym.lib_id = "LDO".into();
    sym.reference = "U1".into();
    sym.value = "3.3V".into();
    sym.footprint = "SOT23-5".into();
    sym.position = oxide_types::schematic::Point::new(10.0, 5.0);
    sheet.symbols.push(sym);
    sheet
}

// ─────────────────────────────────────────────────────────────────
// 1. New Project seeds `.oxsch`, not `.snxsch`
// ─────────────────────────────────────────────────────────────────

#[test]
fn new_project_seeds_oxsch_aeda_companion() {
    let tmp = TempDir::new().expect("tempdir");
    let prj = tmp.path().join("Board.snxprj");
    let (mut app, _t) = Oxide::new();
    let _ = app.update(Message::File(FileMsg::NewProject(Some(prj.clone()))));

    assert!(prj.exists(), ".snxprj project marker must exist");
    let oxsch = tmp.path().join("Board.oxsch");
    assert!(
        oxsch.exists(),
        "F1: the blank companion schematic must be seeded as .oxsch (AEDA v2.0)"
    );
    assert!(
        !tmp.path().join("Board.snxsch").exists(),
        "F1: .snxsch is read-only legacy — new projects must not seed it"
    );
    // The seed is real AEDA v2.0, not TOML in an .oxsch costume.
    let text = std::fs::read_to_string(&oxsch).expect("read .oxsch");
    assert!(
        text.starts_with("#!aeda/2"),
        "seeded .oxsch must carry the AEDA v2.0 header, got: {:?}",
        &text.chars().take(24).collect::<String>()
    );
    // And it parses back through the AEDA codec with the blank sheet.
    let doc = oxide_aeda::mmap_load_aeda(&oxsch).expect("parse seeded .oxsch");
    let sheet = oxide_aeda::aeda_to_sheet(&doc);
    assert!(sheet.symbols.is_empty(), "seed sheet is blank");
}

// ─────────────────────────────────────────────────────────────────
// 2. open_document_path routes every AEDA extension
// ─────────────────────────────────────────────────────────────────

/// Write a minimal valid AEDA v2.0 document for `ext` + `name`.
fn write_aeda_fixture(path: &Path, name: &str) {
    let sheet = one_symbol_sheet();
    let doc = oxide_aeda::sheet_to_aeda(&sheet, name);
    oxide_aeda::write_aeda_atomic(path, &doc).expect("write AEDA fixture");
}

/// Every F1 extension must (a) not bail with "unsupported file type"
/// and (b) spawn the async read+parse (`Task::units() > 0`) with the
/// path recorded in `pending_opens`. An unsupported extension does
/// neither — it logs and returns `Task::none()`.
#[test]
fn open_document_path_routes_aeda_extensions() {
    let tmp = TempDir::new().expect("tempdir");

    // .oxsch / .aeda — AEDA v2.0 schematic.
    let oxsch = tmp.path().join("canon.oxsch");
    write_aeda_fixture(&oxsch, "canon");
    let aeda = tmp.path().join("bundle.aeda");
    write_aeda_fixture(&aeda, "bundle");
    // .docsch — legacy token codec (gzip).
    let docsch = tmp.path().join("legacy.docsch");
    let doc = oxide_engine::doc_io::sheet_to_doc(&one_symbol_sheet());
    oxide_doc::write_doc_atomic(&docsch, &doc).expect("write .docsch fixture");
    // .oxpcb — AEDA v2.0 board.
    let oxpcb = tmp.path().join("canon.oxpcb");
    let mut board = oxide_types::pcb::PcbBoard::default();
    board.nets.push(oxide_types::pcb::NetDef {
        number: 1,
        name: "GND".into(),
    });
    oxide_aeda::write_aeda_atomic(&oxpcb, &oxide_aeda::board_to_aeda(&board, "canon"))
        .expect("write .oxpcb fixture");

    let (mut app, _t) = Oxide::new();
    for path in [&oxsch, &aeda, &docsch, &oxpcb] {
        let task = app.update(Message::File(FileMsg::Opened(Some(path.clone()))));
        assert!(
            task.units() > 0,
            "Opened({}) must spawn the async read+parse Task — .{} was treated as unsupported",
            path.display(),
            path.extension().and_then(|e| e.to_str()).unwrap_or("?"),
        );
        assert!(
            app.document_state.pending_opens.contains(path),
            "Opened({}) must record the path in-flight",
            path.display(),
        );
    }
}

#[test]
fn open_document_path_still_bails_on_truly_unsupported_extensions() {
    let tmp = TempDir::new().expect("tempdir");
    let bogus = tmp.path().join("mystery.xyz");
    std::fs::write(&bogus, b"whatever").expect("write fixture");
    let (mut app, _t) = Oxide::new();
    let task = app.update(Message::File(FileMsg::Opened(Some(bogus.clone()))));
    assert_eq!(
        task.units(),
        0,
        "an unknown extension must still bail (no Task spawned)"
    );
    assert!(
        !app.document_state.pending_opens.contains(&bogus),
        "a bailed open must not record an in-flight path"
    );
}
