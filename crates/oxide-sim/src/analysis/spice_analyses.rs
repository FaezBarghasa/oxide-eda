//! S3 — in-process SPICE analyses beyond transient: `.DC` operating
//! point + sweep, `.AC` small-signal frequency response, `.NOISE`
//! output noise density, and `.FOURIER` total harmonic distortion.
//!
//! All five consume the same stamped matrices ([`stamp_schematic`]) —
//! one front-end, five analyses, exactly like SPICE. Transient lives
//! in [`crate::netlist_mna::simulate_schematic_transient`]; Monte
//! Carlo in [`super::monte_carlo`]. That completes the S3 judge set:
//! transient, AC, DC, noise, distortion, Monte Carlo.
//!
//! # Honest floor
//!
//! * `.NOISE` superposes per-resistor thermal noise through the DC
//!   conductance matrix — capacitors are ignored in the noise path
//!   (frequency-resolved noise gain is out of scope).
//! * `.FOURIER` samples the DC transfer curve at sine phases with a
//!   Newton-stamped diode branch — static-nonlinearity distortion,
//!   not a full periodic steady-state (harmonic balance).
//! * AC uses unit source excitation (amplitude 1 V), the SPICE
//!   convention.

use oxide_types::net::Netlist;
use oxide_types::schematic::SchematicSheet;

use crate::engine::SimError;
use crate::netlist_mna::{StampedCircuit, stamp_schematic};

/// Boltzmann constant (J/K) — the `.NOISE` thermal term.
const K_B: f64 = 1.380_649e-23;
/// Thermal voltage at 300 K (V) — diode Newton stamping.
const V_T: f64 = 0.025_852;

/// One `.AC` frequency point: output magnitude + phase at unit
/// excitation.
#[derive(Debug, Clone, PartialEq)]
pub struct AcPoint {
    pub freq_hz: f64,
    pub magnitude: f64,
    pub phase_deg: f64,
}

/// `.FOURIER` result: fundamental magnitude, harmonic magnitudes, and
/// total harmonic distortion (percent).
#[derive(Debug, Clone, PartialEq)]
pub struct ThdResult {
    pub fundamental: f64,
    pub harmonics: Vec<f64>,
    pub thd_percent: f64,
}

/// Dense real Gaussian elimination with partial pivoting. Uses an
/// augmented `[M | b]` matrix so row elimination carries the RHS with
/// it (eliminating only `M` would leave back-substitution stale).
fn solve_real(a: &[f64], b: &[f64], n: usize) -> Result<Vec<f64>, SimError> {
    if a.len() != n * n || b.len() != n {
        return Err(SimError::DimensionMismatch {
            expected: n,
            found: b.len(),
        });
    }
    let w = n + 1; // augmented width
    let mut aug = vec![0.0f64; n * w];
    for i in 0..n {
        aug[i * w..i * w + n].copy_from_slice(&a[i * n..i * n + n]);
        aug[i * w + n] = b[i];
    }
    let mut piv = (0..n).collect::<Vec<_>>();
    for i in 0..n {
        // Partial pivoting: pick the largest column-i entry among rows
        // i..n (physical rows piv[i..n]).
        let mut max_val = aug[piv[i] * w + i].abs();
        let mut pivot = i;
        for k in (i + 1)..n {
            let val = aug[piv[k] * w + i].abs();
            if val > max_val {
                max_val = val;
                pivot = k;
            }
        }
        piv.swap(i, pivot);
        if max_val < 1e-300 {
            return Err(SimError::SingularMatrix(format!("real row {i}")));
        }
        for k in (i + 1)..n {
            let factor = aug[piv[k] * w + i] / aug[piv[i] * w + i];
            for j in i..=n {
                aug[piv[k] * w + j] -= factor * aug[piv[i] * w + j];
            }
        }
    }
    // Back-substitution (rows in pivot order, bottom-up).
    let mut out = vec![0.0f64; n];
    for i in (0..n).rev() {
        let mut sum = aug[piv[i] * w + n];
        for j in (i + 1)..n {
            sum -= aug[piv[i] * w + j] * out[j];
        }
        out[i] = sum / aug[piv[i] * w + i];
    }
    Ok(out)
}

