//! Live picosecond flight-time & skew-to-accordion-length tuning calculator (P3.3).

/// Speed of light in vacuum (`mm / ps`).
pub const C0_MM_PER_PS: f64 = 0.299_792_458;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DelayTuningSpec {
    pub target_delay_ps: f64,
    pub tolerance_ps: f64,
    pub er_eff: f64,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DelayTuningStatus {
    pub current_delay_ps: f64,
    pub delta_delay_ps: f64,
    pub needed_length_mm: f64,
    pub within_tolerance: bool,
}

/// Propagation velocity in `mm / ps` for effective dielectric constant `er_eff`.
#[inline]
pub fn velocity_mm_per_ps(er_eff: f64) -> f64 {
    C0_MM_PER_PS / er_eff.max(1.0).sqrt()
}

/// Compute live cursor-HUD tuning metrics for a routed trace of `length_mm`.
#[inline]
pub fn evaluate_delay_tuning(length_mm: f64, spec: DelayTuningSpec) -> DelayTuningStatus {
    let v = velocity_mm_per_ps(spec.er_eff);
    let current_delay_ps = length_mm.max(0.0) / v;
    let delta_delay_ps = spec.target_delay_ps - current_delay_ps;
    let within_tolerance = delta_delay_ps.abs() <= spec.tolerance_ps.max(0.0);
    let needed_length_mm = delta_delay_ps * v;
    DelayTuningStatus {
        current_delay_ps,
        delta_delay_ps,
        needed_length_mm,
        within_tolerance,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reports_needed_length_for_picosecond_target() {
        let status = evaluate_delay_tuning(
            10.0,
            DelayTuningSpec {
                target_delay_ps: 100.069_228,
                tolerance_ps: 1.0,
                er_eff: 4.0,
            },
        );
        assert!(!status.within_tolerance);
        assert!((status.needed_length_mm - 5.0).abs() < 0.01);
    }
}
