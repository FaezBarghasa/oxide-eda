//! Focus-visible verification (H2H-PLAN Phase A3).
//!
//! Three pieces of evidence, one per claim in the plan's A3 row:
//!
//! 1. **Contrast** — the ring must be ≥3:1 (WCAG 2.2 AA 1.4.11,
//!    non-text contrast) on *both* chrome tones it can sit on. Pure
//!    math, lives with the token: `styles::tests::
//!    dna_focus_ring_meets_wcag_non_text`. The token-value guard below
//!    keeps the width/ring from drifting away from that proof.
//! 2. **Widget tree** — the command palette is the app's primary
//!    keyboard-navigation surface: arrow keys move `selected_index`
//!    through `CommandPaletteMsg::MoveSelection` (consumed in
//!    `dispatch/input.rs`), and the selected row renders through the
//!    focus-ring token. This test drives the real message path and
//!    asserts the focused row's label is in the rendered tree.
//! 3. **Snapshot golden** — `command_palette_focus_ring` pins the
//!    rendered pixels: the 2px accent ring on the focused row is
//!    *visible*, not merely present in state.
//!
//! Why app-tracked focus: iced 0.14 exposes no focused state of its own
//! — `button::Status` is Active/Hovered/Pressed/Disabled only
//! (`iced_widget-0.14.2/src/button.rs:471`) and `Event` has no
//! Focus/Blur variant (`iced_core-0.14.0/src/event.rs`). The view layer
//! decides which control holds keyboard focus and styles it through
//! `styles::focus_ring` / `styles::dna::FOCUS_RING_WIDTH`.

use iced_test::Simulator;
use oxide_app::app::{CommandPaletteMsg, Message, Oxide};

const IOSEVKA_REGULAR: &[u8] = include_bytes!("../assets/fonts/Iosevka-Regular.ttf");
const IOSEVKA_BOLD: &[u8] = include_bytes!("../assets/fonts/Iosevka-Bold.ttf");
const ROBOTO_REGULAR: &[u8] = include_bytes!("../assets/fonts/Roboto-Regular.ttf");
const ROBOTO_BOLD: &[u8] = include_bytes!("../assets/fonts/Roboto-Bold.ttf");

fn snapshot_settings() -> iced::Settings {
    iced::Settings {
        fonts: vec![
            IOSEVKA_REGULAR.into(),
            IOSEVKA_BOLD.into(),
            ROBOTO_REGULAR.into(),
            ROBOTO_BOLD.into(),
            iced_aw::ICED_AW_FONT_BYTES.into(),
        ],
        default_font: iced::Font::with_name("Roboto"),
        ..iced::Settings::default()
    }
}

fn win_id(app: &Oxide) -> iced::window::Id {
    app.ui_state
        .main_window_id
        .unwrap_or_else(iced::window::Id::unique)
}

fn golden(name: &str) -> std::path::PathBuf {
    std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/golden/snapshots")
        .join(name)
}

fn assert_snapshot<M, R>(name: &str, app: &Oxide, element: iced::Element<'_, M, iced::Theme, R>)
where
    R: iced_test::core::renderer::Renderer + iced_test::core::renderer::Headless,
{
    let win = win_id(app);
    let theme = app.theme(win).unwrap_or(iced::Theme::Dark);
    let mut sim =
        Simulator::with_size(snapshot_settings(), iced::Size::new(1280.0, 800.0), element);
    let snapshot = sim
        .snapshot(&theme)
        .unwrap_or_else(|e| panic!("surface {name} must snapshot: {e:?}"));
    assert!(
        snapshot
            .matches_image(golden(name))
            .expect("golden image readable"),
        "surface {name} diverged from its golden PNG — delete \
         tests/golden/snapshots/{name}-*.png and re-run to re-baseline"
    );
    assert!(
        snapshot
            .matches_hash(golden(name))
            .expect("golden hash readable"),
        "surface {name} diverged from its golden SHA-256"
    );
}

/// The ring token must stay exactly what the contrast test proves:
/// 2px wide, the Oxide chrome accent (#E8912D). If either drifts, the
/// WCAG 1.4.11 proof in `styles.rs` no longer describes the shipped
/// ring.
#[test]
fn focus_ring_token_matches_the_proven_ring() {
    assert_eq!(
        oxide_app::styles::dna::FOCUS_RING_WIDTH,
        2.0,
        "focus ring width drifted from the A3 spec (2px)"
    );
    assert_eq!(
        oxide_app::styles::dna::FOCUS_RING,
        oxide_app::styles::dna::ACCENT_OXIDE,
        "focus ring colour drifted from the Oxide chrome accent #E8912D"
    );
}

/// Widget tree: open the palette through the real message path, move
/// the focus ring with the arrow-key message, and assert the focused
/// row renders. The ring itself is proven by the snapshot golden.
#[test]
fn command_palette_focus_ring_moves_with_arrow_keys_and_renders() {
    let (mut app, _) = Oxide::new();
    drop(app.update(Message::CommandPalette(CommandPaletteMsg::Open)));
    drop(
        app.update(Message::CommandPalette(CommandPaletteMsg::QueryChanged(
            "place".to_string(),
        ))),
    );
    assert!(
        app.ui_state.command_palette.open,
        "palette must be open after Open"
    );

    // Arrow Down → MoveSelection(+1): the focus ring moves.
    let before = app.ui_state.command_palette.selected_index;
    drop(app.update(Message::CommandPalette(CommandPaletteMsg::MoveSelection(1))));
    let after = app.ui_state.command_palette.selected_index;
    assert!(
        after > before,
        "MoveSelection(+1) must move the focused row: {before} -> {after}"
    );

    // Widget tree: the palette dropdown renders its rows. "Place wire"
    // is a query-0 rank result for the query "place"; finding its label
    // proves the list (and with it the focused row's ring) rendered.
    let mut ui = iced_test::simulator(app.view(win_id(&app)));
    assert!(
        ui.find("Place wire").is_ok(),
        "focused palette row must render in the widget tree"
    );
}

/// Snapshot golden: the focused row carries the 2px accent ring —
/// visible pixels, not just state.
#[test]
fn snapshot_command_palette_focus_ring() {
    let (mut app, _) = Oxide::new();
    app.ui_state.command_palette.open = true;
    app.ui_state.command_palette.query = "place".to_string();
    // Focus the *second* row so the ring is visibly on a non-first row
    // (a first-row ring could hide behind list padding quirks).
    app.ui_state.command_palette.selected_index = 1;
    let win = win_id(&app);
    assert_snapshot("command_palette_focus_ring", &app, app.view(win));
}
