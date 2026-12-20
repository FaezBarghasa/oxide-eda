//! Colour-parameterised chrome glyphs shared by every UI crate.
//!
//! Every icon in the app must be an SVG handle, never a Unicode
//! character (`✓`, `×`, `▲`, …): glyph coverage differs per platform
//! and font, and at 9–11 px the text rendering path blurs or drops
//! them. These helpers let a call site keep its exact intended colour
//! while still drawing from the vector path.
//!
//! The named icon registry in `oxide-app` is for icons that follow the
//! active theme accent. This module is for one-off inline controls
//! (close buttons, reorder arrows, dialog check marks, status dots,
//! linetype indicators) whose colour is fixed by their surrounding
//! control.

use iced::Color;
use iced::widget::svg::Handle;

fn hex(color: Color) -> String {
    format!(
        "#{:02x}{:02x}{:02x}",
        (color.r.clamp(0.0, 1.0) * 255.0).round() as u8,
        (color.g.clamp(0.0, 1.0) * 255.0).round() as u8,
        (color.b.clamp(0.0, 1.0) * 255.0).round() as u8,
    )
}

fn render(template: &str, color: Color) -> Handle {
    Handle::from_memory(template.replace("{color}", &hex(color)).into_bytes())
}

/// Check mark (replaces `✓`).
pub fn check(color: Color) -> Handle {
    render(
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16"><polyline points="3,8.5 6.5,12 13,4.5" fill="none" stroke="{color}" stroke-width="2"/></svg>"##,
        color,
    )
}

/// Close / delete cross (replaces `×` and `✕`).
pub fn close(color: Color) -> Handle {
    render(
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16"><line x1="3.5" y1="3.5" x2="12.5" y2="12.5" stroke="{color}" stroke-width="1.8" stroke-linecap="round"/><line x1="12.5" y1="3.5" x2="3.5" y2="12.5" stroke="{color}" stroke-width="1.8" stroke-linecap="round"/></svg>"##,
        color,
    )
}

/// Up arrow (replaces `▲`).
pub fn arrow_up(color: Color) -> Handle {
    render(
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16"><polygon points="8,3 13,11 3,11" fill="{color}"/></svg>"##,
        color,
    )
}

/// Down arrow (replaces `▼`).
pub fn arrow_down(color: Color) -> Handle {
    render(
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16"><polygon points="8,13 13,5 3,5" fill="{color}"/></svg>"##,
        color,
    )
}

/// Left arrow (replaces `←`).
pub fn arrow_left(color: Color) -> Handle {
    render(
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16"><path d="M13 8H3M6.5 4.5L3 8l3.5 3.5" fill="none" stroke="{color}" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round"/></svg>"##,
        color,
    )
}

/// Right arrow (replaces `→` as an arrow control).
pub fn arrow_right(color: Color) -> Handle {
    render(
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16"><path d="M3 8h10M9.5 4.5L13 8l-3.5 3.5" fill="none" stroke="{color}" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round"/></svg>"##,
        color,
    )
}

/// Small down-pointing caret (replaces `▾` / `▾` dropdown markers).
pub fn caret_down(color: Color) -> Handle {
    render(
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16"><polygon points="3,5.5 13,5.5 8,11.5" fill="{color}"/></svg>"##,
        color,
    )
}

/// Small right-pointing caret (replaces `▸` / `▸` disclosure markers).
pub fn caret_right(color: Color) -> Handle {
    render(
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16"><polygon points="5.5,3 11.5,8 5.5,13" fill="{color}"/></svg>"##,
        color,
    )
}

/// Tree-branch elbow corner (replaces `└`).
pub fn corner(color: Color) -> Handle {
    render(
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16"><path d="M5 2v8.5a2 2 0 0 0 2 2h6" fill="none" stroke="{color}" stroke-width="1.5" stroke-linecap="round"/></svg>"##,
        color,
    )
}

/// Closed padlock (replaces `🔒`).
pub fn lock(color: Color) -> Handle {
    render(
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16"><rect x="3.5" y="7" width="9" height="6.5" rx="1.2" fill="{color}"/><path d="M5.5 7V5a2.5 2.5 0 0 1 5 0v2" fill="none" stroke="{color}" stroke-width="1.6"/></svg>"##,
        color,
    )
}

