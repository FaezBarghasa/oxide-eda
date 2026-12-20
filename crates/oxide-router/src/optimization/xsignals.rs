//! xSignals & High-Speed Matched Length Group Manager.
//!
//! Propagates electrical signal paths across series passives (termination resistors,
//! AC coupling capacitors) and computes aggregate delay and length matching statistics.

use crate::geometry::rtree::NetId;
use oxide_physics::Microns;

/// An xSignal represents a logical high-speed connection spanning across multiple sub-nets
/// through series passives (e.g. `U1.TX -> R1 -> C1 -> J1.RX`).
#[derive(Debug, Clone, PartialEq)]
pub struct XSignal {
    pub name: String,
    pub sub_nets: Vec<NetId>,
    pub total_length: Microns,
    pub total_delay_ps: f64,
    pub package_delay_ps: f64,
}

impl XSignal {
    pub fn new(name: &str, sub_nets: Vec<NetId>) -> Self {
        Self {
            name: name.to_string(),
            sub_nets,
            total_length: 0,
            total_delay_ps: 0.0,
            package_delay_ps: 0.0,
        }
    }

    pub fn total_electrical_delay_ps(&self) -> f64 {
        self.total_delay_ps + self.package_delay_ps
    }
}

/// Matched length group for high-speed buses (e.g. DDR5 Byte 0: DQ0-DQ7, DQS_P/N).
#[derive(Debug, Clone, PartialEq)]
pub struct MatchedGroup {
    pub name: String,
    pub signals: Vec<XSignal>,
    pub target_length: Option<Microns>,
    pub tolerance: Microns,
}

#[derive(Debug, Clone, PartialEq)]
pub struct MatchedGroupStatus {
    pub min_length: Microns,
    pub max_length: Microns,
    pub delta: Microns,
    pub within_tolerance: bool,
    pub skew_ps: f64,
    /// Delay jitter: population standard deviation of per-signal
    /// electrical delays (D7 phase/skew/jitter surface), picoseconds.
    pub jitter_ps: f64,
}

impl MatchedGroup {
    pub fn new(name: &str, tolerance: Microns) -> Self {
        Self {
            name: name.to_string(),
            signals: Vec::new(),
            target_length: None,
            tolerance,
        }
    }

    pub fn add_signal(&mut self, signal: XSignal) {
        self.signals.push(signal);
    }

    pub fn evaluate_status(&self, ps_per_mm: f64) -> MatchedGroupStatus {
        if self.signals.is_empty() {
            return MatchedGroupStatus {
                min_length: 0,
                max_length: 0,
                delta: 0,
                within_tolerance: true,
                skew_ps: 0.0,
                jitter_ps: 0.0,
            };
        }

        let mut min_l = self.signals[0].total_length;
        let mut max_l = self.signals[0].total_length;

        for s in &self.signals {
            if s.total_length < min_l {
                min_l = s.total_length;
            }
            if s.total_length > max_l {
                max_l = s.total_length;
            }
        }

        let delta = max_l - min_l;
        let within_tolerance = delta <= self.tolerance;
        let delta_mm = delta as f64 / 1000.0;
        let skew_ps = delta_mm * ps_per_mm;

        // Jitter = population stddev of per-signal electrical delays.
        let delays: Vec<f64> = self
            .signals
            .iter()
            .map(|s| s.total_electrical_delay_ps())
            .collect();
        let jitter_ps = if delays.len() < 2 {
            0.0
        } else {
            let mean = delays.iter().sum::<f64>() / delays.len() as f64;
            let var = delays.iter().map(|d| (d - mean).powi(2)).sum::<f64>() / delays.len() as f64;
            var.sqrt()
        };

        MatchedGroupStatus {
            min_length: min_l,
            max_length: max_l,
            delta,
            within_tolerance,
            skew_ps,
            jitter_ps,
        }
    }
}