/// Dense complex Gaussian elimination (`.AC` only — n is small).
/// Augmented `[M | b]`, same pivoting scheme as [`solve_real`].
fn solve_complex(
    a: &[(f64, f64)],
    b: &[(f64, f64)],
    n: usize,
) -> Result<Vec<(f64, f64)>, SimError> {
    if a.len() != n * n || b.len() != n {
        return Err(SimError::DimensionMismatch {
            expected: n,
            found: b.len(),
        });
    }
    let w = n + 1;
    let mut aug = vec![(0.0f64, 0.0f64); n * w];
    for i in 0..n {
        aug[i * w..i * w + n].copy_from_slice(&a[i * n..i * n + n]);
        aug[i * w + n] = b[i];
    }
    let mut piv = (0..n).collect::<Vec<_>>();
    let abs = |(re, im): (f64, f64)| re.hypot(im);
    for i in 0..n {
        let mut max_val = abs(aug[piv[i] * w + i]);
        let mut pivot = i;
        for k in (i + 1)..n {
            let val = abs(aug[piv[k] * w + i]);
            if val > max_val {
                max_val = val;
                pivot = k;
            }
        }
        piv.swap(i, pivot);
        if max_val < 1e-300 {
            return Err(SimError::SingularMatrix(format!("complex row {i}")));
        }
        for k in (i + 1)..n {
            let (fr, fi) = aug[piv[k] * w + i];
            let (pr, pi) = aug[piv[i] * w + i];
            let denom = pr * pr + pi * pi;
            let (factor_re, factor_im) = ((fr * pr + fi * pi) / denom, (fi * pr - fr * pi) / denom);
            for j in i..=n {
                let (ar, ai) = aug[piv[k] * w + j];
                let (br, bi) = aug[piv[i] * w + j];
                aug[piv[k] * w + j] = (
                    ar - factor_re * br + factor_im * bi,
                    ai - factor_re * bi - factor_im * br,
                );
            }
        }
    }
    let mut out = vec![(0.0, 0.0); n];
    for i in (0..n).rev() {
        let (mut sr, mut si) = aug[piv[i] * w + n];
        for j in (i + 1)..n {
            let (ar, ai) = aug[piv[i] * w + j];
            let (br, bi) = out[j];
            sr -= ar * br - ai * bi;
            si -= ar * bi + ai * br;
        }
        let (pr, pi) = aug[piv[i] * w + i];
        let denom = pr * pr + pi * pi;
        out[i] = ((sr * pr + si * pi) / denom, (si * pr - sr * pi) / denom);
    }
    Ok(out)
}

/// The output node for `.AC` / `.DC` / `.NOISE` / `.FOURIER`: prefer
/// `OUT`/`VOUT`/`QOUT`/`OUTPUT` nets, else the highest-index node that
/// isn't the excitation source.
fn pick_output_node(stamped: &StampedCircuit) -> usize {
    for name in ["OUT", "VOUT", "QOUT", "OUTPUT"] {
        if let Some(&idx) = stamped.net_to_node.get(name) {
            return idx;
        }
    }
    (0..stamped.node_count)
        .find(|&i| i != stamped.source_node)
        .unwrap_or(0)
}

/// Rebuild the RHS with a chosen source voltage (source conductance is
/// always the 1e3 stamp — recovered from the diagonal).
fn rhs_at_source(stamped: &StampedCircuit, v_source: f64) -> Vec<f64> {
    let mut rhs = stamped.rhs.clone();
    let g_src = stamped.g[stamped.source_node * stamped.node_count + stamped.source_node];
    rhs[stamped.source_node] = v_source * g_src;
    rhs
}

/// `.DC` operating point: solve `G·x = b` once. Returns one node
/// voltage per node (0-based, matching `net_to_node`).
pub fn simulate_schematic_dc_operating_point(
    sheet: &SchematicSheet,
    netlist: &Netlist,
) -> Result<Vec<f64>, SimError> {
    let stamped = stamp_schematic(sheet, netlist)?;
    solve_real(&stamped.g, &stamped.rhs, stamped.node_count)
}

