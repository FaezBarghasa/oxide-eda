use std::f64::consts::PI;

/// Escalation status for closed-form analytical physics checks (±15% borderline warning band).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PhysicsCheckStatus {
    Pass,
    WarningBand,
    Fail,
}

/// Microstrip & edge-coupled differential pair impedance + RLGC output.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MicrostripResult {
    pub z0_ohm: f64,
    pub z_diff_ohm: f64,
    pub eps_eff: f64,
    pub t_pd_ps_per_mm: f64,
}

/// Hammerstad–Jensen finite-thickness microstrip $Z_0$ and Wadell $Z_{\text{diff}}$.
pub fn microstrip_z0_and_diff(
    w_mm: f64,
    s_mm: f64,
    h_mm: f64,
    t_mm: f64,
    er: f64,
) -> MicrostripResult {
    let u = w_mm / h_mm;
    let t_h = t_mm / h_mm;
    let delta_u = if u > 1e-6 {
        (t_h / PI) * (1.0 + (2.0 * h_mm / t_mm).ln()).max(0.0) / (1.0 + (1.0 / (u * u)).min(10.0))
    } else {
        0.0
    };
    let u_eff = (u + delta_u).max(1e-4);

    let a = 1.0
        + (1.0 / 49.0) * ((u_eff.powi(4) + (u_eff / 52.0).powi(2)) / (u_eff.powi(4) + 0.432)).ln()
        + (1.0 / 18.7) * (1.0 + (u_eff / 18.1).powi(3)).ln();
    let b = 0.564 * ((er - 0.9) / (er + 3.0)).powf(0.053);
    let eps_eff = (er + 1.0) / 2.0 + ((er - 1.0) / 2.0) * (1.0 + 10.0 / u_eff).powf(-a * b);

    let f_u = 6.0 + (2.0 * PI - 6.0) * (-((30.666 / u_eff).powf(0.7528))).exp();
    let z01 = (376.730313 / (2.0 * PI)) * (f_u / u_eff + (1.0 + (2.0 / u_eff).powi(2)).sqrt()).ln();
    let z0_ohm = z01 / eps_eff.sqrt();
    let z_diff_ohm = 2.0 * z0_ohm * (1.0 - 0.48 * (-0.96 * (s_mm / h_mm)).exp());
    let t_pd_ps_per_mm = (eps_eff.sqrt() / 299.792458) * 1000.0;

    MicrostripResult {
        z0_ohm,
        z_diff_ohm,
        eps_eff,
        t_pd_ps_per_mm,
    }
}

/// Goldfarb/Grover/Johnson via inductance (nH) and IPC-2221 plating ampacity (A).
pub fn via_inductance_and_ampacity(
    board_h_mm: f64,
    drill_mm: f64,
    plating_mm: f64,
    temp_rise_c: f64,
) -> (f64, f64) {
    let l_nh = 0.2 * board_h_mm * ((4.0 * board_h_mm / drill_mm).ln() + 1.0);
    let area_mm2 = PI * drill_mm * plating_mm;
    let area_mils2 = area_mm2 * 1550.0031;
    let ampacity = 0.048 * temp_rise_c.powf(0.44) * area_mils2.powf(0.725);
    (l_nh, ampacity)
}

/// IPC-2152 Olson baseline required copper cross-section (mm²) and baseline width (mm).
pub fn ipc2152_baseline_width_mm(current_a: f64, temp_rise_c: f64, thickness_mm: f64) -> f64 {
    let k1 = 117.555 * temp_rise_c.powf(-0.913) + 1.15;
    let k2 = 0.84 * temp_rise_c.powf(-0.108) + 1.159;
    let area_mils2 = k1 * current_a.powf(k2);
    let area_mm2 = area_mils2 / 1550.0031;
    area_mm2 / thickness_mm.max(1e-4)
}

/// Parallel microstrip crosstalk (NEXT and FEXT ratios).
pub fn parallel_crosstalk_next_fext(
    z_even: f64,
    z_odd: f64,
    coupled_len_mm: f64,
    rise_time_ns: f64,
    v_mm_per_ns: f64,
) -> (f64, f64) {
    let k = (z_even - z_odd) / (z_even + z_odd);
    let kb = k / 4.0;
    let l_sat = (rise_time_ns * v_mm_per_ns) / 2.0;
    let next = kb * (1.0 - (-2.0 * coupled_len_mm / l_sat.max(1e-6)).exp());
    let kf = (z_even - z_odd).abs() / (4.0 * (z_even * z_odd).sqrt() * v_mm_per_ns.max(1e-6));
    let fext = kf * coupled_len_mm / rise_time_ns.max(1e-6);
    (next, fext)
}

/// PDN target impedance (Ω) and decoupling capacitor SRF (Hz).
pub fn pdn_target_z_and_srf(ripple_v: f64, step_i_a: f64, cap_f: f64, esl_h: f64) -> (f64, f64) {
    let z_target = ripple_v / step_i_a.max(1e-9);
    let srf_hz = 1.0 / (2.0 * PI * (esl_h * cap_f).sqrt());
    (z_target, srf_hz)
}

/// $O(1)$ Liang–Barsky exact segment-vs-AABB-slot clipping for return-path split-plane detection.
#[allow(clippy::too_many_arguments)]
pub fn liang_barsky_crosses_slot(
    ax: f64,
    ay: f64,
    bx: f64,
    by: f64,
    slot_xmin: f64,
    slot_ymin: f64,
    slot_xmax: f64,
    slot_ymax: f64,
) -> bool {
    let dx = bx - ax;
    let dy = by - ay;
    let p = [-dx, dx, -dy, dy];
    let q = [
        ax - slot_xmin,
        slot_xmax - ax,
        ay - slot_ymin,
        slot_ymax - ay,
    ];
    let mut t0 = 0.0f64;
    let mut t1 = 1.0f64;
    for i in 0..4 {
        if p[i].abs() < 1e-12 {
            if q[i] < 0.0 {
                return false;
            }
        } else {
            let r = q[i] / p[i];
            if p[i] < 0.0 {
                if r > t1 {
                    return false;
                }
                if r > t0 {
                    t0 = r;
                }
            } else {
                if r < t0 {
                    return false;
                }
                if r < t1 {
                    t1 = r;
                }
            }
        }
    }
    t0 <= t1
}

/// Classify a measured value against a `[min, max]` target using a ±15% warning band.
pub fn classify_with_warning_band(val: f64, target: f64, tol_ratio: f64) -> PhysicsCheckStatus {
    let err = (val - target).abs() / target.max(1e-9);
    if err <= tol_ratio * 0.85 {
        PhysicsCheckStatus::Pass
    } else if err <= tol_ratio * 1.15 {
        PhysicsCheckStatus::WarningBand
    } else {
        PhysicsCheckStatus::Fail
    }
}
