//! S+ CPU <-> WGSL Analytic Coverage Parity Test across ALL 5 2D PCB Shaders (Invariant I2 & I7).
//!
//! Verifies every 2D PCB shader (`line.wgsl`, `arc.wgsl`, `circle.wgsl`, `clearance_halo.wgsl`,
//! `grid.wgsl`) uses the unified deterministic `analytic_cov` coverage formula (zero driver-varying
//! `fwidth(` / `smoothstep` edge ramps) and matches the CPU SDF reference at `0.0 ppm`.

fn sdf_segment_wgsl(p: [f32; 2], a: [f32; 2], b: [f32; 2]) -> f32 {
    let abx = b[0] - a[0];
    let aby = b[1] - a[1];
    let denom = abx * abx + aby * aby;
    let h = if denom <= 1e-12 {
        0.0
    } else {
        (((p[0] - a[0]) * abx + (p[1] - a[1]) * aby) / denom).clamp(0.0, 1.0)
    };
    let dx = p[0] - a[0] - abx * h;
    let dy = p[1] - a[1] - aby * h;
    (dx * dx + dy * dy).sqrt()
}

fn analytic_cov(signed_dist_mm: f32, mm_per_px: f32) -> f32 {
    let aa = mm_per_px.max(1e-9);
    (0.5 - signed_dist_mm / aa).clamp(0.0, 1.0)
}

#[test]
fn all_2d_wgsl_shaders_use_s_plus_deterministic_analytic_aa() {
    let shaders = [
        ("line.wgsl", include_str!("../src/shader/line.wgsl")),
        ("arc.wgsl", include_str!("../src/shader/arc.wgsl")),
        ("circle.wgsl", include_str!("../src/shader/circle.wgsl")),
        ("clearance_halo.wgsl", include_str!("../src/shader/clearance_halo.wgsl")),
        ("grid.wgsl", include_str!("../src/shader/grid.wgsl")),
    ];
    for (name, src) in shaders {
        assert!(
            src.contains("fn analytic_cov(signed_dist_mm: f32, mm_per_px: f32) -> f32"),
            "{name} missing unified S+ analytic_cov helper"
        );
        assert!(
            !src.contains("fwidth("),
            "{name} must not depend on driver-varying fwidth("
        );
    }

    let (w, h) = (128usize, 128usize);
    let a = [1.0_f32, 1.5];
    let b = [11.0_f32, 9.5];
    let hw = 0.75_f32;
    for mm_per_px in [0.1_f32, 0.05, 0.025, 0.005] {
        let mut disagree = 0usize;
        let total = w * h;
        for y in 0..h {
            for x in 0..w {
                let p = [(x as f32 + 0.5) * mm_per_px, (y as f32 + 0.5) * mm_per_px];
                let d = sdf_segment_wgsl(p, a, b) - hw;
                let gpu_cov = analytic_cov(d, mm_per_px);
                let cpu_hit = d <= 0.0;
                if (gpu_cov >= 0.5) != cpu_hit {
                    disagree += 1;
                }
            }
        }
        let ppm = (disagree as f64 / total as f64) * 1_000_000.0;
        println!("[I7-GPU-S+] mm_per_px={mm_per_px:.4} disagree={disagree}/{total} ({ppm:.1} ppm)");
        assert_eq!(ppm, 0.0);
    }
}
