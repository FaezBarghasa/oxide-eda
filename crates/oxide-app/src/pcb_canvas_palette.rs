//! Semantic color palette for `PcbCanvas` (2D overlays, routing HUD, and 3D
//! preview). Replaces hardcoded `Color::from_rgb`/`from_rgba` literals in
//! `pcb_canvas.rs` (Round 18, Phase 3) with named theme presets:
//! - [`PcbCanvasPalette::dark_altium`] (default dark CAD viewport)
//! - [`PcbCanvasPalette::light_print`] (high-legibility documentation / print)
//! - [`PcbCanvasPalette::high_contrast`] (accessibility / low-vision)

use iced::Color;

/// Complete semantic color sheet for the PCB 2D/3D canvas.
#[derive(Debug, Clone, Copy)]
pub struct PcbCanvasPalette {
    // 3D viewport
    pub bg_3d: Color,
    pub fr4_top: Color,
    pub fr4_side_a: Color,
    pub fr4_side_b: Color,
    pub fr4_edge: Color,
    pub copper_top: Color,
    pub copper_bot: Color,
    pub pad_gold: Color,
    pub drill_hole: Color,
    pub via_copper: Color,
    pub body_side_a: Color,
    pub body_side_b: Color,
    pub body_top: Color,
    pub body_edge: Color,
    pub body_top_drc: Color,
    pub body_edge_drc: Color,
    pub body_tall_top: Color,
    pub body_tall_edge: Color,
    pub body_label: Color,
    pub hud_text_bright: Color,

    // 2D layers & previews
    pub layer_f_cu: Color,
    pub layer_b_cu: Color,
    pub pad_preview: Color,
    pub drill_preview: Color,
    pub corridor_fill: Color,
    pub corridor_border: Color,
    pub corridor_active: Color,
    pub handle_fill: Color,
    pub crosshair: Color,
    pub axis_line: Color,
    pub axis_x: Color,
    pub axis_y: Color,

    // HUD / status / measurement
    pub hud_bg: Color,
    pub hud_bg_dark: Color,
    pub hud_bg_panel: Color,
    pub hud_bg_alt: Color,
    pub hud_border: Color,
    pub hud_border_amber: Color,
    pub hud_border_blue: Color,
    pub hud_text: Color,
    pub hud_muted: Color,
    pub bar_track: Color,
    pub ok_green: Color,
    pub warn_amber: Color,
    pub err_red: Color,
    pub info_cyan: Color,
    pub measure_amber: Color,
    pub measure_text: Color,
    pub measure_line: Color,
}

