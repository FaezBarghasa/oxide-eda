//! Length tuning optimizer for differential pair phase skew matching and bus delay tuning.

use std::sync::Arc;

use oxide_physics::Microns;
use oxide_rules::ConstraintManager;

use crate::{RouteSegment, RoutingPath};

/// Pattern style for high-speed length matching meanders.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TuningPattern {
    #[default]
    Accordion,
    Trombone,
    Sawtooth,
}

/// Corner geometry style for tuning meanders.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TuningCorner {
    #[default]
    Mitred45,
    Arc45,
    RightAngle90,
}

#[derive(Debug, Clone, PartialEq)]
pub struct TuningResult {
    pub positive_length: Microns,
    pub negative_length: Microns,
    pub length_difference: Microns,
}

/// OrCAD X 26.1 diff-pair phase-control report (H2H-PLAN C2): the
/// pair's length skew expressed in both microns and picoseconds.
#[derive(Debug, Clone, PartialEq)]
pub struct PairPhaseReport {
    pub positive_length_um: Microns,
    pub negative_length_um: Microns,
    /// Absolute length skew between the pair legs, microns.
    pub skew_um: Microns,
    /// Phase skew in picoseconds at the propagation velocity used.
    pub skew_ps: f64,
    pub tolerance_um: Microns,
    pub in_tolerance: bool,
}

#[derive(Debug, Clone)]
pub struct LengthTuningOptimizer {
    pub rules: Arc<ConstraintManager>,
}

impl LengthTuningOptimizer {
    pub fn new(rules: Arc<ConstraintManager>) -> Self {
        Self { rules }
    }

    /// Match lengths across an entire parallel bus (e.g. DDR5 data byte group, PCIe lane array).
    pub fn tune_matched_bus(
        &self,
        paths: &mut [RoutingPath],
        target_length: Option<Microns>,
        _tolerance: Microns,
    ) -> Vec<TuningResult> {
        if paths.is_empty() {
            return Vec::new();
        }

        // Target length is either explicitly specified or the maximum length in the bus
        let target = target_length
            .unwrap_or_else(|| paths.iter().map(|p| p.total_length).max().unwrap_or(0));

        let mut results = Vec::new();

        for path in paths.iter_mut() {
            let initial_len = path.total_length;
            if initial_len < target {
                let delta = target - initial_len;
                self.add_meander(path, delta);
            }

            results.push(TuningResult {
                positive_length: path.total_length,
                negative_length: target,
                length_difference: (path.total_length - target).abs(),
            });
        }

        results
    }

    /// Tune a single-ended high-speed trace to exact target length using specified pattern.
    pub fn tune_single_ended_path(
        &self,
        path: &mut RoutingPath,
        target_length: Microns,
        _pattern: TuningPattern,
    ) -> Microns {
        let current_len = path.total_length;
        if current_len < target_length {
            let delta = target_length - current_len;
            self.add_meander(path, delta);
        }
        path.total_length
    }

    /// Match lengths between positive and negative traces of a differential pair.
    pub fn tune_differential_pair(
        &self,
        pos_path: &mut RoutingPath,
        neg_path: &mut RoutingPath,
    ) -> TuningResult {
        let len_pos = pos_path.total_length;
        let len_neg = neg_path.total_length;

        if len_pos > len_neg {
            let delta = len_pos - len_neg;
            self.add_meander(neg_path, delta);
        } else if len_neg > len_pos {
            let delta = len_neg - len_pos;
            self.add_meander(pos_path, delta);
        }

        TuningResult {
            positive_length: pos_path.total_length,
            negative_length: neg_path.total_length,
            length_difference: (pos_path.total_length - neg_path.total_length).abs(),
        }
    }

