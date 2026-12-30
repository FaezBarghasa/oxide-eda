//! `draftsman` — Live Associative Production Engineering & Drafting Engine.
//!
//! Conforms to Master Technical Directive §4.5, ASME Y14.5-2018, ISO 128, and ISO 5457:
//! - Bidirectional Associative Model with embedded `DrawingDagEngine`.
//! - Official ASME Y14.5 / ISO 1101 boxed GD&T Feature Control Frames (`Ⓜ`, `⌖`, `▱`, `⊥`).
//! - Multi-view engineering sheets: Fabrication (outline + drill symbols + auto W×H & datums),
//!   Side Section (thickness cross-section), Drill Legend Table, Layer Stackup, and Assembly View.
//! - Automated 12-gate compliance & DFM audit (`audit::audit_draftsman_document`).

pub mod audit;
pub mod dag_links;
pub mod drill_table;
pub mod gdt;

use oxide_types::pcb::{PadType, PcbBoard};
use serde::{Deserialize, Serialize};

pub use audit::{AuditGate, DraftsmanAuditReport, audit_draftsman_document};
pub use dag_links::{
    AnnotationState, AssociativeLinearDimension, DimensionTarget, DraftingError, DrawingDagEngine,
};
pub use drill_table::{DrillTable, DrillTableRow, HolePlating};
pub use gdt::{
    DatumReference, DimensionKind, FeatureControlFrame, GeometricCharacteristic, MaterialCondition,
    xml_escape,
};

/// Standard scale ladder per ISO 5455 / ASME Y14.1.
pub const STANDARD_SCALES: &[f64] = &[5.0, 2.0, 1.0, 0.5, 0.25, 0.2, 0.1];

/// Return true when `scale` matches a standard drafting scale ratio.
pub fn is_standard_scale(scale: f64) -> bool {
    STANDARD_SCALES.iter().any(|&s| (s - scale).abs() < 1e-6)
}

/// Pick the largest standard drafting scale that fits `(w_mm, h_mm)` inside `(max_w, max_h)`.
pub fn pick_standard_scale(w_mm: f64, h_mm: f64, max_w: f64, max_h: f64) -> f64 {
    let w = w_mm.max(1.0);
    let h = h_mm.max(1.0);
    for &s in STANDARD_SCALES {
        if w * s <= max_w && h * s <= max_h {
            return s;
        }
    }
    0.1
}

/// Drafting standard controlling GD&T symbols, notes, and title-block wording.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum DraftingStandard {
    #[default]
    AsmeY145,
    Iso128,
}

/// Orthographic projection convention symbol in the title block.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum ProjectionAngle {
    #[default]
    ThirdAngle,
    FirstAngle,
}

/// Reusable title-block metadata shared across drawing sheets.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TitleBlockMetadata {
    pub drawn_by: String,
    pub checked_by: String,
    pub date: String,
    pub units: String,
    pub material: String,
    pub finish: String,
    pub general_tol: String,
}

impl Default for TitleBlockMetadata {
    fn default() -> Self {
        Self {
            drawn_by: "Oxide-EDA".to_string(),
            checked_by: "QA".to_string(),
            date: "2026-12-31".to_string(),
            units: "MM".to_string(),
            material: "FR4 Tg150".to_string(),
            finish: "ENIG".to_string(),
            general_tol: "ISO 2768-mK (±0.10mm)".to_string(),
        }
    }
}

/// Standard Sheet Formats for Engineering Drawings (ASME & ISO).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SheetSize {
    A4Landscape,
    A3Landscape,
    A2Landscape,
    A1Landscape,
    A0Landscape,
    AnsiA,
    AnsiB,
    AnsiC,
    AnsiD,
    AnsiE,
}

impl SheetSize {
    /// Returns `(width_mm, height_mm)`.
    pub fn dimensions_mm(&self) -> (f64, f64) {
        match self {
            Self::A4Landscape => (297.0, 210.0),
            Self::A3Landscape => (420.0, 297.0),
            Self::A2Landscape => (594.0, 420.0),
            Self::A1Landscape => (841.0, 594.0),
            Self::A0Landscape => (1189.0, 841.0),
            Self::AnsiA => (279.4, 215.9),
            Self::AnsiB => (431.8, 279.4),
            Self::AnsiC => (558.8, 431.8),
            Self::AnsiD => (863.6, 558.8),
            Self::AnsiE => (1117.6, 863.6),
        }
    }
}

/// A Drawing View placed on a Draftsman sheet.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum DrawingView {
    /// Board Fabrication View showing outline, drilled holes, datum flags, and overall dims.
    FabricationView {
        title: String,
        position_mm: [f64; 2],
        scale: f64,
        show_dimensions: bool,
    },
    /// Board thickness cross-section side view with thickness callout.
    SideSectionView {
        title: String,
        position_mm: [f64; 2],
        width_mm: f64,
        thickness_mm: f64,
    },
    /// Board Assembly View showing component courtyards, designators, and pin-1 markers.
    AssemblyView {
        title: String,
        position_mm: [f64; 2],
        scale: f64,
        is_top_side: bool,
    },
    /// Bordered Fabrication Drill Table & Symbol Legend.
    DrillLegend {
        position_mm: [f64; 2],
        table: DrillTable,
    },
    /// Layer Stack Legend showing copper & dielectric thicknesses.
    LayerStackLegend { position_mm: [f64; 2] },
}

