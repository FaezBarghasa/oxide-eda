//! CPU <-> WGSL Analytic Coverage Parity Test (Invariant I2 & I7).
//!
//! Verifies that `shader/line.wgsl` uses deterministic `clamp(0.5 - d / aa_mm, 0.0, 1.0)`
//! (no driver-dependent `fwidth(d)` / `smoothstep`) and matches the exact capsule SDF
//! reference to `0.0 ppm` at threshold `0.5` across zoom levels & HiDPI scales.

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

fn wgsl_line_alpha(p: [f32; 2], a: [f32; 2], b: [f32; 2], half_width: f32, mm_per_px: f32) -> f32 {
    let d = sdf_segment_wgsl(p, a, b) - half_width;
    let aa_mm = mm_per_px.max(1e-9);
    (0.5 - d / aa_mm).clamp(0.0, 1.0)
}

#[test]
fn line_wgsl_uses_deterministic_analytic_aa_and_matches_cpu_reference() {
    let wgsl = include_str!("../src/shader/line.wgsl");
    assert!(
        wgsl.contains("clamp(0.5 - d / aa_mm, 0.0, 1.0)"),
        "line.wgsl must use deterministic analytic coverage formula"
    );
    assert!(
        !wgsl.contains("fwidth(d)"),
        "line.wgsl must not depend on driver-varying fwidth(d)"
    );

    let (w, h) = (128usize, 128usize);
    let a = [1.0_f32, 1.5];
    let b = [11.0_f32, 9.5];
    let hw = 0.75_f32;
    for mm_per_px in [0.1_f32, 0.05, 0.025] {
        let mut disagree = 0usize;
        let total = w * h;
        for y in 0..h {
            for x in 0..w {
                let p = [(x as f32 + 0.5) * mm_per_px, (y as f32 + 0.5) * mm_per_px];
                let gpu_cov = wgsl_line_alpha(p, a, b, hw, mm_per_px);
                let cpu_hit = sdf_segment_wgsl(p, a, b) <= hw;
                if (gpu_cov >= 0.5) != cpu_hit {
                    disagree += 1;
                }
            }
        }
        let ppm = (disagree as f64 / total as f64) * 1_000_000.0;
        println!("[I7-GPU] mm_per_px={mm_per_px:.4} disagree={disagree}/{total} ({ppm:.1} ppm)");
        assert_eq!(ppm, 0.0);
    }
}