/// `.DC` sweep: step the excitation source from `v_start` to `v_stop`
/// in `points` steps; returns `(source_v, output_v)` pairs.
pub fn simulate_schematic_dc_sweep(
    sheet: &SchematicSheet,
    netlist: &Netlist,
    v_start: f64,
    v_stop: f64,
    points: usize,
) -> Result<Vec<(f64, f64)>, SimError> {
    let stamped = stamp_schematic(sheet, netlist)?;
    let out_node = pick_output_node(&stamped);
    let points = points.max(2);
    let mut out = Vec::with_capacity(points);
    for k in 0..points {
        let frac = k as f64 / (points - 1) as f64;
        let v = v_start + frac * (v_stop - v_start);
        let rhs = rhs_at_source(&stamped, v);
        let x = solve_real(&stamped.g, &rhs, stamped.node_count)?;
        out.push((v, x[out_node]));
    }
    Ok(out)
}

/// `.AC` small-signal frequency response: `Y(ω) = G + jωC`, unit
/// excitation at the source node. Returns `(magnitude, phase)` of the
/// output node at each frequency.
pub fn simulate_schematic_ac(
    sheet: &SchematicSheet,
    netlist: &Netlist,
    f_start: f64,
    f_stop: f64,
    points: usize,
) -> Result<Vec<AcPoint>, SimError> {
    let stamped = stamp_schematic(sheet, netlist)?;
    let n = stamped.node_count;
    let out_node = pick_output_node(&stamped);
    let points = points.max(2);
    let mut out = Vec::with_capacity(points);
    for k in 0..points {
        let frac = k as f64 / (points - 1) as f64;
        let freq = f_start * (f_stop / f_start).powf(frac); // log sweep
        let omega = 2.0 * std::f64::consts::PI * freq;

        // Y = G + jωC  (dense complex)
        let mut y = vec![(0.0f64, 0.0f64); n * n];
        for i in 0..n {
            for j in 0..n {
                let g = stamped.g[i * n + j];
                let c = stamped.c[i * n + j];
                y[i * n + j] = (g, omega * c);
            }
        }
        // Ideal AC voltage source: pin the source node at exactly 1 V
        // (row = unit, RHS = 1) — the DC companion conductance would
        // otherwise divide the unit excitation down.
        let src = stamped.source_node;
        for j in 0..n {
            y[src * n + j] = if j == src { (1.0, 0.0) } else { (0.0, 0.0) };
        }
        let mut b = vec![(0.0, 0.0); n];
        b[src] = (1.0, 0.0); // unit AC excitation
        let x = solve_complex(&y, &b, n)?;
        let (re, im) = x[out_node];
        out.push(AcPoint {
            freq_hz: freq,
            magnitude: re.hypot(im),
            phase_deg: im.atan2(re).to_degrees(),
        });
    }
    Ok(out)
}

/// `.NOISE` output noise density (V/√Hz) at the output node: per-
/// resistor thermal noise `√(4kT/R)` superposed through the DC
/// conductance matrix. Capacitors are ignored in the noise path
/// (documented floor). `temp_k` defaults to 300 K at the call site
/// via [`simulate_schematic_noise_at`].
pub fn simulate_schematic_noise(
    sheet: &SchematicSheet,
    netlist: &Netlist,
    temp_k: f64,
) -> Result<f64, SimError> {
    let stamped = stamp_schematic(sheet, netlist)?;
    let n = stamped.node_count;
    let out_node = pick_output_node(&stamped);
    let mut total_sq = 0.0f64;
    for branch in &stamped.resistors {
        // Norton spectral density of the resistor's thermal noise.
        let i_n = (4.0 * K_B * temp_k / branch.resistance_ohms).sqrt();
        let mut rhs = vec![0.0f64; n];
        if branch.node_a < n {
            rhs[branch.node_a] += i_n;
        }
        if branch.node_b < n {
            rhs[branch.node_b] -= i_n;
        }
        let x = solve_real(&stamped.g, &rhs, n)?;
        total_sq += x[out_node] * x[out_node];
    }
    Ok(total_sq.sqrt())
}

