//! Phase 4.4 — Alt+letter keyboard menu access.
//!
//! Altium activates menus with Alt+letter (the Windows convention).
//! A bare Alt+letter that no chord claims opens that root menu's
//! keyboard overlay; a second Alt+letter or Escape closes it. Hover
//! switching stays with iced_aw's mouse path (the module doc pins
//! that division).

use iced_test::simulator;
use oxide_app::app::{Message, Oxide};

fn win_id(app: &Oxide) -> iced::window::Id {
    app.ui_state
        .main_window_id
        .unwrap_or_else(iced::window::Id::unique)
}

fn keypress(
    ch: char,
    code: iced::keyboard::key::Code,
    modifiers: iced::keyboard::Modifiers,
) -> iced::keyboard::Event {
    iced::keyboard::Event::KeyPressed {
        key: iced::keyboard::Key::Character(ch.to_string().into()),
        modified_key: iced::keyboard::Key::Character(ch.to_string().into()),
        physical_key: iced::keyboard::key::Physical::Code(code),
        location: iced::keyboard::Location::Standard,
        modifiers,
        text: Some(ch.to_string().into()),
        repeat: false,
    }
}

/// Type a key through the live route → update path, exactly as the
/// subscription does.
fn type_key(app: &mut Oxide, win: iced::window::Id, event: iced::keyboard::Event) {
    if let Some(msg) = app.route_key(win, &event) {
        drop(app.update(msg));
    }
}

/// A fresh app with the first-run tour dismissed — the tour card
/// paints above the AltMenu overlay and would steal the row clicks.
fn quiet_app() -> Oxide {
    let (mut app, _) = Oxide::new();
    app.ui_state.first_run_tour_open = false;
    app
}

#[test]
fn alt_f_opens_the_file_menu_overlay() {
    let mut app = quiet_app();
    let win = win_id(&app);
    type_key(
        &mut app,
        win,
        keypress(
            'f',
            iced::keyboard::key::Code::KeyF,
            iced::keyboard::Modifiers::ALT,
        ),
    );
    assert_eq!(
        app.ui_state.alt_menu_open.as_deref(),
        Some("File"),
        "Alt+F must open the File menu overlay"
    );
    let mut ui = simulator(app.view(win));
    assert!(
        ui.find("New Project").is_ok(),
        "the File menu overlay must list New Project"
    );
    assert!(
        ui.find("Open...").is_ok(),
        "the File menu overlay must list Open..."
    );
    assert!(
        ui.find("Exit").is_ok(),
        "the File menu overlay must list Exit"
    );
}

#[test]
fn a_second_alt_letter_toggles_the_menu_closed() {
    let mut app = quiet_app();
    let win = win_id(&app);
    let alt_f = keypress(
        'f',
        iced::keyboard::key::Code::KeyF,
        iced::keyboard::Modifiers::ALT,
    );
    type_key(&mut app, win, alt_f.clone());
    assert_eq!(app.ui_state.alt_menu_open.as_deref(), Some("File"));
    type_key(&mut app, win, alt_f);
    assert_eq!(
        app.ui_state.alt_menu_open, None,
        "a second Alt+F must toggle the overlay closed"
    );
}

#[test]
fn another_root_switches_instead_of_stacking() {
    let mut app = quiet_app();
    let win = win_id(&app);
    type_key(
        &mut app,
        win,
        keypress(
            'f',
            iced::keyboard::key::Code::KeyF,
            iced::keyboard::Modifiers::ALT,
        ),
    );
    assert_eq!(app.ui_state.alt_menu_open.as_deref(), Some("File"));
    type_key(
        &mut app,
        win,
        keypress(
            'v',
            iced::keyboard::key::Code::KeyV,
            iced::keyboard::Modifiers::ALT,
        ),
    );
    assert_eq!(
        app.ui_state.alt_menu_open.as_deref(),
        Some("View"),
        "Alt+V while File is open must switch to the View menu"
    );
    let mut ui = simulator(app.view(win));
    assert!(
        ui.find("Zoom In").is_ok(),
        "the View menu overlay must list Zoom In"
    );
}

#[test]
fn escape_closes_the_menu_overlay() {
    let mut app = quiet_app();
    let win = win_id(&app);
    type_key(
        &mut app,
        win,
        keypress(
            'f',
            iced::keyboard::key::Code::KeyF,
            iced::keyboard::Modifiers::ALT,
        ),
    );
    assert_eq!(app.ui_state.alt_menu_open.as_deref(), Some("File"));
    let esc = iced::keyboard::Event::KeyPressed {
        key: iced::keyboard::Key::Named(iced::keyboard::key::Named::Escape),
        modified_key: iced::keyboard::Key::Named(iced::keyboard::key::Named::Escape),
        physical_key: iced::keyboard::key::Physical::Code(iced::keyboard::key::Code::Escape),
        location: iced::keyboard::Location::Standard,
        modifiers: iced::keyboard::Modifiers::NONE,
        text: None,
        repeat: false,
    };
    type_key(&mut app, win, esc);
    assert_eq!(
        app.ui_state.alt_menu_open, None,
        "Escape must close the Alt+letter menu overlay"
    );
}

#[test]
fn a_bound_alt_chord_does_not_open_a_menu() {
    let mut app = quiet_app();
    let win = win_id(&app);
    // Alt+A is a bound chord (annotate schematics) in the built-in
    // Altium profile — it resolves in the keymap and never reaches the
    // Alt+letter fallback.
    type_key(
        &mut app,
        win,
        keypress(
            'a',
            iced::keyboard::key::Code::KeyA,
            iced::keyboard::Modifiers::ALT,
        ),
    );
    assert_eq!(
        app.ui_state.alt_menu_open, None,
        "a chord-resolved Alt+letter must not open the menu overlay"
    );
}

#[test]
fn clicking_an_overlay_row_dispatches_its_menu_message() {
    let mut app = quiet_app();
    // Open a board first: the no-tab start page also carries a "New
    // Project" button, and `find` matches it before the overlay row.
    // With a tab open, the overlay's row is the only match.
    let path = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .join("fixtures/verifiable/real_analog_synth_2layer.snxpcb");
    let content = std::fs::read_to_string(&path).expect("read PCB fixture");
    let snx = oxide_types::format::SnxPcb::parse(&content).expect("parse PCB fixture");
    drop(
        app.update(Message::File(oxide_app::app::FileMsg::PcbOpenFinished {
            path,
            title: "real_analog_synth_2layer".to_string(),
            result: Ok(Box::new(snx.board)),
        })),
    );
    let win = win_id(&app);
    type_key(
        &mut app,
        win,
        keypress(
            'f',
            iced::keyboard::key::Code::KeyF,
            iced::keyboard::Modifiers::ALT,
        ),
    );
    let mut ui = simulator(app.view(win));
    ui.click("New Project").ok();
    let messages: Vec<_> = ui.into_messages().collect();
    assert!(
        messages.iter().any(|m| matches!(
            m,
            Message::Menu(oxide_app::menu_bar::MenuMessage::NewProject)
        )),
        "the overlay row must dispatch the same MenuMessage as the mouse dropdown, got {messages:#?}"
    );
}