/// A single Draftsman drawing sheet.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DraftsmanSheet {
    pub sheet_number: usize,
    pub title: String,
    pub size: SheetSize,
    pub views: Vec<DrawingView>,
    pub dimensions: Vec<DimensionKind>,
    /// GD&T feature-control-frame callouts (ASME Y14.5 / ISO 128).
    pub gdt_frames: Vec<FeatureControlFrame>,
}

impl DraftsmanSheet {
    pub fn new(sheet_number: usize, title: &str, size: SheetSize) -> Self {
        Self {
            sheet_number,
            title: title.to_string(),
            size,
            views: Vec::new(),
            dimensions: Vec::new(),
            gdt_frames: Vec::new(),
        }
    }
}

/// Complete Draftsman Drawing Document (`.snxdraft`).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DraftsmanDocument {
    pub project_name: String,
    pub revision: String,
    pub company_name: String,
    #[serde(default)]
    pub standard: DraftingStandard,
    #[serde(default)]
    pub projection: ProjectionAngle,
    #[serde(default)]
    pub title_block: TitleBlockMetadata,
    #[serde(default)]
    pub dag: DrawingDagEngine,
    pub sheets: Vec<DraftsmanSheet>,
}

/// Compute board bounding box `(min_x, min_y, max_x, max_y)` in mm from outline, segments, pads, or vias.
pub fn board_bounds_mm(board: &PcbBoard) -> Option<(f64, f64, f64, f64)> {
    let mut mn_x = f64::MAX;
    let mut mn_y = f64::MAX;
    let mut mx_x = f64::MIN;
    let mut mx_y = f64::MIN;
    let mut touch = |x: f64, y: f64| {
        if x.is_finite() && y.is_finite() {
            mn_x = mn_x.min(x);
            mn_y = mn_y.min(y);
            mx_x = mx_x.max(x);
            mx_y = mx_y.max(y);
        }
    };
    for p in &board.outline {
        touch(p.x, p.y);
    }
    if board.outline.is_empty() {
        for s in &board.segments {
            touch(s.start.x, s.start.y);
            touch(s.end.x, s.end.y);
        }
        for fp in &board.footprints {
            touch(fp.position.x, fp.position.y);
            let a = (-fp.rotation).to_radians();
            let (ca, sa) = (a.cos(), a.sin());
            for pad in &fp.pads {
                let wx = fp.position.x + pad.position.x * ca - pad.position.y * sa;
                let wy = fp.position.y + pad.position.x * sa + pad.position.y * ca;
                touch(wx - pad.size.x * 0.5, wy - pad.size.y * 0.5);
                touch(wx + pad.size.x * 0.5, wy + pad.size.y * 0.5);
            }
        }
        for v in &board.vias {
            touch(v.position.x - v.diameter * 0.5, v.position.y - v.diameter * 0.5);
            touch(v.position.x + v.diameter * 0.5, v.position.y + v.diameter * 0.5);
        }
    }
    (mn_x < mx_x && mn_y < mx_y).then_some((mn_x, mn_y, mx_x, mx_y))
}

impl DraftsmanDocument {
    pub fn new(project_name: &str) -> Self {
        let mut doc = Self {
            project_name: project_name.to_string(),
            revision: "1.0".to_string(),
            company_name: "Oxide EDA Systems".to_string(),
            standard: DraftingStandard::AsmeY145,
            projection: ProjectionAngle::ThirdAngle,
            title_block: TitleBlockMetadata::default(),
            dag: DrawingDagEngine::new(),
            sheets: Vec::new(),
        };

        let mut sheet1 =
            DraftsmanSheet::new(1, "Fabrication & Drill Drawing", SheetSize::A3Landscape);
        sheet1.views.push(DrawingView::FabricationView {
            title: "BOARD FABRICATION VIEW".to_string(),
            position_mm: [120.0, 125.0],
            scale: 1.0,
            show_dimensions: true,
        });
        sheet1.views.push(DrawingView::SideSectionView {
            title: "SECTION A-A (THICKNESS)".to_string(),
            position_mm: [120.0, 212.0],
            width_mm: 90.0,
            thickness_mm: 1.6,
        });
        sheet1.views.push(DrawingView::DrillLegend {
            position_mm: [242.0, 30.0],
            table: DrillTable::default(),
        });
        sheet1.views.push(DrawingView::LayerStackLegend {
            position_mm: [242.0, 145.0],
        });
        sheet1.gdt_frames.push(FeatureControlFrame::new(
            GeometricCharacteristic::Flatness,
            0.100,
        ));
        sheet1.gdt_frames.push(FeatureControlFrame {
            primary_datum: Some(DatumReference {
                label: "A".to_string(),
                modifier: None,
            }),
            ..FeatureControlFrame::new(GeometricCharacteristic::Perpendicularity, 0.050)
        });
        doc.sheets.push(sheet1);

        let mut sheet2 = DraftsmanSheet::new(2, "Top Assembly Drawing", SheetSize::A3Landscape);
        sheet2.views.push(DrawingView::AssemblyView {
            title: "TOP SIDE ASSEMBLY VIEW".to_string(),
            position_mm: [160.0, 130.0],
            scale: 1.0,
            is_top_side: true,
        });
        doc.sheets.push(sheet2);
        doc
    }

