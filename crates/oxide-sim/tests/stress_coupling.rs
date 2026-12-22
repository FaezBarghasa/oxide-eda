//! X4 — Cross-domain coupling bench (the alien move, Plan-3 §3).
//!
//! One deterministic **stress vector** feeds all three stress domains:
//!
//! | domain     | crate                          | reads the vector via                    |
//! |------------|--------------------------------|-----------------------------------------|
//! | heat       | `oxide_physics::thermal`       | `solve_grid` → hotspot rise             |
//! | electrical | `oxide_sim::analysis::smoke`   | `t_junction_*` → derated SOA verdict    |
//! | telecom    | `oxide_rf::eye_diagram`        | `t_junction_*` → amplitude sag → eye    |
//!
//! Hard invariant (Plan-3 X4): *a single judge test* where a 40 °C-class
//! hotspot flips a component from PASS to overstressed **and** closes the
//! eye — and all three domains read the same stress vector: **no domain
//! caches its own copy** (each receives `StressVector` by reference and
//! derives its quantity through the vector's own methods).
//!
//! Determinism invariant (Plan-3 X1): pure functions only — no wall-clock,
//! no RNG, no thread-order dependence. Identical inputs → identical grids
//! and verdicts, checked byte-for-byte in `determinism_*`.

use oxide_physics::thermal::{ThermalResistance, find_hotspots, junction_temperature, solve_grid};
use oxide_rf::eye_diagram::{EyeDiagramDataset, EyeMetrics};
use oxide_sim::analysis::smoke::{ComponentLimits, SimulatedStress, SmokeAnalyzer};

// ─── The one stress vector ────────────────────────────────────────────────

/// A component with placed-part ratings, consumed by the electrical domain.
#[derive(Debug, Clone, Copy)]
struct PlacedComponent {
    designator: &'static str,
    /// Package thermal model (K/W) — heat domain input.
    theta: ThermalResistance,
    /// Dissipation in watts — drives `Tj = Ta + P·Rθja`.
    power_w: f64,
    /// Electrical stresses for the SOA ratios (held at safe values so the
    /// *temperature* ratio is the only one that can cross 1.0 — the flip
    /// below is unambiguously caused by the hotspot, not by V/I/P).
    peak_voltage_v: f64,
    rms_current_a: f64,
    avg_power_w: f64,
}

/// The single deterministic stress vector every domain reads (X4
/// invariant). Built once from the heat domain's grid output; the
/// electrical and telecom domains derive their quantities through the
/// vector's methods — none of them caches its own copy.
#[derive(Debug, Clone, Copy)]
struct StressVector {
    ambient_c: f64,
    /// Hotspot rise above ambient (°C), produced by the heat domain's
    /// `solve_grid` + `find_hotspots` on the board power map.
    hotspot_rise_c: f64,
    /// The component sitting in the hotspot's thermal neighbourhood.
    component: PlacedComponent,
}

impl StressVector {
    /// Junction temperature with the component in free air (bare ambient).
    fn t_junction_free(&self) -> f64 {
        junction_temperature(self.ambient_c, self.component.power_w, self.component.theta)
    }

    /// Junction temperature with the component in the hotspot's
    /// neighbourhood: the grid's hotspot temperature *is* its local
    /// ambient — the heat→electrical coupling the bench exists to prove.
    fn t_junction_in_hotspot(&self) -> f64 {
        junction_temperature(
            self.ambient_c + self.hotspot_rise_c,
            self.component.power_w,
            self.component.theta,
        )
    }

    /// SOA stress for this vector at a given junction temperature —
    /// the electrical domain's read of the vector.
    fn soa_stress(&self, t_junction_c: f64) -> SimulatedStress {
        SimulatedStress {
            peak_voltage_v: self.component.peak_voltage_v,
            rms_current_a: self.component.rms_current_a,
            avg_power_w: self.component.avg_power_w,
            junction_temp_c: t_junction_c,
        }
    }

    /// Eye amplitude for this vector at a given junction temperature —
    /// the telecom domain's read of the vector. Output swing sags linearly
    /// with junction temperature above the 25 °C reference (driver gain +
    /// output impedance drift; the deterministic stand-in for "the eye
    /// closes when it gets hot").
    fn eye_amplitude(&self, t_junction_c: f64) -> f64 {
        (1.0 - 0.01 * (t_junction_c - 25.0).max(0.0)).max(0.0)
    }
}

