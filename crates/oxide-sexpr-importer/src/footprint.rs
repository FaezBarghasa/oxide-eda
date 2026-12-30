//! Standalone KiCad `.kicad_mod` footprint & `.pretty` library folder loader.
//!
//! Extracts pad definitions (position, size, drill) and `(model ...)` 3D
//! references including `(offset ...)`, `(scale ...)`, and `(rotate ...)`
//! transforms, reusing the existing S-expression parser (`crate::sexpr`).

use std::path::{Path, PathBuf};

use crate::sexpr::{SExpr, parse};

/// Parsed 3D model reference inside a `.kicad_mod` file.
#[derive(Debug, Clone, PartialEq)]
pub struct KicadModModel3D {
    pub path: String,
    pub offset_mm: [f64; 3],
    pub scale: [f64; 3],
    pub rotate_deg: [f64; 3],
}

impl Default for KicadModModel3D {
    fn default() -> Self {
        Self {
            path: String::new(),
            offset_mm: [0.0; 3],
            scale: [1.0; 3],
            rotate_deg: [0.0; 3],
        }
    }
}

/// Minimal parsed pad from a `.kicad_mod` file.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct KicadModPad {
    pub number: String,
    pub pad_type: String,
    pub shape: String,
    pub x_mm: f64,
    pub y_mm: f64,
    pub w_mm: f64,
    pub h_mm: f64,
    pub drill_mm: Option<f64>,
}

/// Standalone `.kicad_mod` footprint record.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct KicadModFootprint {
    pub name: String,
    pub pads: Vec<KicadModPad>,
    pub models: Vec<KicadModModel3D>,
}

fn atom_str(expr: &SExpr) -> Option<&str> {
    match expr {
        SExpr::Atom(s) | SExpr::Str(s) => Some(s.as_str()),
        SExpr::List(_) => None,
    }
}

fn atom_f64(expr: &SExpr) -> Option<f64> {
    atom_str(expr)?.parse::<f64>().ok()
}

fn find_child<'a>(list: &'a [SExpr], tag: &str) -> Option<&'a [SExpr]> {
    list.iter().find_map(|item| {
        if let SExpr::List(sub) = item
            && sub.first().and_then(atom_str) == Some(tag)
        {
            Some(sub.as_slice())
        } else {
            None
        }
    })
}

fn parse_xyz(parent: &[SExpr], tag: &str, default: [f64; 3]) -> [f64; 3] {
    let Some(sub) = find_child(parent, tag) else {
        return default;
    };
    let Some(xyz) = find_child(sub, "xyz") else {
        return default;
    };
    [
        xyz.get(1).and_then(atom_f64).unwrap_or(default[0]),
        xyz.get(2).and_then(atom_f64).unwrap_or(default[1]),
        xyz.get(3).and_then(atom_f64).unwrap_or(default[2]),
    ]
}

/// Parse a standalone `.kicad_mod` S-expression text.
pub fn parse_kicad_mod(text: &str) -> Result<KicadModFootprint, String> {
    let root = parse(text).map_err(|e| format!("kicad_mod parse error: {e}"))?;
    let SExpr::List(items) = root else {
        return Err("kicad_mod root must be an S-expression list".into());
    };
    let tag = items.first().and_then(atom_str).unwrap_or("");
    if tag != "footprint" && tag != "module" {
        return Err(format!("expected (footprint ...) or (module ...), got ({tag})"));
    }
    let name = items.get(1).and_then(atom_str).unwrap_or("").to_string();
    let mut fp = KicadModFootprint {
        name,
        pads: Vec::new(),
        models: Vec::new(),
    };
    for child in &items[2..] {
        let SExpr::List(sub) = child else { continue };
        match sub.first().and_then(atom_str) {
            Some("pad") => {
                let number = sub.get(1).and_then(atom_str).unwrap_or("").to_string();
                let pad_type = sub.get(2).and_then(atom_str).unwrap_or("").to_string();
                let shape = sub.get(3).and_then(atom_str).unwrap_or("").to_string();
                let (x_mm, y_mm) = find_child(sub, "at")
                    .map(|at| {
                        (
                            at.get(1).and_then(atom_f64).unwrap_or(0.0),
                            at.get(2).and_then(atom_f64).unwrap_or(0.0),
                        )
                    })
                    .unwrap_or((0.0, 0.0));
                let (w_mm, h_mm) = find_child(sub, "size")
                    .map(|sz| {
                        (
                            sz.get(1).and_then(atom_f64).unwrap_or(0.0),
                            sz.get(2).and_then(atom_f64).unwrap_or(0.0),
                        )
                    })
                    .unwrap_or((0.0, 0.0));
                let drill_mm = find_child(sub, "drill")
                    .and_then(|dr| dr.get(1).and_then(atom_f64))
                    .filter(|&d| d > 0.0);
                fp.pads.push(KicadModPad {
                    number,
                    pad_type,
                    shape,
                    x_mm,
                    y_mm,
                    w_mm,
                    h_mm,
                    drill_mm,
                });
            }
            Some("model") => {
                let path = sub.get(1).and_then(atom_str).unwrap_or("").to_string();
                fp.models.push(KicadModModel3D {
                    path,
                    offset_mm: parse_xyz(sub, "offset", [0.0; 3]),
                    scale: parse_xyz(sub, "scale", [1.0; 3]),
                    rotate_deg: parse_xyz(sub, "rotate", [0.0; 3]),
                });
            }
            _ => {}
        }
    }
    Ok(fp)
}

/// Scan a KiCad `.pretty` library folder for `*.kicad_mod` files and locate
/// any sibling `.3dshapes` directory with matching stem.
pub fn scan_pretty_folder(pretty_dir: &Path) -> Result<(Vec<KicadModFootprint>, Option<PathBuf>), String> {
    let entries = std::fs::read_dir(pretty_dir)
        .map_err(|e| format!("failed to read {}: {e}", pretty_dir.display()))?;
    let mut fps = Vec::new();
    for entry in entries.flatten() {
        let p = entry.path();
        if p.extension().and_then(|e| e.to_str()) == Some("kicad_mod") {
            let text = std::fs::read_to_string(&p)
                .map_err(|e| format!("failed to read {}: {e}", p.display()))?;
            fps.push(parse_kicad_mod(&text)?);
        }
    }
    let shapes_dir = pretty_dir.with_extension("3dshapes");
    let sibling_3d = shapes_dir.is_dir().then_some(shapes_dir);
    Ok((fps, sibling_3d))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_standalone_kicad_mod_with_model_trs() {
        let src = r#"
(footprint "R_0603_1608Metric"
  (pad "1" smd roundrect (at -0.825 0) (size 0.8 0.95))
  (pad "2" thru_hole circle (at 0.825 0) (size 1.2 1.2) (drill 0.6))
  (model "${KICAD9_3DMODEL_DIR}/Resistor_SMD.3dshapes/R_0603_1608Metric.wrl"
    (offset (xyz 0 0 0.05))
    (scale (xyz 1 1 1))
    (rotate (xyz 0 0 90))
  )
)
"#;
        let fp = parse_kicad_mod(src).expect("parse kicad_mod");
        assert_eq!(fp.name, "R_0603_1608Metric");
        assert_eq!(fp.pads.len(), 2);
        assert_eq!(fp.pads[1].drill_mm, Some(0.6));
        assert_eq!(fp.models.len(), 1);
        assert_eq!(fp.models[0].offset_mm, [0.0, 0.0, 0.05]);
        assert_eq!(fp.models[0].rotate_deg, [0.0, 0.0, 90.0]);
    }
}