impl PcbCanvasPalette {
    /// Default dark Altium Designer 26 canvas palette.
    pub const fn dark_altium() -> Self {
        Self {
            bg_3d: Color::from_rgb(0.03, 0.04, 0.07),
            fr4_top: Color::from_rgba(0.06, 0.17, 0.12, 0.96),
            fr4_side_a: Color::from_rgba(0.04, 0.22, 0.12, 0.98),
            fr4_side_b: Color::from_rgba(0.03, 0.18, 0.09, 0.98),
            fr4_edge: Color::from_rgba(0.10, 0.70, 0.35, 0.80),
            copper_top: Color::from_rgba(0.85, 0.58, 0.22, 0.90),
            copper_bot: Color::from_rgba(0.25, 0.55, 0.90, 0.78),
            pad_gold: Color::from_rgba(0.95, 0.82, 0.35, 0.95),
            drill_hole: Color::from_rgba(0.02, 0.02, 0.03, 1.0),
            via_copper: Color::from_rgba(0.85, 0.58, 0.22, 0.95),
            body_side_a: Color::from_rgba(0.11, 0.12, 0.14, 0.96),
            body_side_b: Color::from_rgba(0.08, 0.09, 0.11, 0.96),
            body_top: Color::from_rgba(0.16, 0.17, 0.20, 0.98),
            body_edge: Color::from_rgba(0.40, 0.45, 0.55, 0.70),
            body_top_drc: Color::from_rgba(0.65, 0.14, 0.14, 0.96),
            body_edge_drc: Color::from_rgba(1.0, 0.25, 0.25, 0.95),
            body_tall_top: Color::from_rgba(0.22, 0.26, 0.32, 0.92),
            body_tall_edge: Color::from_rgba(0.55, 0.65, 0.78, 0.65),
            body_label: Color::from_rgba(0.92, 0.95, 1.0, 0.90),
            hud_text_bright: Color::from_rgba(0.95, 0.95, 0.95, 0.90),

            layer_f_cu: Color::from_rgba(0.90, 0.20, 0.20, 0.85),
            layer_b_cu: Color::from_rgba(0.20, 0.50, 0.90, 0.85),
            pad_preview: Color::from_rgba(0.85, 0.85, 0.20, 0.90),
            drill_preview: Color::from_rgba(0.10, 0.10, 0.10, 1.0),
            corridor_fill: Color::from_rgba(0.0, 0.90, 1.0, 0.04),
            corridor_border: Color::from_rgba(0.0, 0.90, 1.0, 0.15),
            corridor_active: Color::from_rgba(0.0, 0.90, 1.0, 0.95),
            handle_fill: Color::from_rgba(0.0, 0.80, 0.90, 0.90),
            crosshair: Color::from_rgba(0.0, 0.94, 1.0, 0.35),
            axis_line: Color::from_rgba(0.60, 0.60, 0.70, 0.60),
            axis_x: Color::from_rgba(0.90, 0.30, 0.30, 0.80),
            axis_y: Color::from_rgba(0.20, 0.90, 0.30, 0.80),

            hud_bg: Color::from_rgba(0.06, 0.08, 0.12, 0.94),
            hud_bg_dark: Color::from_rgba(0.04, 0.06, 0.10, 0.93),
            hud_bg_panel: Color::from_rgba(0.06, 0.08, 0.12, 0.92),
            hud_bg_alt: Color::from_rgba(0.05, 0.07, 0.11, 0.92),
            hud_border: Color::from_rgba(0.0, 0.85, 1.0, 0.80),
            hud_border_amber: Color::from_rgba(0.90, 0.70, 0.10, 0.80),
            hud_border_blue: Color::from_rgba(0.30, 0.70, 1.0, 0.80),
            hud_text: Color::from_rgb(0.90, 0.90, 0.90),
            hud_muted: Color::from_rgba(0.70, 0.70, 0.70, 0.80),
            bar_track: Color::from_rgba(0.20, 0.20, 0.20, 1.0),
            ok_green: Color::from_rgb(0.20, 0.90, 0.30),
            warn_amber: Color::from_rgb(1.0, 0.80, 0.20),
            err_red: Color::from_rgb(0.90, 0.30, 0.20),
            info_cyan: Color::from_rgb(0.0, 0.90, 1.0),
            measure_amber: Color::from_rgba(0.95, 0.75, 0.25, 0.95),
            measure_text: Color::from_rgb(0.95, 0.85, 0.40),
            measure_line: Color::from_rgba(0.95, 0.75, 0.25, 0.60),
        }
    }

    /// High-legibility light-background documentation/print palette.
    pub const fn light_print() -> Self {
        let mut p = Self::dark_altium();
        p.bg_3d = Color::from_rgb(0.96, 0.97, 0.98);
        p.hud_bg = Color::from_rgba(0.98, 0.98, 0.99, 0.95);
        p.hud_text = Color::from_rgb(0.10, 0.12, 0.15);
        p.hud_muted = Color::from_rgba(0.32, 0.36, 0.42, 0.90);
        p
    }

    /// High-contrast accessibility palette.
    pub const fn high_contrast() -> Self {
        let mut p = Self::dark_altium();
        p.bg_3d = Color::from_rgb(0.0, 0.0, 0.0);
        p.layer_f_cu = Color::from_rgba(1.0, 0.22, 0.16, 1.0);
        p.layer_b_cu = Color::from_rgba(0.16, 0.56, 1.0, 1.0);
        p.hud_text = Color::from_rgb(1.0, 1.0, 1.0);
        p.hud_border = Color::from_rgba(1.0, 1.0, 0.0, 1.0);
        p
    }
}

/// Active default canvas palette constant used by `pcb_canvas.rs`.
pub const CANVAS_PALETTE: PcbCanvasPalette = PcbCanvasPalette::dark_altium();

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn palettes_provide_distinct_bg_and_high_contrast_text() {
        let dark = PcbCanvasPalette::dark_altium();
        let light = PcbCanvasPalette::light_print();
        let hc = PcbCanvasPalette::high_contrast();
        assert!(dark.bg_3d.r < 0.1 && light.bg_3d.r > 0.9);
        assert!(dark.hud_text.r > 0.8 && light.hud_text.r < 0.2);
        assert_eq!(hc.bg_3d.r, 0.0);
        assert_eq!(hc.hud_text.r, 1.0);
    }
}