// ─── Domain fixtures ──────────────────────────────────────────────────────

/// Q1 — a small power package (Rθja 60 K/W) dissipating 0.5 W next to the
/// board's hotspot source. Free-air Tj = 25 + 0.5·60 = **55 °C**.
fn q1() -> PlacedComponent {
    PlacedComponent {
        designator: "Q1",
        theta: ThermalResistance {
            r_theta_ja: 60.0,
            r_theta_jc: 10.0,
        },
        power_w: 0.5,
        peak_voltage_v: 12.0,
        rms_current_a: 0.2,
        avg_power_w: 0.5,
    }
}

/// Q1's SOA limits: 100 °C max junction × 0.8 derating = **80 °C** derated.
/// The X2 invariant lives here — the ratio uses the *derated* limit, never
/// the raw maximum (55 °C free-air would "pass" against 100 °C too, but at
/// 85 °C raw vs 80 °C derated only the derated verdict flips).
fn q1_limits() -> ComponentLimits {
    ComponentLimits {
        max_voltage_v: 50.0,
        max_current_a: 1.0,
        max_power_w: 1.0,
        max_junction_temp_c: 100.0,
        derating_factor: 0.8,
    }
}

/// Board power map for the heat domain: 21×21 FR4 cells, one 5 W source
/// (a small regulator) at the centre, Dirichlet edges at ambient. The
/// discrete Jacobi Green's function of this grid at k = 0.3 W/m·K gives
/// ≈ 8.47 °C per watt of centre rise, so 5 W produces the ~42 °C hotspot
/// the X4 invariant names — "a 40 °C hotspot". (The naive continuum
/// estimate P·ln(R)/(2πk) ≈ 6 °C under-reads it: the fixed point of
/// `mean(neighbours) + q/k` carries the discrete Laplacian's factor-4
/// source plus the lattice Green's constant. Planning-grade, not
/// lab-grade — exactly as `thermal.rs`'s own honest floor records.)
fn board_power_map() -> (usize, usize, Vec<f64>) {
    let rows = 21;
    let cols = 21;
    let mut power = vec![0.0f64; rows * cols];
    power[10 * cols + 10] = 5.0;
    (rows, cols, power)
}

/// Solve the board grid and return the hottest cell's rise above ambient.
fn hotspot_rise(ambient_c: f64) -> f64 {
    let (rows, cols, power) = board_power_map();
    let field = solve_grid(rows, cols, 0.3, ambient_c, &power, 5_000);
    let hotspots = find_hotspots(&field, rows, cols, ambient_c + 5.0, f64::MAX);
    assert!(
        !hotspots.is_empty(),
        "a 33 W source must produce a detectable hotspot"
    );
    let hottest = &hotspots[0];
    assert_eq!(
        (hottest.row, hottest.col),
        (10, 10),
        "the centre source must be the hottest cell"
    );
    hottest.temp_c - ambient_c
}

/// Deterministic NRZ eye signal (no RNG): ±`amplitude` per symbol at
/// 1 Gbd, 100 samples/UI, 10 alternating symbols. `oxide_rf` measures the
/// eye at each trace's centre sample, so the measured eye height is
/// exactly 2·amplitude (pinned by `oxide-rf`'s clean-NRZ test).
fn nrz_eye(amplitude: f64) -> EyeMetrics {
    let symbol_rate = 1e9;
    let samples_per_ui = 100;
    let num_symbols = 10;
    let dt = 1.0 / (symbol_rate * samples_per_ui as f64);
    let time: Vec<f64> = (0..num_symbols * samples_per_ui)
        .map(|i| i as f64 * dt)
        .collect();
    let voltage: Vec<f64> = (0..num_symbols * samples_per_ui)
        .map(|i| {
            let symbol = i / samples_per_ui;
            if symbol % 2 == 0 {
                amplitude
            } else {
                -amplitude
            }
        })
        .collect();
    EyeDiagramDataset::from_signal(&time, &voltage, symbol_rate).metrics
}

// ─── The judge tests ──────────────────────────────────────────────────────

