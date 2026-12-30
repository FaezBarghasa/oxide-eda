//! Geometric Dimensioning and Tolerancing (GD&T) per ASME Y14.5 & ISO 128.
//!
//! Provides data structures for feature control frames, tolerance modifiers,
//! datum reference frames, and associative dimensioning annotations.

use serde::{Deserialize, Serialize};

/// Geometric Characteristic Symbols per ASME Y14.5-2018.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum GeometricCharacteristic {
    // Form
    Straightness,
    Flatness,
    Circularity,
    Cylindricity,
    // Profile
    ProfileOfLine,
    ProfileOfSurface,
    // Orientation
    Perpendicularity,
    Parallelism,
    Angularity,
    // Location
    Position,
    Concentricity,
    Symmetry,
    // Runout
    CircularRunout,
    TotalRunout,
}

impl GeometricCharacteristic {
    /// Render a crisp inline SVG vector glyph centered at `(cx, cy)` with size `s`
    /// (zero font dependency across ImageMagick, Chrome, Inkscape, and Acrobat).
    pub fn to_svg_icon(self, cx: f64, cy: f64, s: f64) -> String {
        let r = s * 0.36;
        match self {
            Self::Flatness => format!(
                "  <polygon points=\"{:.2},{:.2} {:.2},{:.2} {:.2},{:.2} {:.2},{:.2}\" fill=\"none\" stroke=\"#000\" stroke-width=\"0.30\" />\n",
                cx - r * 1.15, cy + r * 0.70,
                cx - r * 0.45, cy - r * 0.70,
                cx + r * 1.15, cy - r * 0.70,
                cx + r * 0.45, cy + r * 0.70,
            ),
            Self::Perpendicularity => format!(
                "  <line x1=\"{:.2}\" y1=\"{:.2}\" x2=\"{:.2}\" y2=\"{:.2}\" stroke=\"#000\" stroke-width=\"0.30\" />\n  <line x1=\"{cx:.2}\" y1=\"{:.2}\" x2=\"{cx:.2}\" y2=\"{:.2}\" stroke=\"#000\" stroke-width=\"0.30\" />\n",
                cx - r, cy + r * 0.8, cx + r, cy + r * 0.8,
                cy - r * 0.8, cy + r * 0.8,
            ),
            Self::Parallelism => format!(
                "  <line x1=\"{:.2}\" y1=\"{:.2}\" x2=\"{:.2}\" y2=\"{:.2}\" stroke=\"#000\" stroke-width=\"0.30\" />\n  <line x1=\"{:.2}\" y1=\"{:.2}\" x2=\"{:.2}\" y2=\"{:.2}\" stroke=\"#000\" stroke-width=\"0.30\" />\n",
                cx - r * 0.9, cy + r * 0.8, cx - r * 0.1, cy - r * 0.8,
                cx + r * 0.1, cy + r * 0.8, cx + r * 0.9, cy - r * 0.8,
            ),
            Self::Position => format!(
                "  <circle cx=\"{cx:.2}\" cy=\"{cy:.2}\" r=\"{:.2}\" fill=\"none\" stroke=\"#000\" stroke-width=\"0.30\" />\n  <line x1=\"{:.2}\" y1=\"{cy:.2}\" x2=\"{:.2}\" y2=\"{cy:.2}\" stroke=\"#000\" stroke-width=\"0.28\" />\n  <line x1=\"{cx:.2}\" y1=\"{:.2}\" x2=\"{cx:.2}\" y2=\"{:.2}\" stroke=\"#000\" stroke-width=\"0.28\" />\n",
                r * 0.72, cx - r * 1.15, cx + r * 1.15, cy - r * 1.15, cy + r * 1.15,
            ),
            Self::Circularity => format!(
                "  <circle cx=\"{cx:.2}\" cy=\"{cy:.2}\" r=\"{r:.2}\" fill=\"none\" stroke=\"#000\" stroke-width=\"0.30\" />\n"
            ),
            Self::Straightness => format!(
                "  <line x1=\"{:.2}\" y1=\"{cy:.2}\" x2=\"{:.2}\" y2=\"{cy:.2}\" stroke=\"#000\" stroke-width=\"0.32\" />\n",
                cx - r, cx + r
            ),
            _ => format!(
                "  <text x=\"{cx:.2}\" y=\"{:.2}\" text-anchor=\"middle\" class=\"fcf-text\">{}</text>\n",
                cy + s * 0.22,
                xml_escape(self.symbol())
            ),
        }
    }

    /// Official ASME Y14.5-2018 / ISO 1101 geometric characteristic glyph.
    pub const fn symbol(self) -> &'static str {
        match self {
            Self::Straightness => "—",
            Self::Flatness => "▱",
            Self::Circularity => "○",
            Self::Cylindricity => "⌭",
            Self::ProfileOfLine => "⌒",
            Self::ProfileOfSurface => "⌓",
            Self::Perpendicularity => "⊥",
            Self::Parallelism => "∥",
            Self::Angularity => "∠",
            Self::Position => "⌖",
            Self::Concentricity => "◎",
            Self::Symmetry => "⌯",
            Self::CircularRunout => "↗",
            Self::TotalRunout => "⌰",
        }
    }
}

/// Escape text for safe SVG XML embedding.
pub fn xml_escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}

/// Material Condition Modifiers per ASME Y14.5.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum MaterialCondition {
    /// Maximum Material Condition (MMC - [M])
    MaximumMaterialCondition,
    /// Least Material Condition (LMC - [L])
    LeastMaterialCondition,
    /// Regardless of Feature Size (RFS) - default
    RegardlessOfFeatureSize,
}

/// Datum Reference with optional material boundary modifier.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DatumReference {
    pub label: String,
    pub modifier: Option<MaterialCondition>,
}

