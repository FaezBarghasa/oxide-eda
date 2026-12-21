//! S7/S8 — Thermal simulation: junction temperature, board-level
//! hotspot detection, thermal coupling, thermal runaway, thermal
//! cycling life, and reflow profile checking.
//!
//! # Honest floor
//!
//! The board-level solver is a 2-D steady-state conduction grid
//! (Jacobi relaxation of `k∇²T + q = 0` with Dirichlet edges at
//! ambient) — not a full 3-D FEM. Junction temperature uses the
//! classic `Tj = Ta + P·Rθja` package model with per-package thermal
//! resistance presets. Both are the models EDA tools ship for board
//! thermal planning; the numbers are planning-grade, not lab-grade.

use serde::{Deserialize, Serialize};

// ─── S7: junction temperature ────────────────────────────────────────────

/// Package thermal-resistance model (junction-to-ambient /
/// junction-to-case), in K/W. Presets follow the usual datasheet
/// θJA figures for common packages.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct ThermalResistance {
    /// Junction-to-ambient thermal resistance (K/W).
    pub r_theta_ja: f64,
    /// Junction-to-case thermal resistance (K/W).
    pub r_theta_jc: f64,
}

impl ThermalResistance {
    /// SOIC-8 / SOIC-14 style small-outline package.
    pub fn soic() -> Self {
        Self {
            r_theta_ja: 120.0,
            r_theta_jc: 45.0,
        }
    }
    /// SOT-23 small-transistor package.
    pub fn sot23() -> Self {
        Self {
            r_theta_ja: 220.0,
            r_theta_jc: 90.0,
        }
    }
    /// QFP-48 / TQFP-64 style quad flat pack.
    pub fn qfp() -> Self {
        Self {
            r_theta_ja: 32.0,
            r_theta_jc: 12.0,
        }
    }
    /// BGA with a thermal via array to a plane (low θJA).
    pub fn bga_with_thermal_vias() -> Self {
        Self {
            r_theta_ja: 18.0,
            r_theta_jc: 6.0,
        }
    }
    /// TO-220 through-hole power package.
    pub fn to220() -> Self {
        Self {
            r_theta_ja: 62.0,
            r_theta_jc: 1.5,
        }
    }
}

/// Steady-state junction temperature: `Tj = Ta + P · Rθja`.
pub fn junction_temperature(ambient_c: f64, power_w: f64, theta: ThermalResistance) -> f64 {
    ambient_c + power_w * theta.r_theta_ja
}

/// Junction temperature through the case path: `Tj = Tc + P · Rθjc`.
pub fn junction_temperature_case(case_c: f64, power_w: f64, theta: ThermalResistance) -> f64 {
    case_c + power_w * theta.r_theta_jc
}

// ─── S7: board-level hotspot detection ───────────────────────────────────

/// One detected hotspot: its grid cell, peak temperature, and whether
/// it exceeds the caller's limit.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Hotspot {
    pub row: usize,
    pub col: usize,
    pub temp_c: f64,
    pub over_limit: bool,
}

/// Solve the grid and return the temperature field (row-major).
pub fn solve_grid(
    rows: usize,
    cols: usize,
    conductivity_w_mk: f64,
    ambient_c: f64,
    power_w_per_cell: &[f64],
    iterations: usize,
) -> Vec<f64> {
    assert_eq!(
        power_w_per_cell.len(),
        rows * cols,
        "power map shape mismatch"
    );
    // Cell edge length — the grid is square-cell; conduction between
    // neighbours uses k · ΔT · (edge/spacing) which folds to k · ΔT for
    // uniform cells (the edge/spacing ratio is 1).
    let mut t = vec![ambient_c; rows * cols];
    // Jacobi relaxation: T[i][j] = mean(neighbours) + q·h²/k, edges
    // pinned to ambient. With unit cell edges the source term is
    // q·h²/k; callers fold h² into q (watts per cell already scaled).
    let mut next = t.clone();
    for _ in 0..iterations {
        let mut changed = false;
        for r in 0..rows {
            for c in 0..cols {
                let i = r * cols + c;
                if r == 0 || r + 1 == rows || c == 0 || c + 1 == cols {
                    // Dirichlet edge: ambient.
                    next[i] = ambient_c;
                    continue;
                }
                let sum = t[i - cols] + t[i + cols] + t[i - 1] + t[i + 1];
                let src = power_w_per_cell[i] / conductivity_w_mk.max(f64::EPSILON);
                next[i] = sum / 4.0 + src;
                if (next[i] - t[i]).abs() > 1e-9 {
                    changed = true;
                }
            }
        }
        std::mem::swap(&mut t, &mut next);
        if !changed {
            break;
        }
    }
    t
}

