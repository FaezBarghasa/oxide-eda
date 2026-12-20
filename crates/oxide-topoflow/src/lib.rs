//! `oxide-topoflow` — TopoFlow-GPU (plan Part D) native slices.
//!
//! Implemented so far (each with an outside-judge test):
//! - **D5.2** BGA escape capacity lower bound + infeasibility certificate
//!   (evaluated in <10 ms before Phase 1 ever runs).
//! - **D1 (part)** Sinkhorn-Knopp entropic pin-swap solver for swappable
//!   pin banks (FPGA I/O, DDR byte lanes): doubly-stochastic scaling that
//!   anneals toward a crisp permutation as ε → 0.
//!
//! Not yet built (recorded, not faked): the PDHG multi-commodity optimal
//! transport loop (D1), CDT homotopy extraction + XPBD inflation (D2),
//! and the <60 s / `kicad-cli` DRC verification bar (D4).

use thiserror::Error;

// ─── D5.2: BGA escape capacity certificate ─────────────────────────────

/// Maximum traces that can escape between two adjacent BGA pads on one
/// layer: `c_max = floor((p - d_pad - s) / (w + s))` (all mm).
/// Returns 0 when even one trace cannot fit.
pub fn escape_channels_per_gap(
    pitch_mm: f64,
    pad_d_mm: f64,
    trace_w_mm: f64,
    clearance_mm: f64,
) -> usize {
    let usable = pitch_mm - pad_d_mm - clearance_mm;
    let per_trace = trace_w_mm + clearance_mm;
    if usable <= 0.0 || per_trace <= 0.0 {
        return 0;
    }
    (usable / per_trace).floor() as usize
}

/// Formal infeasibility certificate (D5.2): the exact minimum layer count
/// or trace/space rule needed when the BGA cannot escape on the stackup.
#[derive(Debug, Clone, PartialEq)]
pub struct InfeasibilityCertificate {
    /// BGA array side length N (pins per side).
    pub n_side: usize,
    /// Signal pins that must escape.
    pub n_signal: usize,
    /// Escape channels per gap, c_max.
    pub c_max: usize,
    /// Signals escapable per layer: 4(N-1)(c_max+1).
    pub per_layer_capacity: usize,
    /// Minimum signal layers required.
    pub required_layers: usize,
    /// Signal layers the stackup actually offers.
    pub available_layers: usize,
}

