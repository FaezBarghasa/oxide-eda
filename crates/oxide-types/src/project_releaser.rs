//! ProjectReleaser: stage-gate release pipeline (Validate ERC/DRC -> Generate Outputs -> Package).

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ReleaseStage {
    ValidateErcDrc,
    GenerateOutJobs,
    PackageRelease,
    TagRevision,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReleaseGateResult {
    pub stage: ReleaseStage,
    pub passed: bool,
    pub message: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct ProjectReleaser {
    pub version_tag: String,
    pub erc_errors: usize,
    pub drc_errors: usize,
    pub outjob_artifacts: Vec<String>,
}

impl ProjectReleaser {
    /// Fail-closed release gate: blocks packaging if any ERC or DRC errors exist.
    pub fn run_gates(&self) -> Vec<ReleaseGateResult> {
        let mut results = Vec::new();
        let clean = self.erc_errors == 0 && self.drc_errors == 0;
        results.push(ReleaseGateResult {
            stage: ReleaseStage::ValidateErcDrc,
            passed: clean,
            message: if clean {
                "0 ERC / 0 DRC errors".into()
            } else {
                format!(
                    "Blocked: {} ERC, {} DRC errors",
                    self.erc_errors, self.drc_errors
                )
            },
        });
        if !clean {
            return results;
        }
        let has_outputs = !self.outjob_artifacts.is_empty();
        results.push(ReleaseGateResult {
            stage: ReleaseStage::GenerateOutJobs,
            passed: has_outputs,
            message: format!("{} OutJob artifacts generated", self.outjob_artifacts.len()),
        });
        if has_outputs {
            results.push(ReleaseGateResult {
                stage: ReleaseStage::PackageRelease,
                passed: true,
                message: format!("Packaged release {}", self.version_tag),
            });
        }
        results
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn project_releaser_blocks_on_drc_errors_and_passes_when_clean() {
        let blocked = ProjectReleaser {
            version_tag: "v1.0.0".into(),
            erc_errors: 0,
            drc_errors: 2,
            outjob_artifacts: vec!["gerbers.zip".into()],
        };
        let res = blocked.run_gates();
        assert_eq!(res.len(), 1);
        assert!(!res[0].passed);

        let clean = ProjectReleaser {
            version_tag: "v1.0.0".into(),
            erc_errors: 0,
            drc_errors: 0,
            outjob_artifacts: vec!["gerbers.zip".into(), "bom.csv".into()],
        };
        let res = clean.run_gates();
        assert_eq!(res.len(), 3);
        assert!(res.iter().all(|r| r.passed));
    }
}
