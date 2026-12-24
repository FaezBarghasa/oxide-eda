//! Post-route finishing helpers: teardrops, unused pad removal, via fencing, and backdrilling.

use crate::homotopy::PointNm;

/// Teardrop fillet dimensions in nanometers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TeardropParams {
    pub length_nm: i64,
    pub width_nm: i64,
}

/// Computes balanced teardrop dimensions from pad diameter and track width.
pub fn compute_teardrop(pad_diameter_nm: i64, track_width_nm: i64) -> TeardropParams {
    let min_w = track_width_nm.max(1);
    let length_nm = (pad_diameter_nm / 2).max(min_w);
    let width_nm = (pad_diameter_nm * 3 / 4).max(min_w);
    TeardropParams {
        length_nm,
        width_nm,
    }
}

/// Returns inner layer indices where an unconnected via/pad annular ring can be removed.
pub fn unused_pad_layers(connected_layer_mask: u64, total_layers: u8) -> Vec<u8> {
    let mut removable = Vec::new();
    for layer in 1..total_layers.saturating_sub(1) {
        if (connected_layer_mask & (1u64 << layer)) == 0 {
            removable.push(layer);
        }
    }
    removable
}

/// Generates ground-stitching / via-fencing centers offset from `path` at `spacing_nm`.
pub fn generate_via_fence(path: &[PointNm], offset_nm: i64, spacing_nm: i64) -> Vec<PointNm> {
    if path.len() < 2 || spacing_nm <= 0 {
        return Vec::new();
    }
    let mut vias = Vec::new();
    for seg in path.windows(2) {
        let dx = (seg[1].x - seg[0].x) as f64;
        let dy = (seg[1].y - seg[0].y) as f64;
        let len = (dx * dx + dy * dy).sqrt();
        if len < 1.0 {
            continue;
        }
        let ux = dx / len;
        let uy = dy / len;
        let nx = -uy * offset_nm as f64;
        let ny = ux * offset_nm as f64;
        let steps = (len / spacing_nm as f64).floor() as usize;
        for s in 0..=steps {
            let d = s as f64 * spacing_nm as f64;
            let bx = seg[0].x as f64 + ux * d;
            let by = seg[0].y as f64 + uy * d;
            vias.push(PointNm {
                x: (bx + nx).round() as i64,
                y: (by + ny).round() as i64,
            });
            vias.push(PointNm {
                x: (bx - nx).round() as i64,
                y: (by - ny).round() as i64,
            });
        }
    }
    vias
}

/// Remaining via stub length after backdrilling to `signal_layer_z_nm` (from board bottom).
pub fn backdrill_stub_nm(
    board_thickness_nm: i64,
    signal_layer_z_nm: i64,
    must_not_cut_nm: i64,
) -> i64 {
    let raw_stub = (board_thickness_nm - signal_layer_z_nm).max(0);
    let drill_depth = (raw_stub - must_not_cut_nm).max(0);
    raw_stub - drill_depth
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unused_pads_skip_outer_and_connected_layers() {
        // 6-layer board, connected on layers 0, 2, 5 -> removable: 1, 3, 4
        let mask = (1u64 << 0) | (1u64 << 2) | (1u64 << 5);
        assert_eq!(unused_pad_layers(mask, 6), vec![1, 3, 4]);
    }

    #[test]
    fn via_fence_generates_symmetric_pairs() {
        let path = [PointNm { x: 0, y: 0 }, PointNm { x: 2_000_000, y: 0 }];
        let vias = generate_via_fence(&path, 500_000, 1_000_000);
        assert_eq!(vias.len(), 6);
        assert_eq!(vias[0].y, 500_000);
        assert_eq!(vias[1].y, -500_000);
    }

    #[test]
    fn backdrill_respects_must_not_cut_margin() {
        assert_eq!(backdrill_stub_nm(1_600_000, 400_000, 150_000), 150_000);
    }
}
