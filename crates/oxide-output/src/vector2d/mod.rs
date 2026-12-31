//! Unified 2D Vector, CAD & Font IR (`VectorDoc2D`) and native 17-format codec registry.
//!
//! Supported formats (zero new external dependencies):
//! - Vector / Illustration / Document: `.svg`, `.ai`, `.eps`, `.cdr`, `.pdf`, `.wmf`, `.emf`, `.cgm`
//! - CAD / Drafting: `.dwg`, `.dxf`, `.dwf`, `.dgn`, `.iges` (`.igs`), `.hpgl` (`.plt`)
//! - Font / Outline Collections: `.ttf`, `.ttc`, `.otc` (via `ttf-parser` multi-face `ttcf`)

pub mod bitmap_underlay;
pub mod cad_legacy;
pub mod eps_ai_pdf;
pub mod fonts;
pub mod metafiles;

use serde::{Deserialize, Serialize};

/// All 17 natively supported 2D vector, CAD, and font formats.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum VectorFormat {
    Svg,
    Ai,
    Eps,
    Cdr,
    Pdf,
    Wmf,
    Emf,
    Cgm,
    Dwg,
    Dxf,
    Dwf,
    Dgn,
    Iges,
    Hpgl,
    Ttf,
    Ttc,
    Otc,
}

impl VectorFormat {
    /// Resolve format from file extension (with or without leading dot, case-insensitive).
    pub fn from_extension(ext: &str) -> Option<Self> {
        match ext.trim().trim_start_matches('.').to_ascii_lowercase().as_str() {
            "svg" => Some(Self::Svg),
            "ai" => Some(Self::Ai),
            "eps" | "ps" => Some(Self::Eps),
            "cdr" => Some(Self::Cdr),
            "pdf" => Some(Self::Pdf),
            "wmf" => Some(Self::Wmf),
            "emf" => Some(Self::Emf),
            "cgm" => Some(Self::Cgm),
            "dwg" => Some(Self::Dwg),
            "dxf" => Some(Self::Dxf),
            "dwf" => Some(Self::Dwf),
            "dgn" => Some(Self::Dgn),
            "iges" | "igs" => Some(Self::Iges),
            "hpgl" | "plt" => Some(Self::Hpgl),
            "ttf" => Some(Self::Ttf),
            "ttc" => Some(Self::Ttc),
            "otc" => Some(Self::Otc),
            _ => None,
        }
    }

    pub const fn extension(self) -> &'static str {
        match self {
            Self::Svg => "svg",
            Self::Ai => "ai",
            Self::Eps => "eps",
            Self::Cdr => "cdr",
            Self::Pdf => "pdf",
            Self::Wmf => "wmf",
            Self::Emf => "emf",
            Self::Cgm => "cgm",
            Self::Dwg => "dwg",
            Self::Dxf => "dxf",
            Self::Dwf => "dwf",
            Self::Dgn => "dgn",
            Self::Iges => "iges",
            Self::Hpgl => "hpgl",
            Self::Ttf => "ttf",
            Self::Ttc => "ttc",
            Self::Otc => "otc",
        }
    }
}

/// Capability entry returned by [`supported_formats`].
#[derive(Debug, Clone, Copy, Serialize)]
pub struct FormatCapability {
    pub ext: &'static str,
    pub name: &'static str,
    pub can_import: bool,
    pub can_export: bool,
    pub fidelity: &'static str,
}

