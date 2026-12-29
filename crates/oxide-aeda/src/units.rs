//! Physical quantity parsing and SI dimensional analysis (`< 2 ms` Tier-A gate).
//!
//! Uses integer-scaled values (`mantissa * 10^scale`) and a 7-component SI
//! dimension vector `[L, M, T, I, Theta, N, J]` so all quantities remain
//! `Eq + Ord + Hash` for deterministic canonical formatting and proptests.

use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::model::{AedaDocument, AedaError};

/// 7-component SI base dimension exponents `[L, M, T, I, Theta, N, J]`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct Dimension(pub [i8; 7]);

impl Dimension {
    pub const DIMENSIONLESS: Self = Self([0, 0, 0, 0, 0, 0, 0]);
    pub const LENGTH: Self = Self([1, 0, 0, 0, 0, 0, 0]);
    pub const AREA: Self = Self([2, 0, 0, 0, 0, 0, 0]);
    pub const VOLUME: Self = Self([3, 0, 0, 0, 0, 0, 0]);
    pub const TIME: Self = Self([0, 0, 1, 0, 0, 0, 0]);
    pub const FREQUENCY: Self = Self([0, 0, -1, 0, 0, 0, 0]);
    pub const CURRENT: Self = Self([0, 0, 0, 1, 0, 0, 0]);
    pub const TEMPERATURE: Self = Self([0, 0, 0, 0, 1, 0, 0]);
    pub const VOLTAGE: Self = Self([2, 1, -3, -1, 0, 0, 0]);
    pub const RESISTANCE: Self = Self([2, 1, -3, -2, 0, 0, 0]);
    pub const CONDUCTIVITY: Self = Self([-3, -1, 3, 2, 0, 0, 0]);
    pub const POWER: Self = Self([2, 1, -3, 0, 0, 0, 0]);
    pub const THERMAL_COND: Self = Self([1, 1, -3, 0, -1, 0, 0]);
    pub const CAPACITANCE: Self = Self([-2, -1, 4, 2, 0, 0, 0]);
    pub const INDUCTANCE: Self = Self([2, 1, -2, -2, 0, 0, 0]);
    pub const ANGLE: Self = Self([0, 0, 0, 0, 0, 0, 0]);

    pub const fn mul(self, rhs: Self) -> Self {
        Self([
            self.0[0] + rhs.0[0],
            self.0[1] + rhs.0[1],
            self.0[2] + rhs.0[2],
            self.0[3] + rhs.0[3],
            self.0[4] + rhs.0[4],
            self.0[5] + rhs.0[5],
            self.0[6] + rhs.0[6],
        ])
    }

    pub const fn div(self, rhs: Self) -> Self {
        Self([
            self.0[0] - rhs.0[0],
            self.0[1] - rhs.0[1],
            self.0[2] - rhs.0[2],
            self.0[3] - rhs.0[3],
            self.0[4] - rhs.0[4],
            self.0[5] - rhs.0[5],
            self.0[6] - rhs.0[6],
        ])
    }

    pub fn is_compatible(self, other: Self) -> bool {
        self == other
    }
}

/// Supported physical units with deterministic wire formatting.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Unit {
    // Length
    Nm,
    Um,
    Mm,
    Mil,
    M,
    // Electrical
    Mv,
    V,
    Ma,
    A,
    Ohm,
    KOhm,
    MOhm,
    F,
    Uf,
    Nf,
    Pf,
    H,
    Uh,
    Nh,
    // Frequency & time
    Hz,
    KHz,
    MHz,
    GHz,
    S,
    Ms,
    Us,
    Ns,
    Ps,
    // Thermal & power
    K,
    DegC,
    Mw,
    W,
    WPerMK,
    SPerM,
    // Dimensionless / angle
    Percent,
    Ppm,
    Deg,
    One,
}

