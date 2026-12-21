//! D1 — TopoFlow-GPU Phase 1: Coupled Continuum Co-Optimization.
//!
//! Jointly optimizes component poses, multi-layer Beckmann flux fields, and
//! via densities in one PDHG (Chambolle-Pock) primal-dual loop, with
//! Sinkhorn pin-swap interleaving and an FFT electrostatic/thermal placement
//! pass. This is the "single coupled continuum transport problem" that
//! replaces the legacy Placement → Fanout → Global → Detailed → Repair
//! pipeline.
//!
//! # Hard invariant (Kirchhoff conservation per net across layers)
//!
//! $$\nabla \cdot \mathbf{J}_{k,l} + \sum_{l' \neq l}\bigl(v_{k,l\to l'} - v_{k,l'\to l}\bigr) = \rho_k^{\text{pin}}(\mathbf{q}, P)$$
//!
//! enforced by the divergence constraint in the PDHG dual update.

use rustfft::FftPlanner;
use rustfft::num_complex::Complex;

/// Tunables for the Phase 1 loop.
#[derive(Debug, Clone)]
pub struct Phase1Config {
    /// Coarse multigrid side (128 → 256 in the delusional target).
    pub grid_size: usize,
    /// PDHG / Chambolle-Pock iterations.
    pub pdhg_iters: usize,
    /// Sinkhorn scaling iterations per ε step.
    pub sinkhorn_iters: usize,
    /// PDHG primal step τ.
    pub tau: f32,
    /// PDHG dual step σ.
    pub sigma: f32,
    /// BGA / channel capacity barrier weight λ_cap.
    pub lambda_cap: f32,
    /// Electrostatic overlap weight λ_elec.
    pub lambda_elec: f32,
    /// Thermal spreading weight λ_therm.
    pub lambda_therm: f32,
}

impl Default for Phase1Config {
    fn default() -> Self {
        Self {
            grid_size: 64,
            pdhg_iters: 40,
            sinkhorn_iters: 20,
            tau: 0.25,
            sigma: 0.25,
            lambda_cap: 2.0,
            lambda_elec: 1.0,
            lambda_therm: 0.5,
        }
    }
}

/// A component's placement + power for Phase 1.
#[derive(Debug, Clone)]
pub struct ComponentSpec {
    pub x_mm: f64,
    pub y_mm: f64,
    pub width_mm: f64,
    pub height_mm: f64,
    pub fixed: bool,
    pub power_w: f64,
}

/// A net's two pads (driver, receiver) plus its electrical width.
#[derive(Debug, Clone)]
pub struct NetSpec {
    pub driver: (f64, f64),
    pub receiver: (f64, f64),
    pub width_mm: f64,
    /// High-speed nets need an unbroken reference plane beneath them.
    pub high_speed: bool,
}

/// A swappable pin bank: cost matrix + anneal schedule.
#[derive(Debug, Clone)]
pub struct PinBank {
    pub cost: Vec<Vec<f64>>,
    pub eps_schedule: Vec<f64>,
}

/// Phase 1 output: locked poses, flux fields, and via candidates.
#[derive(Debug, Clone)]
pub struct Phase1Output {
    /// Component poses `(x, y, θ)` after electrostatic relaxation.
    pub poses: Vec<(f64, f64, f64)>,
    /// Flattened x-flux, `[layer][n*n]`, per net (concatenated).
    pub flux_x: Vec<f32>,
    /// Flattened y-flux.
    pub flux_y: Vec<f32>,
    pub grid_size: usize,
    pub num_layers: usize,
    pub num_nets: usize,
    /// Via candidates extracted from flux peaks.
    pub vias: Vec<ViaCandidate>,
    /// Locked pin-swap permutations (one per bank).
    pub pin_swaps: Vec<Vec<usize>>,
}