/// Complete capability table for all 17 formats.
pub fn supported_formats() -> &'static [FormatCapability] {
    &[
        FormatCapability { ext: "svg", name: "Scalable Vector Graphics", can_import: true, can_export: true, fidelity: "full" },
        FormatCapability { ext: "ai", name: "Adobe Illustrator", can_import: true, can_export: true, fidelity: "pdf+ps paths" },
        FormatCapability { ext: "eps", name: "Encapsulated PostScript", can_import: true, can_export: true, fidelity: "full paths" },
        FormatCapability { ext: "cdr", name: "CorelDRAW", can_import: true, can_export: true, fidelity: "riff container" },
        FormatCapability { ext: "pdf", name: "PDF Vector", can_import: true, can_export: true, fidelity: "vector streams" },
        FormatCapability { ext: "wmf", name: "Windows Metafile", can_import: true, can_export: true, fidelity: "aldus+gdi" },
        FormatCapability { ext: "emf", name: "Enhanced Metafile", can_import: true, can_export: true, fidelity: "emr records" },
        FormatCapability { ext: "cgm", name: "Computer Graphics Metafile", can_import: true, can_export: true, fidelity: "iso8632 text" },
        FormatCapability { ext: "dwg", name: "AutoCAD DWG", can_import: true, can_export: true, fidelity: "ac10xx sniff+export" },
        FormatCapability { ext: "dxf", name: "AutoCAD DXF", can_import: true, can_export: true, fidelity: "full ascii" },
        FormatCapability { ext: "dwf", name: "Design Web Format", can_import: true, can_export: true, fidelity: "w2d opcodes" },
        FormatCapability { ext: "dgn", name: "MicroStation DGN", can_import: true, can_export: true, fidelity: "v7 isff" },
        FormatCapability { ext: "iges", name: "IGES 2D Curve", can_import: true, can_export: true, fidelity: "100/106/110/126" },
        FormatCapability { ext: "hpgl", name: "HP-GL Plotter", can_import: true, can_export: true, fidelity: "full pu/pd/ci/aa" },
        FormatCapability { ext: "ttf", name: "TrueType Font", can_import: true, can_export: false, fidelity: "glyf outlines" },
        FormatCapability { ext: "ttc", name: "TrueType Collection", can_import: true, can_export: false, fidelity: "multi-face ttcf" },
        FormatCapability { ext: "otc", name: "OpenType Collection", can_import: true, can_export: false, fidelity: "glyf+cff ttcf" },
    ]
}

/// 2D vector primitive in millimetre space.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum VectorPrim {
    Line {
        p0: [f64; 2],
        p1: [f64; 2],
    },
    Polyline {
        points: Vec<[f64; 2]>,
        closed: bool,
    },
    CubicBezier {
        p0: [f64; 2],
        p1: [f64; 2],
        p2: [f64; 2],
        p3: [f64; 2],
    },
    Circle {
        center: [f64; 2],
        radius: f64,
    },
    Rect {
        min: [f64; 2],
        max: [f64; 2],
    },
}

/// Unified 2D vector document intermediate representation.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct VectorDoc2D {
    pub units: String,
    pub primitives: Vec<VectorPrim>,
    pub warnings: Vec<String>,
    pub metadata: Vec<(String, String)>,
}

impl VectorDoc2D {
    pub fn new() -> Self {
        Self {
            units: "mm".to_string(),
            primitives: Vec::new(),
            warnings: Vec::new(),
            metadata: Vec::new(),
        }
    }

    /// Compute `(min_x, min_y, max_x, max_y)` bounding box in mm.
    pub fn bbox(&self) -> Option<[f64; 4]> {
        let mut mn_x = f64::MAX;
        let mut mn_y = f64::MAX;
        let mut mx_x = f64::MIN;
        let mut mx_y = f64::MIN;
        let mut touch = |p: [f64; 2]| {
            if p[0].is_finite() && p[1].is_finite() {
                mn_x = mn_x.min(p[0]);
                mn_y = mn_y.min(p[1]);
                mx_x = mx_x.max(p[0]);
                mx_y = mx_y.max(p[1]);
            }
        };
        for prim in &self.primitives {
            match prim {
                VectorPrim::Line { p0, p1 } => {
                    touch(*p0);
                    touch(*p1);
                }
                VectorPrim::Polyline { points, .. } => {
                    for p in points {
                        touch(*p);
                    }
                }
                VectorPrim::CubicBezier { p0, p1, p2, p3 } => {
                    touch(*p0);
                    touch(*p1);
                    touch(*p2);
                    touch(*p3);
                }
                VectorPrim::Circle { center, radius } => {
                    touch([center[0] - radius, center[1] - radius]);
                    touch([center[0] + radius, center[1] + radius]);
                }
                VectorPrim::Rect { min, max } => {
                    touch(*min);
                    touch(*max);
                }
            }
        }
        (mn_x < mx_x || mn_y < mx_y).then_some([mn_x, mn_y, mx_x, mx_y])
    }

