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

/// Load an Allegro-style `step_map.json` mapping `{ "FOOTPRINT_NAME": "relative/or/env/path.step" }`.
pub fn load_step_package_map(map_path: &Path) -> Result<BTreeMap<String, String>, String> {
    let text = std::fs::read_to_string(map_path)
        .map_err(|e| format!("failed to read {}: {e}", map_path.display()))?;
    let val: serde_json::Value =
        serde_json::from_str(&text).map_err(|e| format!("invalid step_map JSON: {e}"))?;
    let obj = val
        .as_object()
        .ok_or_else(|| "step_map.json root must be a JSON object".to_string())?;
    let mut map = BTreeMap::new();
    for (k, v) in obj {
        if let Some(s) = v.as_str() {
            map.insert(k.clone(), s.to_string());
        }
    }
    Ok(map)
}

/// Discover a sibling `.3dshapes` directory adjacent to a `.pretty` library folder.
pub fn discover_sibling_3dshapes(pretty_or_lib_dir: &Path) -> Option<PathBuf> {
    let cand = pretty_or_lib_dir.with_extension("3dshapes");
    cand.is_dir().then_some(cand)
}

/// Verify that `candidate` (after canonicalizing symlinks) stays inside at least
/// one allowed root directory. Prevents symlink-escape attacks.
pub fn canonicalize_within_roots(candidate: &Path, allowed_roots: &[PathBuf]) -> Option<PathBuf> {
    let real = std::fs::canonicalize(candidate).ok()?;
    for root in allowed_roots {
        if let Ok(real_root) = std::fs::canonicalize(root)
            && real.starts_with(&real_root)
        {
            return Some(real);
        }
    }
    None
}

/// Resolve a footprint's 3D model using (1) explicit URI, (2) Allegro `step_map`
/// lookup by footprint name, and (3) root/sibling `.3dshapes` search with symlink guard.
pub fn resolve_footprint_model_with_map(
    footprint_name: &str,
    explicit_uri: Option<&str>,
    step_map: &BTreeMap<String, String>,
    env_vars: &BTreeMap<String, PathBuf>,
    search_roots: &[PathBuf],
) -> Option<PathBuf> {
    let raw = explicit_uri.or_else(|| step_map.get(footprint_name).map(String::as_str))?;
    let resolved = resolve_model_path(raw, env_vars, search_roots)?;
    if search_roots.is_empty() {
        return Some(resolved);
    }
    canonicalize_within_roots(&resolved, search_roots)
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

    #[test]
    fn step_map_and_sibling_3dshapes_and_symlink_guard() {
        let root = tempfile::tempdir().expect("root");
        let outside = tempfile::tempdir().expect("outside");
        let pretty = root.path().join("Package_SO.pretty");
        let shapes = root.path().join("Package_SO.3dshapes");
        std::fs::create_dir_all(&pretty).expect("mkdir pretty");
        std::fs::create_dir_all(&shapes).expect("mkdir shapes");
        assert_eq!(discover_sibling_3dshapes(&pretty), Some(shapes.clone()));

        let model = shapes.join("SOIC-8.step");
        std::fs::write(&model, b"ISO-10303-21;\n").expect("write model");
        let map_path = root.path().join("step_map.json");
        std::fs::write(&map_path, r#"{"SOIC-8": "SOIC-8.step"}"#).expect("write map");

        let map = load_step_package_map(&map_path).expect("load map");
        let found = resolve_footprint_model_with_map(
            "SOIC-8",
            None,
            &map,
            &BTreeMap::new(),
            &[shapes.clone()],
        )
        .expect("resolve via step_map");
        assert_eq!(found, std::fs::canonicalize(&model).expect("canon"));

        // Symlink escaping root must be blocked.
        #[cfg(unix)]
        {
            let secret = outside.path().join("secret.step");
            std::fs::write(&secret, b"SECRET").expect("write secret");
            let link = shapes.join("escape.step");
            std::os::unix::fs::symlink(&secret, &link).expect("symlink");
            assert!(
                canonicalize_within_roots(&link, &[shapes]).is_none(),
                "symlink escape outside allowed roots must be rejected"
            );
        }
    }
}
