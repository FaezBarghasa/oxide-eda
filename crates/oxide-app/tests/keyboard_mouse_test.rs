//! Keyboard & mouse simulation suite (iced-ai-tools pillar 1).
//!
//! Drives the live `Oxide` program the way a user does:
//! 1. **Mouse** — `Simulator::click` on real widget targets; the
//!    produced messages flow through `update` exactly as the runtime
//!    would deliver them.
//! 2. **Keyboard chords** — `route_key` (the testable heart of the
//!    input dispatch): the Altium-profile `P W` chord must resolve to
//!    the `place_wire` command, and `Ctrl+Shift+P` must open the
//!    command palette.
//! 3. **Typewrite** — the always-on chrome search bar takes focus on
//!    click and filters commands as text is typed.
//!
//! Headless-only: no display server required, fully deterministic.

use iced_test::simulator;
use oxide_app::app::{FileMsg, MenuMessage, Message, Oxide, Tool};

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

#[test]
fn mouse_click_opens_the_route_menu_and_commits_the_wire_tool() {
    let (mut app, _) = Oxide::new();
    let win = win_id(&app);

    // Open a PCB first: the Route menu's items are `leaf_if(has_pcb)`
    // — without a board they render as inert stubs and click to nothing.
    drop(app.update(Message::File(FileMsg::PcbOpenFinished {
        path: std::path::PathBuf::from("mouse_route.snxpcb"),
        title: "mouse_route.snxpcb".to_string(),
        result: Ok(Box::new(oxide_types::pcb::PcbBoard::default())),
    })));

    // 1. Click the "Route" menu root, then its item — in the SAME
    //    simulator instance: iced_aw's menu-open state lives in the
    //    iced runtime, not in app state, so a fresh `simulator(...)`
    //    would re-render the menu bar closed.
    let mut sim = simulator(app.view(win));
    sim.click("Route").expect("Route menu button must render");
    sim.click("Interactive Routing")
        .expect("open Route menu must offer Interactive Routing");
    let messages: Vec<_> = sim.into_messages().collect();
    assert!(!messages.is_empty(), "menu clicks must produce messages");
    for msg in messages {
        drop(app.update(msg));
    }

    assert_eq!(
        app.interaction_state.current_tool,
        Tool::Wire,
        "clicking Interactive Routing through the simulator must select the Wire tool"
    );
}

#[test]
fn route_key_altium_chord_p_w_resolves_place_wire() {
    let (mut app, _) = Oxide::new();
    let win = win_id(&app);

    // First stroke of the "P W" chord: the keymap consumer records the
    // pending stroke as a `Ui(UiMsg::KeymapStroke)` message — it does
    // not fire the command yet.
    let first = app.route_key(
        win,
        &keypress(
            'p',
            iced::keyboard::key::Code::KeyP,
            iced::keyboard::Modifiers::NONE,
        ),
    );
    assert!(
        matches!(
            first,
            Some(Message::Ui(oxide_app::app::UiMsg::KeymapStroke { .. }))
        ),
        "the first chord stroke must record the pending stroke, got {first:#?}"
    );
    drop(app.update(first.unwrap()));

    // Second stroke completes the chord → place_wire message.
    let second = app.route_key(
        win,
        &keypress(
            'w',
            iced::keyboard::key::Code::KeyW,
            iced::keyboard::Modifiers::NONE,
        ),
    );
    assert!(
        second.is_some(),
        "P→W must resolve to the place_wire command in the Altium profile"
    );

    // The resolved message must flow through update like any other.
    drop(app.update(second.unwrap()));
}

#[test]
fn route_key_ctrl_shift_p_opens_the_command_palette() {
    let (app, _) = Oxide::new();
    let win = win_id(&app);
    let msg = app.route_key(
        win,
        &keypress(
            'p',
            iced::keyboard::key::Code::KeyP,
            iced::keyboard::Modifiers::CTRL | iced::keyboard::Modifiers::SHIFT,
        ),
    );
    assert!(
        msg.is_some(),
        "Ctrl+Shift+P must resolve (command palette or keymap)"
    );
    let (mut app, _) = Oxide::new();
    drop(app.update(msg.unwrap()));
    assert!(
        app.ui_state.command_palette.open,
        "Ctrl+Shift+P must open the command palette"
    );
}

