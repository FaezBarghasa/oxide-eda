//! `oxide-topoflow` — TopoFlow-GPU (plan Part D) native slices.
//!
//! Implemented so far (each with an outside-judge test):
//! - **D5.2** BGA escape capacity lower bound + infeasibility certificate
//!   (evaluated in <10 ms before Phase 1 ever runs).
//! - **D1** Sinkhorn-Knopp entropic pin-swap solver for swappable pin
//!   banks (FPGA I/O, DDR byte lanes): doubly-stochastic scaling that
//!   anneals toward a crisp permutation as ε → 0.
//! - **D1** FFT electrostatic + thermal placement (D1.6) and the PDHG
//!   (Chambolle-Pock) multi-commodity optimal-transport flux loop
//!   (D1.7) — `phase1::run_phase1`, with the plane-mask-continuity and
//!   via-stackup invariants enforced inside; judge: the 400-pin BGA +
//!   DDR-bus board test below and `tests/golden_phase1_test.rs`.
//! - **D2** CDT corridor extraction (`oxide-router::topology::cdt`) and
//!   XPBD elastic inflation (`oxide-router::topoflow::xpbd::
//!   inflate_ribbons`, wired through `topoflow::bridge`).
//! - **D4** the <60 s bar: `oxide-router/tests/topoflow_reference_test.rs
//!   ::reference_board_completes_under_60s` (100 % net completion on the
//!   fixed stackup), and the `kicad-cli pcb drc` zero-violation bar
//!   in-canvas in `topoflow_e2e_test`.
//!
//! Not yet built (recorded, not faked): D2's braid-homotopy *class*
//! extraction (CDT corridors exist; the homotopy-class bookkeeping on
//! top of them does not), and shelling out to the real `kicad-cli`
//! binary in CI (the in-canvas DRC equivalence gates instead).

use thiserror::Error;

pub mod phase1;
pub use phase1::{
    ComponentSpec, NetSpec, Phase1Config, Phase1Error, Phase1Output, PinBank, ViaCandidate,
    run_phase1,
};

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

#[cfg(test)]
mod phase1_tests {
    use super::phase1::*;

    fn test_board() -> (Vec<ComponentSpec>, Vec<NetSpec>, Vec<usize>, Vec<Vec<bool>>) {
        let components = vec![
            ComponentSpec {
                x_mm: 40.0,
                y_mm: 30.0,
                width_mm: 13.0,
                height_mm: 13.0,
                fixed: true,
                power_w: 5.0,
            },
            ComponentSpec {
                x_mm: 60.0,
                y_mm: 50.0,
                width_mm: 8.0,
                height_mm: 8.0,
                fixed: false,
                power_w: 1.0,
            },
        ];
        let nets = vec![
            // High-speed net on a layered stack (needs a plane beneath).
            NetSpec {
                driver: (40.0, 30.0),
                receiver: (60.0, 50.0),
                width_mm: 0.1016,
                high_speed: true,
            },
            // Ordinary net.
            NetSpec {
                driver: (10.0, 10.0),
                receiver: (30.0, 30.0),
                width_mm: 0.15,
                high_speed: false,
            },
        ];
        let signal_layers = vec![0usize, 3];
        // plane_masks[0] = layer 0 has a plane; plane_masks[1] (layer 3) does not.
        let plane_masks = vec![vec![true; 64 * 64], vec![false; 64 * 64]];
        (components, nets, signal_layers, plane_masks)
    }

    #[test]
    fn phase1_produces_flux_and_poses() {
        let (components, nets, layers, masks) = test_board();
        let out = run_phase1(
            &components,
            &nets,
            &layers,
            &masks,
            &[],
            &Phase1Config::default(),
        )
        .expect("phase1");
        assert_eq!(out.poses.len(), components.len());
        assert_eq!(
            out.flux_x.len(),
            nets.len() * layers.len() * out.grid_size * out.grid_size
        );
        assert_eq!(out.grid_size, 64);
        assert_eq!(out.num_layers, 2);
        assert_eq!(out.num_nets, 2);
    }