    /// Live synchronization from updated PCB board layout (auto-scales views & updates drill table).
    pub fn sync_with_board(&mut self, board: &PcbBoard) {
        let new_drill_table = DrillTable::from_board(board);
        let bounds = board_bounds_mm(board);
        for sheet in &mut self.sheets {
            let (sw, sh) = sheet.size.dimensions_mm();
            for view in &mut sheet.views {
                match view {
                    DrawingView::DrillLegend { table, .. } => *table = new_drill_table.clone(),
                    DrawingView::FabricationView { scale, .. } => {
                        if let Some((x0, y0, x1, y1)) = bounds {
                            *scale = pick_standard_scale(x1 - x0, y1 - y0, sw * 0.42, sh * 0.48);
                        }
                    }
                    DrawingView::AssemblyView { scale, .. } => {
                        if let Some((x0, y0, x1, y1)) = bounds {
                            *scale = pick_standard_scale(x1 - x0, y1 - y0, sw * 0.65, sh * 0.62);
                        }
                    }
                    DrawingView::SideSectionView { thickness_mm, .. } => {
                        *thickness_mm = board.thickness.max(0.1);
                    }
                    DrawingView::LayerStackLegend { .. } => {}
                }
            }
        }
    }

    /// Render a Draftsman sheet to a compliant, escaped ASME Y14.5 / ISO 128 vector SVG.
    pub fn generate_sheet_svg(
        &self,
        sheet_index: usize,
        board: &PcbBoard,
    ) -> Result<String, String> {
        let sheet = self
            .sheets
            .get(sheet_index)
            .ok_or_else(|| format!("Sheet index {sheet_index} out of bounds"))?;
        let (w, h) = sheet.size.dimensions_mm();
        let mut svg = String::with_capacity(16384);

        svg.push_str(&format!(
            "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {w:.1} {h:.1}\" width=\"{w:.1}mm\" height=\"{h:.1}mm\">\n"
        ));
        svg.push_str("  <style>\n");
        svg.push_str("    .border { stroke: #111; stroke-width: 0.7; fill: none; }\n");
        svg.push_str("    .zone-grid { stroke: #444; stroke-width: 0.25; fill: none; }\n");
        svg.push_str("    .zone-txt { font-family: sans-serif; font-size: 3.0px; fill: #333; }\n");
        svg.push_str("    .title-block { stroke: #111; stroke-width: 0.45; fill: #fff; }\n");
        svg.push_str("    .label { font-family: sans-serif; font-size: 3.0px; fill: #111; }\n");
        svg.push_str("    .small { font-family: sans-serif; font-size: 2.3px; fill: #222; }\n");
        svg.push_str("    .title { font-family: sans-serif; font-size: 4.4px; font-weight: bold; fill: #000; }\n");
        svg.push_str("    .outline { stroke: #000; stroke-width: 0.5; fill: #f7faf8; }\n");
        svg.push_str("    .hole { stroke: #004488; stroke-width: 0.25; fill: #fff; }\n");
        svg.push_str("    .dim-line { stroke: #c02828; stroke-width: 0.22; fill: none; }\n");
        svg.push_str("    .dim-txt { font-family: sans-serif; font-size: 3.1px; fill: #a01818; }\n");
        svg.push_str("    .part-box { stroke: #1f4e79; stroke-width: 0.28; fill: #edf3f8; }\n");
        svg.push_str("    .refdes { font-family: monospace; font-size: 2.6px; fill: #111; }\n");
        svg.push_str("    .fcf-box { stroke: #000; stroke-width: 0.30; fill: #fff; }\n");
        svg.push_str("    .fcf-text { font-family: sans-serif; font-size: 3.2px; fill: #000; }\n");
        svg.push_str("    .table-cell { font-family: monospace; font-size: 2.5px; fill: #111; }\n");
        svg.push_str("    .table-grid { stroke: #222; stroke-width: 0.22; fill: none; }\n");
        svg.push_str("    .projection-symbol { stroke: #000; stroke-width: 0.3; fill: none; }\n");
        svg.push_str("  </style>\n");
        svg.push_str(&format!(
            "  <rect x=\"0\" y=\"0\" width=\"{w:.1}\" height=\"{h:.1}\" fill=\"#ffffff\" />\n"
        ));

        // ISO 5457 / ASME Y14.1 zoned border (outer 6mm + inner 12mm drawing frame).
        let (mx, my) = (10.0, 10.0);
        let (iw, ih) = (w - 20.0, h - 20.0);
        svg.push_str(&format!(
            "  <rect x=\"5\" y=\"5\" width=\"{:.1}\" height=\"{:.1}\" class=\"zone-grid\" />\n",
            w - 10.0,
            h - 10.0
        ));
        svg.push_str(&format!(
            "  <rect x=\"{mx:.1}\" y=\"{my:.1}\" width=\"{iw:.1}\" height=\"{ih:.1}\" class=\"border\" />\n"
        ));
        let cols = 8;
        for c in 1..=cols {
            let x_mid = mx + (iw / cols as f64) * (c as f64 - 0.5);
            svg.push_str(&format!(
                "  <text x=\"{x_mid:.1}\" y=\"8.6\" text-anchor=\"middle\" class=\"zone-txt\">{c}</text>\n"
            ));
            svg.push_str(&format!(
                "  <text x=\"{x_mid:.1}\" y=\"{:.1}\" text-anchor=\"middle\" class=\"zone-txt\">{c}</text>\n",
                h - 6.0
            ));
            if c < cols {
                let gx = mx + (iw / cols as f64) * c as f64;
                svg.push_str(&format!(
                    "  <line x1=\"{gx:.1}\" y1=\"5\" x2=\"{gx:.1}\" y2=\"10\" class=\"zone-grid\" />\n"
                ));
                svg.push_str(&format!(
                    "  <line x1=\"{gx:.1}\" y1=\"{:.1}\" x2=\"{gx:.1}\" y2=\"{:.1}\" class=\"zone-grid\" />\n",
                    h - 10.0,
                    h - 5.0
                ));
            }
        }
        let rows = ['F', 'E', 'D', 'C', 'B', 'A'];
        for (ri, rch) in rows.iter().enumerate() {
            let y_mid = my + (ih / rows.len() as f64) * (ri as f64 + 0.5) + 1.0;
            svg.push_str(&format!(
                "  <text x=\"7.5\" y=\"{y_mid:.1}\" text-anchor=\"middle\" class=\"zone-txt\">{rch}</text>\n"
            ));
            svg.push_str(&format!(
                "  <text x=\"{:.1}\" y=\"{y_mid:.1}\" text-anchor=\"middle\" class=\"zone-txt\">{rch}</text>\n",
                w - 7.5
            ));
        }

        // Views.
        for view in &sheet.views {
            match view {
                DrawingView::FabricationView {
                    title,
                    position_mm,
                    scale,
                    show_dimensions,
                } => {
                    render_fabrication_view(
                        &mut svg,
                        board,
                        title,
                        *position_mm,
                        *scale,
                        *show_dimensions,
                    );
                }
                DrawingView::SideSectionView {
                    title,
                    position_mm,
                    width_mm,
                    thickness_mm,
                } => {
                    render_side_section_view(&mut svg, title, *position_mm, *width_mm, *thickness_mm);
                }
                DrawingView::DrillLegend { position_mm, table } => {
                    render_drill_table(&mut svg, *position_mm, table);
                }
                DrawingView::LayerStackLegend { position_mm } => {
                    render_layer_stack(&mut svg, board, *position_mm);
                }
                DrawingView::AssemblyView {
                    title,
                    position_mm,
                    scale,
                    is_top_side,
                } => {
                    render_assembly_view(&mut svg, board, title, *position_mm, *scale, *is_top_side);
                }
            }
        }

        // Boxed GD&T callouts (ASME Y14.5 / ISO 1101).
        if !sheet.gdt_frames.is_empty() {
            let bx = 18.0;
            let by = h - 76.0;
            let std_lbl = match self.standard {
                DraftingStandard::AsmeY145 => "GD&T (ASME Y14.5-2018)",
                DraftingStandard::Iso128 => "GD&T (ISO 128 / ISO 1101)",
            };
            svg.push_str(&format!(
                "  <!-- GD&T Callouts -->\n  <text x=\"{bx:.1}\" y=\"{by:.1}\" class=\"title\">{}</text>\n",
                xml_escape(std_lbl)
            ));
            let mut fy = by + 3.0;
            for frame in &sheet.gdt_frames {
                svg.push_str(&frame.to_svg_box(bx, fy, 6.2));
                fy += 7.8;
            }
        }

        // Fabrication notes & general tolerance block (zero ambiguity).
        let nx = 18.0;
        let ny = h - 42.0;
        svg.push_str(&format!(
            "  <text x=\"{nx:.1}\" y=\"{ny:.1}\" class=\"title\">FABRICATION NOTES</text>\n"
        ));
        for (i, note) in [
            "1. ALL DIMENSIONS IN MILLIMETERS UNLESS OTHERWISE SPECIFIED.".to_string(),
            format!("2. GENERAL TOLERANCE: {}.", self.title_block.general_tol),
            format!(
                "3. IPC-6012 CLASS 2 | MATERIAL: {} | FINISH: {}.",
                self.title_block.material, self.title_block.finish
            ),
            format!(
                "4. NOMINAL BOARD THICKNESS: {:.2} mm ± 0.10 mm.",
                board.thickness.max(0.1)
            ),
        ]
        .iter()
        .enumerate()
        {
            svg.push_str(&format!(
                "  <text x=\"{nx:.1}\" y=\"{:.1}\" class=\"small\">{}</text>\n",
                ny + 5.0 + i as f64 * 4.0,
                xml_escape(note)
            ));
        }

        // Full multi-cell title block with projection cone symbol.
        let tb_x = w - 142.0;
        let tb_y = h - 46.0;
        let tb = &self.title_block;
        svg.push_str(&format!(
            "  <!-- Title Block -->\n  <rect x=\"{tb_x:.1}\" y=\"{tb_y:.1}\" width=\"132\" height=\"36\" class=\"title-block\" />\n"
        ));
        svg.push_str(&format!(
            "  <line x1=\"{tb_x:.1}\" y1=\"{:.1}\" x2=\"{:.1}\" y2=\"{:.1}\" class=\"table-grid\" />\n",
            tb_y + 12.0,
            tb_x + 132.0,
            tb_y + 12.0
        ));
        svg.push_str(&format!(
            "  <line x1=\"{tb_x:.1}\" y1=\"{:.1}\" x2=\"{:.1}\" y2=\"{:.1}\" class=\"table-grid\" />\n",
            tb_y + 24.0,
            tb_x + 132.0,
            tb_y + 24.0
        ));
        svg.push_str(&format!(
            "  <text x=\"{:.1}\" y=\"{:.1}\" class=\"title\">{}</text>\n",
            tb_x + 4.0,
            tb_y + 8.0,
            xml_escape(&self.project_name)
        ));
        svg.push_str(&format!(
            "  <text x=\"{:.1}\" y=\"{:.1}\" class=\"label\">SHEET {}: {}</text>\n",
            tb_x + 4.0,
            tb_y + 19.0,
            sheet.sheet_number,
            xml_escape(&sheet.title)
        ));
        svg.push_str(&format!(
            "  <text x=\"{:.1}\" y=\"{:.1}\" class=\"small\">REV: {} | {} | DRAWN: {} | DATE: {}</text>\n",
            tb_x + 4.0,
            tb_y + 29.0,
            xml_escape(&self.revision),
            xml_escape(&self.company_name),
            xml_escape(&tb.drawn_by),
            xml_escape(&tb.date),
        ));
        svg.push_str(&format!(
            "  <text x=\"{:.1}\" y=\"{:.1}\" class=\"small\">UNITS: {} | MAT: {} | FINISH: {}</text>\n",
            tb_x + 4.0,
            tb_y + 33.5,
            xml_escape(&tb.units),
            xml_escape(&tb.material),
            xml_escape(&tb.finish),
        ));
        // Projection cone symbol (3rd-angle / 1st-angle).
        let px = tb_x + 114.0;
        let py = tb_y + 6.0;
        svg.push_str(&format!(
            "  <g class=\"projection-symbol\">\n    <circle cx=\"{:.1}\" cy=\"{py:.1}\" r=\"3.0\" />\n    <circle cx=\"{:.1}\" cy=\"{py:.1}\" r=\"1.5\" />\n    <polygon points=\"{:.1},{:.1} {:.1},{:.1} {:.1},{:.1} {:.1},{:.1}\" />\n  </g>\n",
            if self.projection == ProjectionAngle::ThirdAngle { px + 8.0 } else { px },
            if self.projection == ProjectionAngle::ThirdAngle { px + 8.0 } else { px },
            if self.projection == ProjectionAngle::ThirdAngle { px - 6.0 } else { px + 5.0 }, py - 1.5,
            if self.projection == ProjectionAngle::ThirdAngle { px + 2.0 } else { px + 13.0 }, py - 3.0,
            if self.projection == ProjectionAngle::ThirdAngle { px + 2.0 } else { px + 13.0 }, py + 3.0,
            if self.projection == ProjectionAngle::ThirdAngle { px - 6.0 } else { px + 5.0 }, py + 1.5,
        ));

        svg.push_str("</svg>\n");
        Ok(svg)
    }
}

