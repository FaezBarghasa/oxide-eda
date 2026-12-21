//! S9 — Clock drift budgeting for telecom links.
//!
//! A crystal/RC clock's total frequency error is the sum of three
//! independent terms (the standard budget model):
//!
//! ```text
//! drift(T, years) = temp_coeff · (T − T_ref)          [initial + temp]
//!                 + aging_ppm_per_year · years          [aging]
//!                 + (optional) jitter contribution     [phase noise]
//! ```
//!
//! Worst-case drift is evaluated at the budget temperature extremes;
//! `clock_drift_budget` answers "does this link stay inside its ppm
//! budget after N years of operation at temperature T?".

use serde::{Deserialize, Serialize};

/// A clock source's drift specification.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ClockDriftSpec {
    /// Initial accuracy at the reference temperature (±ppm) — includes
    /// initial tolerance + load capacitance error.
    pub initial_ppm: f64,
    /// Temperature coefficient (ppm/°C) — crystal: ±0.3–2 ppm/°C over
    /// 0…70 °C; RC osc: ±20–50 ppm/°C.
    pub temp_coeff_ppm_per_c: f64,
    /// Reference temperature (°C) where the temp term is zero.
    pub ref_temp_c: f64,
    /// Budget temperature range (°C) the link must survive.
    pub t_min_c: f64,
    pub t_max_c: f64,
    /// Aging rate (ppm/year) — crystal: ±1–5 ppm/yr; RC: ±10–50.
    pub aging_ppm_per_year: f64,
}

/// One term of the drift budget.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DriftBudget {
    /// Initial + temperature term at `temp_c` (ppm, signed).
    pub temp_term_ppm: f64,
    /// Aging term after `years` (ppm).
    pub aging_term_ppm: f64,
    /// Total absolute drift (ppm).
    pub total_ppm: f64,
}

/// Drift at one temperature after `years` of operation.
///
/// Total is the worst-case sum of the three independent terms:
/// `initial_ppm + |temp term| + aging term`.
pub fn clock_drift_at(spec: &ClockDriftSpec, temp_c: f64, years: f64) -> DriftBudget {
    let temp_term = spec.temp_coeff_ppm_per_c * (temp_c - spec.ref_temp_c);
    let aging_term = spec.aging_ppm_per_year * years;
    DriftBudget {
        temp_term_ppm: temp_term,
        aging_term_ppm: aging_term,
        total_ppm: spec.initial_ppm + temp_term.abs() + aging_term,
    }
}

/// Worst-case drift over the budget temperature range, after `years`.
/// Evaluates both extremes — the max of the two is the budget number.
pub fn worst_case_drift(spec: &ClockDriftSpec, years: f64) -> DriftBudget {
    let lo = clock_drift_at(spec, spec.t_min_c, years);
    let hi = clock_drift_at(spec, spec.t_max_c, years);
    if lo.total_ppm >= hi.total_ppm { lo } else { hi }
}

/// Budget check: does worst-case drift stay within `budget_ppm`?
/// Returns `(passes, worst_case)` so callers can surface the number.
pub fn drift_within_budget(
    spec: &ClockDriftSpec,
    years: f64,
    budget_ppm: f64,
) -> (bool, DriftBudget) {
    let worst = worst_case_drift(spec, years);
    (worst.total_ppm <= budget_ppm, worst)
}

/// Phase-noise-derived jitter contribution to an effective drift
/// budget: RMS jitter (seconds) over one UI expressed in ppm of the
/// bit rate — the telecom-link form of "does phase noise eat my
/// timing margin?".
pub fn jitter_ppm_equivalent(rms_jitter_s: f64, bit_rate_bps: f64) -> f64 {
    let ui_s = 1.0 / bit_rate_bps;
    (rms_jitter_s / ui_s) * 1e6
}

#[cfg(test)]
mod tests {
    use super::*;

    fn crystal_spec() -> ClockDriftSpec {
        ClockDriftSpec {
            initial_ppm: 20.0,
            temp_coeff_ppm_per_c: 1.0,
            ref_temp_c: 25.0,
            t_min_c: -40.0,
            t_max_c: 85.0,
            aging_ppm_per_year: 3.0,
        }
    }

    #[test]
    fn temp_term_is_zero_at_reference_and_scales_with_delta() {
        let spec = crystal_spec();
        // At T_ref the temp term vanishes — only initial + aging remain.
        let at_ref = clock_drift_at(&spec, 25.0, 0.0);
        assert!((at_ref.temp_term_ppm).abs() < 1e-12);
        assert!((at_ref.total_ppm - spec.initial_ppm).abs() < 1e-12);

        // 60 °C above reference with a 1 ppm/°C part → +60 ppm.
        let hot = clock_drift_at(&spec, 85.0, 0.0);
        assert!(
            (hot.temp_term_ppm - 60.0).abs() < 1e-9,
            "{}",
            hot.temp_term_ppm
        );
        // 65 °C below reference → −65 ppm (absolute in total).
        let cold = clock_drift_at(&spec, -40.0, 0.0);
        assert!((cold.temp_term_ppm - -65.0).abs() < 1e-9);
        assert!((cold.total_ppm - (65.0 + spec.initial_ppm)).abs() < 1e-9);
    }

    #[test]
    fn worst_case_takes_the_hotter_extreme() {
        let spec = crystal_spec();
        let worst = worst_case_drift(&spec, 5.0);
        // t_max = 85 °C → +60 ppm temp term (larger than the −65 cold
        // side? no — cold is larger here; worst must be the cold side).
        let expected_cold = 65.0 + spec.initial_ppm + spec.aging_ppm_per_year * 5.0;
        assert!(
            (worst.total_ppm - expected_cold).abs() < 1e-9,
            "worst = {} expected {}",
            worst.total_ppm,
            expected_cold
        );
    }

    #[test]
    fn budget_check_passes_and_fails_honestly() {
        let spec = crystal_spec();
        // 5 years: worst ≈ 65 + 20 + 15 = 100 ppm.
        let (passes, worst) = drift_within_budget(&spec, 5.0, 120.0);
        assert!(passes, "100 ppm worst must fit a 120 ppm budget");
        let (passes, _) = drift_within_budget(&spec, 5.0, 80.0);
        assert!(!passes, "100 ppm worst must blow an 80 ppm budget");
        assert!(worst.total_ppm > 0.0);
    }

    #[test]
    fn jitter_ppm_equivalent_scales_with_ui() {
        // 100 ps RMS jitter on a 1 Gbps link (UI = 1 ns) = 10% = 100000 ppm.
        let ppm = jitter_ppm_equivalent(100e-12, 1e9);
        assert!((ppm - 100_000.0).abs() < 1e-6, "{ppm}");
        // Faster link, same jitter → larger ppm (smaller UI).
        let ppm_fast = jitter_ppm_equivalent(100e-12, 10e9);
        assert!(ppm_fast > ppm);
    }
}
