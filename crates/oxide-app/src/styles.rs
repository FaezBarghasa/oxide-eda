//! Custom Iced styles matching Altium Designer's dark theme chrome.
//!
//! All style functions are token-aware factories that accept `&ThemeTokens`
//! and return closures. This ensures every UI component picks up theme
//! changes in real time.

use iced::widget::{button, container};
use iced::{Background, Border, Color, Theme};
use oxide_types::theme::ThemeTokens;

// ─── Measured Design DNA Palette (AD24–AD26 Reference) ────────
// Pixel-sampled from ./reference/reference-pics/ (AD24_10, AD25_4, AD26_4, AD26_9).
pub mod dna {
    use iced::Color;

    pub const CHROME_BAR: Color = Color::from_rgb(
        0x40 as f32 / 255.0,
        0x40 as f32 / 255.0,
        0x40 as f32 / 255.0,
    );
    pub const SURFACE_PANEL: Color = Color::from_rgb(
        0x3B as f32 / 255.0,
        0x3B as f32 / 255.0,
        0x3B as f32 / 255.0,
    );
    pub const SURFACE_ELEVATED: Color = Color::from_rgb(
        0x48 as f32 / 255.0,
        0x48 as f32 / 255.0,
        0x48 as f32 / 255.0,
    );
    pub const SURFACE_SUNKEN: Color = Color::from_rgb(
        0x35 as f32 / 255.0,
        0x35 as f32 / 255.0,
        0x35 as f32 / 255.0,
    );
    pub const BORDER_HAIRLINE: Color = Color::from_rgb(
        0x22 as f32 / 255.0,
        0x22 as f32 / 255.0,
        0x22 as f32 / 255.0,
    );
    pub const BORDER_CONTROL: Color = Color::from_rgb(
        0x54 as f32 / 255.0,
        0x54 as f32 / 255.0,
        0x54 as f32 / 255.0,
    );
    pub const ACCENT_SELECTION: Color = Color::from_rgb(
        0x62 as f32 / 255.0,
        0x83 as f32 / 255.0,
        0xA2 as f32 / 255.0,
    );
    pub const STATUS_PASS: Color = Color::from_rgb(
        0x73 as f32 / 255.0,
        0x91 as f32 / 255.0,
        0x55 as f32 / 255.0,
    );
    pub const STATUS_WARN: Color = Color::from_rgb(
        0x9B as f32 / 255.0,
        0x65 as f32 / 255.0,
        0x48 as f32 / 255.0,
    );
    pub const TEXT_PRIMARY: Color = Color::from_rgb(
        0xDC as f32 / 255.0,
        0xDC as f32 / 255.0,
        0xDC as f32 / 255.0,
    );
    /// WCAG AA (>= 4.5:1) muted text on `SURFACE_PANEL` (#3B3B3B) and `CHROME_BAR` (#404040).
    pub const TEXT_MUTED_AA: Color = Color::from_rgb(
        0xAD as f32 / 255.0,
        0xAD as f32 / 255.0,
        0xAD as f32 / 255.0,
    );
    pub const ACCENT_OXIDE: Color = Color::from_rgb(
        0xE8 as f32 / 255.0,
        0x91 as f32 / 255.0,
        0x2D as f32 / 255.0,
    );
    /// WCAG AA (>= 4.5:1) oxide accent for text on `SURFACE_ELEVATED` (#484848).
    pub const ACCENT_OXIDE_ELEVATED: Color = Color::from_rgb(
        0xF5 as f32 / 255.0,
        0xA6 as f32 / 255.0,
        0x42 as f32 / 255.0,
    );
    /// H2H-PLAN Phase A3 — keyboard focus-visible ring width (2px).
    ///
    /// iced 0.14 exposes **no focused state**: `button::Status` is
    /// Active/Hovered/Pressed/Disabled only (`iced_widget-0.14.2/src/
    /// button.rs:471`) and `Event` has no Focus/Blur variant
    /// (`iced_core-0.14.0/src/event.rs`). Focus is therefore
    /// app-tracked per surface, and every focused control renders its
    /// ring through [`focus_ring`] / [`dna::FOCUS_RING_WIDTH`] — the
    /// single place the ring is defined.
    pub const FOCUS_RING_WIDTH: f32 = 2.0;
    /// The focus ring colour on the Oxide chrome: `#E8912D`
    /// (`ACCENT_OXIDE`). Themes override via their `accent` token;
    /// the ratio against both chrome tones (≥3:1) is asserted by
    /// `focus_visible_test`.
    pub const FOCUS_RING: Color = ACCENT_OXIDE;
    pub const SPACE_XS: f32 = 4.0;
    pub const SPACE_SM: f32 = 8.0;
    pub const SPACE_MD: f32 = 12.0;
    pub const TEXT_XS: f32 = 10.0;
    pub const TEXT_SM: f32 = 11.0;
    pub const TEXT_MD: f32 = 12.0;
    pub const PCB_CANVAS_BG: Color = Color::BLACK;
    pub const PCB_TOP_CU: Color = Color::from_rgb(1.0, 0.0, 0.0);
    pub const PCB_BOT_CU: Color = Color::from_rgb(0.0, 0.0, 0xFD as f32 / 255.0);
    pub const PCB_TOP_OVERLAY: Color = Color::from_rgb(1.0, 1.0, 0.0);
    pub const PCB_BOT_OVERLAY: Color = Color::from_rgb(
        0x80 as f32 / 255.0,
        0x80 as f32 / 255.0,
        0.0,
    );
    pub const PCB_TOP_PASTE: Color = Color::from_rgb(
        0x9E as f32 / 255.0,
        0x9E as f32 / 255.0,
        0x9E as f32 / 255.0,
    );
    pub const PCB_BOT_PASTE: Color = Color::from_rgb(
        0x55 as f32 / 255.0,
        0x8B as f32 / 255.0,
        0x8B as f32 / 255.0,
    );
    pub const PCB_TOP_MASK: Color = Color::from_rgb(0x80 as f32 / 255.0, 0.0, 0x80 as f32 / 255.0);
    pub const PCB_BOT_MASK: Color = Color::from_rgb(
        0x6A as f32 / 255.0,
        0x1B as f32 / 255.0,
        0x9A as f32 / 255.0,
    );
    pub const PCB_KEEPOUT: Color = Color::from_rgb(1.0, 0.0, 1.0);
    pub const STATUS_ERROR: Color = Color::from_rgb(0.95, 0.35, 0.35);
    pub const PCB_MULTI_PAD: Color = Color::from_rgb(
        0xC0 as f32 / 255.0,
        0xC0 as f32 / 255.0,
        0xC0 as f32 / 255.0,
    );
    pub const PCB_HOLE_TEAL: Color = Color::from_rgb(0.0, 0x91 as f32 / 255.0, 0x90 as f32 / 255.0);
    pub const PCB_DRC_VIOLATION: Color = Color::from_rgb(0.0, 1.0, 0.0);