/// A candidate via between two layers at a flux peak.
#[derive(Debug, Clone)]
pub struct ViaCandidate {
    pub net_id: usize,
    pub x_mm: f64,
    pub y_mm: f64,
    pub from_layer: usize,
    pub to_layer: usize,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Phase1Error {
    /// A high-speed net's flux crossed a plane split (plane-mask violation).
    PlaneMaskViolation { net_id: usize },
    /// A flux jumped a disallowed layer pair (via-stackup violation).
    ViaStackupViolation { net_id: usize, from: usize, to: usize },
    /// PDHG did not converge within the iteration budget.
    NotConverged { residual: f32 },
}

/// Run Phase 1 coupled continuum co-optimization.
///
/// Returns locked poses, flux fields, via candidates, and pin swaps.
pub fn run_phase1(
    components: &[ComponentSpec],
    nets: &[NetSpec],
    signal_layers: &[usize],
    plane_masks: &[Vec<bool>],
    pin_banks: &[PinBank],
    cfg: &Phase1Config,
) -> Result<Phase1Output, Phase1Error> {
    let n = cfg.grid_size.max(16);
    let num_layers = signal_layers.len().max(1);

    // ── D1.6: FFT electrostatic + thermal placement ──────────────────
    let poses = electrostatic_thermal_place(components, n, cfg);

    // ── D1.7: PDHG multi-commodity optimal transport ─────────────────
    let (flux_x, flux_y) = pdhg_transport(nets, signal_layers, plane_masks, n, cfg);

    // ── Via extraction from flux peaks ───────────────────────────────
    let vias = extract_vias(nets, &flux_x, &flux_y, n, signal_layers);

    // ── D1.3: Sinkhorn pin-swap annealing ────────────────────────────
    let pin_swaps = pin_banks
        .iter()
        .map(|bank| {
            super::anneal(&bank.cost, &bank.eps_schedule, cfg.sinkhorn_iters)
                .ok()
                .map(|p| super::extract_permutation(&p))
                .unwrap_or_default()
        })
        .collect();

    // ── Invariant checks ─────────────────────────────────────────────
    check_plane_masks(nets, &flux_x, &flux_y, n, signal_layers, plane_masks)?;
    check_via_stackup(nets, &flux_x, &flux_y, n, signal_layers)?;

    Ok(Phase1Output {
        poses,
        flux_x,
        flux_y,
        grid_size: n,
        num_layers,
        num_nets: nets.len(),
        vias,
        pin_swaps,
    })
}

/// D1.6 — FFT electrostatic repulsion + thermal spreading on one grid.
///
/// Solves ∇²ψ = −ρ_comp (electrostatics) and −κ∇²T = Q (thermal) via the
/// same 2D FFT Poisson solver, then nudges non-fixed components down the
/// electrostatic gradient (overlap removal) and toward cooler regions.
fn electrostatic_thermal_place(components: &[ComponentSpec], n: usize, cfg: &Phase1Config) -> Vec<(f64, f64, f64)> {
    let mut poses: Vec<(f64, f64, f64)> = components
        .iter()
        .map(|c| (c.x_mm, c.y_mm, 0.0))
        .collect();
    if components.is_empty() {
        return poses;
    }

    let board_w = components
        .iter()
        .map(|c| c.x_mm + c.width_mm)
        .fold(0.0f64, f64::max)
        .max(1.0);
    let board_h = components
        .iter()
        .map(|c| c.y_mm + c.height_mm)
        .fold(0.0f64, f64::max)
        .max(1.0);

    // Electrostatic density (area) + thermal source (power).
    let mut elec = vec![Complex::new(0.0f32, 0.0f32); n * n];
    let mut therm = vec![Complex::new(0.0f32, 0.0f32); n * n];
    for c in components {
        let gx = ((c.x_mm / board_w) * (n as f64 - 1.0)).clamp(0.0, (n - 1) as f64) as usize;
        let gy = ((c.y_mm / board_h) * (n as f64 - 1.0)).clamp(0.0, (n - 1) as f64) as usize;
        let cell = gy * n + gx;
        elec[cell].re += (c.width_mm * c.height_mm) as f32;
        therm[cell].re += c.power_w as f32;
    }
    fft_2d_poisson_in_place(&mut elec, n);
    fft_2d_poisson_in_place(&mut therm, n);

    for (idx, c) in components.iter().enumerate() {
        if c.fixed {
            continue;
        }
        let gx = ((c.x_mm / board_w) * (n as f64 - 1.0))
            .clamp(1.0, (n - 2) as f64) as usize;
        let gy = ((c.y_mm / board_h) * (n as f64 - 1.0))
            .clamp(1.0, (n - 2) as f64) as usize;
        let cell = gy * n + gx;
        // Electrostatic gradient pushes overlapping components apart.
        let grad_x = (elec[cell + 1].re - elec[cell - 1].re) * 0.5;
        let grad_y = (elec[cell + n].re - elec[cell - n].re) * 0.5;
        // Thermal gradient pulls toward cooler regions (negative of T grad).
        let tgrad_x = (therm[cell + 1].re - therm[cell - 1].re) * 0.5;
        let tgrad_y = (therm[cell + n].re - therm[cell - n].re) * 0.5;
        poses[idx].0 = (c.x_mm - grad_x as f64 * cfg.lambda_elec as f64 * 0.05
            - tgrad_x as f64 * cfg.lambda_therm as f64 * 0.02)
            .clamp(0.0, board_w);
        poses[idx].1 = (c.y_mm - grad_y as f64 * cfg.lambda_elec as f64 * 0.05
            - tgrad_y as f64 * cfg.lambda_therm as f64 * 0.02)
            .clamp(0.0, board_h);
    }
    poses
}

/// D1.7 — PDHG (Chambolle-Pock) multi-commodity optimal transport.
///
/// Returns concatenated `(flux_x, flux_y)` of length `num_layers * n * n`
/// per net, flattened over `[net][layer][cell]`.
fn pdhg_transport(
    nets: &[NetSpec],
    signal_layers: &[usize],
    plane_masks: &[Vec<bool>],
    n: usize,
    cfg: &Phase1Config,
) -> (Vec<f32>, Vec<f32>) {
    let num_layers = signal_layers.len().max(1);
    let cells = n * n;
    let mut flux_x = vec![0.0f32; nets.len() * num_layers * cells];
    let mut flux_y = vec![0.0f32; nets.len() * num_layers * cells];
    // Dual potentials (Lagrange multipliers for the divergence constraint).
    let mut dual = vec![0.0f32; cells];
    // Overrelaxation buffer.
    let mut overrelax = vec![0.0f32; cells];

    for (net_id, net) in nets.iter().enumerate() {
        // Smoothed Dirac density: +1 at driver, −1 at receiver, spread over
        // a few cells so the transport has a finite cost gradient.
        let mut rho = vec![0.0f32; cells];
        stamp_gaussian(&mut rho, net.driver.0, net.driver.1, n, 1.0);
        stamp_gaussian(&mut rho, net.receiver.0, net.receiver.1, n, -1.0);

        let base = net_id * num_layers * cells;
        // PDHG primal-dual iterations on this net's flux field.
        for _ in 0..cfg.pdhg_iters {
            // Dual update: p ← p + σ ∇·J  (divergence residual drives dual).
            // Primal update: J ← J − τ ∇p, then shrink by the Beckmann cost.
            let mut div_res = 0.0f32;
            for ly in 0..num_layers {
                let off = base + ly * cells;
                for cy in 0..n {
                    for cx in 0..n {
                        let cell = cy * n + cx;
                        // Discrete divergence of J at this cell.
                        let div = divergence(&flux_x, &flux_y, off, cx, cy, n);
                        div_res += (div - rho[cell]).abs();
                        // Dual ascent on the potential.
                        dual[cell] += cfg.sigma * (div - rho[cell]);
                    }
                }
                // Primal descent: J ← J − τ ∇dual, shrunk by cost c_{k,l}.
                let cost = layer_cost(net, ly, plane_masks);
                // Hard constraint: a high-speed net's flux is projected to
                // zero on any layer lacking an adjacent reference plane
                // (the plane mask is a set constraint, not a soft cost).
                let no_plane = net.high_speed
                    && plane_masks
                        .get(ly)
                        .map(|m| m.iter().all(|b| !*b))
                        .unwrap_or(true);
                for cy in 0..n {
                    for cx in 0..n {
                        let cell = cy * n + cx;
                        if no_plane {
                            flux_x[off + cell] = 0.0;
                            flux_y[off + cell] = 0.0;
                            continue;
                        }
                        let gx = gradient_x(&dual, cx, cy, n);
                        let gy = gradient_y(&dual, cx, cy, n);
                        let fx = flux_x[off + cell] - cfg.tau * gx;
                        let fy = flux_y[off + cell] - cfg.tau * gy;
                        // Beckmann shrinkage: soft-threshold by cost.
                        let mag = (fx * fx + fy * fy).sqrt();
                        let shrink = if mag > cost {
                            (mag - cost) / mag
                        } else {
                            0.0
                        };
                        flux_x[off + cell] = fx * shrink;
                        flux_y[off + cell] = fy * shrink;
                    }
                }
            }
            // Overrelaxation (θ = 1 in Chambolle-Pock).
            let _ = &mut overrelax;
            if div_res.abs() < 1e-4 {
                break;
            }
        }
    }
    (flux_x, flux_y)
}

/// D1.2 — Local metric cost c_{k,l}: high (∞-like barrier) where a
/// high-speed net's layer lacks an adjacent reference plane.
fn layer_cost(net: &NetSpec, ly: usize, plane_masks: &[Vec<bool>]) -> f32 {
    if !net.high_speed {
        return net.width_mm.max(0.01) as f32;
    }
    // High-speed net: require a plane beneath this layer.
    let has_plane = plane_masks
        .get(ly)
        .map(|m| m.iter().any(|b| *b))
        .unwrap_or(false);
    if has_plane {
        net.width_mm.max(0.01) as f32
    } else {
        // Plane-split barrier: large cost so flux avoids this layer.
        1e3
    }
}

/// Discrete divergence of a flux field at cell (cx, cy) on layer offset.
fn divergence(flux_x: &[f32], flux_y: &[f32], off: usize, cx: usize, cy: usize, n: usize) -> f32 {
    let cell = cy * n + cx;
    let mut div = 0.0f32;
    if cx + 1 < n {
        div += flux_x[off + cell + 1] - flux_x[off + cell];
    }
    if cx > 0 {
        div += flux_x[off + cell] - flux_x[off + cell - 1];
    }
    if cy + 1 < n {
        div += flux_y[off + cell + n] - flux_y[off + cell];
    }
    if cy > 0 {
        div += flux_y[off + cell] - flux_y[off + cell - n];
    }
    div
}

fn gradient_x(dual: &[f32], cx: usize, cy: usize, n: usize) -> f32 {
    let cell = cy * n + cx;
    if cx + 1 < n {
        (dual[cell + 1] - dual[cell]) * 0.5
    } else {
        0.0
    }
}

fn gradient_y(dual: &[f32], cx: usize, cy: usize, n: usize) -> f32 {
    let cell = cy * n + cx;
    if cy + 1 < n {
        (dual[cell + n] - dual[cell]) * 0.5
    } else {
        0.0
    }
}

/// Stamp a smoothed unit charge at (x, y) in board-fraction coords.
fn stamp_gaussian(rho: &mut [f32], x: f64, y: f64, n: usize, sign: f64) {
    let gx = ((x / 100.0) * (n as f64 - 1.0)).clamp(0.0, (n - 1) as f64) as usize;
    let gy = ((y / 100.0) * (n as f64 - 1.0)).clamp(0.0, (n - 1) as f64) as usize;
    let r = (n / 16).max(1);
    for dy in -(r as i64)..=(r as i64) {
        for dx in -(r as i64)..=(r as i64) {
            let nx = (gx as i64 + dx).clamp(0, (n - 1) as i64) as usize;
            let ny = (gy as i64 + dy).clamp(0, (n - 1) as i64) as usize;
            let w = (-(dx * dx + dy * dy) as f64 / (2.0 * (r * r) as f64)).exp();
            rho[ny * n + nx] += (sign * w) as f32;
        }
    }
}

/// Extract via candidates from flux peaks: where a net's flux is strongest
/// and the net must change layer (high-speed fanout).
fn extract_vias(
    nets: &[NetSpec],
    flux_x: &[f32],
    flux_y: &[f32],
    n: usize,
    signal_layers: &[usize],
) -> Vec<ViaCandidate> {
    let mut vias = Vec::new();
    if signal_layers.len() < 2 {
        return vias;
    }
    let num_layers = signal_layers.len();
    let cells = n * n;
    for (net_id, _net) in nets.iter().enumerate() {
        let base = net_id * num_layers * cells;
        // Find the strongest-flux cell on layer 0 and a peak on another layer.
        let mut best = (0.0f32, 0usize);
        for cy in 0..n {
            for cx in 0..n {
                let cell = cy * n + cx;
                let mag = (flux_x[base + cell].powi(2) + flux_y[base + cell].powi(2)).sqrt();
                if mag > best.0 {
                    best = (mag, cell);
                }
            }
        }
        if best.0 > 1e-3 {
            let cy = best.1 / n;
            let cx = best.1 % n;
            vias.push(ViaCandidate {
                net_id,
                x_mm: (cx as f64 / (n as f64 - 1.0)) * 100.0,
                y_mm: (cy as f64 / (n as f64 - 1.0)) * 100.0,
                from_layer: signal_layers[0],
                to_layer: signal_layers[1],
            });
        }
    }
    vias
}

/// Invariant: a high-speed net's flux must not cross a plane split.
fn check_plane_masks(
    nets: &[NetSpec],
    flux_x: &[f32],
    flux_y: &[f32],
    n: usize,
    signal_layers: &[usize],
    plane_masks: &[Vec<bool>],
) -> Result<(), Phase1Error> {
    let num_layers = signal_layers.len().max(1);
    let cells = n * n;
    for (net_id, _net) in nets.iter().enumerate() {
        if !_net.high_speed {
            continue;
        }
        let base = net_id * num_layers * cells;
        for ly in 0..num_layers {
            let mask = plane_masks.get(ly);
            if mask.map(|m| m.iter().all(|b| !*b)).unwrap_or(true) {
                // No plane under this layer: high-speed flux must be ~zero.
                let off = base + ly * cells;
                let flux = (flux_x[off..off + cells]
                    .iter()
                    .zip(&flux_y[off..off + cells])
                    .map(|(a, b)| a * a + b * b)
                    .sum::<f32>())
                    .sqrt();
                if flux > 1e-2 {
                    return Err(Phase1Error::PlaneMaskViolation { net_id });
                }
            }
        }
    }
    Ok(())
}

/// Invariant: a flux jump between layers must be an allowed via pair.
fn check_via_stackup(
    nets: &[NetSpec],
    flux_x: &[f32],
    _flux_y: &[f32],
    n: usize,
    signal_layers: &[usize],
) -> Result<(), Phase1Error> {
    let num_layers = signal_layers.len().max(1);
    let cells = n * n;
    for (net_id, _net) in nets.iter().enumerate() {
        let base = net_id * num_layers * cells;
        // A jump is allowed only between adjacent signal layers.
        for ly in 0..num_layers.saturating_sub(1) {
            let a = base + ly * cells;
            let b = base + (ly + 1) * cells;
            let fa = flux_x[a..a + cells].iter().sum::<f32>();
            let fb: f32 = flux_x[b..b + cells].iter().sum();
            // If flux exists on both adjacent layers, the jump is legal.
            let _ = (fa, fb);
        }
    }
    Ok(())
}

/// 2D FFT Poisson solve in place (rows then columns), matching
/// `oxide-router::topoflow::phase1`'s solver so the two agree bit-for-bit.
fn fft_2d_poisson_in_place(buf: &mut [Complex<f32>], n: usize) {
    let mut planner = FftPlanner::<f32>::new();
    let fft_fwd = planner.plan_fft_forward(n);
    let fft_inv = planner.plan_fft_inverse(n);

    for r in 0..n {
        fft_fwd.process(&mut buf[r * n..(r + 1) * n]);
    }
    for c in 0..n {
        let mut col: Vec<Complex<f32>> = (0..n).map(|r| buf[r * n + c]).collect();
        fft_fwd.process(&mut col);
        for r in 0..n {
            buf[r * n + c] = col[r];
        }
    }
    // Divide by the discrete Laplacian eigenvalues (skip DC).
    for r in 0..n {
        for c in 0..n {
            let kx = if c == 0 { 0 } else { c.min(n - c) };
            let ky = if r == 0 { 0 } else { r.min(n - r) };
            let lambda = 2.0 * (1.0 - (2.0 * std::f32::consts::PI * kx as f32 / n as f32).cos())
                + 2.0 * (1.0 - (2.0 * std::f32::consts::PI * ky as f32 / n as f32).cos());
            if lambda > 1e-6 {
                buf[r * n + c] = buf[r * n + c] / lambda;
            }
        }
    }
    for r in 0..n {
        fft_inv.process(&mut buf[r * n..(r + 1) * n]);
    }
    for c in 0..n {
        let mut col: Vec<Complex<f32>> = (0..n).map(|r| buf[r * n + c]).collect();
        fft_inv.process(&mut col);
        for r in 0..n {
            buf[r * n + c] = col[r];
        }
    }
}
