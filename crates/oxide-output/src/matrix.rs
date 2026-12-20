//! KiCad output-matrix parity (H2H-PLAN G5 judge + ambition target).
//!
//! The hard invariant lives here as data: **one table drives the
//! matrix diff** — every format KiCad's job handlers export, mapped
//! to the Oxide surface that covers it. A row is either
//! [`MatrixCoverage::Direct`] (a shipped Oxide output — the evidence
//! field names the CLI op or module), [`MatrixCoverage::Superset`]
//! (an Oxide format that subsumes the KiCad one — evidence names the
//! superset), or [`MatrixCoverage::Rationale`] (the role is carried by
//! another exchange format — evidence states which). The ambition
//! target "0 missing *evidence-backed* formats" is asserted by
//! `oxide-cli`'s matrix-diff test: every row must carry evidence.

/// How an Oxide surface covers a KiCad export format.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MatrixCoverage {
    /// A shipped Oxide output produces this format directly.
    Direct,
    /// An Oxide format subsumes it (modern superset).
    Superset,
    /// The role is carried by another exchange format (rationale).
    Rationale,
}

/// One matrix row: KiCad format → Oxide coverage + evidence.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MatrixRow {
    /// The KiCad job-handler format name (evidence:
    /// `reference/kicad-source-mirror/pcbnew/pcbnew_jobs_handler.cpp`).
    pub kicad_format: &'static str,
    pub coverage: MatrixCoverage,
    /// The Oxide surface that covers it — CLI op, module path, or the
    /// rationale sentence. Never empty: evidence is the point.
    pub evidence: &'static str,
}

/// The G5 matrix. Order mirrors the plan's format list.
pub const OUTPUT_MATRIX: &[MatrixRow] = &[
    MatrixRow {
        kicad_format: "3dpdf",
        coverage: MatrixCoverage::Rationale,
        evidence: "3D mesh ships as GLB (`oxide-cli export-glb`) + STEP \
                   (`oxide-cli mcad`); the 3D viewport renders live — the \
                   plan's B-phase dependency carries the role.",
    },
    MatrixRow {
        kicad_format: "brep",
        coverage: MatrixCoverage::Direct,
        evidence: "`oxide-cli mcad` writes the BREP solid as STEP (AP214).",
    },
    MatrixRow {
        kicad_format: "drill",
        coverage: MatrixCoverage::Direct,
        evidence: "Excellon NC drill (`outjob` drill section; \
                   `oxide-output::drill`).",
    },
    MatrixRow {
        kicad_format: "dxf",
        coverage: MatrixCoverage::Direct,
        evidence: "`oxide-cli mcad` writes DXF (`oxide-output::dxf`).",
    },
    MatrixRow {
        kicad_format: "gencad",
        coverage: MatrixCoverage::Rationale,
        evidence: "Gencad's role is generic NC-drill CAD exchange — \
                   carried by Excellon drill + DXF/STEP.",
    },
    MatrixRow {
        kicad_format: "gerbers",
        coverage: MatrixCoverage::Direct,
        evidence: "Gerber X2 (`oxide-cli cam`; `oxide-output::gerber`).",
    },
    MatrixRow {
        kicad_format: "glb",
        coverage: MatrixCoverage::Direct,
        evidence: "`oxide-cli export-glb` (own glTF 2.0 writer, B5).",
    },
    MatrixRow {
        kicad_format: "ipc2581",
        coverage: MatrixCoverage::Direct,
        evidence: "`oxide-cli ipc2581` (IPC-2581C package).",
    },
    MatrixRow {
        kicad_format: "ipcd356",
        coverage: MatrixCoverage::Superset,
        evidence: "IPC-2581 (`oxide-cli ipc2581`) subsumes IPC-D-356's \
                   bare-board test netlist role (2581 carries nets + \
                   stackup + impedance).",
    },
    MatrixRow {
        kicad_format: "odb",
        coverage: MatrixCoverage::Direct,
        evidence: "`oxide-cli odbpp` (ODB++ package).",
    },
    MatrixRow {
        kicad_format: "pdf",
        coverage: MatrixCoverage::Direct,
        evidence: "PDF writer (`oxide-output::pdf`) + Draftsman SVG sheet \
                   (`oxide-cli draftsman`, G1).",
    },
    MatrixRow {
        kicad_format: "ply",
        coverage: MatrixCoverage::Rationale,
        evidence: "PLY's role is mesh exchange for 3D print/DCC — \
                   carried by GLB (mesh) + STEP (solid).",
    },
    MatrixRow {
        kicad_format: "pos",
        coverage: MatrixCoverage::Direct,
        evidence: "`oxide-cli pick-and-place` (assembly pos CSV).",
    },
    MatrixRow {
        kicad_format: "ps",
        coverage: MatrixCoverage::Rationale,
        evidence: "PostScript's role is vector print — carried by SVG \
                   (Draftsman) + PDF.",
    },
    MatrixRow {
        kicad_format: "stats",
        coverage: MatrixCoverage::Direct,
        evidence: "`oxide-cli stats` board statistics report (G5).",
    },
];

/// Rows whose evidence is empty — must stay empty (ambition target).
pub fn rows_missing_evidence() -> Vec<&'static str> {
    OUTPUT_MATRIX
        .iter()
        .filter(|row| row.evidence.trim().is_empty())
        .map(|row| row.kicad_format)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_row_carries_evidence() {
        let missing = rows_missing_evidence();
        assert!(
            missing.is_empty(),
            "evidence-backed formats missing: {missing:?}"
        );
    }

    #[test]
    fn matrix_covers_the_plan_format_list() {
        // The plan's G5 list, verbatim — the matrix must name each.
        let expected = [
            "3dpdf", "brep", "drill", "dxf", "gencad", "gerbers", "glb", "ipc2581", "ipcd356",
            "odb", "pdf", "ply", "pos", "ps", "stats",
        ];
        for format in expected {
            assert!(
                OUTPUT_MATRIX.iter().any(|r| r.kicad_format == format),
                "matrix must cover '{format}'"
            );
        }
    }

    #[test]
    fn direct_and_superset_rows_name_real_cli_ops() {
        // Direct/Superset evidence must cite a shipped surface — a
        // row that names no op is a rationale hiding as coverage.
        for row in OUTPUT_MATRIX
            .iter()
            .filter(|r| r.coverage != MatrixCoverage::Rationale)
        {
            assert!(
                row.evidence.contains("oxide-cli") || row.evidence.contains("oxide-output"),
                "row '{}' names no shipped surface: {}",
                row.kicad_format,
                row.evidence
            );
        }
    }
}