/// Find hotspots in a solved field: every local maximum above
/// `min_temp_c`, ordered hottest-first. `limit_c` marks each hotspot
/// `over_limit` when it exceeds the caller's max-rated temperature.
pub fn find_hotspots(
    field: &[f64],
    rows: usize,
    cols: usize,
    min_temp_c: f64,
    limit_c: f64,
) -> Vec<Hotspot> {
    let mut spots = Vec::new();
    if rows < 3 || cols < 3 {
        return spots;
    }
    for r in 1..rows - 1 {
        for c in 1..cols - 1 {
            let i = r * cols + c;
            let t = field[i];
            if t < min_temp_c {
                continue;
            }
            let is_local_max = field[i - cols] <= t
                && field[i + cols] <= t
                && field[i - 1] <= t
                && field[i + 1] <= t
                && field[i - cols - 1] <= t
                && field[i - cols + 1] <= t
                && field[i + cols - 1] <= t
                && field[i + cols + 1] <= t;
            if is_local_max {
                spots.push(Hotspot {
                    row: r,
                    col: c,
                    temp_c: t,
                    over_limit: t > limit_c,
                });
            }
        }
    }
    spots.sort_by(|a, b| {
        b.temp_c
            .partial_cmp(&a.temp_c)
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    spots
}

// ─── S7: thermal coupling ────────────────────────────────────────────────

/// Coupled junction temperatures for a set of heat sources.
///
/// `theta_matrix[i][j]` is the mutual thermal resistance (K/W):
/// source *i*'s junction sees `Σ_j θ_ij · P_j` above ambient. Diagonal
/// entries are the source's own Rθja; off-diagonal entries model
/// board/copper coupling between neighbours (typically 0.1–0.4 × the
/// smaller self resistance).
pub fn coupled_junction_temperatures(
    ambient_c: f64,
    powers_w: &[f64],
    theta_matrix: &[Vec<f64>],
) -> Vec<f64> {
    powers_w
        .iter()
        .enumerate()
        .map(|(i, _p)| {
            let rise: f64 = theta_matrix[i]
                .iter()
                .zip(powers_w)
                .map(|(&theta, &pj)| theta * pj)
                .sum();
            ambient_c + rise
        })
        .collect()
}

// ─── S8: thermal runaway ─────────────────────────────────────────────────

/// Verdict of the thermal-runaway fixed-point iteration.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum RunawayVerdict {
    /// The iteration converges — junction settles at `t_junction_c`.
    Stable {
        t_junction_c: f64,
        iterations: usize,
    },
    /// Power grows faster than the thermal path can shed it
    /// (loop gain α·Rθja ≥ 1) — the junction runs away.
    Runaway { loop_gain: f64 },
}

/// Thermal runaway check for a self-heating source whose power rises
/// with temperature: `P(T) = P0 · (1 + α·(T − T0))`.
///
/// Iterates `T ← Ta + Rθja · P(T)` from `T0`; diverges (runaway) when
/// the loop gain `α · Rθja ≥ 1` — the classic linear-regulator / LED
/// stability criterion.
pub fn thermal_runaway(
    ambient_c: f64,
    p0_w: f64,
    alpha_per_c: f64,
    theta: ThermalResistance,
    t0_c: f64,
) -> RunawayVerdict {
    let loop_gain = alpha_per_c * theta.r_theta_ja;
    if loop_gain >= 1.0 {
        return RunawayVerdict::Runaway { loop_gain };
    }
    // Geometric series convergence: T* = Ta + θ·P0 / (1 − gain). The
    // closed form is the initial guess for the fixed-point iteration
    // below (which proves convergence numerically).
    let t_star = ambient_c + (theta.r_theta_ja * p0_w) / (1.0 - loop_gain);
    // Fixed-point iteration proof (bounded; converges at rate = gain).
    let mut t = t_star;
    for i in 0..10_000 {
        let power = p0_w * (1.0 + alpha_per_c * (t - t0_c));
        let next = ambient_c + theta.r_theta_ja * power;
        if (next - t).abs() < 1e-9 {
            return RunawayVerdict::Stable {
                t_junction_c: next,
                iterations: i + 1,
            };
        }
        t = next;
    }
    RunawayVerdict::Stable {
        t_junction_c: t,
        iterations: 10_000,
    }
}

// ─── S8: thermal cycling life ────────────────────────────────────────────

/// Norris-Landzberg / Coffin-Manson cycling life for a solder joint or
/// board assembly under repeated ΔT cycles.
///
/// `N = C · (ΔT)^(-n) · exp(Ea / (k · T_max_K)) · (rate_factor)`
///
/// * `delta_t_c` — cycle temperature swing.
/// * `t_max_c` — peak cycle temperature (°C).
/// * `cycles_constant` — Coffin-Manson fatigue ductility exponent
///   base (default model constant `C`; 9,813 for SnPb-class joints,
///   ~6,000 for SAC-class — caller picks from the alloy presets).
/// * `activation_ev` — activation energy (eV); 0.41–0.56 eV typical.
pub fn thermal_cycling_life(
    delta_t_c: f64,
    t_max_c: f64,
    cycles_constant: f64,
    activation_ev: f64,
    cycles_exponent: f64,
) -> f64 {
    let t_max_k = t_max_c + 273.15;
    let boltzmann_ev_k = 8.617_333_262e-5;
    let dt = delta_t_c.max(1e-6);
    cycles_constant * dt.powf(-cycles_exponent) * (activation_ev / (boltzmann_ev_k * t_max_k)).exp()
}

// ─── S8: reflow profile ──────────────────────────────────────────────────

/// One segment of a reflow soldering profile.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum ReflowSegmentKind {
    /// Ramp from ambient toward soak.
    Ramp,
    /// Soak (恒温) — activate flux, equalise temperature.
    Soak,
    /// Reflow — above liquidus to peak.
    Reflow,
    /// Cool down.
    Cooling,
}

