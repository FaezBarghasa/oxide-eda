//! S9 — EMI / RFI estimation for telecom & EMC planning.
//!
//! # Radiated emission (differential mode)
//!
//! The small-dipole far-field model: a trace of electrical length
//! `L ≪ λ` carrying current `I` radiates an electric field
//!
//! ```text
//! E = η₀ · k² · I · L · sin(θ) / (4π · d)      [V/m]
//! ```
//!
//! with `k = 2πf/c`. This is the planning-grade model EDA EMC tools
//! ship (dipole approximation + CISPR/FCC band limits); mutual
//! coupling between adjacent traces and common-mode contributions are
//! out of scope (the honest floor).
//!
//! # RFI immunity
//!
//! A high-impedance digital input picks up an external field through
//! its effective aperture; the coupled voltage is compared against the
//! logic threshold band to decide whether the field can glitch it.

use serde::{Deserialize, Serialize};

/// One radiating source: a clock trace or I/O bundle.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EmiSource {
    /// Trace length in millimetres (the dipole aperture).
    pub trace_length_mm: f64,
    /// Driver edge rate in nanoseconds (fast edges = more harmonics).
    pub edge_rate_ns: f64,
    /// Loop/driver current in milliamps.
    pub current_ma: f64,
    /// Fundamental (or worst harmonic) frequency in MHz.
    pub freq_mhz: f64,
}

/// Speed of light in mm/ns — keeps the dipole model unit-consistent.
const C_MM_NS: f64 = 299.792_458;
/// Free-space impedance η₀ ≈ 376.73 Ω.
const ETA0: f64 = 376.730_313_462;

/// Radiated electric field at distance `distance_m` metres, in
/// dBµV/m (the CISPR measurement unit).
pub fn radiated_field_ubvm_m(source: &EmiSource, distance_m: f64) -> f64 {
    let freq_hz = source.freq_mhz * 1e6;
    let k = 2.0 * std::f64::consts::PI * freq_hz / (C_MM_NS * 1e6); // rad/mm ÷ 1e6 → per metre basis
    let current_a = source.current_ma / 1000.0;
    let length_m = source.trace_length_mm / 1000.0;
    // Broadside (sin θ = 1) worst case.
    let e_v_m =
        ETA0 * k * k * current_a * length_m / (4.0 * std::f64::consts::PI * distance_m.max(1e-9));
    // V/m → dBµV/m: 20·log10(E / 1µV) = 20·log10(E) + 120.
    20.0 * e_v_m.max(1e-15).log10() + 120.0
}

/// CISPR 22 / FCC Part 15 Class B quasi-peak limit (dBµV/m at 3 m /
/// 10 m) for the 30–1000 MHz conducted-radiated band. Below 30 MHz and
/// above 1 GHz the band falls off (documented: 30 MHz floor, 1 GHz
/// ceiling of the model).
pub fn cispr22_class_b_limit(freq_mhz: f64, distance_m: f64) -> f64 {
    // 3 m baseline: 30–230 MHz → 40 dBµV/m, 230–1000 MHz → 47 dBµV/m.
    // Free-space distance correction: 20·log10(d/3) from the 3 m spec.
    let band = if freq_mhz < 230.0 { 40.0 } else { 47.0 };
    band + 20.0 * (distance_m / 3.0).log10()
}

/// EMI compliance verdict: emission vs the Class B limit at the
/// measurement distance.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EmiCompliance {
    /// Radiated field at the measurement distance (dBµV/m).
    pub field_ubvm_m: f64,
    /// Class B limit at that distance (dBµV/m).
    pub limit_ubvm_m: f64,
    /// `limit − field` — positive = margin.
    pub margin_db: f64,
    pub passes: bool,
}

/// Check an [`EmiSource`] against CISPR 22 Class B at `distance_m`.
pub fn emi_compliance(source: &EmiSource, distance_m: f64) -> EmiCompliance {
    let field = radiated_field_ubvm_m(source, distance_m);
    let limit = cispr22_class_b_limit(source.freq_mhz, distance_m);
    EmiCompliance {
        field_ubvm_m: field,
        limit_ubvm_m: limit,
        margin_db: limit - field,
        passes: field <= limit,
    }
}