    // Semantic overlay, tint, and status tokens (eliminates raw literals in views).
    pub const MODAL_BACKDROP: Color = Color::from_rgba(0.0, 0.0, 0.0, 0.55);
    pub const MODAL_SCRIM: Color = Color::from_rgba(0.0, 0.0, 0.0, 0.45);
    pub const DROP_SHADOW: Color = Color::from_rgba(0.0, 0.0, 0.0, 0.35);
    pub const CLOSE_HOVER_RED: Color = Color::from_rgba(0.78, 0.22, 0.22, 1.0);
    pub const SELECTION_BLUE: Color = Color::from_rgb(0.00, 0.47, 0.84);
    pub const SURFACE_TINT_SUBTLE: Color = Color::from_rgba(1.0, 1.0, 1.0, 0.025);
    pub const SURFACE_TINT_XS: Color = Color::from_rgba(1.0, 1.0, 1.0, 0.03);
    pub const SURFACE_TINT_SM: Color = Color::from_rgba(1.0, 1.0, 1.0, 0.04);
    pub const SURFACE_TINT_MD: Color = Color::from_rgba(1.0, 1.0, 1.0, 0.06);
    pub const SURFACE_TINT_LG: Color = Color::from_rgba(1.0, 1.0, 1.0, 0.10);
    pub const SURFACE_TINT_STRONG: Color = Color::from_rgba(1.0, 1.0, 1.0, 0.12);
    pub const BORDER_TINT_LIGHT: Color = Color::from_rgba(1.0, 1.0, 1.0, 0.40);
    pub const SEVERITY_ERROR: Color = Color::from_rgb(0.85, 0.25, 0.25);
    pub const SEVERITY_WARNING: Color = Color::from_rgb(0.95, 0.70, 0.15);
    pub const SEVERITY_INFO: Color = Color::from_rgb(0.30, 0.60, 0.95);
    pub const SEVERITY_OFF: Color = Color::from_rgb(0.35, 0.36, 0.42);
    pub const BADGE_ERROR_BG: Color = Color::from_rgba(0.85, 0.25, 0.25, 0.55);
    pub const BADGE_WARNING_BG: Color = Color::from_rgba(0.95, 0.70, 0.15, 0.55);
    pub const BADGE_INFO_BG: Color = Color::from_rgba(0.30, 0.55, 0.85, 0.55);
    pub const BADGE_OFF_BG: Color = Color::from_rgba(0.25, 0.70, 0.30, 0.35);
    pub const STATUS_OK_GREEN: Color = Color::from_rgb(0.25, 0.75, 0.35);
    pub const HIGHLIGHT_BLUE_TINT: Color = Color::from_rgba(0.40, 0.70, 1.00, 0.20);