/// Feature Control Frame (FCF) per ASME Y14.5.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FeatureControlFrame {
    pub characteristic: GeometricCharacteristic,
    pub is_diameter_zone: bool,
    pub tolerance_value_mm: f64,
    pub material_condition: Option<MaterialCondition>,
    pub primary_datum: Option<DatumReference>,
    pub secondary_datum: Option<DatumReference>,
    pub tertiary_datum: Option<DatumReference>,
}

impl FeatureControlFrame {
    pub fn new(characteristic: GeometricCharacteristic, tolerance_value_mm: f64) -> Self {
        Self {
            characteristic,
            is_diameter_zone: false,
            tolerance_value_mm,
            material_condition: None,
            primary_datum: None,
            secondary_datum: None,
            tertiary_datum: None,
        }
    }

    fn format_modifier(modifier: Option<MaterialCondition>) -> &'static str {
        match modifier {
            Some(MaterialCondition::MaximumMaterialCondition) => " Ⓜ",
            Some(MaterialCondition::LeastMaterialCondition) => " Ⓛ",
            _ => "",
        }
    }

    /// Generates an ASME Y14.5 / ISO 1101 symbolic string e.g. "| ⌖ | Ø0.050 Ⓜ | A | B Ⓜ | C |"
    pub fn to_standard_string(&self) -> String {
        let diam = if self.is_diameter_zone { "Ø" } else { "" };
        let mut parts = vec![
            self.characteristic.symbol().to_string(),
            format!(
                "{}{:.3}{}",
                diam,
                self.tolerance_value_mm,
                Self::format_modifier(self.material_condition)
            ),
        ];
        for d in [&self.primary_datum, &self.secondary_datum, &self.tertiary_datum]
            .into_iter()
            .flatten()
        {
            parts.push(format!("{}{}", d.label, Self::format_modifier(d.modifier)));
        }
        format!("| {} |", parts.join(" | "))
    }

    /// Render this Feature Control Frame as a crisp ASME Y14.5 boxed SVG cell group.
    pub fn to_svg_box(&self, x: f64, y: f64, h: f64) -> String {
        let diam = if self.is_diameter_zone { "Ø" } else { "" };
        let tol_text = format!(
            "{}{:.3}{}",
            diam,
            self.tolerance_value_mm,
            Self::format_modifier(self.material_condition)
        );
        let mut cells: Vec<(String, f64)> = vec![
            (self.characteristic.symbol().to_string(), h * 1.4),
            (tol_text, h * 3.2),
        ];
        for d in [&self.primary_datum, &self.secondary_datum, &self.tertiary_datum]
            .into_iter()
            .flatten()
        {
            let lbl = format!("{}{}", d.label, Self::format_modifier(d.modifier));
            let w = if d.modifier.is_some() { h * 1.8 } else { h * 1.2 };
            cells.push((lbl, w));
        }
        let mut out = String::new();
        let mut cx = x;
        for (i, (txt, cw)) in cells.iter().enumerate() {
            out.push_str(&format!(
                "  <rect x=\"{cx:.2}\" y=\"{y:.2}\" width=\"{cw:.2}\" height=\"{h:.2}\" class=\"fcf-box\" />\n"
            ));
            if i == 0 {
                out.push_str(&self.characteristic.to_svg_icon(cx + cw * 0.5, y + h * 0.5, h));
            } else {
                out.push_str(&format!(
                    "  <text x=\"{:.2}\" y=\"{:.2}\" text-anchor=\"middle\" class=\"fcf-text\">{}</text>\n",
                    cx + cw * 0.5,
                    y + h * 0.68,
                    xml_escape(txt)
                ));
            }
            cx += cw;
        }
        out
    }
}

/// Associative Dimensioning Types.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum DimensionKind {
    Linear {
        p1: [f64; 2],
        p2: [f64; 2],
        text_pos: [f64; 2],
        measured_value_mm: f64,
        tolerance_plus_mm: f64,
        tolerance_minus_mm: f64,
    },
    Ordinate {
        datum_origin: [f64; 2],
        target_point: [f64; 2],
        is_horizontal: bool,
        measured_value_mm: f64,
    },
    Radial {
        center: [f64; 2],
        rim_point: [f64; 2],
        radius_mm: f64,
    },
    Diameter {
        center: [f64; 2],
        diameter_mm: f64,
    },
    GdtCallout {
        anchor_point: [f64; 2],
        frame: FeatureControlFrame,
    },
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_feature_control_frame_formatting() {
        let mut fcf = FeatureControlFrame::new(GeometricCharacteristic::Position, 0.05);
        fcf.is_diameter_zone = true;
        fcf.material_condition = Some(MaterialCondition::MaximumMaterialCondition);
        fcf.primary_datum = Some(DatumReference {
            label: "A".to_string(),
            modifier: None,
        });
        fcf.secondary_datum = Some(DatumReference {
            label: "B".to_string(),
            modifier: Some(MaterialCondition::MaximumMaterialCondition),
        });

        let formatted = fcf.to_standard_string();
        assert!(formatted.contains('⌖'), "expected position glyph: {formatted}");
        assert!(formatted.contains('Ⓜ'), "expected MMC glyph: {formatted}");
        assert!(!formatted.contains('Ⓓ'), "must not emit invalid Ⓓ glyph");
        assert!(formatted.contains("Ø0.050"));
        assert!(formatted.contains("A"));
        assert!(formatted.contains("B"));

        let svg = fcf.to_svg_box(10.0, 20.0, 6.0);
        assert!(svg.contains("<rect") && svg.contains("fcf-box") && svg.contains("<circle") && svg.contains("<line"));
    }
}