/// RFI immunity: the external field (V/m) that couples enough voltage
/// through a high-impedance input to cross its logic threshold band.
///
/// `noise_margin` is the fraction of VDD the input tolerates before
/// glitching (typical CMOS: 0.3). `trace_length_m` is the victim
/// trace's effective aperture; `coupling_impedance_kohm` its source
/// impedance (high-Z inputs couple most).
pub fn rfi_glitch_field_v_m(vdd: f64, noise_margin: f64, trace_length_m: f64) -> f64 {
    // Field-to-voltage transfer: V = E · Leff with Leff ≈ L/2 for an
    // open-ended trace (λ/4 monopole approximation folded in).
    let leff = trace_length_m / 2.0;
    (vdd * noise_margin) / leff.max(1e-9)
}

/// Coupled glitch voltage (volts) on a victim input from an external
/// field of `field_v_m` V/m through an aperture of `trace_length_m`.
pub fn rfi_coupled_voltage(field_v_m: f64, trace_length_m: f64) -> f64 {
    field_v_m * (trace_length_m / 2.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn clock_source() -> EmiSource {
        EmiSource {
            trace_length_mm: 50.0,
            edge_rate_ns: 1.0,
            current_ma: 10.0,
            freq_mhz: 100.0,
        }
    }

    #[test]
    fn radiated_field_falls_with_distance_and_rises_with_frequency() {
        let src = clock_source();
        let at_1m = radiated_field_ubvm_m(&src, 1.0);
        let at_3m = radiated_field_ubvm_m(&src, 3.0);
        let at_10m = radiated_field_ubvm_m(&src, 10.0);
        assert!(
            at_1m > at_3m && at_3m > at_10m,
            "field must fall with distance"
        );
        // 20·log10(3) ≈ 9.54 dB between 1 m and 3 m.
        assert!((at_1m - at_3m - 9.54).abs() < 0.1, "{} vs {}", at_1m, at_3m);

        // Higher frequency radiates more (k² term): E ∝ f², so
        // 2× freq = 4× field = 20·log10(4) ≈ +12.04 dB.
        let mut double = clock_source();
        double.freq_mhz = 200.0;
        let e1 = radiated_field_ubvm_m(&src, 3.0);
        let e2 = radiated_field_ubvm_m(&double, 3.0);
        assert!((e2 - e1 - 12.04).abs() < 0.1, "{e1} vs {e2}");
    }

    #[test]
    fn emi_compliance_class_b_band_limits() {
        let src = clock_source();
        let verdict = emi_compliance(&src, 3.0);
        // 100 MHz < 230 MHz → 40 dBµV/m band at 3 m.
        assert!((verdict.limit_ubvm_m - 40.0).abs() < 1e-9);
        assert!(verdict.passes == (verdict.field_ubvm_m <= verdict.limit_ubvm_m));
        assert!((verdict.margin_db - (verdict.limit_ubvm_m - verdict.field_ubvm_m)).abs() < 1e-9);

        // A long 200 MHz trace at 10 mA must fail Class B at 3 m.
        let loud = EmiSource {
            trace_length_mm: 200.0,
            edge_rate_ns: 0.5,
            current_ma: 10.0,
            freq_mhz: 200.0,
        };
        let v = emi_compliance(&loud, 3.0);
        assert!(
            !v.passes,
            "a 200 mm 200 MHz trace should exceed Class B: {v:?}"
        );
    }

    #[test]
    fn rfi_immunity_threshold_scales_with_margin_and_aperture() {
        // 3.3 V CMOS, 30% margin, 100 mm aperture → glitch field
        // = 3.3·0.3 / 0.05 = 19.8 V/m.
        let e = rfi_glitch_field_v_m(3.3, 0.3, 0.1);
        assert!((e - 19.8).abs() < 1e-9, "{e}");
        // Bigger aperture → lower glitch field (more coupling).
        let e_big = rfi_glitch_field_v_m(3.3, 0.3, 0.5);
        assert!(e_big < e);
        // Coupled voltage round-trips the threshold model.
        let v = rfi_coupled_voltage(19.8, 0.1);
        assert!((v - 0.99).abs() < 1e-9, "{v}");
    }
}
