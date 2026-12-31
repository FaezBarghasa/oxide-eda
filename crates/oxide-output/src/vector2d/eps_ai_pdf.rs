//! Native EPS, Adobe Illustrator (`.ai`), and PDF 2D vector codecs.

use super::{VectorDoc2D, VectorPrim};

pub fn write_eps(doc: &VectorDoc2D) -> String {
    let [x0, y0, x1, y1] = doc.bbox().unwrap_or([0.0, 0.0, 100.0, 100.0]);
    let mut s = format!(
        "%!PS-Adobe-3.0 EPSF-3.0\n%%BoundingBox: {} {} {} {}\n%%Creator: Oxide-EDA\nnewpath\n",
        x0.floor() as i64,
        y0.floor() as i64,
        x1.ceil() as i64,
        y1.ceil() as i64
    );
    for prim in &doc.primitives {
        match prim {
            VectorPrim::Line { p0, p1 } => {
                s.push_str(&format!(
                    "{:.3} {:.3} moveto {:.3} {:.3} lineto\n",
                    p0[0], p0[1], p1[0], p1[1]
                ));
            }
            VectorPrim::CubicBezier { p0, p1, p2, p3 } => {
                s.push_str(&format!(
                    "{:.3} {:.3} moveto {:.3} {:.3} {:.3} {:.3} {:.3} {:.3} curveto\n",
                    p0[0], p0[1], p1[0], p1[1], p2[0], p2[1], p3[0], p3[1]
                ));
            }
            VectorPrim::Circle { center, radius } => {
                s.push_str(&format!(
                    "{:.3} {:.3} {:.3} 0 360 arc closepath\n",
                    center[0], center[1], radius
                ));
            }
            VectorPrim::Arc {
                center,
                radius,
                start_deg,
                sweep_deg,
            } => {
                let end_deg = start_deg + sweep_deg;
                s.push_str(&format!(
                    "{:.3} {:.3} {:.3} {:.3} {:.3} arc\n",
                    center[0], center[1], radius, start_deg, end_deg
                ));
            }
            VectorPrim::Polyline { points, closed } => {
                if let Some((first, rest)) = points.split_first() {
                    s.push_str(&format!("{:.3} {:.3} moveto\n", first[0], first[1]));
                    for p in rest {
                        s.push_str(&format!("{:.3} {:.3} lineto\n", p[0], p[1]));
                    }
                    if *closed {
                        s.push_str("closepath\n");
                    }
                }
            }
            _ => {
                let sub = VectorDoc2D {
                    primitives: vec![prim.clone()],
                };
                for (p0, p1) in sub.flatten_segments() {
                    s.push_str(&format!(
                        "{:.3} {:.3} moveto {:.3} {:.3} lineto\n",
                        p0[0], p0[1], p1[0], p1[1]
                    ));
                }
            }
        }
    }
    s.push_str("stroke\nshowpage\n%%EOF\n");
    s
}

pub fn read_eps(bytes: &[u8]) -> Result<VectorDoc2D, String> {
    let text = std::str::from_utf8(bytes).map_err(|e| format!("eps utf8: {e}"))?;
    let mut doc = VectorDoc2D::new();
    let mut cur: Option<[f64; 2]> = None;
    let mut stack: Vec<f64> = Vec::new();
    for tok in text.split_whitespace() {
        if let Ok(v) = tok.parse::<f64>() {
            stack.push(v);
            continue;
        }
        match tok {
            "moveto" | "m" if stack.len() >= 2 => {
                let y = stack.pop().unwrap();
                let x = stack.pop().unwrap();
                cur = Some([x, y]);
            }
            "lineto" | "l" if stack.len() >= 2 => {
                let y = stack.pop().unwrap();
                let x = stack.pop().unwrap();
                if let Some(p0) = cur {
                    doc.primitives.push(VectorPrim::Line { p0, p1: [x, y] });
                }
                cur = Some([x, y]);
            }
            "curveto" | "c" if stack.len() >= 6 => {
                let y3 = stack.pop().unwrap();
                let x3 = stack.pop().unwrap();
                let y2 = stack.pop().unwrap();
                let x2 = stack.pop().unwrap();
                let y1 = stack.pop().unwrap();
                let x1 = stack.pop().unwrap();
                if let Some(p0) = cur {
                    doc.primitives.push(VectorPrim::CubicBezier {
                        p0,
                        p1: [x1, y1],
                        p2: [x2, y2],
                        p3: [x3, y3],
                    });
                }
                cur = Some([x3, y3]);
            }
            _ => {}
        }
    }
    Ok(doc)
}

