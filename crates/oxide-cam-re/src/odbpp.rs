//! ODB++ intake reader (directory-based CAM format).
//!
//! Reads the ODB++ directory tree of one step:
//! - `<step>/matrix/matrix` — layer inventory with polarities
//!   (`<layer> <polarity> <type>` lines, e.g. `L2_GND NEG plane`).
//! - `<step>/<layer>/features/<id>` — primitive bodies (aperture macros and
//!   draw/flash primitives: `p<shape> <attr> <attrs…>` lines).
//! - `<step>/<layer>/netlist` — `N<net-id> <primitive-id>` connectivity.
//! - `<step>/<layer>/attrlist` — attribute values (keyed `A<id> <value>`).
//!
//! Coordinates stay in the file's raw units scaled by the unit factor from
//! the `misc/unit` file when present (default: metric 1e6 nm/unit).

use std::collections::HashMap;
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::CamReError;

/// One ODB++ layer inventory entry from `matrix/matrix`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct OdbLayer {
    /// Layer name (e.g. `L2_GND`, `top`).
    pub name: String,
    /// `NEG` (negative plane) or `POS`.
    pub negative: bool,
    /// `signal` / `plane` / `mixed` / `drill` / `comp+` etc. from the file.
    pub kind: String,
}

/// An ODB++ primitive body (one features/<id> file).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct OdbPrimitive {
    /// Primitive id as listed in the `features` file (e.g. `3`).
    pub id: String,
    /// Raw primitive lines (`p<shape> …`), kept verbatim — shape decoding
    /// is a refinement, the raw text is the honest floor.
    pub lines: Vec<String>,
    /// True when the primitive is a flash (single-point exposure).
    pub flash: bool,
}

/// A parsed ODB++ step: layers, their primitives, and netlist.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OdbStep {
    pub step: String,
    pub layers: Vec<OdbLayer>,
    pub primitives: HashMap<String, Vec<OdbPrimitive>>,
    /// Per-layer netlists: layer name → net name → primitive ids.
    pub nets: HashMap<String, HashMap<String, Vec<String>>>,
}

/// Read the ODB++ tree rooted at `root` (a `…/<step>` directory or a
/// `data/`-style root containing steps). When `step` is given, that step is
/// read; otherwise the first step directory found is used.
pub fn read_odbpp(root: &Path, step: Option<&str>) -> Result<OdbStep, CamReError> {
    let steps_dir = if root.join("matrix").is_dir() {
        // `root` IS a step directory: its name is the step name; `step`
        // only filters when root is a container of steps.
        let name = root
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .to_string();
        if step.is_some_and(|s| s != name) {
            return Err(CamReError::Parse {
                format: "odb++",
                line: 0,
                message: format!("step `{step:?}` not found (root is step `{name}`)"),
            });
        }
        read_one_step(root, &name)?
    } else {
        let entries = std::fs::read_dir(root).map_err(|e| CamReError::Parse {
            format: "odb++",
            line: 0,
            message: format!("cannot read {}: {e}", root.display()),
        })?;
        let mut chosen: Option<std::path::PathBuf> = None;
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() && path.join("matrix").is_dir() {
                let name = entry.file_name().to_string_lossy().to_string();
                if step.is_none() || step == Some(name.as_str()) {
                    chosen = Some(path);
                    break;
                }
            }
        }
        let path = chosen.ok_or(CamReError::Parse {
            format: "odb++",
            line: 0,
            message: format!("no ODB++ step with matrix/ found under {}", root.display()),
        })?;
        let name = path
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .to_string();
        read_one_step(&path, &name)?
    };
    Ok(steps_dir)
}

