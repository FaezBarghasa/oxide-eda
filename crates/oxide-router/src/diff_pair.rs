//! Coupled differential-pair metrics and skew-budget enforcement (P2.3).

use crate::homotopy::HomotopyPath;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DiffPairSpec {
    pub target_gap_nm: i64,
    pub max_skew_mm: f64,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DiffPairReport {
    pub pos_length_mm: f64,
    pub neg_length_mm: f64,
    pub skew_mm: f64,
    pub phase_bump_needed_mm: f64,
    pub within_budget: bool,
}

/// Evaluate length skew and required symmetric phase-tuning bump for a coupled pair.
pub fn evaluate_diff_pair(
    pos: &HomotopyPath,
    neg: &HomotopyPath,
    spec: DiffPairSpec,
) -> DiffPairReport {
    let pos_length_mm = pos.length_mm();
    let neg_length_mm = neg.length_mm();
    let skew_mm = (pos_length_mm - neg_length_mm).abs();
    let within_budget = skew_mm <= spec.max_skew_mm;
    let phase_bump_needed_mm = if within_budget {
        0.0
    } else {
        skew_mm - spec.max_skew_mm
    };
    DiffPairReport {
        pos_length_mm,
        neg_length_mm,
        skew_mm,
        phase_bump_needed_mm,
        within_budget,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::homotopy::PointNm;

    #[test]
    fn flags_skew_over_budget_and_reports_bump() {
        let p = HomotopyPath {
            layer: 0,
            net_id: 1,
            width_nm: 120_000,
            vertices: vec![PointNm::new(0, 0), PointNm::new(10_000_000, 0)],
        };
        let n = HomotopyPath {
            layer: 0,
            net_id: 2,
            width_nm: 120_000,
            vertices: vec![PointNm::new(0, 300_000), PointNm::new(10_500_000, 300_000)],
        };
        let r = evaluate_diff_pair(
            &p,
            &n,
            DiffPairSpec {
                target_gap_nm: 180_000,
                max_skew_mm: 0.1,
            },
        );
        assert!(!r.within_budget);
        assert!((r.skew_mm - 0.5).abs() < 1e-6);
        assert!((r.phase_bump_needed_mm - 0.4).abs() < 1e-6);
    }
}