impl Unit {
    pub fn parse(raw: &str) -> Option<Self> {
        match raw.trim() {
            "nm" => Some(Self::Nm),
            "um" | "µm" => Some(Self::Um),
            "mm" => Some(Self::Mm),
            "mil" => Some(Self::Mil),
            "m" => Some(Self::M),
            "mV" => Some(Self::Mv),
            "V" => Some(Self::V),
            "mA" => Some(Self::Ma),
            "A" => Some(Self::A),
            "Ohm" | "ohm" | "Ω" => Some(Self::Ohm),
            "kOhm" | "kohm" | "kΩ" => Some(Self::KOhm),
            "MOhm" | "Mohm" | "MΩ" => Some(Self::MOhm),
            "F" => Some(Self::F),
            "uF" | "µF" => Some(Self::Uf),
            "nF" => Some(Self::Nf),
            "pF" => Some(Self::Pf),
            "H" => Some(Self::H),
            "uH" | "µH" => Some(Self::Uh),
            "nH" => Some(Self::Nh),
            "Hz" => Some(Self::Hz),
            "kHz" => Some(Self::KHz),
            "MHz" => Some(Self::MHz),
            "GHz" => Some(Self::GHz),
            "s" => Some(Self::S),
            "ms" => Some(Self::Ms),
            "us" | "µs" => Some(Self::Us),
            "ns" => Some(Self::Ns),
            "ps" => Some(Self::Ps),
            "K" => Some(Self::K),
            "degC" | "C" | "°C" => Some(Self::DegC),
            "mW" => Some(Self::Mw),
            "W" => Some(Self::W),
            "W/(m*K)" | "W/mK" => Some(Self::WPerMK),
            "S/m" => Some(Self::SPerM),
            "%" => Some(Self::Percent),
            "ppm" => Some(Self::Ppm),
            "deg" => Some(Self::Deg),
            "" | "1" => Some(Self::One),
            _ => None,
        }
    }

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Nm => "nm",
            Self::Um => "um",
            Self::Mm => "mm",
            Self::Mil => "mil",
            Self::M => "m",
            Self::Mv => "mV",
            Self::V => "V",
            Self::Ma => "mA",
            Self::A => "A",
            Self::Ohm => "Ohm",
            Self::KOhm => "kOhm",
            Self::MOhm => "MOhm",
            Self::F => "F",
            Self::Uf => "uF",
            Self::Nf => "nF",
            Self::Pf => "pF",
            Self::H => "H",
            Self::Uh => "uH",
            Self::Nh => "nH",
            Self::Hz => "Hz",
            Self::KHz => "kHz",
            Self::MHz => "MHz",
            Self::GHz => "GHz",
            Self::S => "s",
            Self::Ms => "ms",
            Self::Us => "us",
            Self::Ns => "ns",
            Self::Ps => "ps",
            Self::K => "K",
            Self::DegC => "degC",
            Self::Mw => "mW",
            Self::W => "W",
            Self::WPerMK => "W/(m*K)",
            Self::SPerM => "S/m",
            Self::Percent => "%",
            Self::Ppm => "ppm",
            Self::Deg => "deg",
            Self::One => "",
        }
    }

    pub const fn dimension(self) -> Dimension {
        match self {
            Self::Nm | Self::Um | Self::Mm | Self::Mil | Self::M => Dimension::LENGTH,
            Self::Mv | Self::V => Dimension::VOLTAGE,
            Self::Ma | Self::A => Dimension::CURRENT,
            Self::Ohm | Self::KOhm | Self::MOhm => Dimension::RESISTANCE,
            Self::F | Self::Uf | Self::Nf | Self::Pf => Dimension::CAPACITANCE,
            Self::H | Self::Uh | Self::Nh => Dimension::INDUCTANCE,
            Self::Hz | Self::KHz | Self::MHz | Self::GHz => Dimension::FREQUENCY,
            Self::S | Self::Ms | Self::Us | Self::Ns | Self::Ps => Dimension::TIME,
            Self::K | Self::DegC => Dimension::TEMPERATURE,
            Self::Mw | Self::W => Dimension::POWER,
            Self::WPerMK => Dimension::THERMAL_COND,
            Self::SPerM => Dimension::CONDUCTIVITY,
            Self::Percent | Self::Ppm | Self::Deg | Self::One => Dimension::DIMENSIONLESS,
        }
    }

    /// Multiplicative factor to convert this unit into its SI base unit.
    pub const fn si_factor(self) -> f64 {
        match self {
            Self::Nm => 1e-9,
            Self::Um => 1e-6,
            Self::Mm => 1e-3,
            Self::Mil => 2.54e-5,
            Self::M => 1.0,
            Self::Mv => 1e-3,
            Self::V => 1.0,
            Self::Ma => 1e-3,
            Self::A => 1.0,
            Self::Ohm => 1.0,
            Self::KOhm => 1e3,
            Self::MOhm => 1e6,
            Self::F => 1.0,
            Self::Uf => 1e-6,
            Self::Nf => 1e-9,
            Self::Pf => 1e-12,
            Self::H => 1.0,
            Self::Uh => 1e-6,
            Self::Nh => 1e-9,
            Self::Hz => 1.0,
            Self::KHz => 1e3,
            Self::MHz => 1e6,
            Self::GHz => 1e9,
            Self::S => 1.0,
            Self::Ms => 1e-3,
            Self::Us => 1e-6,
            Self::Ns => 1e-9,
            Self::Ps => 1e-12,
            Self::K | Self::DegC => 1.0,
            Self::Mw => 1e-3,
            Self::W => 1.0,
            Self::WPerMK => 1.0,
            Self::SPerM => 1.0,
            Self::Percent => 1e-2,
            Self::Ppm => 1e-6,
            Self::Deg | Self::One => 1.0,
        }
    }
}