/// **X4 — the alien move.** One test, one stress vector, three domains:
/// a 40 °C-class hotspot flips Q1 from PASS to overstressed *and* closes
/// the eye. Every domain reads the same `StressVector`; none caches.
#[test]
fn hotspot_flips_soa_and_closes_the_eye_from_one_stress_vector() {
    // ── Heat domain ──────────────────────────────────────────────────────
    let ambient_c = 25.0;
    let rise = hotspot_rise(ambient_c);
    // Discrete-model anchor: this grid's Green's constant is deterministic
    // (≈ 8.47 °C/W — same inputs, same grid, byte-for-byte), so a 5 W
    // source must produce the ~42 °C hotspot the invariant names.
    assert!(
        (rise - 42.4).abs() < 3.0,
        "5 W source must produce the ~42 °C hotspot of the X4 invariant; \
         got {rise:.1} °C"
    );
    // The flip condition, stated on the grid itself: Tj_hot = (Ta + rise)
    // + P·Rθja must exceed the derated 80 °C limit → rise > 25 °C.
    assert!(
        rise > 25.0,
        "flip requires rise > 25 °C (Tj_hot > 80 °C derated); got {rise:.1} °C"
    );

    let sv = StressVector {
        ambient_c,
        hotspot_rise_c: rise,
        component: q1(),
    };

    // ── Electrical domain: the same vector, two verdicts ─────────────────
    let limits = q1_limits();
    let t_j_free = sv.t_junction_free();
    assert!(
        (t_j_free - 55.0).abs() < 1e-9,
        "free-air Tj must be the closed-form 25 + 0.5·60 = 55 °C, got {t_j_free}"
    );
    let eval_free =
        SmokeAnalyzer::evaluate_stress(sv.component.designator, &limits, &sv.soa_stress(t_j_free));
    assert!(
        !eval_free.is_overstressed,
        "free-air Q1 (55 °C vs 80 °C derated) must PASS, got {eval_free:?}"
    );

    let t_j_hot = sv.t_junction_in_hotspot();
    let eval_hot =
        SmokeAnalyzer::evaluate_stress(sv.component.designator, &limits, &sv.soa_stress(t_j_hot));
    assert!(
        eval_hot.is_overstressed,
        "hotspot-coupled Q1 (Tj = {t_j_hot:.1} °C vs 80 °C derated) must be \
         OVERSTRESSED, got {eval_hot:?}"
    );
    assert_eq!(
        eval_hot.primary_violation.as_deref(),
        Some(format!("Junction Temp ({t_j_hot:.1}°C > rated 80.0°C)").as_str()),
        "the flip must be attributed to the junction temperature"
    );

    // ── Telecom domain: the same vector closes the eye ───────────────────
    let eye_free = nrz_eye(sv.eye_amplitude(t_j_free)); // sag(55 °C) = 0.70 → 1.40 V
    let eye_hot = nrz_eye(sv.eye_amplitude(t_j_hot)); // sag(~95 °C) = 0.30 → 0.60 V
    assert!(
        (eye_free.eye_height - 1.4).abs() < 0.05,
        "free-air eye height must be 2·sag(55 °C) = 1.40 V, got {}",
        eye_free.eye_height
    );
    assert!(
        eye_hot.eye_height < 1.0,
        "hotspot-coupled eye must CLOSE (height < 1.0 V), got {}",
        eye_hot.eye_height
    );
    assert!(
        eye_hot.eye_height < eye_free.eye_height,
        "the eye must close monotonically with the hotspot: hot {} vs free {}",
        eye_hot.eye_height,
        eye_free.eye_height
    );
    assert!(
        eye_hot.eye_opening_ratio < eye_free.eye_opening_ratio,
        "opening ratio must fall with the hotspot: hot {} vs free {}",
        eye_hot.eye_opening_ratio,
        eye_free.eye_opening_ratio
    );
}