fn render_board_outline(svg: &mut String, board: &PcbBoard, ox: f64, oy: f64, scale: f64) -> (f64, f64, f64, f64) {
    let bounds = board_bounds_mm(board).unwrap_or((0.0, 0.0, 50.0, 40.0));
    let (x0, y0, x1, y1) = bounds;
    if board.outline.len() >= 3 {
        let pts: Vec<String> = board
            .outline
            .iter()
            .map(|p| format!("{:.2},{:.2}", ox + (p.x - x0) * scale, oy + (p.y - y0) * scale))
            .collect();
        svg.push_str(&format!(
            "  <polygon points=\"{}\" class=\"outline\" />\n",
            pts.join(" ")
        ));
    } else {
        svg.push_str(&format!(
            "  <rect x=\"{ox:.2}\" y=\"{oy:.2}\" width=\"{:.2}\" height=\"{:.2}\" class=\"outline\" />\n",
            (x1 - x0) * scale,
            (y1 - y0) * scale
        ));
    }
    bounds
}

fn render_fabrication_view(
    svg: &mut String,
    board: &PcbBoard,
    title: &str,
    pos: [f64; 2],
    scale: f64,
    show_dims: bool,
) {
    let (x0, y0, x1, y1) = board_bounds_mm(board).unwrap_or((0.0, 0.0, 50.0, 40.0));
    let bw = (x1 - x0) * scale;
    let bh = (y1 - y0) * scale;
    let ox = pos[0] - bw * 0.5;
    let oy = pos[1] - bh * 0.5;

    svg.push_str(&format!(
        "  <!-- Fabrication View -->\n  <text x=\"{ox:.1}\" y=\"{:.1}\" class=\"title\">{} (SCALE {scale}:1)</text>\n",
        oy - 12.0,
        xml_escape(title)
    ));
    render_board_outline(svg, board, ox, oy, scale);

    // Draw every drill hole (THT/NPTH pads + vias) with centerlines.
    for fp in &board.footprints {
        let a = (-fp.rotation).to_radians();
        let (ca, sa) = (a.cos(), a.sin());
        for pad in &fp.pads {
            if (pad.pad_type == PadType::Thru || pad.pad_type == PadType::NpThru)
                && let Some(ref d) = pad.drill
                && d.diameter > 0.0
            {
                let wx = fp.position.x + pad.position.x * ca - pad.position.y * sa;
                let wy = fp.position.y + pad.position.x * sa + pad.position.y * ca;
                let cx = ox + (wx - x0) * scale;
                let cy = oy + (wy - y0) * scale;
                let r = (d.diameter * 0.5 * scale).max(0.45);
                svg.push_str(&format!(
                    "  <circle cx=\"{cx:.2}\" cy=\"{cy:.2}\" r=\"{r:.2}\" class=\"hole\" />\n  <line x1=\"{:.2}\" y1=\"{cy:.2}\" x2=\"{:.2}\" y2=\"{cy:.2}\" stroke=\"#004488\" stroke-width=\"0.12\" />\n  <line x1=\"{cx:.2}\" y1=\"{:.2}\" x2=\"{cx:.2}\" y2=\"{:.2}\" stroke=\"#004488\" stroke-width=\"0.12\" />\n",
                    cx - r * 1.35, cx + r * 1.35, cy - r * 1.35, cy + r * 1.35
                ));
            }
        }
    }
    for via in &board.vias {
        if via.drill > 0.0 {
            let cx = ox + (via.position.x - x0) * scale;
            let cy = oy + (via.position.y - y0) * scale;
            let r = (via.drill * 0.5 * scale).max(0.35);
            svg.push_str(&format!(
                "  <circle cx=\"{cx:.2}\" cy=\"{cy:.2}\" r=\"{r:.2}\" class=\"hole\" />\n"
            ));
        }
    }

    if show_dims {
        let raw_w = x1 - x0;
        let raw_h = y1 - y0;
        // Horizontal overall width dimension above board.
        let dy = oy - 6.0;
        svg.push_str(&format!(
            "  <line x1=\"{ox:.2}\" y1=\"{:.2}\" x2=\"{ox:.2}\" y2=\"{dy:.2}\" class=\"dim-line\" />\n",
            oy - 1.0
        ));
        svg.push_str(&format!(
            "  <line x1=\"{:.2}\" y1=\"{:.2}\" x2=\"{:.2}\" y2=\"{dy:.2}\" class=\"dim-line\" />\n",
            ox + bw, oy - 1.0, ox + bw
        ));
        svg.push_str(&format!(
            "  <line x1=\"{ox:.2}\" y1=\"{dy:.2}\" x2=\"{:.2}\" y2=\"{dy:.2}\" class=\"dim-line\" />\n",
            ox + bw
        ));
        svg.push_str(&format!(
            "  <text x=\"{:.2}\" y=\"{:.2}\" text-anchor=\"middle\" class=\"dim-txt\">{raw_w:.2} ± 0.10</text>\n",
            ox + bw * 0.5, dy - 1.2
        ));
        // Vertical overall height dimension right of board.
        let dx = ox + bw + 7.0;
        svg.push_str(&format!(
            "  <line x1=\"{:.2}\" y1=\"{oy:.2}\" x2=\"{dx:.2}\" y2=\"{oy:.2}\" class=\"dim-line\" />\n",
            ox + bw + 1.0
        ));
        svg.push_str(&format!(
            "  <line x1=\"{:.2}\" y1=\"{:.2}\" x2=\"{dx:.2}\" y2=\"{:.2}\" class=\"dim-line\" />\n",
            ox + bw + 1.0, oy + bh, oy + bh
        ));
        svg.push_str(&format!(
            "  <line x1=\"{dx:.2}\" y1=\"{oy:.2}\" x2=\"{dx:.2}\" y2=\"{:.2}\" class=\"dim-line\" />\n",
            oy + bh
        ));
        svg.push_str(&format!(
            "  <text x=\"{:.2}\" y=\"{:.2}\" text-anchor=\"start\" class=\"dim-txt\">{raw_h:.2} ± 0.10</text>\n",
            dx + 2.2, oy + bh * 0.5 + 1.0
        ));
        // Datum flags [A], [B].
        svg.push_str(&format!(
            "  <rect x=\"{:.2}\" y=\"{:.2}\" width=\"5.5\" height=\"5.5\" class=\"fcf-box\" />\n  <text x=\"{:.2}\" y=\"{:.2}\" text-anchor=\"middle\" class=\"fcf-text\">A</text>\n",
            ox - 2.75, oy + bh + 3.0, ox, oy + bh + 6.9
        ));
        svg.push_str(&format!(
            "  <rect x=\"{:.2}\" y=\"{:.2}\" width=\"5.5\" height=\"5.5\" class=\"fcf-box\" />\n  <text x=\"{:.2}\" y=\"{:.2}\" text-anchor=\"middle\" class=\"fcf-text\">B</text>\n",
            ox - 9.0, oy + bh - 2.75, ox - 6.25, oy + bh + 1.1
        ));
    }
}

