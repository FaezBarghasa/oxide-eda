//! Calibrated bitmap underlay descriptor & supersampled HiDPI raster export sizing
//! for PCB reverse-engineering and CAM inspection (`PNG`/`JPG`/`BMP`/`WebP`).

use std::path::PathBuf;

use serde::{Deserialize, Serialize};

/// Reference raster image underlay aligned to board millimetre coordinates.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BitmapUnderlay {
    pub path: PathBuf,
    /// Board-space position (mm) corresponding to pixel `(0, 0)`.
    pub origin_mm: [f64; 2],
    /// Millimetres per image pixel (`> 0.0`).
    pub mm_per_px: f64,
    /// Render opacity in `[0.0, 1.0]`.
    pub opacity: f32,
    /// Lock toggle prevents accidental drag/resize on the canvas.
    pub locked: bool,
    /// Horizontal flip (for inspecting bottom-side reference photos).
    pub mirror_x: bool,
    /// Vertical flip.
    pub mirror_y: bool,
}

impl BitmapUnderlay {
    pub fn new(path: PathBuf, mm_per_px: f64) -> Self {
        Self {
            path,
            origin_mm: [0.0, 0.0],
            mm_per_px: mm_per_px.max(1e-6),
            opacity: 0.5,
            locked: false,
            mirror_x: false,
            mirror_y: false,
        }
    }

    /// Compute exact `mm_per_px` scale from two clicked pixel landmarks and
    /// their known real-world separation in millimetres.
    pub fn two_point_calibration(p0_px: [f64; 2], p1_px: [f64; 2], real_distance_mm: f64) -> Option<f64> {
        let dx = p1_px[0] - p0_px[0];
        let dy = p1_px[1] - p0_px[1];
        let dist_px = (dx * dx + dy * dy).sqrt();
        if !dist_px.is_finite() || dist_px < 1e-6 || !real_distance_mm.is_finite() || real_distance_mm <= 0.0 {
            return None;
        }
        Some(real_distance_mm / dist_px)
    }

    /// Map image pixel coordinate to board-space mm.
    pub fn pixel_to_world(&self, px: [f64; 2]) -> [f64; 2] {
        let sx = if self.mirror_x { -1.0 } else { 1.0 };
        let sy = if self.mirror_y { -1.0 } else { 1.0 };
        [
            self.origin_mm[0] + px[0] * sx * self.mm_per_px,
            self.origin_mm[1] + px[1] * sy * self.mm_per_px,
        ]
    }

    /// Map board-space mm coordinate back to image pixel space.
    pub fn world_to_pixel(&self, world_mm: [f64; 2]) -> [f64; 2] {
        let sx = if self.mirror_x { -1.0 } else { 1.0 };
        let sy = if self.mirror_y { -1.0 } else { 1.0 };
        [
            (world_mm[0] - self.origin_mm[0]) / (sx * self.mm_per_px),
            (world_mm[1] - self.origin_mm[1]) / (sy * self.mm_per_px),
        ]
    }
}

/// Standard CAM/mask raster export DPI presets.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum DpiPreset {
    Dpi300,
    Dpi600,
    Dpi1200,
    Dpi2400,
}

impl DpiPreset {
    pub const fn dpi(self) -> u32 {
        match self {
            Self::Dpi300 => 300,
            Self::Dpi600 => 600,
            Self::Dpi1200 => 1200,
            Self::Dpi2400 => 2400,
        }
    }
}

/// Compute `(width_px, height_px)` for supersampled raster export of a board.
pub fn supersample_dims_px(board_w_mm: f64, board_h_mm: f64, preset: DpiPreset, supersample: u32) -> (u32, u32) {
    let ss = supersample.clamp(1, 8) as f64;
    let px_per_mm = (preset.dpi() as f64 / 25.4) * ss;
    let w = (board_w_mm.max(0.0) * px_per_mm).round().max(1.0) as u32;
    let h = (board_h_mm.max(0.0) * px_per_mm).round().max(1.0) as u32;
    (w, h)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn two_point_calibration_recovers_exact_mm_per_px_scale() {
        let scale = BitmapUnderlay::two_point_calibration([100.0, 200.0], [400.0, 600.0], 25.0)
            .expect("valid calibration points");
        assert!((scale - 0.05).abs() < 1e-12);
        assert!(BitmapUnderlay::two_point_calibration([1.0, 1.0], [1.0, 1.0], 10.0).is_none());

        let mut u = BitmapUnderlay::new(PathBuf::from("board.png"), scale);
        u.origin_mm = [10.0, -5.0];
        u.mirror_x = true;
        let w = u.pixel_to_world([120.0, 80.0]);
        let p = u.world_to_pixel(w);
        assert!((p[0] - 120.0).abs() < 1e-9);
        assert!((p[1] - 80.0).abs() < 1e-9);
    }

    #[test]
    fn supersample_dims_scale_linearly() {
        let (w1, h1) = supersample_dims_px(25.4, 50.8, DpiPreset::Dpi300, 1);
        let (w4, h4) = supersample_dims_px(25.4, 50.8, DpiPreset::Dpi300, 4);
        assert_eq!((w1, h1), (300, 600));
        assert_eq!((w4, h4), (1200, 2400));
    }
}