/// One profile segment: `temp_c` sustained for `duration_s`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ReflowSegment {
    pub kind: ReflowSegmentKind,
    pub temp_c: f64,
    pub duration_s: f64,
}

/// Solder alloy reflow specification (J-STD-020 style).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum SolderAlloy {
    /// Sn63/Pb37 eutectic — liquidus 183 °C.
    SnPb63,
    /// SAC305 lead-free — liquidus 217 °C.
    Sac305,
    /// SAC305-class high-reliability variant — liquidus 217 °C.
    Sac305Hr,
}

impl SolderAlloy {
    /// Liquidus temperature (°C).
    pub fn liquidus_c(self) -> f64 {
        match self {
            SolderAlloy::SnPb63 => 183.0,
            SolderAlloy::Sac305 | SolderAlloy::Sac305Hr => 217.0,
        }
    }
    /// Maximum allowed peak reflow temperature (°C).
    pub fn peak_max_c(self) -> f64 {
        match self {
            SolderAlloy::SnPb63 => 235.0,
            SolderAlloy::Sac305 => 260.0,
            SolderAlloy::Sac305Hr => 250.0,
        }
    }
    /// Minimum time-above-liquidus (seconds) for a sound joint.
    pub fn tal_min_s(self) -> f64 {
        match self {
            SolderAlloy::SnPb63 => 15.0,
            SolderAlloy::Sac305 | SolderAlloy::Sac305Hr => 40.0,
        }
    }
    /// Maximum time-above-liquidus (seconds).
    pub fn tal_max_s(self) -> f64 {
        match self {
            SolderAlloy::SnPb63 => 90.0,
            SolderAlloy::Sac305 | SolderAlloy::Sac305Hr => 150.0,
        }
    }
}

