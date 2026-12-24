//! Phase 6 Import Fidelity Dock model (S6.1).
//! Surfaces `CoverageLedger` counts and clickable board-pinned warning locations.

/// Summary displayed in the Import Fidelity Dock after importing a board/project.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ImportFidelitySummary {
    pub source_file: String,
    pub converted_count: usize,
    pub benign_metadata_count: usize,
    pub warnings: Vec<FidelityWarningItem>,
}

/// A single warning row that zooms the canvas to `anchor_nm` on click.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FidelityWarningItem {
    pub record_id: String,
    pub message: String,
    pub anchor_nm: Option<(i64, i64)>,
}

impl ImportFidelitySummary {
    pub fn is_lossless(&self) -> bool {
        self.warnings.is_empty()
    }

    pub fn total_accounted(&self) -> usize {
        self.converted_count + self.benign_metadata_count + self.warnings.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fidelity_summary_counts_and_lossless_flag() {
        let mut s = ImportFidelitySummary {
            source_file: "Main.PcbDoc".into(),
            converted_count: 120,
            benign_metadata_count: 8,
            warnings: vec![],
        };
        assert!(s.is_lossless());
        assert_eq!(s.total_accounted(), 128);

        s.warnings.push(FidelityWarningItem {
            record_id: "ExtendedPrimitiveInfo".into(),
            message: "Unmapped custom hatch metadata".into(),
            anchor_nm: Some((1_000_000, 2_000_000)),
        });
        assert!(!s.is_lossless());
        assert_eq!(s.total_accounted(), 129);
    }
}
