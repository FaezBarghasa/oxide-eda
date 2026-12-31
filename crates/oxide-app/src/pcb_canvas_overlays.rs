//! Pure, headless-testable Altium Designer 26 on-copper overlay geometry &
//! culling rules for the 2D PCB editor canvas (Phase 3, R16).
//!
//! Covers:
//! - In-pad stacked pin + net labels (culled below `18 px` screen height)
//! - In-track net labels (culled below `14 px` width / `60 px` length)
//! - Purple solder-mask expansion halos around SMD/THT pads
//! - Inline DRC clearance dimension callout formatting (`< 0.10mm`)
//! - Interactive Length Tuning live gauge bar state (min / current / max ticks)
//! - Back-drill split-color annular ring descriptor

/// Minimum pad screen height (px) before rendering stacked pin + net labels.
pub const PAD_LABEL_MIN_PX: f32 = 18.0;
/// Minimum track screen width (px) before rendering in-track net names.
pub const TRACK_LABEL_MIN_WIDTH_PX: f32 = 14.0;
/// Minimum track screen length (px) before rendering in-track net names.
pub const TRACK_LABEL_MIN_LEN_PX: f32 = 60.0;

/// Altium `f4925c35` solder-mask expansion halo color (semi-transparent purple).
pub const MASK_EXPANSION_RGBA: [f32; 4] = [0.58, 0.10, 0.68, 0.62];
/// Altium `78e52754` / `41dcd000` DRC violation `×`-hatch green.
pub const DRC_VIOLATION_RGBA: [f32; 4] = [0.15, 0.95, 0.25, 0.85];

/// Whether a pad is large enough on screen to draw stacked pin + net labels.
pub fn should_draw_pad_label(pad_screen_height_px: f32) -> bool {
    pad_screen_height_px.is_finite() && pad_screen_height_px >= PAD_LABEL_MIN_PX
}

/// Format stacked Altium-style two-line pad label (`("2", "LED1")`).
pub fn format_pad_label(pin: &str, net: &str) -> (String, String) {
    (pin.trim().to_string(), net.trim().to_string())
}

/// Whether a routed trace is wide and long enough on screen to draw its net name.
pub fn should_draw_track_net_label(width_px: f32, length_px: f32) -> bool {
    width_px.is_finite()
        && length_px.is_finite()
        && width_px >= TRACK_LABEL_MIN_WIDTH_PX
        && length_px >= TRACK_LABEL_MIN_LEN_PX
}

/// Expanded half-size `[hx, hy]` of the purple solder-mask halo around a pad.
pub fn mask_expansion_half_extents(half_x_mm: f32, half_y_mm: f32, expansion_mm: f32) -> [f32; 2] {
    let e = expansion_mm.max(0.0);
    [(half_x_mm.max(0.0)) + e, (half_y_mm.max(0.0)) + e]
}

/// Format inline DRC clearance gap callout (`< 0.10mm`).
pub fn format_clearance_callout(gap_mm: f64) -> String {
    format!("< {:.2}mm", gap_mm.max(0.0))
}

/// Live Length Tuning gauge bar state matching Altium `c9489641`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LengthGaugeState {
    pub current_mm: f64,
    pub min_mm: f64,
    pub target_mm: f64,
    pub max_mm: f64,
}

impl LengthGaugeState {
    pub fn in_tolerance(&self) -> bool {
        self.current_mm >= self.min_mm && self.current_mm <= self.max_mm
    }

    /// Normalize a length into `[0.0, 1.0]` over `[0.0, max_mm * 1.15]` for bar rendering.
    pub fn normalized(&self, value_mm: f64) -> f32 {
        let span = (self.max_mm.max(self.target_mm).max(1.0)) * 1.15;
        (value_mm / span).clamp(0.0, 1.0) as f32
    }

    pub fn readout(&self) -> String {
        format!("{:.3}mm", self.current_mm)
    }
}

/// Split-color 2D back-drill annular ring descriptor matching Altium `f4c1793a`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BackDrillRing {
    pub outer_radius_mm: f32,
    pub drill_radius_mm: f32,
    pub start_layer: u8,
    pub end_layer: u8,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pad_labels_cull_below_18px_and_show_above() {
        assert!(!should_draw_pad_label(17.9));
        assert!(should_draw_pad_label(18.0));
        assert_eq!(format_pad_label("2", " LED1 "), ("2".into(), "LED1".into()));
    }

    #[test]
    fn track_net_labels_respect_width_and_length_floors() {
        assert!(!should_draw_track_net_label(12.0, 100.0));
        assert!(!should_draw_track_net_label(16.0, 40.0));
        assert!(should_draw_track_net_label(14.0, 60.0));
    }

    #[test]
    fn mask_halo_and_clearance_callout() {
        assert_eq!(mask_expansion_half_extents(0.5, 0.4, 0.1), [0.6, 0.5]);
        assert_eq!(format_clearance_callout(0.098), "< 0.10mm");
    }

    #[test]
    fn length_gauge_tracks_tolerance_and_normalized_position() {
        let g = LengthGaugeState {
            current_mm: 47.197,
            min_mm: 46.58,
            target_mm: 47.58,
            max_mm: 47.58,
        };
        assert!(g.in_tolerance());
        assert_eq!(g.readout(), "47.197mm");
        assert!(g.normalized(g.min_mm) < g.normalized(g.current_mm));
        assert!(g.normalized(g.current_mm) <= g.normalized(g.max_mm));
    }
}