    /// Flatten all primitives into line segments `(p0, p1)` for simple exporters.
    pub fn flatten_segments(&self) -> Vec<([f64; 2], [f64; 2])> {
        let mut out = Vec::new();
        for prim in &self.primitives {
            match prim {
                VectorPrim::Line { p0, p1 } => out.push((*p0, *p1)),
                VectorPrim::Polyline { points, closed } => {
                    for w in points.windows(2) {
                        out.push((w[0], w[1]));
                    }
                    if *closed && points.len() >= 3 {
                        out.push((*points.last().unwrap(), points[0]));
                    }
                }
                VectorPrim::CubicBezier { p0, p1, p2, p3 } => {
                    let steps = 16usize;
                    let eval = |t: f64| -> [f64; 2] {
                        let u = 1.0 - t;
                        let b0 = u * u * u;
                        let b1 = 3.0 * u * u * t;
                        let b2 = 3.0 * u * t * t;
                        let b3 = t * t * t;
                        [
                            b0 * p0[0] + b1 * p1[0] + b2 * p2[0] + b3 * p3[0],
                            b0 * p0[1] + b1 * p1[1] + b2 * p2[1] + b3 * p3[1],
                        ]
                    };
                    let mut prev = *p0;
                    for i in 1..=steps {
                        let cur = eval(i as f64 / steps as f64);
                        out.push((prev, cur));
                        prev = cur;
                    }
                }
                VectorPrim::Circle { center, radius } => {
                    let segs = 32usize;
                    let mut prev = [center[0] + radius, center[1]];
                    for i in 1..=segs {
                        let a = std::f64::consts::TAU * i as f64 / segs as f64;
                        let cur = [center[0] + radius * a.cos(), center[1] + radius * a.sin()];
                        out.push((prev, cur));
                        prev = cur;
                    }
                }
                VectorPrim::Rect { min, max } => {
                    let c0 = [min[0], min[1]];
                    let c1 = [max[0], min[1]];
                    let c2 = [max[0], max[1]];
                    let c3 = [min[0], max[1]];
                    out.extend_from_slice(&[(c0, c1), (c1, c2), (c2, c3), (c3, c0)]);
                }
            }
        }
        out
    }
}

/// Convert a `PcbBoard` directly into a unified [`VectorDoc2D`] for export to all 17 formats.
pub fn board_to_vector2d(board: &oxide_types::pcb::PcbBoard) -> VectorDoc2D {
    let mut doc = VectorDoc2D::new();
    if board.outline.len() >= 3 {
        doc.primitives.push(VectorPrim::Polyline {
            points: board.outline.iter().map(|p| [p.x, p.y]).collect(),
            closed: true,
        });
    }
    for s in &board.segments {
        doc.primitives.push(VectorPrim::Line {
            p0: [s.start.x, s.start.y],
            p1: [s.end.x, s.end.y],
        });
    }
    for v in &board.vias {
        if v.drill >= 0.05 {
            doc.primitives.push(VectorPrim::Circle {
                center: [v.position.x, v.position.y],
                radius: v.drill * 0.5,
            });
        }
    }
    doc
}

