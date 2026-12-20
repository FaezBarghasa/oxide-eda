//! Per-dock empty-state snapshot suite (H2H-PLAN Phase A4).
//!
//! F3 found "no empty/loading state surfaces — cold start is chrome
//! over void". The audit below proves each named dock fills its void,
//! pinned by a committed golden:
//!
//! | Dock        | Empty state                                              | Golden |
//! |-------------|----------------------------------------------------------|--------|
//! | Projects    | "No project open" + "File > Open to begin"                | `projects_empty` |
//! | Messages    | "No runtime messages yet" + log hint + **latency brag**   | `messages_empty` |
//! | DRC         | "No DRC violations detected. Click 'Run DRC (F9)'…"       | `drc_empty` |
//! | ERC         | "No ERC diagnostics yet" + "Run ERC to populate…"         | `erc_empty` |
//! | Canvas      | first-run tour landing card ("Welcome to Oxide" + the    | `first_run_main_window` |
//! |             | three gestures)                                          | (existing golden in |
//! |             |                                                          | `visual_snapshot_test`) |
//!
//! The Messages brag is the published benchmark (benchmark_results.json:
//! DRC T1 ~3.5 ms on the 2-layer spine board vs KiCad 10 1.6–2.3 s),
//! not an invented number.
//!
//! First run (or `UPDATE` after an intentional redesign): delete the
//! golden and re-run — `matches_image`/`matches_hash` recreate missing
//! goldens and pass.

use iced_test::Simulator;
use oxide_app::app::Oxide;
use oxide_app::panels::{self, PanelKind};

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

/// A fresh `Oxide` is the empty state for every dock: no project, no
/// diagnostics, no violations. Render each named dock's empty state and
/// pin it.
#[test]
fn snapshot_projects_empty_state() {
    let app = Oxide::new().0;
    let ctx = &app.document_state.panel_ctx;
    assert!(
        ctx.project_tree.is_empty(),
        "fresh app must have no project"
    );
    assert_snapshot(
        "projects_empty",
        &app,
        panels::view_panel(PanelKind::Projects, ctx),
    );
}

#[test]
fn snapshot_messages_empty_state_with_latency_brag() {
    let app = Oxide::new().0;
    let ctx = &app.document_state.panel_ctx;
    assert!(
        ctx.diagnostics.is_empty(),
        "fresh app must have no runtime messages"
    );
    let element = panels::view_panel(PanelKind::Messages, ctx);
    // Structural proof the brag renders (the golden pins its pixels).
    let mut ui = iced_test::simulator(element);
    assert!(
        ui.find("Engine idle — DRC on the 2-layer spine board: ~3.5 ms (KiCad 10: 1.6–2.3 s)")
            .is_ok(),
        "Messages empty state must carry the latency brag"
    );
    drop(ui);
    assert_snapshot(
        "messages_empty",
        &app,
        panels::view_panel(PanelKind::Messages, ctx),
    );
}

#[test]
fn snapshot_drc_empty_state() {
    let app = Oxide::new().0;
    let ctx = &app.document_state.panel_ctx;
    assert!(
        ctx.drc_violations.is_empty(),
        "fresh app must have no DRC violations"
    );
    assert_snapshot("drc_empty", &app, panels::view_panel(PanelKind::Drc, ctx));
}

#[test]
fn snapshot_erc_empty_state() {
    let app = Oxide::new().0;
    let ctx = &app.document_state.panel_ctx;
    assert!(
        ctx.erc_diagnostics.is_empty(),
        "fresh app must have no ERC diagnostics"
    );
    assert_snapshot("erc_empty", &app, panels::view_panel(PanelKind::Erc, ctx));
}

/// The canvas tour landing is the first-run tour card over the main
/// window — already pinned by `visual_snapshot_test::
/// snapshot_first_run_main_window`. This test proves the card is part
/// of that rendered surface (widget-tree assertion, no second golden).
#[test]
fn canvas_tour_landing_renders_on_first_run() {
    let (app, _) = Oxide::new();
    let mut ui = iced_test::simulator(app.view(win_id(&app)));
    assert!(
        ui.find("Welcome to Oxide").is_ok(),
        "first-run tour landing card must render on a fresh app"
    );
}