    pub fn svg_check() -> iced::widget::svg::Handle {
        iced::widget::svg::Handle::from_memory(
            br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16"><polyline points="3,8.5 6.5,12 13,4.5" fill="none" stroke="#739155" stroke-width="2"/></svg>"##.as_slice(),
        )
    }

    pub fn svg_warn() -> iced::widget::svg::Handle {
        iced::widget::svg::Handle::from_memory(
            br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16"><polygon points="8,2 14.5,13.5 1.5,13.5" fill="none" stroke="#E8912D" stroke-width="1.6"/><line x1="8" y1="6.5" x2="8" y2="9.8" stroke="#E8912D" stroke-width="1.6"/><circle cx="8" cy="11.8" r="0.9" fill="#E8912D"/></svg>"##.as_slice(),
        )
    }
}

/// Colour-parameterised chrome glyphs live in `oxide-widgets` so the
/// widget sandbox and chrome catalog share the exact same SVG set.
pub use oxide_widgets::glyph;

// ─── Color conversion ─────────────────────────────────────────

/// Convert a oxide-types Color to an iced Color.
#[inline]
pub fn ti(c: oxide_types::theme::Color) -> Color {
    Color::from_rgba8(c.r, c.g, c.b, c.a as f32 / 255.0)
}

// ─── Container styles ─────────────────────────────────────────

/// Panel region (left/right/bottom docks)
pub fn panel_region(tokens: &ThemeTokens) -> impl Fn(&Theme) -> container::Style + 'static {
    let bg = ti(tokens.panel_bg);
    let text = ti(tokens.text);
    let border = ti(tokens.border);
    move |_| container::Style {
        background: Some(bg.into()),
        text_color: Some(text),
        border: Border {
            width: 1.0,
            radius: 0.0.into(),
            color: border,
        },
        ..container::Style::default()
    }
}

/// 1 px horizontal divider that sits between two strips of chrome —
/// used between the menu/Active-Bar row and the document tab strip
/// so the two zones read as separate UI bands.
pub fn chrome_separator(tokens: &ThemeTokens) -> impl Fn(&Theme) -> container::Style + 'static {
    let border = ti(tokens.border);
    move |_| container::Style {
        background: Some(Background::Color(border)),
        ..container::Style::default()
    }
}

/// Toolbar / menu bar strip
pub fn toolbar_strip(tokens: &ThemeTokens) -> impl Fn(&Theme) -> container::Style + 'static {
    let bg = ti(tokens.toolbar_bg);
    let text = ti(tokens.text);
    let border = ti(tokens.border);
    move |_| container::Style {
        background: Some(bg.into()),
        text_color: Some(text),
        border: Border {
            width: 0.0,
            radius: 0.0.into(),
            color: border,
        },
        ..container::Style::default()
    }
}