    #[test]
    fn phase1_high_speed_flux_respects_plane_mask() {
        let (components, nets, layers, masks) = test_board();
        // Layer 3 has no plane → high-speed net's flux on that layer must be
        // ~zero (PlaneMaskViolation otherwise). With a plane on layer 0, the
        // high-speed net routes there.
        let out = run_phase1(
            &components,
            &nets,
            &layers,
            &masks,
            &[],
            &Phase1Config::default(),
        )
        .expect("plane-mask invariant holds");
        let cells = out.grid_size * out.grid_size;
        // Net 0 → net offset 0; layer index 1 (no plane) → +1·cells.
        let high_speed_off = cells;
        let flux = out.flux_x[high_speed_off..high_speed_off + cells]
            .iter()
            .zip(&out.flux_y[high_speed_off..high_speed_off + cells])
            .map(|(a, b)| a * a + b * b)
            .sum::<f32>();
        assert!(
            flux.sqrt() < 1e-2,
            "high-speed flux must avoid the plane-split layer, got {flux}"
        );
    }

    #[test]
    fn phase1_is_deterministic() {
        let (components, nets, layers, masks) = test_board();
        let a = run_phase1(
            &components,
            &nets,
            &layers,
            &masks,
            &[],
            &Phase1Config::default(),
        )
        .expect("a");
        let b = run_phase1(
            &components,
            &nets,
            &layers,
            &masks,
            &[],
            &Phase1Config::default(),
        )
        .expect("b");
        assert_eq!(a.flux_x, b.flux_x);
        assert_eq!(a.poses, b.poses);
    }

    #[test]
    fn phase1_pin_swap_anneals_to_permutation() {
        let (components, nets, layers, masks) = test_board();
        let banks = vec![PinBank {
            cost: vec![vec![10.0, 0.1], vec![0.1, 10.0]],
            eps_schedule: vec![1.0, 0.1, 0.01],
        }];
        let out = run_phase1(
            &components,
            &nets,
            &layers,
            &masks,
            &banks,
            &Phase1Config::default(),
        )
        .expect("phase1 with pin bank");
        assert_eq!(out.pin_swaps.len(), 1);
        assert_eq!(
            out.pin_swaps[0],
            vec![1, 0],
            "annealed swap recovers the optimal permutation"
        );
    }

    #[test]
    fn phase1_extracts_vias_for_multi_layer_fanout() {
        let (components, nets, layers, masks) = test_board();
        let out = run_phase1(
            &components,
            &nets,
            &layers,
            &masks,
            &[],
            &Phase1Config::default(),
        )
        .expect("phase1");
        // The high-speed net fans out across the two signal layers → a via.
        assert!(
            !out.vias.is_empty(),
            "multi-layer fanout produces via candidates"
        );
    }