/// Open padlock (replaces `🔓`).
pub fn unlock(color: Color) -> Handle {
    render(
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16"><rect x="3.5" y="7" width="9" height="6.5" rx="1.2" fill="{color}"/><path d="M5.5 7V5a2.5 2.5 0 0 1 4.7-1.1" fill="none" stroke="{color}" stroke-width="1.6" stroke-linecap="round"/></svg>"##,
        color,
    )
}

/// Chain link (replaces `🔗`).
pub fn link(color: Color) -> Handle {
    render(
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16"><path d="M6.5 9.5l3-3M5.8 6.8L4.5 8.1a2.4 2.4 0 0 0 3.4 3.4l1.3-1.3M10.2 9.2l1.3-1.3a2.4 2.4 0 0 0-3.4-3.4L6.8 5.8" fill="none" stroke="{color}" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"/></svg>"##,
        color,
    )
}

/// Pause bars (replaces `⏸`).
pub fn pause(color: Color) -> Handle {
    render(
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16"><rect x="4" y="2.5" width="2.8" height="11" rx="0.4" fill="{color}"/><rect x="9.2" y="2.5" width="2.8" height="11" rx="0.4" fill="{color}"/></svg>"##,
        color,
    )
}

/// Pencil / rename glyph (replaces `✎`).
pub fn pencil(color: Color) -> Handle {
    render(
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16"><path d="M3 13l1-3.2 7.2-7.2 2.2 2.2L6.2 12 3 13z" fill="{color}"/><path d="M10.2 3.6l2.2 2.2" stroke="{color}" stroke-width="1.2"/></svg>"##,
        color,
    )
}

/// Trash / delete glyph (replaces `🗑`).
pub fn trash(color: Color) -> Handle {
    render(
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16"><path d="M5.5 5V3.5h5V5M4 5h8M5 5l.6 8h4.8L11 5M7 7v4M9 7v4" fill="none" stroke="{color}" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"/></svg>"##,
        color,
    )
}

/// Warning triangle (replaces `⚠`).
pub fn warn(color: Color) -> Handle {
    render(
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16"><polygon points="8,2 14.5,13.5 1.5,13.5" fill="none" stroke="{color}" stroke-width="1.6"/><line x1="8" y1="6.5" x2="8" y2="9.8" stroke="{color}" stroke-width="1.6"/><circle cx="8" cy="11.8" r="0.9" fill="{color}"/></svg>"##,
        color,
    )
}

/// Filled status dot (replaces `●`).
pub fn dot(color: Color) -> Handle {
    render(
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16"><circle cx="8" cy="8" r="4" fill="{color}"/></svg>"##,
        color,
    )
}

/// Hollow status ring (replaces `○`).
pub fn ring(color: Color) -> Handle {
    render(
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16"><circle cx="8" cy="8" r="4" fill="none" stroke="{color}" stroke-width="1.5"/></svg>"##,
        color,
    )
}

/// Double ring / annular target (replaces `◎`).
pub fn annular(color: Color) -> Handle {
    render(
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16"><circle cx="8" cy="8" r="4.6" fill="none" stroke="{color}" stroke-width="1.4"/><circle cx="8" cy="8" r="1.9" fill="none" stroke="{color}" stroke-width="1.2"/></svg>"##,
        color,
    )
}

/// Four-point sparkle (replaces `✨`).
pub fn sparkle(color: Color) -> Handle {
    render(
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16"><path d="M8 1.5l1.4 4.1L13.5 7l-4.1 1.4L8 12.5 6.6 8.4 2.5 7l4.1-1.4L8 1.5z" fill="{color}"/><circle cx="12.5" cy="12.5" r="1.1" fill="{color}"/></svg>"##,
        color,
    )
}

/// Solid linetype indicator (replaces `━`).
pub fn line_normal(color: Color) -> Handle {
    render(
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16"><line x1="2" y1="8" x2="14" y2="8" stroke="{color}" stroke-width="1.6"/></svg>"##,
        color,
    )
}

/// Centerline linetype indicator (long-short dash).
pub fn line_center(color: Color) -> Handle {
    render(
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16"><line x1="2" y1="8" x2="14" y2="8" stroke="{color}" stroke-width="1.6" stroke-dasharray="5 1.6 1 1.6"/></svg>"##,
        color,
    )
}

/// Construction linetype indicator (dashed).
pub fn line_construction(color: Color) -> Handle {
    render(
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16"><line x1="2" y1="8" x2="14" y2="8" stroke="{color}" stroke-width="1.6" stroke-dasharray="2 2"/></svg>"##,
        color,
    )
}