/// Modal header strip — same toolbar bg as `toolbar_strip` but with a
/// top-only rounded radius matching `MODAL_CORNER_RADIUS`. Without
/// this, the modal's outer 8 px rounded border is visually masked by
/// the header's own rectangular background filling into the corners
/// (iced's `Container::clip(true)` clips to the bounds rectangle, not
/// the rounded path).
pub fn modal_header_strip(tokens: &ThemeTokens) -> impl Fn(&Theme) -> container::Style + 'static {
    let bg = ti(tokens.toolbar_bg);
    let text = ti(tokens.text);
    let border = ti(tokens.border);
    move |_| container::Style {
        background: Some(bg.into()),
        text_color: Some(text),
        border: Border {
            width: 0.0,
            radius: iced::border::Radius::default()
                .top_left(MODAL_CORNER_RADIUS)
                .top_right(MODAL_CORNER_RADIUS),
            color: border,
        },
        ..container::Style::default()
    }
}

/// Modal footer strip — mirrors `modal_header_strip` for the bottom
/// of a modal: same toolbar bg, BL+BR rounded radius matching
/// `MODAL_CORNER_RADIUS`. Apply to the very bottom container of a
/// modal that's wider than the body padding (button rows, status
/// rows) so the rectangular bg doesn't paint into the modal's
/// rounded bottom corners.
pub fn modal_footer_strip(tokens: &ThemeTokens) -> impl Fn(&Theme) -> container::Style + 'static {
    let bg = ti(tokens.toolbar_bg);
    let text = ti(tokens.text);
    let border = ti(tokens.border);
    move |_| container::Style {
        background: Some(bg.into()),
        text_color: Some(text),
        border: Border {
            width: 0.0,
            radius: iced::border::Radius::default()
                .bottom_left(MODAL_CORNER_RADIUS)
                .bottom_right(MODAL_CORNER_RADIUS),
            color: border,
        },
        ..container::Style::default()
    }
}

/// Active Bar strip (centered toolbar above canvas)
pub fn active_bar_strip(tokens: &ThemeTokens) -> impl Fn(&Theme) -> container::Style + 'static {
    let bg = ti(tokens.statusbar_bg);
    move |_| container::Style {
        background: Some(bg.into()),
        ..container::Style::default()
    }
}

/// Status bar at the bottom
pub fn status_bar(tokens: &ThemeTokens) -> impl Fn(&Theme) -> container::Style + 'static {
    let bg = ti(tokens.statusbar_bg);
    let text = ti(tokens.text);
    let border = ti(tokens.border);
    move |_| container::Style {
        background: Some(bg.into()),
        text_color: Some(text),
        border: Border {
            width: 1.0,
            radius: 0.0.into(),
            color: border,
        },
        ..container::Style::default()
    }
}

/// Tab bar background (dock region header)
pub fn tab_bar_strip(tokens: &ThemeTokens) -> impl Fn(&Theme) -> container::Style + 'static {
    let bg = ti(tokens.toolbar_bg);
    let text = ti(tokens.text);
    let border = ti(tokens.border);
    move |_| container::Style {
        background: Some(bg.into()),
        text_color: Some(text),
        border: Border {
            width: 1.0,
            radius: 0.0.into(),
            color: border,
        },
        ..container::Style::default()
    }
}

/// Collapsed rail (vertical/horizontal panel strip)
pub fn collapsed_rail(tokens: &ThemeTokens) -> impl Fn(&Theme) -> container::Style + 'static {
    let bg = ti(tokens.panel_bg);
    let border = ti(tokens.border);
    move |_| container::Style {
        background: Some(bg.into()),
        border: Border {
            width: 1.0,
            radius: 0.0.into(),
            color: border,
        },
        ..container::Style::default()
    }
}

/// Resize handle between panels (thin draggable border)
pub fn resize_handle(tokens: &ThemeTokens) -> impl Fn(&Theme) -> container::Style + 'static {
    let bg = ti(tokens.border);
    move |_| container::Style {
        background: Some(bg.into()),
        ..container::Style::default()
    }
}

/// Panel content area (inside the dock)
pub fn panel_content(tokens: &ThemeTokens) -> impl Fn(&Theme) -> container::Style + 'static {
    let bg = ti(tokens.panel_bg);
    let text = ti(tokens.text);
    move |_| container::Style {
        background: Some(bg.into()),
        text_color: Some(text),
        border: Border::default(),
        ..container::Style::default()
    }
}