/// Deterministic decimal fixed-point number (`mantissa * 10^-scale`), `Eq + Ord + Hash`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct DecimalVal {
    pub mantissa: i128,
    pub scale: u8,
}

impl DecimalVal {
    pub const ZERO: Self = Self {
        mantissa: 0,
        scale: 0,
    };

    pub fn parse(raw: &str) -> Result<Self, AedaError> {
        let s = raw.trim();
        if s.is_empty() {
            return Err(AedaError::InvalidNumber(s.to_string()));
        }
        let (neg, body) = if let Some(rest) = s.strip_prefix('-') {
            (true, rest)
        } else if let Some(rest) = s.strip_prefix('+') {
            (false, rest)
        } else {
            (false, s)
        };
        if let Some((whole, frac)) = body.split_once('.') {
            if !whole.bytes().all(|b| b.is_ascii_digit())
                || !frac.bytes().all(|b| b.is_ascii_digit())
                || (whole.is_empty() && frac.is_empty())
            {
                return Err(AedaError::InvalidNumber(s.to_string()));
            }
            let frac_trimmed = frac.trim_end_matches('0');
            let scale = frac_trimmed.len().min(u8::MAX as usize) as u8;
            let digits = format!(
                "{}{}",
                if whole.is_empty() { "0" } else { whole },
                &frac_trimmed[..scale as usize]
            );
            let mut m: i128 = digits
                .parse()
                .map_err(|_| AedaError::InvalidNumber(s.to_string()))?;
            if neg {
                m = -m;
            }
            Ok(Self { mantissa: m, scale })
        } else {
            if !body.bytes().all(|b| b.is_ascii_digit()) {
                return Err(AedaError::InvalidNumber(s.to_string()));
            }
            let mut m: i128 = body
                .parse()
                .map_err(|_| AedaError::InvalidNumber(s.to_string()))?;
            if neg {
                m = -m;
            }
            Ok(Self {
                mantissa: m,
                scale: 0,
            })
        }
    }

    pub fn to_f64(self) -> f64 {
        (self.mantissa as f64) / 10_f64.powi(self.scale as i32)
    }

    pub fn format_canonical(self) -> String {
        if self.scale == 0 {
            return self.mantissa.to_string();
        }
        let neg = self.mantissa < 0;
        let abs = self.mantissa.unsigned_abs().to_string();
        let scale = self.scale as usize;
        let out = if abs.len() <= scale {
            let zeros = "0".repeat(scale - abs.len());
            format!("0.{zeros}{abs}")
        } else {
            let split = abs.len() - scale;
            format!("{}.{}", &abs[..split], &abs[split..])
        };
        let trimmed = out.trim_end_matches('0').trim_end_matches('.');
        if neg {
            format!("-{trimmed}")
        } else {
            trimmed.to_string()
        }
    }
}

/// Optional symmetric tolerance (e.g., `+- 1%`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct Tolerance {
    pub value: DecimalVal,
    pub unit: Unit,
}