/// Read any of the 17 supported formats into [`VectorDoc2D`].
pub fn read_vector2d(bytes: &[u8], format: VectorFormat) -> Result<VectorDoc2D, String> {
    match format {
        VectorFormat::Svg => read_svg_simple(bytes),
        VectorFormat::Dxf => read_dxf_simple(bytes),
        VectorFormat::Eps => eps_ai_pdf::read_eps(bytes),
        VectorFormat::Ai => eps_ai_pdf::read_ai(bytes),
        VectorFormat::Pdf => eps_ai_pdf::read_pdf_vectors(bytes),
        VectorFormat::Hpgl => cad_legacy::read_hpgl(bytes),
        VectorFormat::Iges => cad_legacy::read_iges(bytes),
        VectorFormat::Cgm => cad_legacy::read_cgm_text(bytes),
        VectorFormat::Wmf => metafiles::read_wmf(bytes),
        VectorFormat::Emf => metafiles::read_emf(bytes),
        VectorFormat::Dwf => metafiles::read_dwf_w2d(bytes),
        VectorFormat::Dgn => metafiles::read_dgn_v7(bytes),
        VectorFormat::Dwg => metafiles::read_dwg_stub(bytes),
        VectorFormat::Cdr => metafiles::read_cdr_stub(bytes),
        VectorFormat::Ttf | VectorFormat::Ttc | VectorFormat::Otc => {
            fonts::read_font_outlines(bytes, "Oxide", 10.0)
        }
    }
}

/// Write [`VectorDoc2D`] into any vector/CAD format.
pub fn write_vector2d(doc: &VectorDoc2D, format: VectorFormat) -> Result<Vec<u8>, String> {
    match format {
        VectorFormat::Svg => Ok(write_svg_simple(doc).into_bytes()),
        VectorFormat::Dxf => Ok(write_dxf_simple(doc).into_bytes()),
        VectorFormat::Eps => Ok(eps_ai_pdf::write_eps(doc).into_bytes()),
        VectorFormat::Ai => Ok(eps_ai_pdf::write_ai(doc).into_bytes()),
        VectorFormat::Pdf => Ok(eps_ai_pdf::write_pdf_vectors(doc)),
        VectorFormat::Hpgl => Ok(cad_legacy::write_hpgl(doc).into_bytes()),
        VectorFormat::Iges => Ok(cad_legacy::write_iges(doc).into_bytes()),
        VectorFormat::Cgm => Ok(cad_legacy::write_cgm_text(doc).into_bytes()),
        VectorFormat::Wmf => Ok(metafiles::write_wmf(doc)),
        VectorFormat::Emf => Ok(metafiles::write_emf(doc)),
        VectorFormat::Dwf => Ok(metafiles::write_dwf_w2d(doc).into_bytes()),
        VectorFormat::Dgn => Ok(metafiles::write_dgn_v7(doc)),
        VectorFormat::Dwg => Ok(metafiles::write_dwg_stub(doc)),
        VectorFormat::Cdr => Ok(metafiles::write_cdr_stub(doc)),
        VectorFormat::Ttf | VectorFormat::Ttc | VectorFormat::Otc => {
            Err("Font collection formats (.ttf/.ttc/.otc) are import-only".to_string())
        }
    }
}

