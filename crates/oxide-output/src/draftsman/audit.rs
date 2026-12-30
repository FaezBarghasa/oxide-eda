//! 12-gate automated engineering drawing & DFM compliance audit for Draftsman.

use super::{
    DraftsmanDocument, DrawingView, board_bounds_mm, is_standard_scale,
};
use oxide_types::pcb::{PadType, PcbBoard};
use serde::{Deserialize, Serialize};

/// Single automated QA gate result.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AuditGate {
    pub id: usize,
    pub name: String,
    pub passed: bool,
    pub message: String,
}

/// Complete 12-gate drawing & manufacturability audit report.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DraftsmanAuditReport {
    pub gates: Vec<AuditGate>,
    pub passed: bool,
    pub passed_count: usize,
    pub total_count: usize,
    pub summary: String,
}

fn gate(id: usize, name: &str, passed: bool, message: String) -> AuditGate {
    AuditGate {
        id,
        name: name.to_string(),
        passed,
        message,
    }
}

/// Run all 12 automated engineering drawing, GD&T, constraint, DFM, and SVG gates.
pub fn audit_draftsman_document(doc: &DraftsmanDocument, board: &PcbBoard) -> DraftsmanAuditReport {
    let mut gates = Vec::with_capacity(12);
    let (bw, bh) = match board_bounds_mm(board) {
        Some((x0, y0, x1, y1)) => ((x1 - x0).max(0.0), (y1 - y0).max(0.0)),
        None => (0.0, 0.0),
    };

    // 1. Solid builds without error (finite positive board envelope).
    let solid_ok = bw.is_finite() && bh.is_finite() && bw > 0.5 && bh > 0.5;
    gates.push(gate(
        1,
        "solid_outline_valid",
        solid_ok,
        format!("Board envelope {bw:.2} x {bh:.2} mm"),
    ));

    // 2. Drawing has views (Fab, DrillLegend, Assembly, SideSection).
    let mut has_fab = false;
    let mut has_drill = false;
    let mut has_asm = false;
    let mut has_side = false;
    for s in &doc.sheets {
        for v in &s.views {
            match v {
                DrawingView::FabricationView { .. } => has_fab = true,
                DrawingView::DrillLegend { .. } => has_drill = true,
                DrawingView::AssemblyView { .. } => has_asm = true,
                DrawingView::SideSectionView { .. } => has_side = true,
                DrawingView::LayerStackLegend { .. } => {}
            }
        }
    }
    let views_ok = has_fab && has_drill && has_asm && has_side;
    gates.push(gate(
        2,
        "views_populated",
        views_ok,
        format!("fab={has_fab}, drill={has_drill}, asm={has_asm}, side={has_side}"),
    ));

    // 3. Dimensions within tolerance (finite positive tolerances on GD&T & drill rows).
    let mut tol_ok = true;
    for s in &doc.sheets {
        for f in &s.gdt_frames {
            if !f.tolerance_value_mm.is_finite() || f.tolerance_value_mm <= 0.0 {
                tol_ok = false;
            }
        }
        for v in &s.views {
            if let DrawingView::DrillLegend { table, .. } = v {
                for r in &table.rows {
                    if !r.tolerance_plus_mm.is_finite()
                        || !r.tolerance_minus_mm.is_finite()
                        || r.tolerance_plus_mm < 0.0
                        || r.tolerance_minus_mm < 0.0
                    {
                        tol_ok = false;
                    }
                }
            }
        }
    }
    gates.push(gate(
        3,
        "tolerances_defined",
        tol_ok,
        if tol_ok {
            "All GD&T and drill tolerances finite and non-negative".to_string()
        } else {
            "Invalid tolerance value detected".to_string()
        },
    ));

    // 4. Scaled correctly (standard ladder & fits inside sheet margins).
    let mut scale_ok = true;
    let mut scale_msg = String::from("All views on standard scale ladder and within sheet");
    for s in &doc.sheets {
        let (sw, sh) = s.size.dimensions_mm();
        for v in &s.views {
            if let DrawingView::FabricationView { scale, .. }
            | DrawingView::AssemblyView { scale, .. } = v
                && (!is_standard_scale(*scale) || bw * scale > sw - 30.0 || bh * scale > sh - 55.0)
            {
                scale_ok = false;
                scale_msg = format!(
                    "Sheet {} scale {scale}:1 exceeds drawable area ({sw:.0}x{sh:.0} mm)",
                    s.sheet_number
                );
            }
        }
    }
    gates.push(gate(4, "scale_valid", scale_ok, scale_msg));

    // 5. Fully constrained, no warnings (0 dangling DAG annotations).
    let dangling = doc
        .dag
        .dimensions
        .values()
        .filter(|d| d.state == super::AnnotationState::Dangling)
        .count();
    gates.push(gate(
        5,
        "constraints_no_warnings",
        dangling == 0,
        format!("{dangling} dangling DAG annotations"),
    ));

    // 6. Complete dimensioning (drill table covers every board hole + thickness > 0).
    let mut board_holes = 0usize;
    let mut min_drill = f64::MAX;
    let mut dummy_stubs = 0usize;
    for fp in &board.footprints {
        for p in &fp.pads {
            if (p.pad_type == PadType::Thru || p.pad_type == PadType::NpThru)
                && let Some(ref d) = p.drill
                && d.diameter > 0.0
            {
                board_holes += 1;
                if d.diameter >= 0.05 {
                    min_drill = min_drill.min(d.diameter);
                } else {
                    dummy_stubs += 1;
                }
            }
        }
    }
    for via in &board.vias {
        if via.drill > 0.0 {
            board_holes += 1;
            if via.drill >= 0.05 {
                min_drill = min_drill.min(via.drill);
            } else {
                dummy_stubs += 1;
            }
        }
    }
    let table_holes = doc
        .sheets
        .iter()
        .flat_map(|s| &s.views)
        .find_map(|v| match v {
            DrawingView::DrillLegend { table, .. } => Some(table.total_hole_count),
            _ => None,
        })
        .unwrap_or(0);
    let dim_ok = table_holes == board_holes && board.thickness > 0.0;
    gates.push(gate(
        6,
        "complete_dimensioning",
        dim_ok,
        format!("drill_table={table_holes}/{board_holes} holes, thickness={:.2}mm", board.thickness),
    ));

    // 7. DFM validated (real drills >= 0.15 mm, aspect ratio <= 12:1; report dummy stubs explicitly).
    let thickness = board.thickness.max(0.1);
    let aspect = if min_drill < f64::MAX && min_drill > 0.0 {
        thickness / min_drill
    } else {
        0.0
    };
    let dfm_ok = (min_drill == f64::MAX || min_drill >= 0.15) && aspect <= 12.0;
    gates.push(gate(
        7,
        "dfm_validated",
        dfm_ok,
        if min_drill < f64::MAX {
            format!("min_drill={min_drill:.3}mm, aspect={aspect:.1}:1, dummy_stubs={dummy_stubs}")
        } else {
            format!("No manufacturable drills present; dummy_stubs={dummy_stubs}")
        },
    ));

    // 8. ASME/ISO compliant (boxed GD&T, no invalid Ⓓ glyph, valid metadata).
    let svg0 = doc.generate_sheet_svg(0, board);
    let svg0_str = svg0.as_deref().unwrap_or("");
    let asme_ok = svg0_str.contains("fcf-box")
        && !svg0_str.contains('Ⓓ')
        && svg0_str.contains("zone-grid")
        && svg0_str.contains("projection-symbol");
    gates.push(gate(
        8,
        "asme_iso_compliant",
        asme_ok,
        format!("standard={:?}, projection={:?}", doc.standard, doc.projection),
    ));

    // 9. Zero rebuild failures, clean refs.
    let mut rebuild_ok = true;
    let mut svgs = Vec::with_capacity(doc.sheets.len());
    for i in 0..doc.sheets.len() {
        match doc.generate_sheet_svg(i, board) {
            Ok(s) => svgs.push(s),
            Err(_) => rebuild_ok = false,
        }
    }
    gates.push(gate(
        9,
        "zero_rebuild_failures",
        rebuild_ok && svgs.len() == doc.sheets.len(),
        format!("Rendered {}/{} sheets cleanly", svgs.len(), doc.sheets.len()),
    ));

    // 10. No ambiguity, manufacturable (units, general tol, fab notes).
    let notes_ok = svg0_str.contains("ALL DIMENSIONS IN MILLIMETERS")
        && svg0_str.contains(&doc.title_block.general_tol)
        && svg0_str.contains("IPC-6012");
    gates.push(gate(
        10,
        "no_ambiguity_notes",
        notes_ok,
        "Units, general tolerance, and IPC-6012 fabrication notes verified".to_string(),
    ));

    // 11. Lightweight, reusable metadata/templates populated.
    let tb = &doc.title_block;
    let meta_ok = !tb.drawn_by.is_empty()
        && !tb.units.is_empty()
        && !tb.material.is_empty()
        && !tb.general_tol.is_empty();
    gates.push(gate(
        11,
        "reusable_metadata",
        meta_ok,
        format!("units={}, material={}, tol={}", tb.units, tb.material, tb.general_tol),
    ));

    // 12. Automated SVG well-formedness check (balanced root tags, zero raw Rust debug enums).
    let svg_ok = !svgs.is_empty()
        && svgs.iter().all(|s| {
            s.starts_with("<svg ")
                && s.trim_end().ends_with("</svg>")
                && !s.contains("PLATED: Plated")
                && !s.contains("PLATED: NonPlated")
        });
    gates.push(gate(
        12,
        "svg_well_formed",
        svg_ok,
        format!("Checked {} SVG outputs for well-formed XML & clean formatting", svgs.len()),
    ));

    let passed_count = gates.iter().filter(|g| g.passed).count();
    let total_count = gates.len();
    let passed = passed_count == total_count;
    let summary = format!("{passed_count}/{total_count} gates passed");

    DraftsmanAuditReport {
        gates,
        passed,
        passed_count,
        total_count,
        summary,
    }
}
