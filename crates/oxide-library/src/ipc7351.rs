//! Pure-Rust IPC-7351B parametric land-pattern generators for SMD chip
//! passives (`0201–2512`), dual-row gull-wing (`SOIC`/`TSSOP`), and quad
//! (`QFN`/`LQFP`) packages, with courtyard and 3D body envelope metadata.

use serde::{Deserialize, Serialize};

/// IPC-7351B board density level.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum DensityLevel {
    /// Level C — High component density (smallest fillets).
    Least,
    /// Level B — Nominal / balanced (default).
    #[default]
    Nominal,
    /// Level A — Rugged / low density (largest fillets).
    Most,
}

impl DensityLevel {
    pub const fn courtyard_excess_mm(self) -> f64 {
        match self {
            Self::Least => 0.10,
            Self::Nominal => 0.25,
            Self::Most => 0.50,
        }
    }

    pub const fn chip_toe_mm(self) -> f64 {
        match self {
            Self::Least => 0.15,
            Self::Nominal => 0.35,
            Self::Most => 0.55,
        }
    }

    pub const fn chip_side_mm(self) -> f64 {
        match self {
            Self::Least => -0.05,
            Self::Nominal => 0.0,
            Self::Most => 0.05,
        }
    }

    pub const fn gullwing_toe_mm(self) -> f64 {
        match self {
            Self::Least => 0.15,
            Self::Nominal => 0.35,
            Self::Most => 0.55,
        }
    }

    pub const fn gullwing_heel_mm(self) -> f64 {
        match self {
            Self::Least => 0.25,
            Self::Nominal => 0.35,
            Self::Most => 0.45,
        }
    }
}

/// Generated rectangular SMD pad in millimeters relative to package origin.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GeneratedPad {
    pub number: String,
    pub x_mm: f64,
    pub y_mm: f64,
    pub width_mm: f64,
    pub height_mm: f64,
}

/// Generated land-pattern geometry + courtyard + 3D body envelope.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LandPattern {
    pub name: String,
    pub pads: Vec<GeneratedPad>,
    pub courtyard_width_mm: f64,
    pub courtyard_height_mm: f64,
    pub body_width_mm: f64,
    pub body_length_mm: f64,
    pub body_height_mm: f64,
}

/// 2-terminal chip passive specification (mm).
#[derive(Debug, Clone, Copy)]
pub struct ChipSpec {
    pub length_mm: f64,
    pub width_mm: f64,
    pub height_mm: f64,
    pub terminal_length_mm: f64,
}

/// Dual-row gull-wing IC specification (`SOIC`, `TSSOP`, `SSOP`, `MSOP`).
#[derive(Debug, Clone, Copy)]
pub struct DualRowSpec {
    pub pin_count: usize,
    pub pitch_mm: f64,
    pub lead_span_mm: f64,
    pub lead_length_mm: f64,
    pub lead_width_mm: f64,
    pub body_width_mm: f64,
    pub body_length_mm: f64,
    pub body_height_mm: f64,
}

/// Quad flat package specification (`QFN`, `DFN`, `LQFP`).
#[derive(Debug, Clone, Copy)]
pub struct QuadSpec {
    pub pins_per_side: usize,
    pub pitch_mm: f64,
    pub body_mm: f64,
    pub body_height_mm: f64,
    pub pad_length_mm: f64,
    pub pad_width_mm: f64,
    pub exposed_pad_mm: Option<f64>,
}

/// Generates an IPC-7351B 2-pad SMD chip passive land pattern.
pub fn generate_chip_passive(name: &str, spec: &ChipSpec, density: DensityLevel) -> LandPattern {
    let toe = density.chip_toe_mm();
    let side = density.chip_side_mm();
    let outer = spec.length_mm + 2.0 * toe;
    let inner = (spec.length_mm - 2.0 * spec.terminal_length_mm).max(0.2);
    let pad_w = ((outer - inner) * 0.5).max(0.25);
    let pad_h = (spec.width_mm + 2.0 * side).max(0.25);
    let cx = (inner + pad_w) * 0.5;
    let excess = density.courtyard_excess_mm();

    LandPattern {
        name: name.to_string(),
        pads: vec![
            GeneratedPad {
                number: "1".into(),
                x_mm: -cx,
                y_mm: 0.0,
                width_mm: pad_w,
                height_mm: pad_h,
            },
            GeneratedPad {
                number: "2".into(),
                x_mm: cx,
                y_mm: 0.0,
                width_mm: pad_w,
                height_mm: pad_h,
            },
        ],
        courtyard_width_mm: outer + 2.0 * excess,
        courtyard_height_mm: pad_h.max(spec.width_mm) + 2.0 * excess,
        body_width_mm: spec.length_mm,
        body_length_mm: spec.width_mm,
        body_height_mm: spec.height_mm,
    }
}