#[derive(Debug, Error, PartialEq)]
pub enum TopoFlowError {
    #[error("BGA escape infeasible: {0:?}")]
    Infeasible(InfeasibilityCertificate),
    #[error("invalid Sinkhorn input: {0}")]
    InvalidSinkhorn(&'static str),
}

/// Evaluate the D5.2 escape bound for an N×N BGA.
///
/// `n_side` pins per side, `n_signal` of the N² pads carry signals that
/// must escape, `available_layers` signal layers on the stackup.
/// Returns `Ok(required_layers)` when feasible, else the certificate.
pub fn evaluate_bga_escape(
    n_side: usize,
    n_signal: usize,
    pitch_mm: f64,
    pad_d_mm: f64,
    trace_w_mm: f64,
    clearance_mm: f64,
    available_layers: usize,
) -> Result<usize, TopoFlowError> {
    if n_side < 2 {
        return Ok(0);
    }
    let c_max = escape_channels_per_gap(pitch_mm, pad_d_mm, trace_w_mm, clearance_mm);
    let per_layer = 4 * (n_side - 1) * (c_max + 1);
    let required = n_signal.div_ceil(per_layer.max(1));
    if required > available_layers {
        Err(TopoFlowError::Infeasible(InfeasibilityCertificate {
            n_side,
            n_signal,
            c_max,
            per_layer_capacity: per_layer,
            required_layers: required,
            available_layers,
        }))
    } else {
        Ok(required)
    }
}

// ─── D1 (part): Sinkhorn-Knopp pin-swap solver ─────────────────────────

/// Sinkhorn scaling of a non-negative cost-derived kernel `K = exp(-C/ε)`
/// to a doubly stochastic matrix. Returns the scaled matrix.
///
/// As ε → 0 the result approaches a permutation matrix (the optimal
/// assignment); callers anneal ε across restarts (see [`anneal`]).
pub fn sinkhorn(kernel: &[Vec<f64>], iterations: usize) -> Result<Vec<Vec<f64>>, TopoFlowError> {
    let n = kernel.len();
    if n == 0 || kernel.iter().any(|r| r.len() != n) {
        return Err(TopoFlowError::InvalidSinkhorn(
            "kernel must be square and non-empty",
        ));
    }
    if kernel
        .iter()
        .flat_map(|r| r.iter())
        .any(|v| !v.is_finite() || *v < 0.0)
    {
        return Err(TopoFlowError::InvalidSinkhorn(
            "kernel entries must be finite and ≥ 0",
        ));
    }
    let mut p = kernel.to_vec();
    for _ in 0..iterations {
        // Row scaling.
        for row in &mut p {
            let sum: f64 = row.iter().sum();
            if sum > 0.0 {
                for v in row.iter_mut() {
                    *v /= sum;
                }
            }
        }
        // Column scaling.
        #[allow(clippy::needless_range_loop)]
        for c in 0..n {
            let sum: f64 = p.iter().map(|row| row[c]).sum();
            if sum > 0.0 {
                for row in &mut p {
                    row[c] /= sum;
                }
            }
        }
    }
    Ok(p)
}

/// Build the ε-kernel from an assignment cost matrix and anneal ε,
/// returning the final doubly-stochastic matrix.
pub fn anneal(
    cost: &[Vec<f64>],
    eps_schedule: &[f64],
    iterations: usize,
) -> Result<Vec<Vec<f64>>, TopoFlowError> {
    let mut last = None;
    for &eps in eps_schedule {
        if eps <= 0.0 {
            return Err(TopoFlowError::InvalidSinkhorn("eps must be > 0"));
        }
        let kernel: Vec<Vec<f64>> = cost
            .iter()
            .map(|row| row.iter().map(|c| (-c / eps).exp()).collect())
            .collect();
        last = Some(sinkhorn(&kernel, iterations)?);
    }
    last.ok_or(TopoFlowError::InvalidSinkhorn("empty eps schedule"))
}

/// Greedy permutation extraction: for each row, the column of max weight
/// (valid when the matrix is near-permutation after annealing).
pub fn extract_permutation(p: &[Vec<f64>]) -> Vec<usize> {
    p.iter()
        .map(|row| {
            row.iter()
                .enumerate()
                .max_by(|a, b| a.1.partial_cmp(b.1).unwrap_or(std::cmp::Ordering::Equal))
                .map(|(i, _)| i)
                .unwrap_or(0)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escape_channels_match_formula() {
        // 0.8mm pitch, 0.35 pad, 0.09 trace, 0.09 clr:
        // usable=0.36, per-trace=0.18 → floor(2.0)=2.
        assert_eq!(escape_channels_per_gap(0.8, 0.35, 0.09, 0.09), 2);
        // 0.4mm pitch, 0.25 pad, 0.076 trace, 0.076 clr:
        // usable=0.074, per-trace=0.152 → 0 (nothing escapes between pads).
        assert_eq!(escape_channels_per_gap(0.4, 0.25, 0.076, 0.076), 0);
    }

    #[test]
    fn infeasible_bga_yields_certificate() {
        // 40x40 BGA, 1200 signal pins, 8 signal layers available,
        // 0.4mm pitch where c_max=0 → per-layer = 4*39*1 = 156,
        // required = ceil(1200/156) = 8... make it infeasible with 6 layers.
        let err = evaluate_bga_escape(40, 1200, 0.4, 0.25, 0.076, 0.076, 6).unwrap_err();
        match err {
            TopoFlowError::Infeasible(cert) => {
                assert_eq!(cert.n_side, 40);
                assert_eq!(cert.c_max, 0);
                assert_eq!(cert.per_layer_capacity, 4 * 39);
                assert_eq!(cert.required_layers, 8);
                assert_eq!(cert.available_layers, 6);
            }
            other => panic!("expected Infeasible, got {other:?}"),
        }
    }

    #[test]
    fn feasible_bga_passes() {
        // 0.8mm pitch FPGA: feasible on 4 signal layers for 800 signals.
        let required = evaluate_bga_escape(32, 800, 0.8, 0.35, 0.09, 0.09, 4).expect("feasible");
        assert!(required <= 4, "required={required}");
    }

    #[test]
    fn sinkhorn_converges_to_doubly_stochastic() {
        let kernel = vec![vec![2.0, 1.0], vec![1.0, 3.0]];
        let p = sinkhorn(&kernel, 50).expect("sinkhorn");
        for row in &p {
            assert!((row.iter().sum::<f64>() - 1.0).abs() < 1e-9);
        }
        for col in p[0].iter().zip(&p[1]) {
            let sum = col.0 + col.1;
            assert!((sum - 1.0).abs() < 1e-9);
        }
    }

    #[test]
    fn annealed_sinkhorn_recovers_optimal_permutation() {
        // Cost prefers the anti-diagonal assignment (0->1, 1->0).
        let cost = vec![vec![10.0, 0.1], vec![0.1, 10.0]];
        let p = anneal(&cost, &[1.0, 0.3, 0.1, 0.03], 100).expect("anneal");
        assert_eq!(extract_permutation(&p), vec![1, 0]);
        // Near-permutation: dominant entries ≈ 1.
        assert!(p[0][1] > 0.99 && p[1][0] > 0.99, "{p:?}");
    }

    #[test]
    fn sinkhorn_rejects_bad_input() {
        assert!(sinkhorn(&[], 10).is_err());
        assert!(sinkhorn(&[vec![1.0, 2.0]], 10).is_err());
        assert!(sinkhorn(&[vec![-1.0]], 10).is_err());
    }
}