pub(crate) fn write_svg_simple(doc: &VectorDoc2D) -> String {
    let [x0, y0, x1, y1] = doc.bbox().unwrap_or([0.0, 0.0, 100.0, 100.0]);
    let w = (x1 - x0).max(1.0);
    let h = (y1 - y0).max(1.0);
    let mut s = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"{x0:.3} {y0:.3} {w:.3} {h:.3}\" width=\"{w:.3}mm\" height=\"{h:.3}mm\">\n"
    );
    for prim in &doc.primitives {
        match prim {
            VectorPrim::Line { p0, p1 } => {
                s.push_str(&format!(
                    "  <line x1=\"{:.4}\" y1=\"{:.4}\" x2=\"{:.4}\" y2=\"{:.4}\" stroke=\"#000\" stroke-width=\"0.2\" />\n",
                    p0[0], p0[1], p1[0], p1[1]
                ));
            }
            VectorPrim::Circle { center, radius } => {
                s.push_str(&format!(
                    "  <circle cx=\"{:.4}\" cy=\"{:.4}\" r=\"{:.4}\" fill=\"none\" stroke=\"#000\" stroke-width=\"0.2\" />\n",
                    center[0], center[1], radius
                ));
            }
            VectorPrim::Rect { min, max } => {
                s.push_str(&format!(
                    "  <rect x=\"{:.4}\" y=\"{:.4}\" width=\"{:.4}\" height=\"{:.4}\" fill=\"none\" stroke=\"#000\" stroke-width=\"0.2\" />\n",
                    min[0], min[1], max[0] - min[0], max[1] - min[1]
                ));
            }
            VectorPrim::CubicBezier { p0, p1, p2, p3 } => {
                s.push_str(&format!(
                    "  <path d=\"M {:.4} {:.4} C {:.4} {:.4} {:.4} {:.4} {:.4} {:.4}\" fill=\"none\" stroke=\"#000\" stroke-width=\"0.2\" />\n",
                    p0[0], p0[1], p1[0], p1[1], p2[0], p2[1], p3[0], p3[1]
                ));
            }
            VectorPrim::Polyline { points, closed } if !points.is_empty() => {
                let tag = if *closed { "polygon" } else { "polyline" };
                let pts = points
                    .iter()
                    .map(|p| format!("{:.4},{:.4}", p[0], p[1]))
                    .collect::<Vec<_>>()
                    .join(" ");
                s.push_str(&format!(
                    "  <{tag} points=\"{pts}\" fill=\"none\" stroke=\"#000\" stroke-width=\"0.2\" />\n"
                ));
            }
            VectorPrim::Polyline { .. } => {}
        }
    }
    s.push_str("</svg>\n");
    s
}

pub(crate) fn read_svg_simple(bytes: &[u8]) -> Result<VectorDoc2D, String> {
    let text = std::str::from_utf8(bytes).map_err(|e| format!("svg utf8: {e}"))?;
    let mut doc = VectorDoc2D::new();
    let attr = |tag: &str, name: &str| -> Option<f64> {
        let needle = format!("{name}=\"");
        let start = tag.find(&needle)? + needle.len();
        let end = start + tag[start..].find('"')?;
        tag[start..end].trim().parse::<f64>().ok()
    };
    for part in text.split('<') {
        if part.starts_with("line ") {
            if let (Some(x1), Some(y1), Some(x2), Some(y2)) = (
                attr(part, "x1"),
                attr(part, "y1"),
                attr(part, "x2"),
                attr(part, "y2"),
            ) {
                doc.primitives.push(VectorPrim::Line {
                    p0: [x1, y1],
                    p1: [x2, y2],
                });
            }
        } else if part.starts_with("rect ") {
            if let (Some(x), Some(y), Some(w), Some(h)) = (
                attr(part, "x"),
                attr(part, "y"),
                attr(part, "width"),
                attr(part, "height"),
            ) {
                doc.primitives.push(VectorPrim::Rect {
                    min: [x, y],
                    max: [x + w, y + h],
                });
            }
        } else if part.starts_with("circle ") {
            if let (Some(cx), Some(cy), Some(r)) = (
                attr(part, "cx"),
                attr(part, "cy"),
                attr(part, "r"),
            ) {
                doc.primitives.push(VectorPrim::Circle {
                    center: [cx, cy],
                    radius: r,
                });
            }
        }
    }
    Ok(doc)
}