/// First-class dimensional physical quantity with optional tolerance or interval.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct Quantity {
    pub value: DecimalVal,
    pub unit: Unit,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tolerance: Option<Tolerance>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub interval: Option<(DecimalVal, DecimalVal)>,
}

impl Quantity {
    pub fn to_si_f64(&self) -> f64 {
        self.value.to_f64() * self.unit.si_factor()
    }

    pub fn to_mm_f64(&self) -> Option<f64> {
        if self.unit.dimension() != Dimension::LENGTH {
            return None;
        }
        Some(self.to_si_f64() * 1000.0)
    }

    pub fn format_canonical(&self) -> String {
        if let Some((lo, hi)) = self.interval {
            let u = self.unit.as_str();
            if u.is_empty() {
                return format!("[{} .. {}]", lo.format_canonical(), hi.format_canonical());
            }
            return format!(
                "[{} {u} .. {} {u}]",
                lo.format_canonical(),
                hi.format_canonical()
            );
        }
        let u = self.unit.as_str();
        let mut s = if u.is_empty() {
            self.value.format_canonical()
        } else {
            format!("{} {u}", self.value.format_canonical())
        };
        if let Some(tol) = self.tolerance {
            let tu = tol.unit.as_str();
            if tu.is_empty() {
                s.push_str(&format!(" +- {}", tol.value.format_canonical()));
            } else if tol.unit == Unit::Percent {
                s.push_str(&format!(" +- {}%", tol.value.format_canonical()));
            } else {
                s.push_str(&format!(" +- {} {tu}", tol.value.format_canonical()));
            }
        }
        s
    }
}

/// Parse a physical quantity literal such as `1.40 mm`, `35 um`, `10 kOhm +- 1%`,
/// or an interval `[8.0 V .. 24.0 V]`.
pub fn parse_quantity(raw: &str) -> Result<Quantity, AedaError> {
    let s = raw.trim();
    if let Some(inner) = s.strip_prefix('[').and_then(|r| r.strip_suffix(']')) {
        let (lo_s, hi_s) = inner
            .split_once("..")
            .ok_or_else(|| AedaError::InvalidNumber(s.to_string()))?;
        let lo_q = parse_simple_quantity(lo_s)?;
        let hi_q = parse_simple_quantity(hi_s)?;
        if !lo_q.unit.dimension().is_compatible(hi_q.unit.dimension()) {
            return Err(AedaError::Parse {
                line: 0,
                message: format!(
                    "interval unit mismatch: `{}` vs `{}`",
                    lo_q.unit.as_str(),
                    hi_q.unit.as_str()
                ),
            });
        }
        return Ok(Quantity {
            value: lo_q.value,
            unit: hi_q.unit,
            tolerance: None,
            interval: Some((lo_q.value, hi_q.value)),
        });
    }

    if let Some((base_s, tol_s)) = s.split_once("+-") {
        let mut q = parse_simple_quantity(base_s)?;
        let tol_trim = tol_s.trim();
        let tol = if let Some(pct) = tol_trim.strip_suffix('%') {
            Tolerance {
                value: DecimalVal::parse(pct)?,
                unit: Unit::Percent,
            }
        } else {
            let tq = parse_simple_quantity(tol_trim)?;
            if tq.unit != Unit::One && !tq.unit.dimension().is_compatible(q.unit.dimension()) {
                return Err(AedaError::Parse {
                    line: 0,
                    message: format!(
                        "tolerance unit mismatch: `{}` vs `{}`",
                        q.unit.as_str(),
                        tq.unit.as_str()
                    ),
                });
            }
            Tolerance {
                value: tq.value,
                unit: tq.unit,
            }
        };
        q.tolerance = Some(tol);
        return Ok(q);
    }

    parse_simple_quantity(s)
}

