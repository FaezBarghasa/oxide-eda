//! Interactive PCB Routing: LookAhead segment solver, RoutingHUD, ClearanceBoundary,
//! BoardPlanningMode, and RelativeOrigin (headless-testable, zero iced dependency).

use crate::schematic::Point;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum RoutingMode {
    #[default]
    Walkaround,
    PushAndShove,
    HugAndPush,
    IgnoreObstacles,
}

/// OrCAD X 26.1 customizable RoutingHUD color schemes (H2H-PLAN C4).
///
/// Each scheme is a (surface, accent, text) triple the HUD overlay
/// renders with. The schemes are fixed names — users pick one, they do
/// not author arbitrary palettes — matching OrCAD's named-scheme model.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum HudColorScheme {
    /// Dark elevated surface, oxide-orange accent (default; matches
    /// the pre-C4 hardcoded HUD colors).
    #[default]
    DarkOxide,
    /// Light surface, dark text — for bright-room / print-review work.
    LightContrast,
    /// High-contrast safety scheme: black surface, amber accent.
    HighContrast,
    /// Colorblind-safe scheme (blue/orange pair, OKabe-Ito derived).
    ColorblindSafe,
}

impl HudColorScheme {
    /// All scheme ids in display order (for the prefs selector).
    pub const ALL: &'static [HudColorScheme] = &[
        HudColorScheme::DarkOxide,
        HudColorScheme::LightContrast,
        HudColorScheme::HighContrast,
        HudColorScheme::ColorblindSafe,
    ];

    /// Human-readable name shown in the selector.
    pub fn label(self) -> &'static str {
        match self {
            Self::DarkOxide => "Dark (Oxide)",
            Self::LightContrast => "Light contrast",
            Self::HighContrast => "High contrast",
            Self::ColorblindSafe => "Colorblind-safe",
        }
    }

    /// The scheme's (surface, accent, text, muted-text) palette as
    /// RGB triples in 0.0–1.0 — headless so `oxide-types` keeps its
    /// zero-iced dependency; the iced overlay maps these to `Color`s.
    ///
    /// `DarkOxide` reproduces the pre-C4 hardcoded HUD colors exactly
    /// (`dna::SURFACE_ELEVATED` / `ACCENT_OXIDE_ELEVATED` /
    /// `TEXT_PRIMARY` / `TEXT_MUTED_AA`), so boards saved before C4
    /// render byte-identically.
    pub fn colors(self) -> HudPalette {
        match self {
            Self::DarkOxide => HudPalette {
                // dna::SURFACE_ELEVATED #484848 / ACCENT_OXIDE_ELEVATED
                // #F5A642 / TEXT_PRIMARY #DCDCDC / TEXT_MUTED_AA #ADADAD
                // — the pre-C4 hardcoded HUD colors, byte-identical.
                surface: [0x48 as f64 / 255.0; 3],
                accent: [
                    0xF5 as f64 / 255.0,
                    0xA6 as f64 / 255.0,
                    0x42 as f64 / 255.0,
                ],
                text: [0xDC as f64 / 255.0; 3],
                muted: [0xAD as f64 / 255.0; 3],
            },
            Self::LightContrast => HudPalette {
                surface: [0.973, 0.973, 0.961],
                accent: [0.722, 0.404, 0.110],
                text: [0.118, 0.125, 0.145],
                muted: [0.420, 0.439, 0.470],
            },
            Self::HighContrast => HudPalette {
                surface: [0.039, 0.039, 0.043],
                accent: [1.000, 0.753, 0.000],
                text: [1.000, 1.000, 1.000],
                muted: [0.820, 0.820, 0.820],
            },
            Self::ColorblindSafe => HudPalette {
                surface: [0.125, 0.141, 0.180],
                accent: [0.337, 0.706, 0.914],
                text: [0.925, 0.933, 0.945],
                muted: [0.659, 0.690, 0.741],
            },
        }
    }
}

/// One HUD color scheme's four roles, as RGB triples in 0.0–1.0.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HudPalette {
    pub surface: [f64; 3],
    pub accent: [f64; 3],
    pub text: [f64; 3],
    pub muted: [f64; 3],
}

/// `pick_list` renders options through `ToString` — use the scheme's
/// human label.
impl std::fmt::Display for HudColorScheme {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.label())
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LookAheadSegment {
    pub start: Point,
    pub elbow: Point,
    pub end: Point,
    pub width_mm: f64,
    pub layer: String,
    pub total_length_mm: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ClearanceBoundary {
    pub net_name: String,
    pub clearance_mm: f64,
    pub active: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RoutingHudState {
    pub active_net: String,
    pub layer: String,
    pub track_width_mm: f64,
    pub via_diameter_mm: f64,
    pub via_hole_mm: f64,
    pub clearance_mm: f64,
    pub routed_length_mm: f64,
    pub mode: RoutingMode,
    /// OrCAD X 26.1 HUD color scheme (H2H-PLAN C4). `#[serde(default)]`
    /// keeps boards saved before C4 loading unchanged.
    #[serde(default)]
    pub scheme: HudColorScheme,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum BoardPlanningMode {
    #[default]
    Standard2D,
    BoardPlanning,
    Native3D,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, Default)]
pub struct RelativeOrigin {
    pub origin: Point,
    pub active: bool,
}

/// Computes a 45-degree mitered LookAhead segment from `start` to `cursor`.
pub fn compute_lookahead_45(
    start: Point,
    cursor: Point,
    width_mm: f64,
    layer: impl Into<String>,
) -> LookAheadSegment {
    let dx = cursor.x - start.x;
    let dy = cursor.y - start.y;
    let adx = dx.abs();
    let ady = dy.abs();
    let diag = adx.min(ady);
    let sx = if dx >= 0.0 { 1.0 } else { -1.0 };
    let sy = if dy >= 0.0 { 1.0 } else { -1.0 };

    let elbow = Point::new(start.x + sx * diag, start.y + sy * diag);
    let len1 = (diag * diag + diag * diag).sqrt();
    let len2 = ((cursor.x - elbow.x).powi(2) + (cursor.y - elbow.y).powi(2)).sqrt();

    LookAheadSegment {
        start,
        elbow,
        end: cursor,
        width_mm,
        layer: layer.into(),
        total_length_mm: len1 + len2,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lookahead_45_computes_mitered_elbow_and_length() {
        let seg = compute_lookahead_45(Point::new(0.0, 0.0), Point::new(10.0, 4.0), 0.25, "F.Cu");
        assert!((seg.elbow.x - 4.0).abs() < 1e-9);
        assert!((seg.elbow.y - 4.0).abs() < 1e-9);
        let expected_len = (32.0_f64).sqrt() + 6.0;
        assert!((seg.total_length_mm - expected_len).abs() < 1e-9);
    }
}
