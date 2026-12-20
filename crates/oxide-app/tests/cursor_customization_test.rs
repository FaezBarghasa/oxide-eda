//! OrCAD X 26.1 canvas cursor customization (H2H-PLAN Phase C5).
//!
//! Gates:
//! 1. Pure geometry: `cursor_half_arms` gives Cross 4 diagonal arms,
//!    Octal 8 arms at 45° steps, InfiniteCross 4 axis arms; a 45°
//!    angle rotates Cross onto the axes.
//! 2. The Appearance pane mounts the Canvas Cursor section
//!    (Style / Colour / Angle selectors).
//! 3. Draft → Save commits the live cursor fields AND persists them
//!    (#629 draft-only rule); Discard reverts.

use iced_test::simulator;
use oxide_app::app::{Message, Oxide, PreferencesMsg};
use oxide_app::preferences::PrefMsg;
use oxide_app::render_config::{CursorAngle, CursorColor, CursorStyle, cursor_half_arms};

fn win_id(app: &Oxide) -> iced::window::Id {
    app.ui_state
        .main_window_id
        .unwrap_or_else(iced::window::Id::unique)
}

#[test]
fn test_cursor_half_arms_geometry() {
    let cross = cursor_half_arms(CursorStyle::Cross, 0.0);
    assert_eq!(cross.len(), 4, "Cross has 4 diagonal half-arms");
    for [x, y] in &cross {
        assert!(
            (x.abs() - y.abs()).abs() < 1e-6,
            "Cross arms must lie on the diagonals, got [{x}, {y}]"
        );
        assert!((x * x + y * y - 1.0).abs() < 1e-6, "arms are unit length");
    }

    let octal = cursor_half_arms(CursorStyle::Octal, 0.0);
    assert_eq!(octal.len(), 8, "Octal has 8 half-arms at 45° steps");
    assert!(octal.contains(&[1.0, 0.0]), "Octal includes due east");

    let infinite = cursor_half_arms(CursorStyle::InfiniteCross, 0.0);
    assert_eq!(infinite.len(), 4);
    assert!(
        infinite.contains(&[0.0, -1.0]),
        "InfiniteCross includes due north"
    );
    assert!(
        infinite.contains(&[1.0, 0.0]),
        "InfiniteCross includes due east"
    );

    // Rotating Cross by 45° lands its arms on the axes.
    let rotated = cursor_half_arms(CursorStyle::Cross, 45.0);
    let on_axis = rotated
        .iter()
        .any(|[x, y]| x.abs() < 1e-5 && (y.abs() - 1.0).abs() < 1e-5);
    assert!(
        on_axis,
        "Cross rotated 45° must have a vertical arm: {rotated:?}"
    );
}

#[test]
fn test_cursor_preset_tokens_roundtrip_and_nearest_angle() {
    for c in CursorColor::ALL {
        assert_eq!(
            CursorColor::from_token(c.token()),
            *c,
            "colour token roundtrips"
        );
    }
    assert_eq!(CursorColor::from_token("bogus"), CursorColor::Gray);
    assert_eq!(CursorAngle::from_degrees(44.0), CursorAngle::Deg45);
    assert_eq!(CursorAngle::from_degrees(0.0), CursorAngle::Deg0);
    assert_eq!(CursorAngle::from_degrees(90.0), CursorAngle::Deg90);
}

#[test]
fn test_cursor_section_mounts_and_saves() {
    let (mut app, _) = Oxide::new();
    app.ui_state.preferences_open = true;

    let mut sim = simulator(app.view(win_id(&app)));
    let theme = app.theme(win_id(&app)).unwrap_or(iced::Theme::Dark);
    let _snap = sim.snapshot(&theme); // warm: build the widget tree
    assert!(
        sim.find("Canvas Cursor").is_ok(),
        "the Appearance pane must mount the Canvas Cursor section"
    );
    assert!(
        sim.find("Cursor Style").is_ok(),
        "the cursor style row must be mounted"
    );
    assert!(
        sim.find("Cursor Colour").is_ok(),
        "the cursor colour row must be mounted"
    );
    assert!(
        sim.find("Cursor Angle").is_ok(),
        "the cursor angle row must be mounted"
    );
    drop(sim);

    // Draft changes — draft-only (#629): live fields unchanged.
    drop(app.update(Message::Preferences(PreferencesMsg::Inner(
        PrefMsg::DraftCursorStyle(CursorStyle::Octal),
    ))));
    drop(app.update(Message::Preferences(PreferencesMsg::Inner(
        PrefMsg::DraftCursorColor(CursorColor::Cyan),
    ))));
    drop(app.update(Message::Preferences(PreferencesMsg::Inner(
        PrefMsg::DraftCursorAngle(CursorAngle::Deg30),
    ))));
    assert_eq!(
        app.ui_state.cursor_style,
        CursorStyle::Cross,
        "live style waits for Save"
    );
    assert_eq!(
        app.ui_state.cursor_color,
        CursorColor::Gray,
        "live colour waits for Save"
    );
    assert!(
        (app.ui_state.cursor_angle_deg - 0.0).abs() < 1e-6,
        "live angle waits for Save"
    );
    assert!(
        app.ui_state.preferences_dirty,
        "pending cursor changes must mark dirty"
    );

    // Save commits + persists.
    drop(app.update(Message::Preferences(PreferencesMsg::Inner(PrefMsg::Save))));
    assert_eq!(app.ui_state.cursor_style, CursorStyle::Octal);
    assert_eq!(app.ui_state.cursor_color, CursorColor::Cyan);
    assert!((app.ui_state.cursor_angle_deg - 30.0).abs() < 1e-6);
    assert_eq!(
        oxide_app::fonts::read_cursor_style_pref(),
        CursorStyle::Octal
    );
    assert_eq!(
        oxide_app::fonts::read_cursor_color_pref(),
        CursorColor::Cyan
    );
    assert!((oxide_app::fonts::read_cursor_angle_pref() - 30.0).abs() < 1e-6);

    // Restore defaults so the test does not leak into other runs.
    oxide_app::fonts::write_cursor_style_pref(CursorStyle::Cross);
    oxide_app::fonts::write_cursor_color_pref(CursorColor::Gray);
    oxide_app::fonts::write_cursor_angle_pref(0.0);
}