fn parse_simple_quantity(raw: &str) -> Result<Quantity, AedaError> {
    let s = raw.trim();
    if s.is_empty() {
        return Err(AedaError::InvalidNumber(s.to_string()));
    }
    let split_idx = s
        .bytes()
        .position(|b| !(b.is_ascii_digit() || matches!(b, b'.' | b'-' | b'+')))
        .unwrap_or(s.len());
    let num_s = s[..split_idx].trim();
    let unit_s = s[split_idx..].trim();
    let value = DecimalVal::parse(num_s)?;
    let unit = Unit::parse(unit_s).ok_or_else(|| AedaError::Parse {
        line: 0,
        message: format!("unknown physical unit `{unit_s}` in `{s}`"),
    })?;
    Ok(Quantity {
        value,
        unit,
        tolerance: None,
        interval: None,
    })
}

/// Diagnostic returned by dimensional analysis.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Error)]
#[error("unit mismatch in `{sid}` key `{key}`: {message}")]
pub struct UnitDiagnostic {
    pub sid: String,
    pub key: String,
    pub message: String,
}

/// Verify dimensional compatibility of quantities in binary additive/multiplicative
/// expressions across all `AspectBlock`s and `InvariantRule`s in `doc` (`< 2 ms`).
pub fn check_dimensions(doc: &AedaDocument) -> Vec<UnitDiagnostic> {
    let mut diags = Vec::new();
    for aspect in &doc.aspects {
        for (key, val) in &aspect.params {
            check_expr_dims(&aspect.target.0, key, val, &mut diags);
            if (val.starts_with('[') || val.contains("+-"))
                && let Err(err) = parse_quantity(val)
            {
                diags.push(UnitDiagnostic {
                    sid: aspect.target.0.clone(),
                    key: key.clone(),
                    message: err.to_string(),
                });
            }
        }
        for rule in &aspect.rules {
            check_expr_dims(&aspect.target.0, rule.op.as_str(), &rule.expr, &mut diags);
        }
    }
    diags
}

fn check_expr_dims(sid: &str, key: &str, expr: &str, diags: &mut Vec<UnitDiagnostic>) {
    // Strip trailing inline comment before scanning operators.
    let clean = expr
        .split('#')
        .next()
        .unwrap_or(expr)
        .split("//")
        .next()
        .unwrap_or(expr)
        .trim();
    if clean.is_empty() || clean.starts_with('[') || clean.contains("+-") {
        return;
    }
    // Check additive/subtractive pairs even without surrounding spaces (e.g. `10mm+5V`).
    if let Some((lhs, rhs)) = split_additive(clean)
        && let (Ok(lq), Ok(rq)) = (parse_quantity(lhs), parse_quantity(rhs))
        && !lq.unit.dimension().is_compatible(rq.unit.dimension())
    {
        diags.push(UnitDiagnostic {
            sid: sid.to_string(),
            key: key.to_string(),
            message: format!(
                "cannot combine `{}` ({:?}) with `{}` ({:?})",
                lhs.trim(),
                lq.unit.dimension(),
                rhs.trim(),
                rq.unit.dimension()
            ),
        });
    }
}

fn split_additive(expr: &str) -> Option<(&str, &str)> {
    let bytes = expr.as_bytes();
    for i in 1..bytes.len() {
        let b = bytes[i];
        if (b == b'+' || b == b'-')
            && bytes[i - 1] != b'('
            && bytes[i - 1] != b'e'
            && bytes[i - 1] != b'E'
        {
            let lhs = expr[..i].trim();
            let rhs = expr[i + 1..].trim();
            if !lhs.is_empty() && !rhs.is_empty() {
                return Some((lhs, rhs));
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_and_formats_quantities() {
        let q = parse_quantity("1.40 mm").expect("length");
        assert_eq!(q.unit, Unit::Mm);
        assert_eq!(q.format_canonical(), "1.4 mm");

        let r = parse_quantity("10 kOhm +- 1%").expect("resistor");
        assert_eq!(r.unit, Unit::KOhm);
        assert_eq!(r.format_canonical(), "10 kOhm +- 1%");

        let iv = parse_quantity("[8.0 V .. 24.0 V]").expect("interval");
        assert_eq!(iv.unit, Unit::V);
        assert_eq!(iv.format_canonical(), "[8 V .. 24 V]");
    }

    #[test]
    fn rejects_mismatched_dimensions() {
        assert!(parse_quantity("[8.0 V .. 24.0 mm]").is_err());
        assert!(parse_quantity("10 mm +- 1 V").is_err());
    }
}