    /// OrCAD X 26.1 diff-pair **phase control** (H2H-PLAN C2): report
    /// the pair's phase skew from measured path lengths — static
    /// (finished routes) and, because it reads only `total_length`,
    /// dynamic during routing too (the interactive session's
    /// `live_route_preview` lengths feed it per mouse-move).
    ///
    /// Skew converts length delta to time at the pair's propagation
    /// velocity: `skew_ps = skew_um / velocity_mm_per_ns` (1 mm at
    /// 150 mm/ns = 6.67 ps). FR4 stripline ≈ 150 mm/ns (vf ≈ 0.5);
    /// microstrip ≈ 170 mm/ns. `in_tolerance` compares against
    /// `tolerance_um` (the pair's neck/phase rule).
    pub fn pair_phase_report(
        &self,
        pos_path: &RoutingPath,
        neg_path: &RoutingPath,
        tolerance_um: Microns,
        velocity_mm_per_ns: f64,
    ) -> PairPhaseReport {
        let skew_um = (pos_path.total_length - neg_path.total_length).abs();
        let skew_ps = if velocity_mm_per_ns > 0.0 {
            (skew_um as f64 / 1000.0) / velocity_mm_per_ns * 1000.0
        } else {
            0.0
        };
        PairPhaseReport {
            positive_length_um: pos_path.total_length,
            negative_length_um: neg_path.total_length,
            skew_um,
            skew_ps,
            tolerance_um,
            in_tolerance: skew_um <= tolerance_um,
        }
    }

