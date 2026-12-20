//! OrCAD X 26.1 RoutingHUD color schemes (H2H-PLAN Phase C4).
//!
//! Gates:
//! 1. The Appearance pane mounts the "Routing HUD ▸ Color Scheme"
//!    selector with the four OrCAD schemes (widget-tree).
//! 2. Draft → Save commits the live scheme AND persists it to
//!    `prefs.json` (the #629 rule: draft-only until Save).
//! 3. The routing HUD overlay renders per scheme — the HighContrast
//!    overlay mounts its net/layer text through a fresh simulator.

use iced_test::simulator;
use oxide_app::app::{Message, Oxide, PreferencesMsg};
use oxide_app::panels::routing_hud_overlay::view_routing_hud;
use oxide_app::preferences::PrefMsg;
use oxide_types::routing_hud::{HudColorScheme, RoutingHudState, RoutingMode};

fn win_id(app: &Oxide) -> iced::window::Id {
    app.ui_state
        .main_window_id
        .unwrap_or_else(iced::window::Id::unique)
}

fn hud_state(scheme: HudColorScheme) -> RoutingHudState {
    RoutingHudState {
        active_net: "VCC_3V3".to_string(),
        layer: "F.Cu".to_string(),
        track_width_mm: 0.25,
        via_diameter_mm: 0.6,
        via_hole_mm: 0.3,
        clearance_mm: 0.2,
        routed_length_mm: 12.5,
        mode: RoutingMode::PushAndShove,
        scheme,
    }
}

#[test]
fn test_hud_color_scheme_selector_mounts_and_saves() {
    let (mut app, _) = Oxide::new();
    // Open Preferences — default nav is Appearance (bootstrap).
    app.ui_state.preferences_open = true;

    // The Routing HUD section + scheme selector row must be mounted.
    // (The pick_list's selected label is drawn via `fill_text` inside
    // the widget's own draw pass, not a `text` widget — the row label
    // is the widget-tree proof the section renders.)
    let mut sim = simulator(app.view(win_id(&app)));
    let theme = app.theme(win_id(&app)).unwrap_or(iced::Theme::Dark);
    let _snap = sim.snapshot(&theme); // warm: build the widget tree
    assert!(
        sim.find("Routing HUD").is_ok(),
        "the Appearance pane must mount the Routing HUD section"
    );
    assert!(
        sim.find("Color Scheme").is_ok(),
        "the Appearance pane must mount the scheme selector row"
    );
    assert!(
        sim.find(
            "Palette of the cursor-anchored routing HUD shown while routing. Applies on Save."
        )
        .is_ok(),
        "the scheme row must carry its Save-semantics note"
    );
    drop(sim);

    // Draft change: pick HighContrast. Draft-only (#629) — the live
    // field must NOT change before Save.
    drop(app.update(Message::Preferences(PreferencesMsg::Inner(
        PrefMsg::DraftHudColorScheme(HudColorScheme::HighContrast),
    ))));
    assert_eq!(
        app.ui_state.preferences_draft_hud_color_scheme,
        HudColorScheme::HighContrast
    );
    assert_eq!(
        app.ui_state.hud_color_scheme,
        HudColorScheme::DarkOxide,
        "the live field must not change before Save (#629)"
    );
    assert!(
        app.ui_state.preferences_dirty,
        "a pending scheme change must mark the dialog dirty"
    );

    // Save commits the live scheme AND persists it.
    drop(app.update(Message::Preferences(PreferencesMsg::Inner(PrefMsg::Save))));
    assert_eq!(app.ui_state.hud_color_scheme, HudColorScheme::HighContrast);
    assert_eq!(
        oxide_app::fonts::read_hud_color_scheme_pref(),
        HudColorScheme::HighContrast,
        "Save must persist the scheme to prefs.json"
    );

    // Restore the default so the test does not leak into other runs.
    oxide_app::fonts::write_hud_color_scheme_pref(HudColorScheme::DarkOxide);
}

#[test]
fn test_routing_hud_overlay_renders_per_scheme() {
    // Every scheme renders its overlay without panicking, and the
    // net/layer text mounts (structural check through a fresh
    // simulator per scheme).
    for scheme in HudColorScheme::ALL {
        let hud = hud_state(*scheme);
        let mut sim = simulator(view_routing_hud(&hud));
        let theme = iced::Theme::Dark;
        let _snap = sim.snapshot(&theme);
        assert!(
            sim.find("Net: VCC_3V3").is_ok(),
            "the {} scheme overlay must mount its net text",
            scheme.label()
        );
        assert!(
            sim.find("  [F.Cu]").is_ok(),
            "the {} scheme overlay must mount its layer text",
            scheme.label()
        );
        drop(sim);
    }
}

#[test]
fn test_dark_oxide_palette_reproduces_pre_c4_dna_colors() {
    // The DarkOxide palette must byte-match the pre-C4 hardcoded HUD
    // dna colors: SURFACE_ELEVATED #484848, ACCENT_OXIDE_ELEVATED
    // #F5A642, TEXT_PRIMARY #DCDCDC, TEXT_MUTED_AA #ADADAD.
    let p = HudColorScheme::DarkOxide.colors();
    let f32_eq = |a: [f64; 3], b: [f32; 3]| (0..3).all(|i| (a[i] as f32 - b[i]).abs() < 1e-6);
    assert!(f32_eq(p.surface, [0x48 as f32 / 255.0; 3]));
    assert!(f32_eq(
        p.accent,
        [
            0xF5 as f32 / 255.0,
            0xA6 as f32 / 255.0,
            0x42 as f32 / 255.0
        ]
    ));
    assert!(f32_eq(p.text, [0xDC as f32 / 255.0; 3]));
    assert!(f32_eq(p.muted, [0xAD as f32 / 255.0; 3]));
}