/// Context menu / popup container (right-click menu, panel list)
pub fn context_menu(tokens: &ThemeTokens) -> impl Fn(&Theme) -> container::Style + 'static {
    let bg = ti(tokens.paper);
    let text = ti(tokens.text);
    let border = ti(tokens.border);
    move |_| container::Style {
        background: Some(bg.into()),
        text_color: Some(text),
        border: Border {
            width: 1.0,
            radius: 4.0.into(),
            color: border,
        },
        shadow: iced::Shadow {
            color: Color::from_rgba(0.0, 0.0, 0.0, 0.4),
            offset: iced::Vector::new(2.0, 3.0),
            blur_radius: 8.0,
        },
        ..container::Style::default()
    }
}

/// Corner radius shared by every modal card — sized to match the
/// Windows 11 OS-window rounding so the modal chrome reads as a
/// continuation of the app shell, not a separate panel.
pub const MODAL_CORNER_RADIUS: f32 = 8.0;

/// Modal-card surface — same panel/text/border palette as
/// `context_menu`, but with a wider corner radius matching the
/// OS chrome. Used by every modal so the rounding stays in step
/// with the surrounding window shell.
pub fn modal_card(tokens: &ThemeTokens) -> impl Fn(&Theme) -> container::Style + 'static {
    let bg = ti(tokens.paper);
    let text = ti(tokens.text);
    let border = ti(tokens.border);
    move |_| container::Style {
        background: Some(bg.into()),
        text_color: Some(text),
        border: Border {
            width: 1.0,
            radius: MODAL_CORNER_RADIUS.into(),
            color: border,
        },
        shadow: iced::Shadow {
            color: Color::from_rgba(0.0, 0.0, 0.0, 0.4),
            offset: iced::Vector::new(2.0, 3.0),
            blur_radius: 12.0,
        },
        ..container::Style::default()
    }
}

/// Physics-based spring micro-interaction constants (Emil Kowalski / Apple standard).
pub const SPRING_EASE: (f64, f64, f64, f64) = (0.16, 1.0, 0.3, 1.0);
pub const SPRING_DURATION_MS: u64 = 200;

/// Panel card / section card container with a subtle background and rounded border
pub fn panel_card(tokens: &ThemeTokens) -> impl Fn(&Theme) -> container::Style + 'static {
    let bg = ti(tokens.paper);
    let text = ti(tokens.text);
    let border = ti(tokens.border);
    move |_| container::Style {
        background: Some(bg.into()),
        text_color: Some(text),
        border: Border {
            width: 1.0,
            radius: 4.0.into(),
            color: border,
        },
        ..container::Style::default()
    }
}

/// Elevated glassmorphic panel card with subtle translucent depth and border illumination
pub fn panel_card_elevated(tokens: &ThemeTokens) -> impl Fn(&Theme) -> container::Style + 'static {
    let bg = ti(tokens.paper);
    let text = ti(tokens.text);
    let border = ti(tokens.border);
    move |_| container::Style {
        background: Some(Background::Color(Color { a: 0.90, ..bg })),
        text_color: Some(text),
        border: Border {
            width: 1.0,
            radius: 6.0.into(),
            color: Color { a: 0.65, ..border },
        },
        shadow: iced::Shadow {
            color: Color::from_rgba(0.0, 0.0, 0.0, 0.45),
            offset: iced::Vector::new(0.0, 4.0),
            blur_radius: 16.0,
        },
        ..container::Style::default()
    }
}

/// HUD overlay card for in-canvas telemetry metrics
pub fn hud_overlay_card(tokens: &ThemeTokens) -> impl Fn(&Theme) -> container::Style + 'static {
    let bg = ti(tokens.panel_bg);
    let text = ti(tokens.text);
    let accent = ti(tokens.accent);
    move |_| container::Style {
        background: Some(Background::Color(Color { a: 0.85, ..bg })),
        text_color: Some(text),
        border: Border {
            width: 1.0,
            radius: 4.0.into(),
            color: Color { a: 0.45, ..accent },
        },
        shadow: iced::Shadow {
            color: Color::from_rgba(0.0, 0.0, 0.0, 0.5),
            offset: iced::Vector::new(0.0, 2.0),
            blur_radius: 10.0,
        },
        ..container::Style::default()
    }
}

