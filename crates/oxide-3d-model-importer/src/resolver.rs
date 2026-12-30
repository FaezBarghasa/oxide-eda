//! Unified 3D model path resolver & VRML→STEP substitution helper.
//!
//! Expands `${KICAD6_3DMODEL_DIR}`..`${KICAD10_3DMODEL_DIR}` and arbitrary
//! `${VAR}` prefixes, resolves sibling `.3dshapes` directories, rejects path
//! traversal (`..` escaping configured roots), and substitutes `.wrl` →
//! sibling `.step`/`.stp` during STEP exports.

use std::collections::BTreeMap;
use std::path::{Component, Path, PathBuf};

/// Expand `${VAR}` references using `vars` (then process environment).
pub fn expand_env_vars(raw: &str, vars: &BTreeMap<String, PathBuf>) -> String {
    let mut out = raw.to_string();
    for (k, v) in vars {
        let token = format!("${{{k}}}");
        out = out.replace(&token, &v.to_string_lossy());
    }
    // Expand any remaining ${KICAD*_3DMODEL_DIR} or ${NAME} from process env.
    let mut result = String::with_capacity(out.len());
    let mut rest = out.as_str();
    while let Some(start) = rest.find("${") {
        result.push_str(&rest[..start]);
        let after = &rest[start + 2..];
        if let Some(end) = after.find('}') {
            let name = &after[..end];
            if let Ok(val) = std::env::var(name) {
                result.push_str(&val);
            } else {
                result.push_str("${");
                result.push_str(name);
                result.push('}');
            }
            rest = &after[end + 1..];
        } else {
            result.push_str("${");
            rest = after;
        }
    }
    result.push_str(rest);
    result
}

/// Reject paths containing parent-directory traversal (`..`).
pub fn has_parent_traversal(path: &Path) -> bool {
    path.components().any(|c| matches!(c, Component::ParentDir))
}

/// Resolve a footprint's external 3D model URI against configured roots and
/// optional sibling `.3dshapes` directories. Returns `None` on missing file or
/// rejected traversal.
pub fn resolve_model_path(
    raw_uri: &str,
    env_vars: &BTreeMap<String, PathBuf>,
    search_roots: &[PathBuf],
) -> Option<PathBuf> {
    let expanded = expand_env_vars(raw_uri.trim(), env_vars);
    let candidate = PathBuf::from(&expanded);
    if has_parent_traversal(&candidate) {
        return None;
    }
    if candidate.is_absolute() {
        return candidate.is_file().then_some(candidate);
    }
    for root in search_roots {
        let full = root.join(&candidate);
        if full.is_file() {
            return Some(full);
        }
    }
    None
}

/// For STEP export workflows: given a `.wrl` (VRML) path, substitute a sibling
/// `.step` or `.stp` file with the identical stem when present.
pub fn substitute_vrml_with_step(path: &Path) -> Option<PathBuf> {
    let ext = path.extension()?.to_str()?.to_ascii_lowercase();
    if ext != "wrl" {
        return matches!(ext.as_str(), "step" | "stp")
            .then(|| path.to_path_buf())
            .filter(|p| p.is_file());
    }
    for step_ext in ["step", "stp"] {
        let cand = path.with_extension(step_ext);
        if cand.is_file() {
            return Some(cand);
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn expands_kicad_vars_rejects_traversal_and_substitutes_wrl_to_step() {
        let dir = tempfile::tempdir().expect("tempdir");
        let models = dir.path().join("Resistor_SMD.3dshapes");
        std::fs::create_dir_all(&models).expect("mkdir");
        let wrl = models.join("R_0603.wrl");
        let step = models.join("R_0603.step");
        std::fs::write(&wrl, b"#VRML V2.0 utf8\n").expect("write wrl");
        std::fs::write(&step, b"ISO-10303-21;\n").expect("write step");

        let mut vars = BTreeMap::new();
        vars.insert("KICAD9_3DMODEL_DIR".into(), dir.path().to_path_buf());

        let resolved = resolve_model_path(
            "${KICAD9_3DMODEL_DIR}/Resistor_SMD.3dshapes/R_0603.wrl",
            &vars,
            &[],
        )
        .expect("must resolve");
        assert_eq!(resolved, wrl);
        assert_eq!(substitute_vrml_with_step(&resolved), Some(step));

        assert!(
            resolve_model_path("${KICAD9_3DMODEL_DIR}/../secret.step", &vars, &[]).is_none(),
            "parent traversal must be rejected"
        );
    }
}