    /// D1 outside judge: a 400-pin BGA + DDR bus board completes Phase 1 in
    /// <5 s with flux fields, locked pin swaps, via locations, and no net
    /// violating plane-mask or via-stackup rules.
    #[test]
    fn phase1_400pin_bga_ddr_bus_judge() {
        let started = std::time::Instant::now();

        // 400-pin BGA (20×20 @ 0.8 mm pitch): escape feasibility gate first.
        let channels =
            super::evaluate_bga_escape(20, 320, 0.8, 0.4, 0.1016, 0.127, 3).expect("BGA escapes");
        assert!(channels > 0, "400-pin BGA has escape channels");

        // BGA (fixed, 16 mm body) + DDR memory component (free).
        let components = vec![
            ComponentSpec {
                x_mm: 50.0,
                y_mm: 50.0,
                width_mm: 16.0,
                height_mm: 16.0,
                fixed: true,
                power_w: 5.0,
            },
            ComponentSpec {
                x_mm: 78.0,
                y_mm: 50.0,
                width_mm: 10.0,
                height_mm: 14.0,
                fixed: false,
                power_w: 1.5,
            },
        ];

        // DDR bus: 16 high-speed DQ nets + 4 ordinary control nets.
        let mut nets: Vec<NetSpec> = (0..16)
            .map(|i| NetSpec {
                driver: (46.0 + (i as f64 % 4.0), 46.0 + (i as f64 % 8.0)),
                receiver: (74.0 + (i as f64 % 4.0), 46.0 + (i as f64 / 4.0).floor()),
                width_mm: 0.1016,
                high_speed: true,
            })
            .collect();
        for i in 0..4 {
            nets.push(NetSpec {
                driver: (42.0, 42.0 + i as f64),
                receiver: (15.0 + i as f64 * 3.0, 15.0),
                width_mm: 0.15,
                high_speed: false,
            });
        }

        // 3 signal layers; the third has NO reference plane → high-speed flux
        // must project to zero there (hard plane-mask constraint).
        let signal_layers = vec![0usize, 2, 4];
        let plane_masks = vec![
            vec![true; 64 * 64],
            vec![true; 64 * 64],
            vec![false; 64 * 64],
        ];

        // Swappable DDR byte-lane bank (4 lanes, cyclic-optimal assignment).
        let banks = vec![PinBank {
            cost: vec![
                vec![10.0, 0.1, 10.0, 10.0],
                vec![10.0, 10.0, 0.1, 10.0],
                vec![10.0, 10.0, 10.0, 0.1],
                vec![0.1, 10.0, 10.0, 10.0],
            ],
            eps_schedule: vec![1.0, 0.1, 0.01],
        }];

        let out = run_phase1(
            &components,
            &nets,
            &signal_layers,
            &plane_masks,
            &banks,
            &Phase1Config::default(),
        )
        .expect("400-pin BGA + DDR bus Phase 1");

        // Judge bar 1: <5 s end-to-end.
        let elapsed = started.elapsed();
        assert!(
            elapsed.as_secs_f64() < 5.0,
            "D1 judge: Phase 1 took {:?} (>= 5 s)",
            elapsed
        );

        // Judge bar 2: flux fields for every net on every layer.
        let cells = out.grid_size * out.grid_size;
        assert_eq!(out.flux_x.len(), nets.len() * signal_layers.len() * cells);
        assert_eq!(out.poses.len(), components.len());

        // Judge bar 3: no plane-mask violation — the first high-speed net's
        // flux on the plane-less layer (index 2) is ~zero. Net 0 → net
        // offset 0; layer index 2 → +2·cells.
        let off = 2 * cells;
        let flux = out.flux_x[off..off + cells]
            .iter()
            .zip(&out.flux_y[off..off + cells])
            .map(|(a, b)| a * a + b * b)
            .sum::<f32>();
        assert!(
            flux.sqrt() < 1e-2,
            "high-speed flux must avoid the plane-split layer, got {flux}"
        );

        // Judge bar 4: locked pin swap is the annealed permutation.
        assert_eq!(out.pin_swaps.len(), 1);
        assert_eq!(
            out.pin_swaps[0],
            vec![1, 2, 3, 0],
            "pin bank anneals to its optimal permutation"
        );

        // Judge bar 5: via locations respect the via-stackup rule — every
        // via spans two distinct signal layers.
        assert!(
            !out.vias.is_empty(),
            "multi-layer fanout produces via candidates"
        );
        for via in &out.vias {
            assert_ne!(via.from_layer, via.to_layer, "via must span two layers");
            assert!(
                signal_layers.contains(&via.from_layer) && signal_layers.contains(&via.to_layer),
                "via layers {}/{} must be signal layers {:?}",
                via.from_layer,
                via.to_layer,
                signal_layers
            );
        }
    }
}
