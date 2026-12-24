//! Parallel speculative push-and-shove candidate evaluator (P2.2).
//!
//! Evaluates routing hypotheses in parallel via `rayon` and picks the lowest-cost
//! zero-violation candidate for live 240 Hz preview & commit.

use rayon::prelude::*;

use crate::homotopy::HomotopyPath;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RouteStrategy {
    Push,
    WalkAround,
    HugArc,
    AutoViaJump,
}

#[derive(Debug, Clone)]
pub struct RouteCandidate {
    pub strategy: RouteStrategy,
    pub path: HomotopyPath,
    pub drc_violations: usize,
    pub via_count: usize,
}

impl RouteCandidate {
    /// Deterministic lexicographic-weighted cost: DRC cleanliness dominates,
    /// followed by acid-trap avoidance, via count, and total length.
    #[inline]
    pub fn score(&self) -> f64 {
        (self.drc_violations as f64) * 1_000_000.0
            + (self.path.acid_trap_count() as f64) * 10_000.0
            + (self.via_count as f64) * 50.0
            + (self.path.vertices.len() as f64) * 0.5
            + self.path.length_mm()
    }
}

/// Evaluate all candidate routing hypotheses in parallel and select the winner.
pub fn select_best_candidate(candidates: &[RouteCandidate]) -> Option<RouteCandidate> {
    candidates
        .par_iter()
        .min_by(|a, b| a.score().total_cmp(&b.score()))
        .cloned()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::homotopy::PointNm;

    #[test]
    fn picks_zero_violation_candidate_over_shorter_violating_path() {
        let short_bad = RouteCandidate {
            strategy: RouteStrategy::Push,
            path: HomotopyPath {
                layer: 0,
                net_id: 1,
                width_nm: 150_000,
                vertices: vec![PointNm::new(0, 0), PointNm::new(1_000_000, 0)],
            },
            drc_violations: 1,
            via_count: 0,
        };
        let clean = RouteCandidate {
            strategy: RouteStrategy::HugArc,
            path: HomotopyPath {
                layer: 0,
                net_id: 1,
                width_nm: 150_000,
                vertices: vec![
                    PointNm::new(0, 0),
                    PointNm::new(500_000, 500_000),
                    PointNm::new(1_500_000, 0),
                ],
            },
            drc_violations: 0,
            via_count: 0,
        };
        let best = select_best_candidate(&[short_bad, clean]).unwrap();
        assert_eq!(best.strategy, RouteStrategy::HugArc);
        assert_eq!(best.drc_violations, 0);
    }
}