/// Floating panel title bar
pub fn floating_title_bar(tokens: &ThemeTokens) -> impl Fn(&Theme) -> container::Style + 'static {
    let bg = ti(tokens.paper);
    let border = ti(tokens.border);
    move |_| container::Style {
        background: Some(bg.into()),
        border: Border {
            width: 1.0,
            radius: 6.0.into(),
            color: border,
        },
        ..container::Style::default()
    }
}

/// Floating panel body
pub fn floating_panel_body(tokens: &ThemeTokens) -> impl Fn(&Theme) -> container::Style + 'static {
    let bg = ti(tokens.panel_bg);
    let border = ti(tokens.border);
    move |_| container::Style {
        background: Some(bg.into()),
        border: Border {
            width: 1.0,
            radius: 6.0.into(),
            color: border,
        },
        ..container::Style::default()
    }
}

/// Floating panel outer wrapper (shadow only)
pub fn floating_panel_shadow(
    _tokens: &ThemeTokens,
) -> impl Fn(&Theme) -> container::Style + 'static {
    move |_| container::Style {
        shadow: iced::Shadow {
            color: Color::from_rgba(0.0, 0.0, 0.0, 0.5),
            offset: iced::Vector::new(0.0, 4.0),
            blur_radius: 12.0,
        },
        ..container::Style::default()
    }
}

/// Translucent highlight overlay shown on dock regions when a floating panel
/// is dragged near a window edge.
pub fn dock_zone_highlight(tokens: &ThemeTokens) -> impl Fn(&Theme) -> container::Style + 'static {
    let accent = ti(tokens.accent);
    move |_| container::Style {
        background: Some(Background::Color(Color::from_rgba(
            accent.r, accent.g, accent.b, 0.15,
        ))),
        border: Border {
            width: 2.0,
            radius: 4.0.into(),
            color: Color::from_rgba(accent.r, accent.g, accent.b, 0.4),
        },
        ..container::Style::default()
    }
}

// ─── Button styles ────────────────────────────────────────────

pub fn dock_tab_container(
    tokens: &ThemeTokens,
    is_active: bool,
) -> impl Fn(&Theme) -> container::Style + 'static {
    let tab_active = ti(tokens.hover);
    let border_c = ti(tokens.border);
    // Inactive tabs get a subtle fill derived from the hover color
    // (about half its alpha) so they still read as clickable tabs
    // rather than bare text on the header strip.
    let inactive_fill = iced::Color {
        a: tab_active.a * 0.35,
        ..tab_active
    };
    move |_: &Theme| container::Style {
        background: Some(Background::Color(if is_active {
            tab_active
        } else {
            inactive_fill
        })),
        // Thin border on all sides so adjacent tabs have a visible
        // divider between them. Iced Border is uniform 4-sided; the
        // vertical edges give the tab-strip its "cell" look, and the
        // horizontal edges blend into the surrounding strip padding.
        border: Border {
            width: 1.0,
            radius: 0.0.into(),
            color: border_c,
        },
        ..container::Style::default()
    }
}

/// Rail tab button (collapsed dock) — rounded corners.
pub fn rail_tab(
    tokens: &ThemeTokens,
    is_active: bool,
) -> impl Fn(&Theme, button::Status) -> button::Style + 'static {
    let tab_active = ti(tokens.hover);
    let border = ti(tokens.border);
    move |_: &Theme, status: button::Status| {
        let bg = match (is_active, status) {
            (true, _) => Some(Background::Color(tab_active)),
            (false, button::Status::Hovered) => Some(Background::Color(tab_active)),
            _ => None,
        };
        button::Style {
            background: bg,
            border: Border {
                width: 1.0,
                radius: 3.0.into(),
                color: border,
            },
            ..button::Style::default()
        }
    }
}

/// Menu item / popup list button — full-width hover highlight.
pub fn menu_item(
    tokens: &ThemeTokens,
) -> impl Fn(&Theme, button::Status) -> button::Style + 'static {
    let hover = ti(tokens.hover);
    let text = ti(tokens.text);
    move |_: &Theme, status: button::Status| {
        let bg = match status {
            button::Status::Hovered => Some(Background::Color(hover)),
            _ => None,
        };
        button::Style {
            background: bg,
            border: Border::default(),
            text_color: text,
            ..button::Style::default()
        }
    }
}

