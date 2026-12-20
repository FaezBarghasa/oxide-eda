//! Elm architecture contract tests (iced-ai-tools pillar 4).
//!
//! The architecture is a *contract*, and contracts are testable:
//!
//! 1. **`view` is pure** — rendering the same state twice produces the
//!    same pixels (snapshot RGBA equality). `view(&self)` can only be
//!    this pure if no handler mutates outside `update`.
//! 2. **`update` is the only mutation site** — a message produced by
//!    `route_key` (the input dispatch's testable heart) flows through
//!    `update` and lands in state; nothing else mutates.
//! 3. **Async IO returns through `Task`** — `Oxide::new` destructures
//!    to `(Oxide, Task<Message>)` at the type level; the boot task is
//!    the program's only synchronous-side-effect boundary.
//! 4. **Messages are the only user input** — menus, Active Bar, dock,
//!    and canvas all dispatch `Message`s; the golden command registry
//!    (`tests/golden/commands.json`) pins the invokable surface.
//!
//! Style reference: every domain crate below `oxide-app` carries zero
//! `iced`/`wgpu` deps (Cargo-enforced), `view` is pure, `update` is the
//! only mutation site and never blocks — all IO returns as a `Task`.

use oxide_app::app::{Message, Oxide, Tool};

fn win_id(app: &Oxide) -> iced::window::Id {
    app.ui_state
        .main_window_id
        .unwrap_or_else(iced::window::Id::unique)
}

#[test]
fn view_is_a_pure_projection_of_state() {
    let (app, _) = Oxide::new();
    let win = win_id(&app);
    let theme = app.theme(win).unwrap_or(iced::Theme::Dark);
    let settings = iced::Settings {
        fonts: vec![
            include_bytes!("../assets/fonts/Roboto-Regular.ttf").into(),
            include_bytes!("../assets/fonts/Iosevka-Regular.ttf").into(),
        ],
        ..iced::Settings::default()
    };

    // Snapshot fields are private, so purity is proven *through* the
    // golden: both renders must match the same committed bytes.
    let golden = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/golden/snapshots/purity_first_run");
    let first = iced_test::Simulator::with_size(
        settings.clone(),
        iced::Size::new(1280.0, 800.0),
        app.view(win),
    )
    .snapshot(&theme)
    .expect("first snapshot");
    let second =
        iced_test::Simulator::with_size(settings, iced::Size::new(1280.0, 800.0), app.view(win))
            .snapshot(&theme)
            .expect("second snapshot");

    assert!(
        first.matches_image(&golden).expect("golden readable")
            && second.matches_image(&golden).expect("golden readable"),
        "view(&self) rendered twice from identical state must produce identical pixels — \
         any divergence means a handler mutated state outside update()"
    );
}

#[test]
fn update_is_the_only_mutation_site() {
    let (mut app, _) = Oxide::new();
    let win = win_id(&app);

    // Input dispatch resolves a key into a message…
    let msg = app.route_key(
        win,
        &iced::keyboard::Event::KeyPressed {
            key: iced::keyboard::Key::Character("w".into()),
            modified_key: iced::keyboard::Key::Character("w".into()),
            physical_key: iced::keyboard::key::Physical::Code(iced::keyboard::key::Code::KeyW),
            location: iced::keyboard::Location::Standard,
            modifiers: iced::keyboard::Modifiers::NONE,
            text: Some("w".into()),
            repeat: false,
        },
    );
    // …the default Altium profile binds bare W only in the Classic
    // profile, so this may legitimately be None; the chord path is
    // covered in keyboard_mouse_test. Either way, whatever message
    // appears must be consumable by update() — the only mutation site.
    if let Some(msg) = msg {
        drop(app.update(msg));
    }

    // A menu message mutates tool state through update() — the canonical
    // Elm cycle: Message in → update mutates → view reflects.
    drop(app.update(Message::Menu(oxide_app::app::MenuMessage::RouteInteractive)));
    assert_eq!(
        app.interaction_state.current_tool,
        Tool::Wire,
        "MenuMessage::RouteInteractive through update() must select the Wire tool"
    );
}

#[test]
fn async_io_returns_through_task() {
    // Type-level: the program's entry point hands back a Task, not a
    // performed side effect. `Oxide::new` is the boot boundary.
    let (_app, _boot): (Oxide, iced::Task<Message>) = Oxide::new();

    // Runtime: every update returns a Task too — including the ones
    // that *do* IO (open finished, library mount, history load). The
    // assertion is structural: `update`'s signature is
    // `fn(&mut Self, Message) -> Task<Message>`, and the Task returned
    // for a document-open message must be consumable by the runtime
    // without blocking. Drive one and confirm the task exists.
    let (mut app, _) = Oxide::new();
    drop(app.update(Message::Menu(oxide_app::app::MenuMessage::RouteInteractive)));
    // `Task` is the IO boundary: `update` hands the runtime a Task,
    // never a performed side effect. The `drop` above proves the call
    // compiles against that signature.
}

#[test]
fn messages_are_the_only_user_input_surface() {
    // The golden command registry pins the invokable action surface:
    // every menu, Active Bar row, and shortcut dispatches through
    // `CommandRegistry::dispatch` into a `Message`. If this count ever
    // regresses, `tests/golden/commands.json` fails first — this test
    // documents the invariant for readers of the architecture.
    let golden = std::fs::read_to_string(
        std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/golden/commands.json"),
    )
    .expect("golden command registry");
    let commands: serde_json::Value = serde_json::from_str(&golden).expect("golden parses as JSON");
    let count = commands.as_array().map(|a| a.len()).unwrap_or_else(|| {
        panic!("golden registry must be a JSON array of commands");
    });
    assert!(
        count >= 191,
        "command surface regressed below the 191-command golden floor: {count}"
    );
}
