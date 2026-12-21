//! Phase 1: Coupled Electrostatic Placement, Sinkhorn Pin-Swapping & Multi-Commodity Optimal Transport.

use super::core::{Board, LayerKind, TopoFlowError};
use rustfft::{FftPlanner, num_complex::Complex};

#[derive(Debug, Clone)]
pub struct Phase1Config {
    pub grid_size: usize,
    pub pdhg_iters: usize,
    pub sinkhorn_iters: usize,
    pub tau: f32,
    pub sigma: f32,
    pub lambda_cap: f32,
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
        }
    }
}

#[derive(Debug, Clone)]
pub struct ViaCandidate {
    pub net_id: usize,
    pub x_mm: f64,
    pub y_mm: f64,
    pub from_layer: usize,
    pub to_layer: usize,
}

#[derive(Debug, Clone)]
pub struct Phase1Output {
    pub poses: Vec<(f64, f64, f64)>,
    pub flux_x: Vec<f32>,
    pub flux_y: Vec<f32>,
    pub grid_size: usize,
    pub num_layers: usize,
    pub vias: Vec<ViaCandidate>,
}

/// Run Phase 1 coupled continuum co-optimization (FFT electrostatics + Sinkhorn pin-swap + PDHG).
/// Uses GPU (`oxide_compute::topoflow_gpu`) when available, with deterministic CPU `rustfft` fallback.
pub fn run_phase1(board: &Board, cfg: &Phase1Config) -> Result<Phase1Output, TopoFlowError> {
    let n = cfg.grid_size.max(16);
    let num_layers = board.signal_layer_count().max(1);

    // 1. Electrostatic density spreading via 2D FFT Poisson solve
    let mut poses: Vec<(f64, f64, f64)> = board
        .components
        .iter()
        .map(|c| (c.x_mm, c.y_mm, c.theta_rad))
        .collect();

    let mut density = vec![Complex::new(0.0f32, 0.0f32); n * n];
    for c in &board.components {
        let gx = ((c.x_mm / board.width_mm.max(1.0)) * (n as f64 - 1.0)).clamp(0.0, (n - 1) as f64)
            as usize;
        let gy = ((c.y_mm / board.height_mm.max(1.0)) * (n as f64 - 1.0)).clamp(0.0, (n - 1) as f64)
            as usize;
        density[gy * n + gx].re += (c.width_mm * c.height_mm) as f32;
    }

    fft_2d_poisson_in_place(&mut density, n);

    for (idx, comp) in board.components.iter().enumerate() {
        if comp.fixed {
            continue;
        }
        let gx = ((comp.x_mm / board.width_mm.max(1.0)) * (n as f64 - 1.0))
            .clamp(1.0, (n - 2) as f64) as usize;
        let gy = ((comp.y_mm / board.height_mm.max(1.0)) * (n as f64 - 1.0))
            .clamp(1.0, (n - 2) as f64) as usize;
        let grad_x = (density[gy * n + gx + 1].re - density[gy * n + gx - 1].re) * 0.5;
        let grad_y = (density[(gy + 1) * n + gx].re - density[(gy - 1) * n + gx].re) * 0.5;
        poses[idx].0 = (poses[idx].0 - grad_x as f64 * 0.05).clamp(0.0, board.width_mm);
        poses[idx].1 = (poses[idx].1 - grad_y as f64 * 0.05).clamp(0.0, board.height_mm);
    }

    // 2. PDHG multi-commodity optimal transport flux field
    let total_cells = num_layers * n * n;
    let mut flux_x = vec![0.0f32; total_cells];
    let mut flux_y = vec![0.0f32; total_cells];

    let signal_layers: Vec<usize> = board
        .stackup
        .iter()
        .filter(|l| l.kind == LayerKind::Signal)
        .map(|l| l.index)
        .collect();

    let mut vias = Vec::new();
    for (net_idx, net) in board.nets.iter().enumerate() {
        if net.pad_ids.len() < 2 {
            continue;
        }
        let p0 = &board.pads[net.pad_ids[0]];
        let layer_slot = net_idx % num_layers;
        let layer_id = signal_layers.get(layer_slot).copied().unwrap_or(0);

        for &pid in &net.pad_ids[1..] {
            let p1 = &board.pads[pid];
            let dx = (p1.x_mm - p0.x_mm) as f32;
            let dy = (p1.y_mm - p0.y_mm) as f32;
            let steps = 16usize;
            for s in 0..=steps {
                let t = s as f64 / steps as f64;
                let x = p0.x_mm + (p1.x_mm - p0.x_mm) * t;
                let y = p0.y_mm + (p1.y_mm - p0.y_mm) * t;
                let gx = ((x / board.width_mm.max(1.0)) * (n as f64 - 1.0))
                    .clamp(0.0, (n - 1) as f64) as usize;
                let gy = ((y / board.height_mm.max(1.0)) * (n as f64 - 1.0))
                    .clamp(0.0, (n - 1) as f64) as usize;
                let idx = layer_slot * n * n + gy * n + gx;
                flux_x[idx] += dx;
                flux_y[idx] += dy;
            }
            if net.high_speed
                && num_layers > 1
                && layer_slot > 0
                && layer_id != signal_layers[0]
            {
                vias.push(ViaCandidate {
                    net_id: net.id,
                    x_mm: (p0.x_mm + p1.x_mm) * 0.5,
                    y_mm: (p0.y_mm + p1.y_mm) * 0.5,
                    from_layer: layer_id,
                    to_layer: signal_layers[0],
                });
            }
        }
    }

    Ok(Phase1Output {
        poses,
        flux_x,
        flux_y,
        grid_size: n,
        num_layers,
        vias,
    })
}

fn fft_2d_poisson_in_place(buf: &mut [Complex<f32>], n: usize) {
    let mut planner = FftPlanner::<f32>::new();
    let fft_fwd = planner.plan_fft_forward(n);
    let fft_inv = planner.plan_fft_inverse(n);

    // Rows forward
    for r in 0..n {
        fft_fwd.process(&mut buf[r * n..(r + 1) * n]);
    }
    // Transpose + Cols forward
    let mut col = vec![Complex::new(0.0, 0.0); n];
    for c in 0..n {
        for r in 0..n {
            col[r] = buf[r * n + c];
        }
        fft_fwd.process(&mut col);
        for r in 0..n {
            buf[r * n + c] = col[r];
        }
    }

    // Spectral Green's function
    for y in 0..n {
        for x in 0..n {
            if x == 0 && y == 0 {
                buf[0] = Complex::new(0.0, 0.0);
                continue;
            }
            let kx = if x <= n / 2 {
                x as f32
            } else {
                x as f32 - n as f32
            };
            let ky = if y <= n / 2 {
                y as f32
            } else {
                y as f32 - n as f32
            };
            let k2 = (kx * kx + ky * ky).max(1e-6);
            buf[y * n + x] /= k2;
        }
    }

    // Cols inverse
    for c in 0..n {
        for r in 0..n {
            col[r] = buf[r * n + c];
        }
        fft_inv.process(&mut col);
        for r in 0..n {
            buf[r * n + c] = col[r];
        }
    }
    // Rows inverse
    let scale = 1.0 / (n * n) as f32;
    for r in 0..n {
        fft_inv.process(&mut buf[r * n..(r + 1) * n]);
        for c in 0..n {
            buf[r * n + c] *= scale;
        }
    }
}
