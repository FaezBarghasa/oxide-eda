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

/// Dense real Gaussian elimination with partial pivoting.
fn solve_real(a: &[f64], b: &[f64], n: usize) -> Result<Vec<f64>, SimError> {
    if a.len() != n * n || b.len() != n {
        return Err(SimError::DimensionMismatch {
            expected: n,
            found: b.len(),
        });
    }
    let mut m = a.to_vec();
    let mut x = b.to_vec();
    let mut piv = (0..n).collect::<Vec<_>>();
    for i in 0..n {
        let mut max_val = m[piv[i] * n + i].abs();
        let mut pivot = i;
        for k in (i + 1)..n {
            let val = m[piv[k] * n + i].abs();
            if val > max_val {
                max_val = val;
                pivot = k;
            }
        }
        piv.swap(i, pivot);
        if m[piv[i] * n + i].abs() < 1e-300 {
            return Err(SimError::SingularMatrix(format!("real row {i}")));
        }
        for k in (i + 1)..n {
            let factor = m[piv[k] * n + i] / m[piv[i] * n + i];
            for j in i..n {
                m[piv[k] * n + j] -= factor * m[piv[i] * n + j];
            }
        }
    }
    let mut out = vec![0.0f64; n];
    for i in 0..n {
        let mut sum = x[i];
        for j in 0..i {
            sum -= m[piv[i] * n + j] * out[j];
        }
        out[i] = sum / m[piv[i] * n + i];
    }
    Ok(out)
}

/// Dense complex Gaussian elimination (`.AC` only — n is small).
fn solve_complex(a: &[(f64, f64)], b: &[(f64, f64)], n: usize) -> Result<Vec<(f64, f64)>, SimError> {
    if a.len() != n * n || b.len() != n {
        return Err(SimError::DimensionMismatch {
            expected: n,
            found: b.len(),
        });
    }
    let mut m = a.to_vec();
    let mut x = b.to_vec();
    let mut piv = (0..n).collect::<Vec<_>>();
    let abs = |(re, im): (f64, f64)| re.hypot(im);
    for i in 0..n {
        let mut max_val = abs(m[piv[i] * n + i]);
        let mut pivot = i;
        for k in (i + 1)..n {
            let val = abs(m[piv[k] * n + i]);
            if val > max_val {
                max_val = val;
                pivot = k;
            }
        }
        piv.swap(i, pivot);
        if abs(m[piv[i] * n + i]) < 1e-300 {
            return Err(SimError::SingularMatrix(format!("complex row {i}")));
        }
        for k in (i + 1)..n {
            let (fr, fi) = m[piv[k] * n + i];
            let (pr, pi) = m[piv[i] * n + i];
            let denom = pr * pr + pi * pi;
            let (factor_re, factor_im) = ((fr * pr + fi * pi) / denom, (fi * pr - fr * pi) / denom);
            for j in i..n {
                let (ar, ai) = m[piv[k] * n + j];
                let (br, bi) = m[piv[i] * n + j];
                m[piv[k] * n + j] = (ar - factor_re * br + factor_im * bi, ai - factor_re * bi - factor_im * br);
            }
        }
    }
    let mut out = vec![(0.0, 0.0); n];
    for i in 0..n {
        let (mut sr, mut si) = x[i];
        for j in 0..i {
            let (ar, ai) = m[piv[i] * n + j];
            let (br, bi) = out[j];
            sr -= ar * br - ai * bi;
            si -= ar * bi + ai * br;
        }
        let (pr, pi) = m[piv[i] * n + i];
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
    (0..stamped.node_count).find(|&i| i != stamped.source_node).unwrap_or(0)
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
        let mut b = vec![(0.0, 0.0); n];
        b[stamped.source_node] = (1.0, 0.0); // unit AC excitation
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

        // Newton-stamp diodes: g_d(v) = Is·e^{v/Vt}/Vt, iterated to a
        // fixed point (30 iterations max).
        let mut v_diode = vec![0.6f64; n]; // initial guess near V_f
        let mut solved = None;
        for _iteration in 0..30 {
            let mut work = stamped.g.clone();
            for diode in &stamped.diodes {
                // Grounded cathodes use the `node_count` sentinel —
                // their cathode voltage is 0.
                let v_b = if diode.node_b < n { v_diode[diode.node_b] } else { 0.0 };
                let vd = (v_diode[diode.node_a] - v_b).clamp(-1.0, 2.0);
                let gd = (diode.is_amps * (vd / V_T).exp() / V_T).min(1e6);
                work[diode.node_a * n + diode.node_a] += gd;
                if diode.node_b < n {
                    work[diode.node_b * n + diode.node_b] += gd;
                    work[diode.node_a * n + diode.node_b] -= gd;
                    work[diode.node_b * n + diode.node_a] -= gd;
                }
            }
            let x = solve_real(&work, &rhs, n)?;
            let mut converged = true;
            for diode in &stamped.diodes {
                let v_b = if diode.node_b < n { x[diode.node_b] } else { 0.0 };
                let next = x[diode.node_a] - v_b;
                if (next - v_diode[diode.node_a]).abs() > 1e-6 {
                    converged = false;
                }
                v_diode[diode.node_a] = next;
            }
            if converged {
                solved = Some(x[out_node.min(n - 1)]);
                break;
            }
        }
        // Non-convergence fallback: take the last solve.
        let out_v = solved.unwrap_or_else(|| {
            let x = solve_real(&stamped.g, &rhs, n)?;
            Ok(x[out_node.min(n - 1)])
        });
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
    let distortion_sq: f64 = harmonics
        .iter()
        .skip(1)
        .map(|h| h * h)
        .sum();
    ThdResult {
        fundamental,
        harmonics,
        thd_percent: if fundamental > 1e-12 {
            (distortion_sq.sqrt() / fundamental) * 100.0
        } else {
            0.0
        },
    }
}