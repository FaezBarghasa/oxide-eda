//! Multi-track parallel bus routing and BGA/QFN automatic dogbone fanout.

use crate::homotopy::PointNm;

/// Specification for a parallel multi-track bus bundle.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BusSpec {
    pub track_count: usize,
    pub track_width_nm: i64,
    pub gap_nm: i64,
}

impl BusSpec {
    /// Center-to-center pitch between adjacent bus tracks.
    pub fn pitch_nm(self) -> i64 {
        self.track_width_nm + self.gap_nm
    }
}

/// Generates parallel track centerlines offset symmetrically around `spine`.
pub fn generate_bus_tracks(spine: &[PointNm], spec: BusSpec) -> Vec<Vec<PointNm>> {
    if spine.len() < 2 || spec.track_count == 0 {
        return Vec::new();
    }
    let pitch = spec.pitch_nm() as f64;
    let half = (spec.track_count - 1) as f64 * 0.5;
    let mut tracks = Vec::with_capacity(spec.track_count);

    for t in 0..spec.track_count {
        let offset = (t as f64 - half) * pitch;
        let mut pts = Vec::with_capacity(spine.len());
        for i in 0..spine.len() {
            let (nx, ny) = normal_at(spine, i);
            pts.push(PointNm {
                x: spine[i].x + (nx * offset).round() as i64,
                y: spine[i].y + (ny * offset).round() as i64,
            });
        }
        tracks.push(pts);
    }
    tracks
}

fn normal_at(spine: &[PointNm], idx: usize) -> (f64, f64) {
    let (a, b) = if idx == 0 {
        (spine[0], spine[1])
    } else if idx + 1 == spine.len() {
        (spine[idx - 1], spine[idx])
    } else {
        (spine[idx - 1], spine[idx + 1])
    };
    let dx = (b.x - a.x) as f64;
    let dy = (b.y - a.y) as f64;
    let len = (dx * dx + dy * dy).sqrt().max(1.0);
    (-dy / len, dx / len)
}

/// Single dogbone fanout escape from a BGA/QFN pad to a via center.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FanoutEscape {
    pub pad_index: usize,
    pub pad_center: PointNm,
    pub via_center: PointNm,
}

/// Computes diagonal dogbone fanout escapes radially away from `array_center`.
pub fn generate_bga_fanout(
    pads: &[PointNm],
    array_center: PointNm,
    pitch_nm: i64,
) -> Vec<FanoutEscape> {
    let half = pitch_nm / 2;
    pads.iter()
        .enumerate()
        .map(|(i, &p)| {
            let sx = if p.x >= array_center.x { 1 } else { -1 };
            let sy = if p.y >= array_center.y { 1 } else { -1 };
            FanoutEscape {
                pad_index: i,
                pad_center: p,
                via_center: PointNm {
                    x: p.x + sx * half,
                    y: p.y + sy * half,
                },
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bus_tracks_preserve_symmetric_pitch() {
        let spine = [
            PointNm { x: 0, y: 0 },
            PointNm {
                x: 10_000_000,
                y: 0,
            },
        ];
        let tracks = generate_bus_tracks(
            &spine,
            BusSpec {
                track_count: 3,
                track_width_nm: 100_000,
                gap_nm: 100_000,
            },
        );
        assert_eq!(tracks.len(), 3);
        assert_eq!(tracks[0][0].y, -200_000);
        assert_eq!(tracks[1][0].y, 0);
        assert_eq!(tracks[2][0].y, 200_000);
    }

    #[test]
    fn bga_fanout_escapes_outward_from_center() {
        let pads = [
            PointNm {
                x: -500_000,
                y: -500_000,
            },
            PointNm {
                x: 500_000,
                y: 500_000,
            },
        ];
        let escapes = generate_bga_fanout(&pads, PointNm { x: 0, y: 0 }, 1_000_000);
        assert_eq!(escapes[0].via_center.x, -1_000_000);
        assert_eq!(escapes[0].via_center.y, -1_000_000);
        assert_eq!(escapes[1].via_center.x, 1_000_000);
        assert_eq!(escapes[1].via_center.y, 1_000_000);
    }
}
