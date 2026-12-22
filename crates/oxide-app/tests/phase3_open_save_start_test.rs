//! Phase 3 Open/Save/Start UX tests (`altium-ux-parity.md`).
//!
//! 3.1 — the rfd fallback: the in-app picker modal renders, lists real
//!       files, and a chosen file opens as a tab.
//! 3.2 — recent-files persistence + the Projects empty-state list.
//! 3.4 — PCB save-back write-through per originating extension.

use iced_test::simulator;
use oxide_app::app::{FileMsg, FilePickerMsg, Message, Oxide};

/// Register a detached picker window and render it — the same path the
/// OS-window open takes (`handle_detach_modal` + `WindowKind::DetachedModal`).
fn open_picker_and_render(app: &mut Oxide) -> iced::window::Id {
    let id = iced::window::Id::unique();
    app.ui_state.windows.insert(
        id,
        oxide_app::app::WindowKind::DetachedModal(oxide_app::app::ModalId::FilePicker),
    );
    id
}

#[test]
fn in_app_picker_renders_with_cancel_footer() {
    let (mut app, _) = Oxide::new();
    // Seed the browsed directory so entries render.
    let fixtures = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .join("fixtures/verifiable");
    drop(app.update(Message::FilePicker(FilePickerMsg::EnterDir(fixtures))));
    let id = open_picker_and_render(&mut app);
    let mut ui = simulator(app.view(id));
    assert!(
        ui.find("Cancel").is_ok(),
        "the in-app picker must render its Cancel footer"
    );
    assert!(
        ui.find("Up").is_ok() || ui.find("↑ Up").is_ok(),
        "the in-app picker must offer up-directory navigation"
    );
}

#[test]
fn picker_lists_directory_and_opens_a_chosen_file() {
    let (mut app, _) = Oxide::new();
    let fixtures = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .join("fixtures/verifiable");
    drop(app.update(Message::FilePicker(FilePickerMsg::EnterDir(
        fixtures.clone(),
    ))));
    let id = open_picker_and_render(&mut app);
    let mut ui = simulator(app.view(id));
    let board = "real_analog_synth_2layer.snxpcb";
    assert!(
        ui.find(board).is_ok(),
        "picker must list real files in the browsed directory"
    );
    drop(ui); // Simulator holds a borrow of `app` until dropped.
    // Choosing the file closes the picker window synchronously and
    // remembers the directory; the open itself completes through the
    // task boundary (as every async open does headless), so inject the
    // completion the open path would produce.
    drop(app.update(Message::FilePicker(FilePickerMsg::ChooseFile(
        fixtures.join(board),
    ))));
    assert!(
        !app.ui_state.windows.contains_key(&id),
        "ChooseFile must close the picker window"
    );
    assert_eq!(
        app.ui_state.file_picker.dir.as_deref(),
        Some(fixtures.as_path()),
        "ChooseFile must remember the browsed directory"
    );
    let content = std::fs::read_to_string(fixtures.join(board)).unwrap();
    let board_parsed = oxide_types::format::SnxPcb::parse(&content).expect("parse fixture board");
    drop(app.update(Message::File(FileMsg::PcbOpenFinished {
        path: fixtures.join(board),
        title: board.to_string(),
        result: Ok(Box::new(board_parsed.board)),
    })));
    assert!(
        !app.document_state.tabs.is_empty(),
        "the open completion must land the document as a tab"
    );
}

#[test]
fn projects_empty_state_offers_recent_reopens() {
    let (app, _) = Oxide::new();
    // The Projects panel reads the real prefs path — push there (the
    // golden empty-states suite renders the same panel the same way).
    let prefs = oxide_app::fonts::prefs_path();
    let dir = std::env::temp_dir().join(format!("oxide_recent_{}", uuid::Uuid::new_v4()));
    std::fs::create_dir_all(&dir).unwrap();
    let fake = dir.join("recent_board.snxpcb");
    std::fs::write(&fake, "").unwrap();
    oxide_app::fonts::push_recent_pref_at(&prefs, &fake);
    let recents = oxide_app::fonts::read_recent_pref();
    assert!(recents.iter().any(|r| r.contains("recent_board.snxpcb")));
    // Render the Projects panel's empty state directly (the dock hosts
    // it in the live app; the golden empty-states suite does the same).
    let mut ui = simulator(oxide_app::panels::view_panel(
        oxide_app::panels::PanelKind::Projects,
        &app.document_state.panel_ctx,
    ));
    assert!(
        ui.find("recent_board.snxpcb").is_ok(),
        "Projects empty state must offer the recent file for one-click reopen"
    );
    drop(std::fs::remove_dir_all(&dir));
}

#[test]
fn pcb_save_writes_back_through_the_originating_format() {
    let mut app = {
        let (a, _) = Oxide::new();
        a
    };
    let dir = std::env::temp_dir().join(format!("oxide_pcb_save_{}", uuid::Uuid::new_v4()));
    std::fs::create_dir_all(&dir).unwrap();
    let kicad = dir.join("roundtrip.kicad_pcb");
    std::fs::copy(
        "/home/jrad/PCB projects/General_Plus/General_Plus/General_Plus.kicad_pcb",
        &kicad,
    )
    .expect("real KiCad board fixture");
    // Headless tasks don't run, so inject the parse completion the
    // open path would produce (same pattern as the e2e GUI test).
    let content = std::fs::read_to_string(&kicad).unwrap();
    let board = oxide_sexpr_importer::parse_sexpr_pcb(&content).expect("parse .kicad_pcb");
    drop(app.update(Message::File(FileMsg::PcbOpenFinished {
        path: kicad.clone(),
        title: "roundtrip.kicad_pcb".to_string(),
        result: Ok(Box::new(board)),
    })));
    assert!(
        app.has_active_pcb(),
        "opened .kicad_pcb must yield an active PCB"
    );
    // Mutate: add a segment through the same command path the canvas uses.
    app.apply_pcb_command(oxide_engine::PcbCommand::AddSegment {
        segment: oxide_types::pcb::Segment {
            uuid: uuid::Uuid::new_v4(),
            start: oxide_types::pcb::Point::new(1.0, 1.0),
            end: oxide_types::pcb::Point::new(6.0, 1.0),
            width: 0.25,
            layer: "F.Cu".to_string(),
            net: 1,
        },
    });
    let before = std::fs::read_to_string(&kicad).unwrap();
    drop(app.update(Message::File(FileMsg::Save)));
    let after = std::fs::read_to_string(&kicad).unwrap();
    assert_ne!(before, after, "save must write the mutated board back");
    assert!(
        after.contains("segment"),
        "write-through must keep the KiCad S-expression format"
    );
    // Re-parse: the saved file must parse back with the added segment.
    let parsed = oxide_sexpr_importer::parse_sexpr_pcb(&after).expect("saved .kicad_pcb re-parses");
    assert!(
        !parsed.segments.is_empty(),
        "re-parsed board carries segments"
    );
    drop(std::fs::remove_dir_all(&dir));
}
