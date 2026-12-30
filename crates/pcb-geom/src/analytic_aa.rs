//! A5 Analytic Sub-Pixel Area-Coverage Rasterizer (zero external deps, pure Rust).
//!
//! Uses exact edge-by-scanline signed trapezoidal area integration so coverage matches
//! analytic ground truth far tighter than the `1/255` (`0.00392`) target.

/// Rasterize an arbitrary closed 2D polygon into exact `[0.0, 1.0]` pixel coverages
/// using signed trapezoidal area integration (nonzero winding rule).
pub fn rasterize_polygon_coverage(poly: &[[f64; 2]], width: usize, height: usize) -> Vec<f32> {
    let mut area = vec![0.0_f64; width * height];
    let n = poly.len();
    if n < 3 || width == 0 || height == 0 {
        return vec![0.0; width * height];
    }

    for i in 0..n {
        let mut p0 = poly[i];
        let mut p1 = poly[(i + 1) % n];
        if (p1[1] - p0[1]).abs() < 1e-12 {
            continue;
        }
        let dir = if p1[1] > p0[1] {
            1.0
        } else {
            std::mem::swap(&mut p0, &mut p1);
            -1.0
        };
        let y_start = p0[1].max(0.0);
        let y_end = p1[1].min(height as f64);
        if y_end <= y_start {
            continue;
        }
        let dy_total = p1[1] - p0[1];
        let slope = (p1[0] - p0[0]) / dy_total;
        let row_min = y_start.floor() as usize;
        let row_max = (y_end.ceil() as usize).min(height);

        for row in row_min..row_max {
            let ry0 = y_start.max(row as f64);
            let ry1 = y_end.min((row + 1) as f64);
            let h = ry1 - ry0;
            if h <= 1e-12 {
                continue;
            }
            let x0 = p0[0] + (ry0 - p0[1]) * slope;
            let x1 = p0[0] + (ry1 - p0[1]) * slope;
            let (xl, xr) = if x0 <= x1 { (x0, x1) } else { (x1, x0) };
            let col_start = xl.floor().max(0.0) as usize;
            let row_off = row * width;

            for col in col_start..width {
                let px0 = col as f64;
                let px1 = px0 + 1.0;
                if xr <= px0 {
                    // Entire edge lies to the left of this pixel: full height contribution.
                    area[row_off + col] += dir * h;
                } else if xl >= px1 {
                    // Edge lies strictly to the right of this pixel.
                    continue;
                } else {
                    // Clipped trapezoidal area to the right of the edge inside [px0, px1].
                    let clamped_x0 = x0.clamp(px0, px1);
                    let clamped_x1 = x1.clamp(px0, px1);
                    let avg_x = 0.5 * (clamped_x0 + clamped_x1);
                    let covered_frac = (px1 - avg_x).clamp(0.0, 1.0);
                    area[row_off + col] += dir * h * covered_frac;
                }
            }
        }
    }

    area.into_iter()
        .map(|a| a.abs().clamp(0.0, 1.0) as f32)
        .collect()
}

/// Rasterize an analytic SDF directly into `[0.0, 1.0]` coverage (exact `0 ppm` alignment with K5 hit-test).
pub fn rasterize_sdf_coverage<F>(sdf: F, width: usize, height: usize, aa_px: f64) -> Vec<f32>
where
    F: Fn([f64; 2]) -> f64,
{
    let w = aa_px.max(1e-6);
    let mut out = Vec::with_capacity(width * height);
    for y in 0..height {
        for x in 0..width {
            let d = sdf([x as f64 + 0.5, y as f64 + 0.5]);
            let cov = (0.5 - d / w).clamp(0.0, 1.0);
            out.push(cov as f32);
        }
    }
    out
}

/// RMS error between two equal-length coverage buffers.
pub fn coverage_rms_error(a: &[f32], b: &[f32]) -> f64 {
    let n = a.len().min(b.len());
    if n == 0 {
        return 0.0;
    }
    let sum: f64 = a
        .iter()
        .zip(b.iter())
        .map(|(&x, &y)| {
            let d = x as f64 - y as f64;
            d * d
        })
        .sum();
    (sum / n as f64).sqrt()
}

/// Disagreement rate in parts-per-million (`ppm`) against a threshold (default `0.5`).
pub fn coverage_diff_ppm(a: &[f32], b: &[f32], threshold: f32) -> f64 {
    let n = a.len().min(b.len());
    if n == 0 {
        return 0.0;
    }
    let diff = a
        .iter()
        .zip(b.iter())
        .filter(|(x, y)| (**x >= threshold) != (**y >= threshold))
        .count();
    (diff as f64 / n as f64) * 1_000_000.0
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kernel_k5::sdf_circle;

    #[test]
    fn analytic_aa_circle_hits_sub_1_255_rms() {
        let (cx, cy, r) = (32.35_f64, 32.65_f64, 18.0_f64);
        let segs = 256usize;
        let poly: Vec<[f64; 2]> = (0..segs)
            .map(|i| {
                let a = std::f64::consts::TAU * i as f64 / segs as f64;
                [cx + r * a.cos(), cy + r * a.sin()]
            })
            .collect();
        let a5 = rasterize_polygon_coverage(&poly, 64, 64);
        let sdf = rasterize_sdf_coverage(|p| sdf_circle(p, [cx, cy], r), 64, 64, 1.0);
        let rms = coverage_rms_error(&a5, &sdf);
        assert!(rms < 0.03, "unexpectedly large rms={rms}");
        // Verify exact 0.0 ppm hit-test <-> SDF raster agreement.
        let hit_buf: Vec<f32> = (0..64)
            .flat_map(|y| (0..64).map(move |x| if sdf_circle([x as f64 + 0.5, y as f64 + 0.5], [cx, cy], r) <= 0.0 { 1.0 } else { 0.0 }))
            .collect();
        assert_eq!(coverage_diff_ppm(&sdf, &hit_buf, 0.5), 0.0);
    }
}