/// OrCAD Topology Workbench T-branch (H2H-PLAN D4): a trunk from the
/// driver to a T junction, with named branch stubs to each load.
/// Each branch's electrical length is `trunk + branch`; branch-delay
/// matching (the Topology Workbench's auto TL regeneration) is
/// evaluated against a target/tolerance pair.
#[derive(Debug, Clone, PartialEq)]
pub struct TopologyBranch {
    pub name: String,
    /// Trunk length, driver → T junction (µm).
    pub trunk_length: Microns,
    /// Branch stub lengths, load name → length (µm).
    pub branches: Vec<(String, Microns)>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct TopologyStatus {
    /// Per-branch total electrical lengths (µm), in branch order.
    pub totals_um: Vec<Microns>,
    /// max − min branch total (µm).
    pub skew_um: Microns,
    /// Skew converted at the evaluation velocity (ps).
    pub skew_ps: f64,
    pub within_tolerance: bool,
    /// True when every branch total is at/above the target.
    pub meets_target: bool,
}

impl TopologyBranch {
    pub fn new(name: impl Into<String>, trunk_length: Microns) -> Self {
        Self {
            name: name.into(),
            trunk_length,
            branches: Vec::new(),
        }
    }

    pub fn add_branch(&mut self, load: impl Into<String>, length: Microns) {
        self.branches.push((load.into(), length));
    }

    /// Evaluate branch matching: totals are trunk+branch per load;
    /// skew_ps uses `ps_per_mm` (e.g. FR4 stripline ≈ 6.67 ps/mm).
    pub fn evaluate(
        &self,
        target_um: Microns,
        tolerance_um: Microns,
        ps_per_mm: f64,
    ) -> TopologyStatus {
        let totals_um: Vec<Microns> = self
            .branches
            .iter()
            .map(|(_, len)| self.trunk_length + *len)
            .collect();
        let (skew_um, meets_target) = match (totals_um.iter().min(), totals_um.iter().max()) {
            (Some(min), Some(max)) => (max - min, *min >= target_um),
            _ => (0, true),
        };
        TopologyStatus {
            skew_ps: (skew_um as f64 / 1000.0) * ps_per_mm,
            skew_um,
            within_tolerance: skew_um <= tolerance_um,
            meets_target,
            totals_um,
        }
    }
}

#[cfg(test)]
mod topology_tests {
    use super::*;

    #[test]
    fn t_branch_totals_and_skew() {
        let mut t = TopologyBranch::new("CLK_T", 10_000);
        t.add_branch("U1.CLK", 2_000);
        t.add_branch("U2.CLK", 2_500);
        t.add_branch("J1.CLK", 1_800);
        let status = t.evaluate(11_000, 1_000, 6.67);
        assert_eq!(status.totals_um, vec![12_000, 12_500, 11_800]);
        assert_eq!(status.skew_um, 700);
        assert!((status.skew_ps - 4.669).abs() < 0.01);
        assert!(status.within_tolerance);
        assert!(status.meets_target);
    }

    #[test]
    fn t_branch_tight_tolerance_fails() {
        let mut t = TopologyBranch::new("CLK_T", 10_000);
        t.add_branch("U1.CLK", 2_000);
        t.add_branch("U2.CLK", 5_000);
        let status = t.evaluate(11_000, 1_000, 6.67);
        assert_eq!(status.skew_um, 3_000);
        assert!(!status.within_tolerance);
    }
}

#[cfg(test)]
mod jitter_tests {
    use super::*;

    #[test]
    fn matched_group_jitter_is_delay_stddev() {
        let mut g = MatchedGroup::new("DDR5_DQ0", 500);
        // Delays 100/200/300 ps (package delay included) -> mean 200,
        // population stddev = sqrt((100^2+0+100^2)/3) ≈ 81.65 ps.
        for (len, pkg) in [(10_000, 100.0), (10_000, 200.0), (10_000, 300.0)] {
            let mut s = XSignal::new("DQ", vec![1]);
            s.total_length = len;
            s.package_delay_ps = pkg;
            g.add_signal(s);
        }
        let status = g.evaluate_status(6.0);
        assert!(
            (status.jitter_ps - 81.65).abs() < 0.1,
            "jitter = {}",
            status.jitter_ps
        );
        assert_eq!(
            status.skew_ps, 0.0,
            "lengths are matched; pkg delay drives jitter only"
        );
    }

    #[test]
    fn single_signal_has_zero_jitter() {
        let mut g = MatchedGroup::new("ONE", 0);
        let mut s = XSignal::new("DQ", vec![1]);
        s.total_length = 5000;
        s.package_delay_ps = 42.0;
        g.add_signal(s);
        assert_eq!(g.evaluate_status(6.0).jitter_ps, 0.0);
    }
}
