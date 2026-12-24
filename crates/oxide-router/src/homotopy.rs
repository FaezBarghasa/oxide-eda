//! Planar homotopy (topological rubber-band) route checks and acid-trap detection (P2.1).

/// 2D point in canonical integer nanometers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PointNm {
    pub x: i64,
    pub y: i64,
}

impl PointNm {
    #[inline]
    pub const fn new(x: i64, y: i64) -> Self {
        Self { x, y }
    }

    #[inline]
    pub fn dist_mm(self, other: Self) -> f64 {
        let dx = (other.x - self.x) as f64;
        let dy = (other.y - self.y) as f64;
        (dx * dx + dy * dy).sqrt() * 1e-6
    }
}

/// Topological rubber-band polyline route on a single layer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HomotopyPath {
    pub layer: u8,
    pub net_id: u32,
    pub width_nm: i64,
    pub vertices: Vec<PointNm>,
}

impl HomotopyPath {
    /// Total Euclidean centerline length in millimeters.
    pub fn length_mm(&self) -> f64 {
        self.vertices
            .windows(2)
            .map(|w| w[0].dist_mm(w[1]))
            .sum()
    }

    /// Count acute interior bends (`< 90°`, acid traps) using exact `i128` dot product.
    /// An interior angle at `b` is strictly acute iff `(a - b) · (c - b) > 0`.
    pub fn acid_trap_count(&self) -> usize {
        self.vertices
            .windows(3)
            .filter(|w| {
                let (a, b, c) = (w[0], w[1], w[2]);
                let ux = (a.x - b.x) as i128;
                let uy = (a.y - b.y) as i128;
                let vx = (c.x - b.x) as i128;
                let vy = (c.y - b.y) as i128;
                // Ignore degenerate zero-length legs.
                if (ux == 0 && uy == 0) || (vx == 0 && vy == 0) {
                    return false;
                }
                ux * vx + uy * vy > 0
            })
            .count()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_acid_traps_and_accepts_45_and_90_deg() {
        let ok = HomotopyPath {
            layer: 0,
            net_id: 1,
            width_nm: 150_000,
            vertices: vec![
                PointNm::new(0, 0),
                PointNm::new(1_000_000, 0),
                PointNm::new(1_000_000, 1_000_000),
            ],
        };
        assert_eq!(ok.acid_trap_count(), 0);

        let acute = HomotopyPath {
            layer: 0,
            net_id: 1,
            width_nm: 150_000,
            vertices: vec![
                PointNm::new(0, 0),
                PointNm::new(1_000_000, 0),
                PointNm::new(200_000, 500_000),
            ],
        };
        assert_eq!(acute.acid_trap_count(), 1);
    }
}