/// Focus-visible ring for a keyboard-focused control (H2H-PLAN Phase A3).
///
/// A 2px border in the theme's accent (`#E8912D` on the Oxide chrome),
/// ≥3:1 against both chrome tones — asserted by
/// `dna_focus_ring_meets_wcag_non_text`. Callers compose this with their
/// own background/text fields; the ring is the border, nothing else.
///
/// App-tracked because iced 0.14 exposes no focused state (see
/// [`dna::FOCUS_RING_WIDTH`]): the view layer decides which control
/// holds keyboard focus and hands it this style.
pub fn focus_ring(
    tokens: &ThemeTokens,
) -> impl Fn(&Theme, button::Status) -> button::Style + 'static {
    let accent = ti(tokens.accent);
    move |_: &Theme, _status: button::Status| button::Style {
        border: Border {
            width: dna::FOCUS_RING_WIDTH,
            radius: 3.0.into(),
            color: accent,
        },
        ..button::Style::default()
    }
}

#[cfg(test)]
mod tests {
    use super::dna;
    use iced::Color;

    fn relative_luminance(c: Color) -> f32 {
        fn channel(v: f32) -> f32 {
            if v <= 0.03928 {
                v / 12.92
            } else {
                ((v + 0.055) / 1.055).powf(2.4)
            }
        }
        0.2126 * channel(c.r) + 0.7152 * channel(c.g) + 0.0722 * channel(c.b)
    }

    fn contrast_ratio(a: Color, b: Color) -> f32 {
        let la = relative_luminance(a);
        let lb = relative_luminance(b);
        let (hi, lo) = if la >= lb { (la, lb) } else { (lb, la) };
        (hi + 0.05) / (lo + 0.05)
    }

    #[test]
    fn dna_text_pairs_meet_wcag_aa() {
        let surfaces = [
            ("SURFACE_PANEL", dna::SURFACE_PANEL),
            ("CHROME_BAR", dna::CHROME_BAR),
            ("SURFACE_SUNKEN", dna::SURFACE_SUNKEN),
            ("SURFACE_ELEVATED", dna::SURFACE_ELEVATED),
        ];
        for (name, bg) in surfaces {
            let primary = contrast_ratio(dna::TEXT_PRIMARY, bg);
            assert!(
                primary >= 4.5,
                "TEXT_PRIMARY on {name} = {primary:.2}:1 < 4.5:1"
            );
        }
        for (name, bg) in [
            ("SURFACE_PANEL", dna::SURFACE_PANEL),
            ("CHROME_BAR", dna::CHROME_BAR),
            ("SURFACE_SUNKEN", dna::SURFACE_SUNKEN),
        ] {
            let muted = contrast_ratio(dna::TEXT_MUTED_AA, bg);
            assert!(
                muted >= 4.5,
                "TEXT_MUTED_AA on {name} = {muted:.2}:1 < 4.5:1"
            );
        }
        let accent_elevated = contrast_ratio(dna::ACCENT_OXIDE_ELEVATED, dna::SURFACE_ELEVATED);
        assert!(
            accent_elevated >= 4.5,
            "ACCENT_OXIDE_ELEVATED on SURFACE_ELEVATED = {accent_elevated:.2}:1 < 4.5:1"
        );
    }

    /// H2H-PLAN Phase A3 — the focus ring is a *non-text* graphical
    /// object, so WCAG 2.2 AA's 1.4.11 threshold (≥3:1) applies, not
    /// 4.5:1. Both chrome tones the ring can sit on must clear it.
    #[test]
    fn dna_focus_ring_meets_wcag_non_text() {
        for (name, bg) in [
            ("CHROME_BAR", dna::CHROME_BAR),
            ("SURFACE_PANEL", dna::SURFACE_PANEL),
        ] {
            let ratio = contrast_ratio(dna::FOCUS_RING, bg);
            assert!(
                ratio >= 3.0,
                "FOCUS_RING on {name} = {ratio:.2}:1 < 3:1 (WCAG 1.4.11)"
            );
        }
        assert_eq!(dna::FOCUS_RING_WIDTH, 2.0);
    }
}
