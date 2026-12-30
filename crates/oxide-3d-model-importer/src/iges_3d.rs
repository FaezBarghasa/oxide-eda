//! Clean-room IGES 3D entity reader (types 106, 110, 126, 128, 144).
//!
//! Reads fixed-column (80-char) IGES Global (`G`), Directory Entry (`D`), and
//! Parameter Data (`P`) sections for 3D curves/lines and trimmed-surface metadata.

#[derive(Debug, Clone, PartialEq)]
pub enum IgesEntity {
    /// Type 110: 3D line segment `(x1, y1, z1) → (x2, y2, z2)`.
    Line {
        start: [f64; 3],
        end: [f64; 3],
    },
    /// Type 106: 3D copious data / polyline points.
    Polyline {
        points: Vec<[f64; 3]>,
    },
    /// Type 126: Rational B-spline curve (degree & control-point count).
    BSplineCurve {
        degree: usize,
        control_points: usize,
    },
    /// Type 128: Rational B-spline surface header.
    BSplineSurface {
        degree_u: usize,
        degree_v: usize,
    },
    /// Type 144: Trimmed parametric surface reference.
    TrimmedSurface {
        surface_ptr: usize,
    },
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct IgesDocument {
    pub entities: Vec<IgesEntity>,
    pub raw_entity_counts: std::collections::BTreeMap<u32, usize>,
}

/// Parse 3D entities from an IGES ASCII string.
pub fn parse_iges_3d(text: &str) -> Result<IgesDocument, String> {
    let mut doc = IgesDocument::default();
    let mut param_lines: Vec<String> = Vec::new();
    for line in text.lines() {
        if line.len() < 73 {
            continue;
        }
        let section = line.as_bytes()[72] as char;
        if section == 'P' {
            let content = line[..64].trim();
            if !content.is_empty() {
                param_lines.push(content.to_string());
            }
        }
    }
    let joined = param_lines.join("");
    for record in joined.split(';') {
        let rec = record.trim();
        if rec.is_empty() {
            continue;
        }
        let toks: Vec<&str> = rec.split(',').map(str::trim).collect();
        let Ok(kind) = toks[0].parse::<u32>() else {
            continue;
        };
        *doc.raw_entity_counts.entry(kind).or_insert(0) += 1;
        match kind {
            110 if toks.len() >= 7 => {
                let p = |i: usize| toks[i].replace('D', "E").parse::<f64>().unwrap_or(0.0);
                doc.entities.push(IgesEntity::Line {
                    start: [p(1), p(2), p(3)],
                    end: [p(4), p(5), p(6)],
                });
            }
            106 if toks.len() >= 6 => {
                let count = toks[2].parse::<usize>().unwrap_or(0);
                let mut points = Vec::with_capacity(count);
                let mut idx = 4;
                for _ in 0..count {
                    if idx + 2 >= toks.len() {
                        break;
                    }
                    let x = toks[idx].replace('D', "E").parse::<f64>().unwrap_or(0.0);
                    let y = toks[idx + 1].replace('D', "E").parse::<f64>().unwrap_or(0.0);
                    let z = toks[idx + 2].replace('D', "E").parse::<f64>().unwrap_or(0.0);
                    points.push([x, y, z]);
                    idx += 3;
                }
                doc.entities.push(IgesEntity::Polyline { points });
            }
            126 if toks.len() >= 3 => {
                let k = toks[1].parse::<usize>().unwrap_or(0);
                let m = toks[2].parse::<usize>().unwrap_or(0);
                doc.entities.push(IgesEntity::BSplineCurve {
                    degree: m,
                    control_points: k + 1,
                });
            }
            128 if toks.len() >= 5 => {
                let m1 = toks[3].parse::<usize>().unwrap_or(0);
                let m2 = toks[4].parse::<usize>().unwrap_or(0);
                doc.entities.push(IgesEntity::BSplineSurface {
                    degree_u: m1,
                    degree_v: m2,
                });
            }
            144 if toks.len() >= 2 => {
                let ptr = toks[1].parse::<usize>().unwrap_or(0);
                doc.entities.push(IgesEntity::TrimmedSurface { surface_ptr: ptr });
            }
            _ => {}
        }
    }
    Ok(doc)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_iges_3d_line_and_bspline_and_trimmed_surface() {
        let p_line = |body: &str, seq: u32| format!("{body:<64}       1P{seq:>7}");
        let src = [
            p_line("110,0.0,0.0,0.0,10.0,5.0,2.5;", 1),
            p_line("126,3,3,0,0,1,0;", 2),
            p_line("128,3,3,3,3,0,0,1,0,0;", 3),
            p_line("144,3,0,0;", 4),
        ]
        .join("\n");
        let doc = parse_iges_3d(&src).expect("parse iges");
        assert_eq!(doc.entities.len(), 4);
        assert_eq!(
            doc.entities[0],
            IgesEntity::Line {
                start: [0.0, 0.0, 0.0],
                end: [10.0, 5.0, 2.5],
            }
        );
        assert_eq!(
            doc.entities[1],
            IgesEntity::BSplineCurve {
                degree: 3,
                control_points: 4
            }
        );
        assert_eq!(
            doc.entities[2],
            IgesEntity::BSplineSurface {
                degree_u: 3,
                degree_v: 3
            }
        );
        assert_eq!(doc.entities[3], IgesEntity::TrimmedSurface { surface_ptr: 3 });
    }
}