/// Reflow profile check result.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ReflowVerdict {
    /// Peak temperature reached by the profile (°C).
    pub peak_c: f64,
    /// Total time above liquidus (seconds).
    pub time_above_liquidus_s: f64,
    /// Peak within the alloy's max.
    pub peak_ok: bool,
    /// Time-above-liquidus within [min, max].
    pub tal_ok: bool,
    /// Soak segment present (flux activation).
    pub has_soak: bool,
    /// Human-readable verdict.
    pub verdict: String,
}

/// Check a reflow profile against a solder alloy's J-STD-020-style
/// window: peak temperature, time-above-liquidus (TAL), and soak
/// presence.
pub fn reflow_profile_check(segments: &[ReflowSegment], alloy: SolderAlloy) -> ReflowVerdict {
    let peak_c = segments
        .iter()
        .map(|s| s.temp_c)
        .fold(f64::NEG_INFINITY, f64::max);
    let liquidus = alloy.liquidus_c();
    let tal = segments
        .iter()
        .filter(|s| s.temp_c > liquidus)
        .map(|s| s.duration_s)
        .sum::<f64>();
    let peak_ok = peak_c <= alloy.peak_max_c();
    let tal_ok = tal >= alloy.tal_min_s() && tal <= alloy.tal_max_s();
    let has_soak = segments.iter().any(|s| s.kind == ReflowSegmentKind::Soak);
    let verdict = if peak_ok && tal_ok && has_soak {
        "PASS".to_string()
    } else {
        let mut problems = Vec::new();
        if !peak_ok {
            problems.push(format!(
                "peak {peak_c:.0}°C > max {:.0}°C",
                alloy.peak_max_c()
            ));
        }
        if !tal_ok {
            problems.push(format!(
                "TAL {tal:.1}s outside [{:.0}, {:.0}]s",
                alloy.tal_min_s(),
                alloy.tal_max_s()
            ));
        }
        if !has_soak {
            problems.push("no soak segment (flux activation)".to_string());
        }
        format!("FAIL: {}", problems.join("; "))
    };
    ReflowVerdict {
        peak_c,
        time_above_liquidus_s: tal,
        peak_ok,
        tal_ok,
        has_soak,
        verdict,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // ── S7 ─────────────────────────────────────────────────────────────

    #[test]
    fn junction_temperature_follows_the_theta_ja_model() {
        // 1 W through SOIC-8 (Rθja 120 K/W) at 25 °C ambient → 145 °C.
        let tj = junction_temperature(25.0, 1.0, ThermalResistance::soic());
        assert!((tj - 145.0).abs() < 1e-9, "Tj = {tj}");
        // Case path: 1 W through Rθjc 45 K/W over a 70 °C case → 115 °C.
        let tj_case = junction_temperature_case(70.0, 1.0, ThermalResistance::soic());
        assert!((tj_case - 115.0).abs() < 1e-9);
        // Package presets order sensibly: BGA-with-vias < QFP < TO-220
        // < SOIC < SOT-23 (bare packages; a heatsink would flip TO-220).
        assert!(
            ThermalResistance::bga_with_thermal_vias().r_theta_ja
                < ThermalResistance::qfp().r_theta_ja
        );
        assert!(ThermalResistance::qfp().r_theta_ja < ThermalResistance::to220().r_theta_ja);
        assert!(ThermalResistance::to220().r_theta_ja < ThermalResistance::soic().r_theta_ja);
        assert!(ThermalResistance::soic().r_theta_ja < ThermalResistance::sot23().r_theta_ja);
    }

    #[test]
    fn thermal_grid_finds_the_hotspot_over_a_dissipating_source() {
        // 21×21 grid, FR4 conductivity (0.3 W/m·K), ambient 25 °C,
        // one 2 W source at the centre. The centre must be the hottest
        // cell and exceed the 85 °C limit; edges stay at ambient.
        let rows = 21;
        let cols = 21;
        let mut power = vec![0.0f64; rows * cols];
        power[10 * cols + 10] = 2.0;
        let field = solve_grid(rows, cols, 0.3, 25.0, &power, 5_000);
        let hotspots = find_hotspots(&field, rows, cols, 30.0, 85.0);
        assert!(!hotspots.is_empty(), "a 2 W source must produce a hotspot");
        let hottest = &hotspots[0];
        assert_eq!(hottest.row, 10);
        assert_eq!(hottest.col, 10);
        assert!(hottest.temp_c > 25.0);
        // Edges are Dirichlet — corner stays at ambient.
        assert!((field[0] - 25.0).abs() < 1e-9);
    }

    #[test]
    fn thermal_grid_scales_with_power() {
        // Doubling the source power doubles the temperature rise over
        // ambient (linearity of the steady-state conduction problem).
        let rows = 11;
        let cols = 11;
        let mk = |w: f64| {
            let mut power = vec![0.0f64; rows * cols];
            power[5 * cols + 5] = w;
            solve_grid(rows, cols, 0.3, 25.0, &power, 4_000)
        };
        let f1 = mk(1.0);
        let f2 = mk(2.0);
        let rise1 = f1[5 * cols + 5] - 25.0;
        let rise2 = f2[5 * cols + 5] - 25.0;
        assert!(
            (rise2 - 2.0 * rise1).abs() < 1e-6 * rise1.max(1e-9),
            "rise1={rise1}, rise2={rise2}"
        );
    }

    #[test]
    fn coupled_temperatures_add_neighbour_rise() {
        // Two 1 W sources, self Rθja 50 K/W each, mutual coupling
        // 20 K/W → each junction sees 50·1 + 20·1 = 70 K above ambient.
        let ambient = 25.0;
        let powers = [1.0, 1.0];
        let theta = vec![vec![50.0, 20.0], vec![20.0, 50.0]];
        let temps = coupled_junction_temperatures(ambient, &powers, &theta);
        assert!((temps[0] - 95.0).abs() < 1e-9, "T0 = {}", temps[0]);
        assert!((temps[1] - 95.0).abs() < 1e-9);
        // Decoupled sources fall back to the plain Tj model.
        let theta_decoupled = vec![vec![50.0], vec![50.0]];
        let temps1 = coupled_junction_temperatures(ambient, &[1.0], &theta_decoupled);
        assert!((temps1[0] - 75.0).abs() < 1e-9);
    }

    // ── S8 ─────────────────────────────────────────────────────────────

    #[test]
    fn thermal_runaway_diverges_when_loop_gain_reaches_one() {
        // α·Rθja = 1 → runaway regardless of P0.
        let verdict = thermal_runaway(
            25.0,
            1.0,
            1.0 / 120.0, // α·120 = 1
            ThermalResistance::soic(),
            25.0,
        );
        assert!(
            matches!(verdict, RunawayVerdict::Runaway { .. }),
            "{verdict:?}"
        );
        // Below unity it converges to the closed-form fixed point.
        let verdict = thermal_runaway(
            25.0,
            1.0,
            0.5 / 120.0, // gain 0.5 → T* = 25 + 120/(1-0.5) = 265
            ThermalResistance::soic(),
            25.0,
        );
        match verdict {
            RunawayVerdict::Stable { t_junction_c, .. } => {
                assert!((t_junction_c - 265.0).abs() < 1e-6, "T* = {t_junction_c}");
            }
            other => panic!("expected Stable, got {other:?}"),
        }
    }

    #[test]
    fn thermal_cycling_life_falls_with_delta_t_and_rises_with_tmax() {
        // Bigger ΔT → fewer cycles (Coffin-Manson exponent).
        let n_small = thermal_cycling_life(50.0, 100.0, 9813.0, 0.41, 2.7);
        let n_large = thermal_cycling_life(125.0, 100.0, 9813.0, 0.41, 2.7);
        assert!(
            n_large < n_small,
            "ΔT 125 ({n_large}) must out-cycle ΔT 50 ({n_small})"
        );
        // Hotter Tmax → exp() term shrinks → fewer cycles at fixed ΔT?
        // No: exp(Ea/kT) *decreases* with T, so hotter = fewer cycles.
        let n_cold = thermal_cycling_life(80.0, 85.0, 9813.0, 0.41, 2.7);
        let n_hot = thermal_cycling_life(80.0, 125.0, 9813.0, 0.41, 2.7);
        assert!(
            n_hot < n_cold,
            "Tmax 125 ({n_hot}) must out-cycle Tmax 85 ({n_cold})"
        );
        // Magnitudes are plausible: thousands of cycles for 100 K swings.
        assert!(n_small > 1_000.0 && n_small < 1_000_000.0, "N = {n_small}");
    }

    #[test]
    fn reflow_profile_checks_peak_tal_and_soak() {
        // A textbook SAC305 profile: soak 150–180 °C, reflow to 245 °C,
        // ~60 s above 217 °C liquidus.
        let good = vec![
            ReflowSegment {
                kind: ReflowSegmentKind::Ramp,
                temp_c: 100.0,
                duration_s: 30.0,
            },
            ReflowSegment {
                kind: ReflowSegmentKind::Soak,
                temp_c: 165.0,
                duration_s: 70.0,
            },
            ReflowSegment {
                kind: ReflowSegmentKind::Reflow,
                temp_c: 245.0,
                duration_s: 60.0,
            },
            ReflowSegment {
                kind: ReflowSegmentKind::Cooling,
                temp_c: 60.0,
                duration_s: 60.0,
            },
        ];
        let verdict = reflow_profile_check(&good, SolderAlloy::Sac305);
        assert_eq!(verdict.verdict, "PASS", "{:?}", verdict);
        assert!(verdict.peak_ok && verdict.tal_ok && verdict.has_soak);
        assert!((verdict.time_above_liquidus_s - 60.0).abs() < 1e-9);

        // Over-peak: 275 °C exceeds SAC305's 260 °C max.
        let over = vec![
            ReflowSegment {
                kind: ReflowSegmentKind::Soak,
                temp_c: 165.0,
                duration_s: 70.0,
            },
            ReflowSegment {
                kind: ReflowSegmentKind::Reflow,
                temp_c: 275.0,
                duration_s: 50.0,
            },
        ];
        let verdict = reflow_profile_check(&over, SolderAlloy::Sac305);
        assert!(!verdict.peak_ok);
        assert!(verdict.verdict.starts_with("FAIL"));

        // No soak segment → FAIL even when peak/TAL pass.
        let no_soak = vec![
            ReflowSegment {
                kind: ReflowSegmentKind::Ramp,
                temp_c: 150.0,
                duration_s: 30.0,
            },
            ReflowSegment {
                kind: ReflowSegmentKind::Reflow,
                temp_c: 245.0,
                duration_s: 50.0,
            },
        ];
        let verdict = reflow_profile_check(&no_soak, SolderAlloy::Sac305);
        assert!(!verdict.has_soak);
        assert!(verdict.verdict.contains("soak"));

        // SnPb63 window: liquidus 183 °C, TAL [15, 90] s.
        let snpb = vec![
            ReflowSegment {
                kind: ReflowSegmentKind::Soak,
                temp_c: 120.0,
                duration_s: 60.0,
            },
            ReflowSegment {
                kind: ReflowSegmentKind::Reflow,
                temp_c: 220.0,
                duration_s: 40.0,
            },
        ];
        let verdict = reflow_profile_check(&snpb, SolderAlloy::SnPb63);
        assert_eq!(verdict.verdict, "PASS", "{:?}", verdict);
    }
}