fn render_side_section_view(svg: &mut String, title: &str, pos: [f64; 2], width_mm: f64, thickness_mm: f64) {
    let x = pos[0] - width_mm * 0.5;
    let draw_h = (thickness_mm * 4.0).clamp(5.0, 14.0);
    let y = pos[1];
    svg.push_str(&format!(
        "  <!-- Side Section View -->\n  <text x=\"{x:.1}\" y=\"{:.1}\" class=\"title\">{}</text>\n",
        y - 3.0,
        xml_escape(title)
    ));
    svg.push_str(&format!(
        "  <rect x=\"{x:.1}\" y=\"{y:.1}\" width=\"{width_mm:.1}\" height=\"{draw_h:.1}\" fill=\"#c8dfcc\" stroke=\"#111\" stroke-width=\"0.4\" />\n"
    ));
    svg.push_str(&format!(
        "  <line x1=\"{x:.1}\" y1=\"{y:.1}\" x2=\"{:.1}\" y2=\"{y:.1}\" stroke=\"#b86b1a\" stroke-width=\"0.7\" />\n",
        x + width_mm
    ));
    svg.push_str(&format!(
        "  <line x1=\"{x:.1}\" y1=\"{:.1}\" x2=\"{:.1}\" y2=\"{:.1}\" stroke=\"#b86b1a\" stroke-width=\"0.7\" />\n",
        y + draw_h, x + width_mm, y + draw_h
    ));
    svg.push_str(&format!(
        "  <text x=\"{:.1}\" y=\"{:.1}\" class=\"dim-txt\">T = {thickness_mm:.2} ± 0.10 mm</text>\n",
        x + width_mm + 4.0,
        y + draw_h * 0.5 + 1.0
    ));
}