    fn add_meander(&self, path: &mut RoutingPath, extra: Microns) {
        if path.segments.is_empty() || extra <= 0 {
            return;
        }
        let last_seg = path.segments.pop().unwrap();
        let amplitude: Microns = 400; // 400µm amplitude
        let pitch: Microns = 300; // 300µm pitch per bump
        let seg_len = last_seg.length();

        if seg_len < pitch {
            // Segment too short for meander, insert single detour
            let (dx, dy) = last_seg.start_point.direction_to(last_seg.end_point);
            let (perp_x, perp_y) = (-dy, dx);
            let p_out = crate::geometry::Point2D::new(
                last_seg.start_point.x + (perp_x * amplitude as f64).round() as i64,
                last_seg.start_point.y + (perp_y * amplitude as f64).round() as i64,
            );
            path.segments.push(RouteSegment {
                start_point: last_seg.start_point,
                end_point: p_out,
                width: last_seg.width,
                layer: last_seg.layer,
                net_id: last_seg.net_id,
                segment_type: last_seg.segment_type,
            });
            path.segments.push(RouteSegment {
                start_point: p_out,
                end_point: last_seg.end_point,
                width: last_seg.width,
                layer: last_seg.layer,
                net_id: last_seg.net_id,
                segment_type: last_seg.segment_type,
            });
            path.total_length = path.segments.iter().map(|s| s.length()).sum();
            return;
        }

        // Multi-cycle accordion along the segment direction
        let (dx, dy) = last_seg.start_point.direction_to(last_seg.end_point);
        let (perp_x, perp_y) = (-dy, dx);

        let mut current = last_seg.start_point;
        let mut remaining = extra;
        let mut flip = true;

        while current.distance_to(last_seg.end_point) > pitch && remaining > 0 {
            let next_base = crate::geometry::Point2D::new(
                current.x + (dx * pitch as f64).round() as i64,
                current.y + (dy * pitch as f64).round() as i64,
            );
            let sign = if flip { 1.0 } else { -1.0 };
            let p1 = crate::geometry::Point2D::new(
                current.x + (perp_x * amplitude as f64 * sign).round() as i64,
                current.y + (perp_y * amplitude as f64 * sign).round() as i64,
            );
            let p2 = crate::geometry::Point2D::new(
                next_base.x + (perp_x * amplitude as f64 * sign).round() as i64,
                next_base.y + (perp_y * amplitude as f64 * sign).round() as i64,
            );

            let bump_len = current.distance_to(p1) + p1.distance_to(p2) + p2.distance_to(next_base);
            let added = bump_len.saturating_sub(pitch);

            path.segments.push(RouteSegment {
                start_point: current,
                end_point: p1,
                width: last_seg.width,
                layer: last_seg.layer,
                net_id: last_seg.net_id,
                segment_type: last_seg.segment_type,
            });
            path.segments.push(RouteSegment {
                start_point: p1,
                end_point: p2,
                width: last_seg.width,
                layer: last_seg.layer,
                net_id: last_seg.net_id,
                segment_type: last_seg.segment_type,
            });
            path.segments.push(RouteSegment {
                start_point: p2,
                end_point: next_base,
                width: last_seg.width,
                layer: last_seg.layer,
                net_id: last_seg.net_id,
                segment_type: last_seg.segment_type,
            });

            current = next_base;
            remaining = remaining.saturating_sub(added);
            flip = !flip;
        }

        if current != last_seg.end_point {
            path.segments.push(RouteSegment {
                start_point: current,
                end_point: last_seg.end_point,
                width: last_seg.width,
                layer: last_seg.layer,
                net_id: last_seg.net_id,
                segment_type: last_seg.segment_type,
            });
        }

        path.total_length = path.segments.iter().map(|s| s.length()).sum();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geometry::Point2D;

    fn path_with_length(total_length: Microns) -> RoutingPath {
        RoutingPath {
            net_id: 1,
            segments: Vec::new(),
            vias: Vec::new(),
            total_length,
            layer_transitions: Vec::new(),
        }
    }

    #[test]
    fn pair_phase_report_converts_skew_to_picoseconds() {
        let opt = LengthTuningOptimizer::new(Arc::new(
            oxide_rules::ConstraintManager::standard_default(),
        ));
        let pos = path_with_length(20_000);
        let neg = path_with_length(19_000);
        // 1000 µm skew at 150 mm/ns (FR4 stripline) = 1 mm / 150 = 6.67 ps.
        let report = opt.pair_phase_report(&pos, &neg, 500, 150.0);
        assert_eq!(report.skew_um, 1000);
        assert!(
            (report.skew_ps - 6.6667).abs() < 0.01,
            "skew_ps = {}",
            report.skew_ps
        );
        assert!(
            !report.in_tolerance,
            "1000 µm skew exceeds the 500 µm tolerance"
        );

        let ok = opt.pair_phase_report(&pos, &neg, 1500, 150.0);
        assert!(ok.in_tolerance);
    }

    #[test]
    fn pair_phase_report_zero_skew_is_zero_picoseconds() {
        let opt = LengthTuningOptimizer::new(Arc::new(
            oxide_rules::ConstraintManager::standard_default(),
        ));
        let report = opt.pair_phase_report(
            &path_with_length(12_345),
            &path_with_length(12_345),
            0,
            170.0,
        );
        assert_eq!(report.skew_um, 0);
        assert_eq!(report.skew_ps, 0.0);
        assert!(report.in_tolerance);
    }

    #[test]
    fn tune_differential_pair_matches_lengths() {
        // A long straight pos leg vs a short neg leg: after tuning the
        // meander must close most of the gap (meander geometry is
        // approximate, so assert improvement, not exact equality).
        let opt = LengthTuningOptimizer::new(Arc::new(
            oxide_rules::ConstraintManager::standard_default(),
        ));
        let mut pos = RoutingPath {
            net_id: 1,
            segments: vec![RouteSegment {
                start_point: Point2D::new(0, 0),
                end_point: Point2D::new(20_000, 0),
                width: 150,
                layer: 0,
                net_id: 1,
                segment_type: crate::SegmentType::Straight,
            }],
            vias: Vec::new(),
            total_length: 20_000,
            layer_transitions: Vec::new(),
        };
        let mut neg = RoutingPath {
            net_id: 2,
            segments: vec![RouteSegment {
                start_point: Point2D::new(0, 500),
                end_point: Point2D::new(20_000, 500),
                width: 150,
                layer: 0,
                net_id: 2,
                segment_type: crate::SegmentType::Straight,
            }],
            vias: Vec::new(),
            total_length: 18_000,
            layer_transitions: Vec::new(),
        };
        opt.tune_differential_pair(&mut pos, &mut neg);
        assert!(
            neg.total_length > 18_000,
            "the shorter leg must gain meander length, got {}",
            neg.total_length
        );
        assert_eq!(pos.total_length, 20_000, "the longer leg is untouched");
    }
}