/// `.FOURIER` total harmonic distortion: sample the DC transfer curve
/// at `samples` sine phases with `v_peak` drive, Newton-stamping every
/// diode branch at each phase, then DFT the output waveform for
/// harmonics `1..=n_harmonics`. Returns fundamental magnitude,
/// harmonic magnitudes, and THD%.
pub fn simulate_schematic_fourier(
    sheet: &SchematicSheet,
    netlist: &Netlist,
    v_peak: f64,
    n_harmonics: usize,
    samples: usize,
) -> Result<ThdResult, SimError> {
    let stamped = stamp_schematic(sheet, netlist)?;
    let n = stamped.node_count;
    let out_node = pick_output_node(&stamped);
    let samples = samples.max(64);
    let g_src = stamped.g[stamped.source_node * n + stamped.source_node];

    // 1. Sample the transfer curve at sine phases (diode Newton inside).
    let mut waveform = Vec::with_capacity(samples);
    for k in 0..samples {
        let phi = 2.0 * std::f64::consts::PI * k as f64 / samples as f64;
        let v_source = v_peak * phi.sin();
        let mut rhs = stamped.rhs.clone();
        rhs[stamped.source_node] = v_source * g_src;

        // Full MNA Newton on the diode nonlinearity: F_i = (G·v)_i +
        // I_diode,i − rhs_i, Jacobian J = G + ∂I/∂v (diode stamps
        // Gd = Is·e^{Vd/Vt}/Vt), step clamped ±0.5 V for global
        // safety on the steep exponential. Converges quadratically
        // near the solution; the clamp bounds far-from-solution steps.
        let mut v_state = vec![0.6f64; n]; // initial guess near V_f
        let mut solved = None;
        for _iteration in 0..60 {
            let mut j = stamped.g.clone();
            // Residual F_i = (G·v)_i + I_diode,i − rhs_phase[i].
            let mut f = vec![0.0f64; n];
            for diode in &stamped.diodes {
                let a = diode.node_a;
                let b_idx = diode.node_b;
                let v_a = v_state[a];
                let v_b = if b_idx < n { v_state[b_idx] } else { 0.0 };
                let vd = (v_a - v_b).clamp(-2.0, 2.0);
                let exp = (vd / V_T).exp();
                let i0 = diode.is_amps * (exp - 1.0);
                let gd = (diode.is_amps * exp / V_T).min(1e6);
                j[a * n + a] += gd;
                f[a] += i0; // diode draws I0 from anode to cathode
                if b_idx < n {
                    j[b_idx * n + b_idx] += gd;
                    j[a * n + b_idx] -= gd;
                    j[b_idx * n + a] -= gd;
                    f[b_idx] -= i0;
                }
            }
            for (i, f_i) in f.iter_mut().enumerate() {
                let gv: f64 = (0..n).map(|jj| stamped.g[i * n + jj] * v_state[jj]).sum();
                *f_i += gv - rhs[i];
            }
            let neg_f: Vec<f64> = f.iter().map(|x| -x).collect();
            let delta = solve_real(&j, &neg_f, n)?;
            let mut max_step = 0.0f64;
            for i in 0..n {
                let step = delta[i].clamp(-0.5, 0.5);
                v_state[i] += step;
                max_step = max_step.max(step.abs());
            }
            if max_step < 1e-10 {
                solved = Some(v_state[out_node.min(n - 1)]);
                break;
            }
        }
        // Non-convergence fallback: the linear (diode-free) solve.
        let out_v = match solved {
            Some(v) => v,
            None => solve_real(&stamped.g, &rhs, n)?[out_node.min(n - 1)],
        };
        waveform.push(out_v);
    }

    // 2. DFT the waveform at harmonics 1..=n_harmonics.
    let mut harmonics = Vec::with_capacity(n_harmonics);
    for h in 1..=n_harmonics {
        let mut re = 0.0;
        let mut im = 0.0;
        for (k, &y) in waveform.iter().enumerate() {
            let angle = 2.0 * std::f64::consts::PI * h as f64 * k as f64 / samples as f64;
            re += y * angle.cos();
            im -= y * angle.sin();
        }
        harmonics.push(2.0 * re.hypot(im) / samples as f64);
    }
    let fundamental = harmonics.first().copied().unwrap_or(0.0);
    let distortion_sq: f64 = harmonics.iter().skip(1).map(|h| h * h).sum();
    Ok(ThdResult {
        fundamental,
        harmonics,
        thd_percent: if fundamental > 1e-12 {
            (distortion_sq.sqrt() / fundamental) * 100.0
        } else {
            0.0
        },
    })
}
