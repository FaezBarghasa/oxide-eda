//! Interactive diff-pair meander/phase length tuning and pad-to-track teardrop generation.

/// Parameters controlling serpentine/trombone length-tuning meanders.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MeanderConfig {
    pub amplitude_mm: f64,
    pub pitch_mm: f64,
    pub min_end_margin_mm: f64,
}

impl Default for MeanderConfig {
    fn default() -> Self {
        Self {
            amplitude_mm: 1.5,
            pitch_mm: 0.8,
            min_end_margin_mm: 0.5,
        }
    }
}

/// Total Euclidean polyline length in mm.
pub fn polyline_length_mm(pts: &[[f64; 2]]) -> f64 {
    pts.windows(2)
        .map(|w| (w[1][0] - w[0][0]).hypot(w[1][1] - w[0][1]))
        .sum()
}

/// Compute absolute skew (mm) between positive and negative differential-pair paths.
pub fn compute_diff_pair_skew_mm(pos_pts: &[[f64; 2]], neg_pts: &[[f64; 2]]) -> f64 {
    (polyline_length_mm(pos_pts) - polyline_length_mm(neg_pts)).abs()
}

/// Synthesize a deterministic serpentine meander from `p0` to `p1` matching `target_len_mm`
/// within `< 0.01 mm` (falls back to straight segment if `target_len_mm <= base_len`).
pub fn tune_length_meander(
    p0: [f64; 2],
    p1: [f64; 2],
    target_len_mm: f64,
    cfg: MeanderConfig,
) -> Vec<[f64; 2]> {
    let dx = p1[0] - p0[0];
    let dy = p1[1] - p0[1];
    let base_len = dx.hypot(dy);
    if base_len < 1e-6 || target_len_mm <= base_len + 1e-4 {
        return vec![p0, p1];
    }
    let ux = dx / base_len;
    let uy = dy / base_len;
    let nx = -uy;
    let ny = ux;

    let extra_needed = target_len_mm - base_len;
    let usable = (base_len - 2.0 * cfg.min_end_margin_mm).max(0.1);
    let pitch = cfg.pitch_mm.max(0.1);
    let n_bumps = ((usable / pitch).floor() as usize).max(1);
    let actual_pitch = usable / n_bumps as f64;
    // Each square bump adds `2 * amp` extra path length.
    let amp = (extra_needed / (2.0 * n_bumps as f64)).min(cfg.amplitude_mm.max(0.05));
    let mut amp_eff = amp;
    if 2.0 * n_bumps as f64 * amp_eff < extra_needed {
        // Increase bump amplitude to exactly hit target length when pitch limits bump count.
        amp_eff = extra_needed / (2.0 * n_bumps as f64);
    }

    let mut pts = Vec::with_capacity(n_bumps * 4 + 2);
    pts.push(p0);
    for i in 0..n_bumps {
        let s0 = cfg.min_end_margin_mm + i as f64 * actual_pitch;
        let s1 = s0 + actual_pitch * 0.25;
        let s2 = s0 + actual_pitch * 0.75;
        let sign = if i % 2 == 0 { 1.0 } else { -1.0 };
        let at = |s: f64, off: f64| -> [f64; 2] {
            [p0[0] + ux * s + nx * off, p0[1] + uy * s + ny * off]
        };
        pts.push(at(s1, 0.0));
        pts.push(at(s1, sign * amp_eff));
        pts.push(at(s2, sign * amp_eff));
        pts.push(at(s2, 0.0));
    }
    pts.push(p1);
    pts
}

/// Generate a closed teardrop fillet polygon blending a circular pad into an exiting track.
pub fn generate_teardrop_polygon(
    pad_center: [f64; 2],
    pad_radius: f64,
    track_dir: [f64; 2],
    track_width: f64,
    length_ratio: f64,
) -> Vec<[f64; 2]> {
    let dir_len = track_dir[0].hypot(track_dir[1]).max(1e-9);
    let ux = track_dir[0] / dir_len;
    let uy = track_dir[1] / dir_len;
    let nx = -uy;
    let ny = ux;
    let r = pad_radius.max(0.05);
    let hw = (track_width * 0.5).clamp(0.01, r);
    let tip_dist = r + r * length_ratio.clamp(0.25, 2.0);
    let tip_l = [
        pad_center[0] + ux * tip_dist + nx * hw,
        pad_center[1] + uy * tip_dist + ny * hw,
    ];
    let tip_r = [
        pad_center[0] + ux * tip_dist - nx * hw,
        pad_center[1] + uy * tip_dist - ny * hw,
    ];
    let mut poly = Vec::with_capacity(14);
    poly.push(tip_l);
    // Tangent arc around the back of the pad from +90° through 180° to +270°.
    let base_angle = uy.atan2(ux);
    let arc_segs = 10usize;
    for i in 0..=arc_segs {
        let a = base_angle + std::f64::consts::FRAC_PI_2
            + std::f64::consts::PI * (i as f64 / arc_segs as f64);
        poly.push([pad_center[0] + r * a.cos(), pad_center[1] + r * a.sin()]);
    }
    poly.push(tip_r);
    poly
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn meander_hits_target_length_within_tolerance() {
        let p0 = [0.0, 0.0];
        let p1 = [10.0, 0.0];
        let target = 16.5;
        let pts = tune_length_meander(p0, p1, target, MeanderConfig::default());
        let len = polyline_length_mm(&pts);
        assert!(
            (len - target).abs() < 0.01,
            "expected {target} mm, got {len:.4} mm"
        );
        assert!(compute_diff_pair_skew_mm(&pts, &pts) < 1e-9);
    }

    #[test]
    fn teardrop_polygon_is_closed_and_non_degenerate() {
        let poly = generate_teardrop_polygon([0.0, 0.0], 0.5, [1.0, 0.0], 0.25, 0.8);
        assert!(poly.len() >= 12);
        let area: f64 = (0..poly.len())
            .map(|i| {
                let a = poly[i];
                let b = poly[(i + 1) % poly.len()];
                a[0] * b[1] - b[0] * a[1]
            })
            .sum::<f64>()
            .abs()
            * 0.5;
        assert!(area > 0.2, "teardrop area too small: {area}");
    }
}