fn render_drill_table(svg: &mut String, pos: [f64; 2], table: &DrillTable) {
    let (tx, ty) = (pos[0], pos[1]);
    let cols = [12.0, 22.0, 22.0, 24.0, 16.0, 14.0, 28.0];
    let total_w: f64 = cols.iter().sum();
    let row_h = 5.2;
    svg.push_str(&format!(
        "  <!-- Drill Table Legend -->\n  <text x=\"{tx:.1}\" y=\"{:.1}\" class=\"title\">DRILL TABLE (TOTAL HOLES: {})</text>\n",
        ty - 2.0,
        table.total_hole_count
    ));
    let headers = ["SYM", "DIA mm", "DIA mil", "TOL mm", "TYPE", "QTY", "LAYERS"];
    let mut cx = tx;
    for (hdr, cw) in headers.iter().zip(cols.iter()) {
        svg.push_str(&format!(
            "  <rect x=\"{cx:.1}\" y=\"{ty:.1}\" width=\"{cw:.1}\" height=\"{row_h:.1}\" fill=\"#e8edf2\" stroke=\"#222\" stroke-width=\"0.25\" />\n"
        ));
        svg.push_str(&format!(
            "  <text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"middle\" class=\"table-cell\" font-weight=\"bold\">{hdr}</text>\n",
            cx + cw * 0.5,
            ty + 3.6
        ));
        cx += cw;
    }
    let mut ry = ty + row_h;
    for row in table.rows.iter().take(16) {
        let plating = match row.plating {
            HolePlating::Plated => "PTH",
            HolePlating::NonPlated => "NPTH",
        };
        let vals = [
            row.symbol_char.to_string(),
            format!("{:.3}", row.diameter_mm),
            format!("{:.1}", row.diameter_mil),
            format!("+{:.2}/-{:.2}", row.tolerance_plus_mm, row.tolerance_minus_mm),
            plating.to_string(),
            row.count.to_string(),
            row.layer_pair.clone(),
        ];
        let mut cx = tx;
        for (val, cw) in vals.iter().zip(cols.iter()) {
            svg.push_str(&format!(
                "  <rect x=\"{cx:.1}\" y=\"{ry:.1}\" width=\"{cw:.1}\" height=\"{row_h:.1}\" class=\"table-grid\" />\n"
            ));
            svg.push_str(&format!(
                "  <text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"middle\" class=\"table-cell\">{}</text>\n",
                cx + cw * 0.5,
                ry + 3.6,
                xml_escape(val)
            ));
            cx += cw;
        }
        ry += row_h;
    }
    let _ = total_w;
}