pub fn write_ai(doc: &VectorDoc2D) -> String {
    let mut s = write_eps(doc);
    s.insert_str(0, "%%Title: Oxide-EDA Illustrator Compatible\n");
    s
}

pub fn read_ai(bytes: &[u8]) -> Result<VectorDoc2D, String> {
    if bytes.starts_with(b"%PDF-") {
        read_pdf_vectors(bytes)
    } else {
        read_eps(bytes)
    }
}

pub fn write_pdf_vectors(doc: &VectorDoc2D) -> Vec<u8> {
    let [x0, y0, x1, y1] = doc.bbox().unwrap_or([0.0, 0.0, 100.0, 100.0]);
    let mut stream = String::from("0.5 w\n");
    for prim in &doc.primitives {
        match prim {
            VectorPrim::Line { p0, p1 } => {
                stream.push_str(&format!(
                    "{:.3} {:.3} m {:.3} {:.3} l S\n",
                    p0[0], p0[1], p1[0], p1[1]
                ));
            }
            VectorPrim::CubicBezier { p0, p1, p2, p3 } => {
                stream.push_str(&format!(
                    "{:.3} {:.3} m {:.3} {:.3} {:.3} {:.3} {:.3} {:.3} c S\n",
                    p0[0], p0[1], p1[0], p1[1], p2[0], p2[1], p3[0], p3[1]
                ));
            }
            _ => {
                let sub = VectorDoc2D {
                    primitives: vec![prim.clone()],
                };
                for (p0, p1) in sub.flatten_segments() {
                    stream.push_str(&format!(
                        "{:.3} {:.3} m {:.3} {:.3} l S\n",
                        p0[0], p0[1], p1[0], p1[1]
                    ));
                }
            }
        }
    }
    let pdf = format!(
        "%PDF-1.4\n1 0 obj\n<< /Type /Catalog /Pages 2 0 R >>\nendobj\n2 0 obj\n<< /Type /Pages /Kids [3 0 R] /Count 1 >>\nendobj\n3 0 obj\n<< /Type /Page /Parent 2 0 R /MediaBox [{x0:.2} {y0:.2} {x1:.2} {y1:.2}] /Contents 4 0 R >>\nendobj\n4 0 obj\n<< /Length {} >>\nstream\n{stream}endstream\nendobj\n%%EOF\n",
        stream.len()
    );
    pdf.into_bytes()
}

pub fn read_pdf_vectors(bytes: &[u8]) -> Result<VectorDoc2D, String> {
    let text = String::from_utf8_lossy(bytes);
    if !text.contains("%PDF-") {
        return Err("missing %PDF- header".to_string());
    }
    // Reuse the path-token scanner (`m`, `l`, `c`).
    let body = if let Some(s) = text.find("stream") {
        let rest = &text[s + 6..];
        let e = rest.find("endstream").unwrap_or(rest.len());
        &rest[..e]
    } else {
        text.as_ref()
    };
    read_eps(body.as_bytes())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn eps_and_pdf_emit_native_curves_without_flattening() {
        let doc = VectorDoc2D {
            primitives: vec![
                VectorPrim::Circle {
                    center: [10.0, 20.0],
                    radius: 5.0,
                },
                VectorPrim::Arc {
                    center: [0.0, 0.0],
                    radius: 8.0,
                    start_deg: 0.0,
                    sweep_deg: 90.0,
                },
                VectorPrim::CubicBezier {
                    p0: [0.0, 0.0],
                    p1: [2.0, 5.0],
                    p2: [6.0, 5.0],
                    p3: [8.0, 0.0],
                },
            ],
        };
        let eps = write_eps(&doc);
        assert!(eps.contains("0 360 arc closepath"), "EPS must preserve native Circle");
        assert!(eps.contains("0.000 90.000 arc"), "EPS must preserve native Arc");
        assert!(eps.contains("curveto"), "EPS must preserve native CubicBezier");

        let pdf = String::from_utf8_lossy(&write_pdf_vectors(&doc)).to_string();
        assert!(pdf.contains(" c S"), "PDF must preserve native cubic Bezier operator");
    }
}