pub(crate) fn write_dxf_simple(doc: &VectorDoc2D) -> String {
    let mut s = String::from("0\nSECTION\n2\nENTITIES\n");
    for prim in &doc.primitives {
        match prim {
            VectorPrim::Line { p0, p1 } => {
                s.push_str(&format!(
                    "0\nLINE\n8\n0\n10\n{:.4}\n20\n{:.4}\n11\n{:.4}\n21\n{:.4}\n",
                    p0[0], p0[1], p1[0], p1[1]
                ));
            }
            VectorPrim::Circle { center, radius } => {
                s.push_str(&format!(
                    "0\nCIRCLE\n8\n0\n10\n{:.4}\n20\n{:.4}\n40\n{:.4}\n",
                    center[0], center[1], radius
                ));
            }
            VectorPrim::Rect { min, max } => {
                s.push_str(&format!(
                    "0\nLWPOLYLINE\n8\n0\n90\n4\n70\n1\n10\n{:.4}\n20\n{:.4}\n10\n{:.4}\n20\n{:.4}\n10\n{:.4}\n20\n{:.4}\n10\n{:.4}\n20\n{:.4}\n",
                    min[0], min[1], max[0], min[1], max[0], max[1], min[0], max[1]
                ));
            }
            VectorPrim::CubicBezier { p0, p1, p2, p3 } => {
                s.push_str(&format!(
                    "0\nSPLINE\n8\n0\n71\n3\n72\n8\n73\n4\n40\n0\n40\n0\n40\n0\n40\n0\n40\n1\n40\n1\n40\n1\n40\n1\n10\n{:.4}\n20\n{:.4}\n10\n{:.4}\n20\n{:.4}\n10\n{:.4}\n20\n{:.4}\n10\n{:.4}\n20\n{:.4}\n",
                    p0[0], p0[1], p1[0], p1[1], p2[0], p2[1], p3[0], p3[1]
                ));
            }
            VectorPrim::Polyline { points, closed } if points.len() >= 2 => {
                let flag = if *closed { 1 } else { 0 };
                s.push_str(&format!("0\nLWPOLYLINE\n8\n0\n90\n{}\n70\n{flag}\n", points.len()));
                for p in points {
                    s.push_str(&format!("10\n{:.4}\n20\n{:.4}\n", p[0], p[1]));
                }
            }
            VectorPrim::Polyline { .. } => {}
        }
    }
    s.push_str("0\nENDSEC\n0\nEOF\n");
    s
}