fn render_layer_stack(svg: &mut String, board: &PcbBoard, pos: [f64; 2]) {
    let (sx, sy) = (pos[0], pos[1]);
    svg.push_str(&format!(
        "  <!-- Layer Stack Legend -->\n  <text x=\"{sx:.1}\" y=\"{:.1}\" class=\"title\">LAYER STACKUP ({:.2} mm)</text>\n",
        sy - 2.0,
        board.thickness.max(0.1)
    ));
    let layers: Vec<String> = if board.layers.is_empty() {
        vec!["F.Cu".to_string(), "Core FR4".to_string(), "B.Cu".to_string()]
    } else {
        board
            .layers
            .iter()
            .filter(|l| l.name.ends_with(".Cu") || l.name.contains("Layer"))
            .map(|l| l.name.clone())
            .collect()
    };
    let mut cy = sy;
    for (i, lname) in layers.iter().take(10).enumerate() {
        let fill = if i % 2 == 0 { "#d9a05b" } else { "#b7d6bc" };
        svg.push_str(&format!(
            "  <rect x=\"{sx:.1}\" y=\"{cy:.1}\" width=\"60\" height=\"4.5\" fill=\"{fill}\" stroke=\"#222\" stroke-width=\"0.22\" />\n"
        ));
        svg.push_str(&format!(
            "  <text x=\"{:.1}\" y=\"{:.1}\" class=\"table-cell\">{}</text>\n",
            sx + 63.0,
            cy + 3.3,
            xml_escape(lname)
        ));
        cy += 5.0;
    }
}