/// Generates an IPC-7351B dual-row gull-wing IC land pattern.
pub fn generate_soic(name: &str, spec: &DualRowSpec, density: DensityLevel) -> LandPattern {
    let per_side = (spec.pin_count / 2).max(1);
    let toe = density.gullwing_toe_mm();
    let heel = density.gullwing_heel_mm();
    let pad_w = (spec.lead_length_mm + toe + heel).max(0.4);
    let pad_h = (spec.lead_width_mm + 0.06).max(0.2);
    let inner = (spec.lead_span_mm - 2.0 * spec.lead_length_mm - 2.0 * heel).max(0.4);
    let cx = (inner + pad_w) * 0.5;
    let y0 = -((per_side - 1) as f64) * spec.pitch_mm * 0.5;

    let mut pads = Vec::with_capacity(per_side * 2);
    for i in 0..per_side {
        let y = y0 + i as f64 * spec.pitch_mm;
        pads.push(GeneratedPad {
            number: (i + 1).to_string(),
            x_mm: -cx,
            y_mm: y,
            width_mm: pad_w,
            height_mm: pad_h,
        });
    }
    for i in 0..per_side {
        let y = -y0 - i as f64 * spec.pitch_mm;
        pads.push(GeneratedPad {
            number: (per_side + i + 1).to_string(),
            x_mm: cx,
            y_mm: y,
            width_mm: pad_w,
            height_mm: pad_h,
        });
    }
    let excess = density.courtyard_excess_mm();
    let total_w = (2.0 * cx + pad_w).max(spec.body_width_mm);
    let total_h = (spec.body_length_mm).max((per_side as f64 - 1.0) * spec.pitch_mm + pad_h);

    LandPattern {
        name: name.to_string(),
        pads,
        courtyard_width_mm: total_w + 2.0 * excess,
        courtyard_height_mm: total_h + 2.0 * excess,
        body_width_mm: spec.body_width_mm,
        body_length_mm: spec.body_length_mm,
        body_height_mm: spec.body_height_mm,
    }
}

/// Generates a square QFN/LQFP land pattern with optional central exposed thermal pad.
pub fn generate_qfn(name: &str, spec: &QuadSpec, density: DensityLevel) -> LandPattern {
    let n = spec.pins_per_side.max(1);
    let start = -((n - 1) as f64) * spec.pitch_mm * 0.5;
    let offset = spec.body_mm * 0.5;
    let mut pads = Vec::with_capacity(n * 4 + usize::from(spec.exposed_pad_mm.is_some()));

    for i in 0..n {
        let pos = start + i as f64 * spec.pitch_mm;
        // Left side (top to bottom)
        pads.push(GeneratedPad {
            number: (i + 1).to_string(),
            x_mm: -offset,
            y_mm: pos,
            width_mm: spec.pad_length_mm,
            height_mm: spec.pad_width_mm,
        });
    }
    for i in 0..n {
        let pos = start + i as f64 * spec.pitch_mm;
        // Bottom side (left to right)
        pads.push(GeneratedPad {
            number: (n + i + 1).to_string(),
            x_mm: pos,
            y_mm: offset,
            width_mm: spec.pad_width_mm,
            height_mm: spec.pad_length_mm,
        });
    }
    for i in 0..n {
        let pos = -start - i as f64 * spec.pitch_mm;
        // Right side (bottom to top)
        pads.push(GeneratedPad {
            number: (2 * n + i + 1).to_string(),
            x_mm: offset,
            y_mm: pos,
            width_mm: spec.pad_length_mm,
            height_mm: spec.pad_width_mm,
        });
    }
    for i in 0..n {
        let pos = -start - i as f64 * spec.pitch_mm;
        // Top side (right to left)
        pads.push(GeneratedPad {
            number: (3 * n + i + 1).to_string(),
            x_mm: pos,
            y_mm: -offset,
            width_mm: spec.pad_width_mm,
            height_mm: spec.pad_length_mm,
        });
    }
    if let Some(ep) = spec.exposed_pad_mm {
        pads.push(GeneratedPad {
            number: (4 * n + 1).to_string(),
            x_mm: 0.0,
            y_mm: 0.0,
            width_mm: ep,
            height_mm: ep,
        });
    }

    let excess = density.courtyard_excess_mm();
    let span = spec.body_mm + spec.pad_length_mm;
    LandPattern {
        name: name.to_string(),
        pads,
        courtyard_width_mm: span + 2.0 * excess,
        courtyard_height_mm: span + 2.0 * excess,
        body_width_mm: spec.body_mm,
        body_length_mm: spec.body_mm,
        body_height_mm: spec.body_height_mm,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chip_0603_density_scales_courtyard_monotonically() {
        let spec = ChipSpec {
            length_mm: 1.6,
            width_mm: 0.8,
            height_mm: 0.45,
            terminal_length_mm: 0.35,
        };
        let l = generate_chip_passive("R_0603", &spec, DensityLevel::Least);
        let n = generate_chip_passive("R_0603", &spec, DensityLevel::Nominal);
        let m = generate_chip_passive("R_0603", &spec, DensityLevel::Most);
        assert_eq!(n.pads.len(), 2);
        assert!(l.courtyard_width_mm < n.courtyard_width_mm);
        assert!(n.courtyard_width_mm < m.courtyard_width_mm);
    }

    #[test]
    fn soic8_generates_two_opposing_rows() {
        let spec = DualRowSpec {
            pin_count: 8,
            pitch_mm: 1.27,
            lead_span_mm: 6.0,
            lead_length_mm: 0.7,
            lead_width_mm: 0.42,
            body_width_mm: 3.9,
            body_length_mm: 4.9,
            body_height_mm: 1.75,
        };
        let lp = generate_soic("SOIC-8", &spec, DensityLevel::Nominal);
        assert_eq!(lp.pads.len(), 8);
        assert!(lp.pads[0].x_mm < 0.0);
        assert!(lp.pads[4].x_mm > 0.0);
    }

    #[test]
    fn qfn16_includes_exposed_thermal_pad() {
        let spec = QuadSpec {
            pins_per_side: 4,
            pitch_mm: 0.5,
            body_mm: 3.0,
            body_height_mm: 0.85,
            pad_length_mm: 0.6,
            pad_width_mm: 0.25,
            exposed_pad_mm: Some(1.7),
        };
        let lp = generate_qfn("QFN-16", &spec, DensityLevel::Nominal);
        assert_eq!(lp.pads.len(), 17);
        assert_eq!(lp.pads.last().unwrap().number, "17");
    }
}