/// **X1/X4 determinism invariant** — identical inputs → identical outputs,
/// byte-for-byte: the grid, the SOA verdicts, and the eye metrics are pure
/// functions of the stress vector (no wall-clock, no RNG, no thread order).
#[test]
fn determinism_identical_inputs_identical_outputs() {
    let rise_a = hotspot_rise(25.0);
    let rise_b = hotspot_rise(25.0);
    assert_eq!(rise_a, rise_b, "grid solve must be deterministic");

    let mk = || StressVector {
        ambient_c: 25.0,
        hotspot_rise_c: rise_a,
        component: q1(),
    };
    let sv_a = mk();
    let sv_b = mk();

    // Electrical verdicts identical across constructions.
    let limits = q1_limits();
    let eval_a = SmokeAnalyzer::evaluate_stress("Q1", &limits, &sv_a.soa_stress(95.0));
    let eval_b = SmokeAnalyzer::evaluate_stress("Q1", &limits, &sv_b.soa_stress(95.0));
    assert_eq!(eval_a, eval_b, "SOA verdict must be deterministic");

    // Eye metrics identical across constructions (PartialEq on EyeMetrics).
    let eye_a = nrz_eye(sv_a.eye_amplitude(95.0));
    let eye_b = nrz_eye(sv_b.eye_amplitude(95.0));
    assert_eq!(eye_a, eye_b, "eye metrics must be deterministic");

    // And the grid itself, cell-for-cell.
    let (rows, cols, power) = board_power_map();
    let field_a = solve_grid(rows, cols, 0.3, 25.0, &power, 5_000);
    let field_b = solve_grid(rows, cols, 0.3, 25.0, &power, 5_000);
    assert_eq!(field_a, field_b, "thermal grid must be byte-identical");
}

/// **X3 corners inside the coupling bench** — the eye, the SOA verdict, and
/// the BER waterfall anchor across three temperature corners of the same
/// vector family: 55 °C (free air, PASS + open eye), 85 °C (raw-max pass /
/// derated flip boundary), 125 °C (runaway-class hotspot, overstressed +
/// closed eye). The BER anchor is the closed form ½·erfc(1) ≈ 0.0787 at
/// 0 dB Eb/N0 (pinned in `oxide-rf`; re-anchored here so the bench is
/// self-contained).
#[test]
fn three_temperature_corners_verdict_eye_and_ber_anchor() {
    // Corner 1 — free air 55 °C: PASS, open eye.
    let eval = SmokeAnalyzer::evaluate_stress(
        "Q1",
        &q1_limits(),
        &SimulatedStress {
            peak_voltage_v: 12.0,
            rms_current_a: 0.2,
            avg_power_w: 0.5,
            junction_temp_c: 55.0,
        },
    );
    assert!(!eval.is_overstressed);
    assert!(nrz_eye(0.70).eye_height > 1.0, "corner 55 °C eye open");

    // Corner 2 — 85 °C: above the raw-max? No (85 < 100) but above the
    // derated 80 °C → the *derating* is what flips it (X2 invariant).
    let eval = SmokeAnalyzer::evaluate_stress(
        "Q1",
        &q1_limits(),
        &SimulatedStress {
            peak_voltage_v: 12.0,
            rms_current_a: 0.2,
            avg_power_w: 0.5,
            junction_temp_c: 85.0,
        },
    );
    assert!(
        eval.is_overstressed,
        "85 °C must flip against the 80 °C DERATED limit (X2: never raw maxima)"
    );
    assert!(
        eval.temp_ratio > 1.0 && eval.temp_ratio < 1.1,
        "temp ratio at 85 °C = {}",
        eval.temp_ratio
    );

    // Corner 3 — 125 °C: overstressed, eye fully sagged shut.
    let eval = SmokeAnalyzer::evaluate_stress(
        "Q1",
        &q1_limits(),
        &SimulatedStress {
            peak_voltage_v: 12.0,
            rms_current_a: 0.2,
            avg_power_w: 0.5,
            junction_temp_c: 125.0,
        },
    );
    assert!(eval.is_overstressed);
    let eye_125 = nrz_eye(0.0); // sag(125 °C) = max(0, 1 − 0.01·100) = 0
    assert_eq!(
        eye_125.eye_height, 0.0,
        "125 °C sags the swing to zero — fully closed eye"
    );

    // BER anchor — ½·erfc(1) ≈ 0.07865 at 0 dB, the X3 closed-form pin.
    let curve = oxide_rf::ber::BerCurve::theoretical_bpsk_awgn(&[0.0]);
    assert!(
        (curve.points[0].ber - 0.078_65).abs() < 5e-4,
        "BPSK-AWGN anchor drifted: {}",
        curve.points[0].ber
    );
}