fn render_assembly_view(
    svg: &mut String,
    board: &PcbBoard,
    title: &str,
    pos: [f64; 2],
    scale: f64,
    is_top_side: bool,
) {
    let side_str = if is_top_side { "TOP" } else { "BOTTOM" };
    let (x0, y0, x1, y1) = board_bounds_mm(board).unwrap_or((0.0, 0.0, 50.0, 40.0));
    let bw = (x1 - x0) * scale;
    let bh = (y1 - y0) * scale;
    let ox = pos[0] - bw * 0.5;
    let oy = pos[1] - bh * 0.5;
    svg.push_str(&format!(
        "  <!-- Assembly View -->\n  <text x=\"{ox:.1}\" y=\"{:.1}\" class=\"title\">{} ({side_str} SIDE, SCALE {scale}:1)</text>\n",
        oy - 8.0,
        xml_escape(title)
    ));
    render_board_outline(svg, board, ox, oy, scale);

    for fp in &board.footprints {
        let is_bot = fp.layer.to_ascii_lowercase().contains("bottom")
            || fp.layer.eq_ignore_ascii_case("b.cu");
        if is_top_side == is_bot {
            continue;
        }
        let cx = ox + (fp.position.x - x0) * scale;
        let cy = oy + (fp.position.y - y0) * scale;
        let (mut pw, mut ph) = (2.4 * scale, 2.0 * scale);
        if !fp.pads.is_empty() {
            let (mut mn_x, mut mn_y, mut mx_x, mut mx_y) = (f64::MAX, f64::MAX, f64::MIN, f64::MIN);
            for p in &fp.pads {
                mn_x = mn_x.min(p.position.x - p.size.x * 0.5);
                mn_y = mn_y.min(p.position.y - p.size.y * 0.5);
                mx_x = mx_x.max(p.position.x + p.size.x * 0.5);
                mx_y = mx_y.max(p.position.y + p.size.y * 0.5);
            }
            if mx_x > mn_x && mx_y > mn_y {
                pw = ((mx_x - mn_x) * scale).max(1.8);
                ph = ((mx_y - mn_y) * scale).max(1.4);
            }
        }
        let rad = (-fp.rotation).to_radians();
        let (cr, sr) = (rad.cos(), rad.sin());
        let hw = pw * 0.5;
        let hh = ph * 0.5;
        let corner = |lx: f64, ly: f64| -> String {
            format!("{:.2},{:.2}", cx + lx * cr - ly * sr, cy + lx * sr + ly * cr)
        };
        svg.push_str(&format!(
            "  <polygon points=\"{} {} {} {}\" class=\"part-box\" />\n",
            corner(-hw, -hh),
            corner(hw, -hh),
            corner(hw, hh),
            corner(-hw, hh),
        ));
        if let Some(p1) = fp.pads.iter().find(|p| p.number.trim() == "1") {
            let a = (-fp.rotation).to_radians();
            let (ca, sa) = (a.cos(), a.sin());
            let wx = fp.position.x + p1.position.x * ca - p1.position.y * sa;
            let wy = fp.position.y + p1.position.x * sa + p1.position.y * ca;
            svg.push_str(&format!(
                "  <circle cx=\"{:.2}\" cy=\"{:.2}\" r=\"0.55\" fill=\"#c02828\" />\n",
                ox + (wx - x0) * scale,
                oy + (wy - y0) * scale
            ));
        }
        svg.push_str(&format!(
            "  <text x=\"{cx:.2}\" y=\"{:.2}\" text-anchor=\"middle\" class=\"refdes\">{}</text>\n",
            cy + 0.9,
            xml_escape(&fp.reference)
        ));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_draftsman_document_creation_and_sync() {
        let mut doc = DraftsmanDocument::new("Smart_Sensor_Node");
        assert_eq!(doc.sheets.len(), 2);
        assert_eq!(doc.sheets[0].views.len(), 4);

        let mut board = PcbBoard::default();
        board.thickness = 1.6;
        board.outline = vec![
            oxide_types::pcb::Point::new(0.0, 0.0),
            oxide_types::pcb::Point::new(50.0, 0.0),
            oxide_types::pcb::Point::new(50.0, 40.0),
            oxide_types::pcb::Point::new(0.0, 40.0),
        ];
        board.vias.push(oxide_types::pcb::Via {
            uuid: uuid::Uuid::new_v4(),
            position: oxide_types::pcb::Point::new(10.0, 10.0),
            diameter: 0.6,
            drill: 0.3,
            layers: vec!["F.Cu".to_string(), "B.Cu".to_string()],
            net: 0,
            via_type: oxide_types::pcb::ViaType::Through,
            back_drill_depth_um: None,
            via_span: None,
        });

        doc.sync_with_board(&board);
        let report = audit_draftsman_document(&doc, &board);
        assert!(
            report.passed,
            "expected all 12 gates to pass: {:#?}",
            report.gates
        );
    }

    #[test]
    fn test_draftsman_sheet_svg_generation() {
        let mut doc = DraftsmanDocument::new("STM32_Core & Power");
        let mut board = PcbBoard::default();
        board.thickness = 1.6;
        board.outline = vec![
            oxide_types::pcb::Point::new(0.0, 0.0),
            oxide_types::pcb::Point::new(100.0, 0.0),
            oxide_types::pcb::Point::new(100.0, 60.0),
            oxide_types::pcb::Point::new(0.0, 60.0),
        ];
        doc.sync_with_board(&board);
        let svg = doc
            .generate_sheet_svg(0, &board)
            .expect("SVG generation should succeed");
        assert!(svg.contains("<svg") && svg.trim_end().ends_with("</svg>"));
        assert!(svg.contains("STM32_Core &amp; Power"), "must XML-escape &");
        assert!(svg.contains("DRILL TABLE"));
        assert!(svg.contains("fcf-box"), "must emit boxed GD&T SVG frames");
        assert!(svg.contains("zone-grid"), "must emit ISO 5457 zoned border");
        assert!(!svg.contains('Ⓓ'), "must never emit invalid Ⓓ glyph");
    }
}