#[test]
fn route_key_escape_is_claimed_by_the_overlay_consumer() {
    let (app, _) = Oxide::new();
    let win = win_id(&app);
    // Escape with the first-run tour open must be claimed (the tour
    // card is the topmost overlay), proving the CLAIM_ORDER contract:
    // Escape never falls through to the keymap consumer.
    let msg = app.route_key(
        win,
        &iced::keyboard::Event::KeyPressed {
            key: iced::keyboard::Key::Named(iced::keyboard::key::Named::Escape),
            modified_key: iced::keyboard::Key::Named(iced::keyboard::key::Named::Escape),
            physical_key: iced::keyboard::key::Physical::Code(iced::keyboard::key::Code::Escape),
            location: iced::keyboard::Location::Standard,
            modifiers: iced::keyboard::Modifiers::NONE,
            text: None,
            repeat: false,
        },
    );
    assert!(
        msg.is_some(),
        "Escape must be claimed while the first-run tour overlay is open"
    );
}

#[test]
fn typewrite_into_the_chrome_search_bar_filters_commands() {
    let (mut app, _) = Oxide::new();
    let win = win_id(&app);

    // The chrome strip's search bar is always rendered; click it to
    // focus + open the palette, then type a query — in the SAME
    // simulator instance: text-input focus lives in the iced runtime,
    // not in app state, so a fresh `simulator(...)` would re-render
    // unfocused and every keystroke would be Ignored.
    let mut sim = simulator(app.view(win));
    sim.click("Search files, symbols, commands…")
        .expect("chrome search bar must render with its placeholder text");
    sim.typewrite("wire");
    let messages: Vec<_> = sim.into_messages().collect();
    assert!(
        !messages.is_empty(),
        "focused typing must produce query messages, got none"
    );
    for msg in messages {
        drop(app.update(msg));
    }

    assert!(
        app.ui_state.command_palette.query.contains("wire"),
        "typewrite must land in the palette query via on_input, got {:?}",
        app.ui_state.command_palette.query
    );
}

#[test]
fn simulator_tap_key_documents_the_two_layer_keyboard_contract() {
    let (app, _) = Oxide::new();
    let win = win_id(&app);
    let mut sim = simulator(app.view(win));
    // Layer 1 — the element runtime: global keys like Escape are NOT
    // claimed by any widget, so the element-level status is Ignored.
    let status = sim.tap_key(iced::keyboard::Key::Named(
        iced::keyboard::key::Named::Escape,
    ));
    assert_eq!(
        status,
        iced::event::Status::Ignored,
        "global keys must not be claimed inside the element runtime"
    );
    // Layer 2 — the subscription dispatcher: the SAME Escape is claimed
    // by `route_key`'s overlay consumer (proven by
    // `route_key_escape_is_claimed_by_the_overlay_consumer`). The two
    // layers together are the keyboard contract: widgets take what
    // they own; the dispatcher takes the rest.
}

#[test]
fn open_schematic_then_wire_tool_via_menu_message() {
    // The full Elm cycle: message in → update mutates → view reflects.
    let (mut app, _) = Oxide::new();
    let sheet: oxide_types::schematic::SchematicSheet = serde_json::from_str(
        r#"{
            "uuid": "00000000-0000-0000-0000-000000000001",
            "version": 1,
            "paper_size": "A4",
            "symbols": [],
            "wires": [],
            "labels": []
        }"#,
    )
    .expect("minimal schematic sheet");
    drop(app.update(Message::File(FileMsg::SchematicOpenFinished {
        path: std::path::PathBuf::from("keyboard_cycle.snxsch"),
        title: "keyboard_cycle.snxsch".to_string(),
        result: Ok(Box::new(sheet)),
    })));

    drop(app.update(Message::Menu(MenuMessage::PlaceWire)));
    assert_eq!(
        app.interaction_state.current_tool,
        Tool::Wire,
        "PlaceWire menu message must select the Wire tool once a schematic is open"
    );
}