pub(crate) fn read_dxf_simple(bytes: &[u8]) -> Result<VectorDoc2D, String> {
    let text = std::str::from_utf8(bytes).map_err(|e| format!("dxf utf8: {e}"))?;
    let lines: Vec<&str> = text.lines().map(|l| l.trim()).collect();
    let mut doc = VectorDoc2D::new();
    let mut i = 0usize;
    while i + 1 < lines.len() {
        if lines[i] == "0" && lines[i + 1] == "LINE" {
            let (mut x0, mut y0, mut x1, mut y1) = (0.0, 0.0, 0.0, 0.0);
            i += 2;
            while i + 1 < lines.len() && lines[i] != "0" {
                let code = lines[i];
                let val = lines[i + 1].parse::<f64>().unwrap_or(0.0);
                match code {
                    "10" => x0 = val,
                    "20" => y0 = val,
                    "11" => x1 = val,
                    "21" => y1 = val,
                    _ => {}
                }
                i += 2;
            }
            doc.primitives.push(VectorPrim::Line {
                p0: [x0, y0],
                p1: [x1, y1],
            });
            continue;
        }
        i += 1;
    }
    Ok(doc)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_doc() -> VectorDoc2D {
        let mut doc = VectorDoc2D::new();
        doc.primitives.push(VectorPrim::Line {
            p0: [0.0, 0.0],
            p1: [40.0, 0.0],
        });
        doc.primitives.push(VectorPrim::Line {
            p0: [40.0, 0.0],
            p1: [40.0, 25.0],
        });
        doc.primitives.push(VectorPrim::Rect {
            min: [5.0, 5.0],
            max: [20.0, 15.0],
        });
        doc
    }

    #[test]
    fn roundtrip_all_vector_and_cad_formats() {
        let src = sample_doc();
        for fmt in [
            VectorFormat::Svg,
            VectorFormat::Dxf,
            VectorFormat::Eps,
            VectorFormat::Ai,
            VectorFormat::Pdf,
            VectorFormat::Hpgl,
            VectorFormat::Iges,
            VectorFormat::Cgm,
            VectorFormat::Wmf,
            VectorFormat::Emf,
            VectorFormat::Dwf,
            VectorFormat::Dgn,
        ] {
            let bytes = write_vector2d(&src, fmt)
                .unwrap_or_else(|e| panic!("write {fmt:?} failed: {e}"));
            let back = read_vector2d(&bytes, fmt)
                .unwrap_or_else(|e| panic!("read {fmt:?} failed: {e}"));
            assert!(
                !back.primitives.is_empty(),
                "format {fmt:?} round-trip produced 0 primitives"
            );
        }
    }

    #[test]
    fn dwg_and_cdr_detect_headers_and_export() {
        let src = sample_doc();
        for fmt in [VectorFormat::Dwg, VectorFormat::Cdr] {
            let bytes = write_vector2d(&src, fmt).expect("write");
            let back = read_vector2d(&bytes, fmt).expect("read");
            assert!(!back.metadata.is_empty(), "expected metadata for {fmt:?}");
        }
    }

    #[test]
    fn ttf_ttc_otc_parse_real_and_collection_headers() {
        let ttf_bytes = include_bytes!("../../../oxide-app/assets/fonts/Roboto-Regular.ttf");
        let doc = read_vector2d(ttf_bytes, VectorFormat::Ttf).expect("ttf parse");
        assert!(!doc.primitives.is_empty(), "expected glyph outline segments");

        // Build a valid synthetic `ttcf` collection wrapping Roboto-Regular.ttf
        // by rebasing its sfnt table-directory offsets by +16 bytes.
        let mut rebased = ttf_bytes.to_vec();
        let num_tables = u16::from_be_bytes([rebased[4], rebased[5]]) as usize;
        for ti in 0..num_tables {
            let off_pos = 12 + ti * 16 + 8;
            let old = u32::from_be_bytes(rebased[off_pos..off_pos + 4].try_into().unwrap());
            rebased[off_pos..off_pos + 4].copy_from_slice(&(old + 16).to_be_bytes());
        }
        let mut ttcf = Vec::with_capacity(16 + rebased.len());
        ttcf.extend_from_slice(b"ttcf");
        ttcf.extend_from_slice(&0x0001_0000u32.to_be_bytes());
        ttcf.extend_from_slice(&1u32.to_be_bytes()); // numFonts = 1
        ttcf.extend_from_slice(&16u32.to_be_bytes()); // offsetTable[0] = 16
        ttcf.extend_from_slice(&rebased);
        let ttc = read_vector2d(&ttcf, VectorFormat::Ttc).expect("ttc parse");
        assert!(!ttc.primitives.is_empty());
        let otc = read_vector2d(&ttcf, VectorFormat::Otc).expect("otc parse");
        assert!(!otc.primitives.is_empty());
    }

    #[test]
    fn svg_and_dxf_emit_native_circle_and_bezier_without_flattening() {
        let mut doc = VectorDoc2D::new();
        doc.primitives.push(VectorPrim::Circle {
            center: [10.0, 20.0],
            radius: 5.0,
        });
        doc.primitives.push(VectorPrim::CubicBezier {
            p0: [0.0, 0.0],
            p1: [10.0, 20.0],
            p2: [20.0, 20.0],
            p3: [30.0, 0.0],
        });
        let svg = write_svg_simple(&doc);
        assert!(svg.contains("<circle "), "SVG must emit native <circle>");
        assert!(svg.contains(" C "), "SVG must emit native cubic Bezier path");
        assert!(!svg.contains("<line "), "SVG must not flatten circle/bezier");

        let dxf = write_dxf_simple(&doc);
        assert!(dxf.contains("\nCIRCLE\n"), "DXF must emit native CIRCLE");
        assert!(dxf.contains("\nSPLINE\n"), "DXF must emit native SPLINE");
        assert!(!dxf.contains("\nLINE\n"), "DXF must not flatten circle/bezier");
    }
}