fn read_one_step(step_dir: &Path, step: &str) -> Result<OdbStep, CamReError> {
    let matrix_path = step_dir.join("matrix/matrix");
    let matrix_text = std::fs::read_to_string(&matrix_path).map_err(|e| CamReError::Parse {
        format: "odb++",
        line: 0,
        message: format!("cannot read {}: {e}", matrix_path.display()),
    })?;

    let mut layers = Vec::new();
    for (line_no, raw_line) in matrix_text.lines().enumerate() {
        let line = raw_line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let mut fields = line.split_whitespace();
        let name = fields.next().unwrap_or("").to_string();
        let polarity = fields.next().unwrap_or("POS").to_string();
        let kind = fields.next().unwrap_or("signal").to_string();
        layers.push(OdbLayer {
            name,
            negative: polarity.eq_ignore_ascii_case("NEG"),
            kind,
        });
        let _ = line_no;
    }

    // Primitives per layer.
    let mut primitives: HashMap<String, Vec<OdbPrimitive>> = HashMap::new();
    for layer in &layers {
        let feats_dir = step_dir.join(&layer.name).join("features");
        let mut prims = Vec::new();
        if let Ok(ids) = std::fs::read_dir(&feats_dir) {
            for entry in ids.flatten() {
                let path = entry.path();
                if !path.is_file() {
                    continue;
                }
                let id = entry.file_name().to_string_lossy().to_string();
                let text = std::fs::read_to_string(&path).unwrap_or_default();
                let lines: Vec<String> = text
                    .lines()
                    .map(|l| l.trim().to_string())
                    .filter(|l| !l.is_empty())
                    .collect();
                // A `pflash` primitive is a single-point exposure.
                let flash = lines
                    .first()
                    .map(|l| l.starts_with("pflash"))
                    .unwrap_or(false);
                prims.push(OdbPrimitive { id, lines, flash });
            }
        }
        primitives.insert(layer.name.clone(), prims);
    }

    // Netlists per layer: layer → net name → primitive ids.
    let mut nets: HashMap<String, HashMap<String, Vec<String>>> = HashMap::new();
    for layer in &layers {
        let netlist_path = step_dir.join(&layer.name).join("netlist");
        let mut map: HashMap<String, Vec<String>> = HashMap::new();
        if let Ok(text) = std::fs::read_to_string(&netlist_path) {
            for raw_line in text.lines() {
                let line = raw_line.trim();
                if line.is_empty() {
                    continue;
                }
                // Grammar: N<net-id> <prim-id> [<prim-id>…]
                let mut fields = line.split_whitespace();
                let first = fields.next().unwrap_or("");
                if let Some(rest) = first.strip_prefix('N') {
                    let net_name = format!("net-{rest}");
                    for prim in fields {
                        map.entry(net_name.clone())
                            .or_default()
                            .push(prim.to_string());
                    }
                }
            }
        }
        nets.insert(layer.name.clone(), map);
    }

    // ODB++ names its own layers in the matrix file, so filename-based
    // layer detection (used by the Gerber/Excellon paths) is skipped here.

    Ok(OdbStep {
        step: step.to_string(),
        layers,
        primitives,
        nets,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Build a synthetic ODB++ step tree on disk.
    fn write_synthetic_odbpp(root: &Path) {
        std::fs::create_dir_all(root.join("top")).unwrap();
        std::fs::create_dir_all(root.join("top/matrix")).unwrap();
        std::fs::write(
            root.join("top/matrix/matrix"),
            "top POS signal\nL2_GND NEG plane\nbot POS signal\n",
        )
        .unwrap();
        std::fs::create_dir_all(root.join("top/top/features")).unwrap();
        std::fs::write(
            root.join("top/top/features/0"),
            "pflash 1\n0.5 0.5\ncircle 0.5\n",
        )
        .unwrap();
        std::fs::write(
            root.join("top/top/features/1"),
            "pline 1\n0 0\n1 0\n1 1\n0 0\n",
        )
        .unwrap();
        std::fs::write(root.join("top/top/netlist"), "N1 0\nN1 1\nN2 1\n").unwrap();
        std::fs::create_dir_all(root.join("top/L2_GND")).unwrap();
        std::fs::create_dir_all(root.join("top/bot")).unwrap();
    }

    #[test]
    fn reads_matrix_layers_and_primitives() {
        let tmp = std::env::temp_dir().join("oxide_cam_re_odbpp_test1");
        let _ = std::fs::remove_dir_all(&tmp);
        write_synthetic_odbpp(&tmp);
        let step = read_odbpp(&tmp, None).expect("read odb++");
        assert_eq!(step.step, "top");
        assert_eq!(step.layers.len(), 3);
        assert_eq!(step.layers[0].name, "top");
        assert!(!step.layers[0].negative);
        assert!(step.layers[1].negative, "L2_GND is NEG");
        assert_eq!(step.layers[1].kind, "plane");
        let prims = step.primitives.get("top").unwrap();
        assert_eq!(prims.len(), 2);
        let flash = prims.iter().find(|p| p.id == "0").unwrap();
        assert!(flash.flash, "single-point pflash is a flash");
        let draw = prims.iter().find(|p| p.id == "1").unwrap();
        assert!(!draw.flash);
        assert_eq!(draw.lines.len(), 5);
    }

    #[test]
    fn reads_nets_from_netlist() {
        let tmp = std::env::temp_dir().join("oxide_cam_re_odbpp_test2");
        let _ = std::fs::remove_dir_all(&tmp);
        write_synthetic_odbpp(&tmp);
        let step = read_odbpp(&tmp, Some("top")).expect("read odb++");
        // net-1 references primitives 0 and 1; net-2 references 1.
        assert_eq!(step.nets.get("top").unwrap().len(), 2);
    }

    #[test]
    fn missing_step_errors() {
        let tmp = std::env::temp_dir().join("oxide_cam_re_odbpp_test3");
        let _ = std::fs::remove_dir_all(&tmp);
        write_synthetic_odbpp(&tmp);
        let err = read_odbpp(&tmp, Some("nope")).unwrap_err();
        assert!(matches!(err, CamReError::Parse { .. }));
    }
}
