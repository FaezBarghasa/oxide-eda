//! Offline local COTS 3D STEP/STP/GLB/STL library indexer and footprint resolver.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

/// Case-insensitive index mapping normalized model stems to absolute local file paths.
#[derive(Debug, Default, Clone)]
pub struct StepLibraryIndex {
    by_stem: HashMap<String, PathBuf>,
}

fn normalize_stem(s: &str) -> String {
    s.trim()
        .to_ascii_lowercase()
        .replace([':', '/', '\\', ' '], "_")
}

fn is_supported_model(path: &Path) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .is_some_and(|ext| {
            matches!(
                ext.to_ascii_lowercase().as_str(),
                "step" | "stp" | "glb" | "gltf" | "stl" | "obj" | "wrl"
            )
        })
}

impl StepLibraryIndex {
    /// Recursively scan one or more local directories for 3D models.
    pub fn scan(roots: &[PathBuf]) -> Self {
        let mut index = Self::default();
        for root in roots {
            if root.is_dir() {
                index.walk(root, 0);
            }
        }
        index
    }

    fn walk(&mut self, dir: &Path, depth: usize) {
        if depth > 6 {
            return;
        }
        let Ok(entries) = std::fs::read_dir(dir) else {
            return;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                self.walk(&path, depth + 1);
            } else if is_supported_model(&path)
                && let Some(stem) = path.file_stem().and_then(|s| s.to_str())
            {
                self.by_stem
                    .entry(normalize_stem(stem))
                    .or_insert(path);
            }
        }
    }

    /// Number of unique indexed model stems.
    pub fn len(&self) -> usize {
        self.by_stem.len()
    }

    pub fn is_empty(&self) -> bool {
        self.by_stem.is_empty()
    }

    /// Expand `${KICAD*_3DMODEL_DIR}` / `${KIPRJMOD}` prefixes and resolve against the index.
    pub fn resolve_for_footprint(
        &self,
        footprint_id: &str,
        model_hint: Option<&str>,
    ) -> Option<&Path> {
        if let Some(hint) = model_hint {
            let file_name = hint
                .rsplit(['/', '\\'])
                .next()
                .unwrap_or(hint);
            let stem = file_name
                .rsplit_once('.')
                .map(|(s, _)| s)
                .unwrap_or(file_name);
            if let Some(found) = self.by_stem.get(&normalize_stem(stem)) {
                return Some(found.as_path());
            }
        }
        let fp_name = footprint_id
            .rsplit([':', '/', '\\'])
            .next()
            .unwrap_or(footprint_id);
        self.by_stem
            .get(&normalize_stem(fp_name))
            .map(PathBuf::as_path)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scans_and_resolves_kicad_model_hint_and_footprint_id() {
        let dir = tempfile::tempdir().expect("tempdir");
        let model = dir.path().join("LQFP-48_7x7mm_P0.5mm.step");
        std::fs::write(&model, b"ISO-10303-21;").expect("write");

        let idx = StepLibraryIndex::scan(&[dir.path().to_path_buf()]);
        assert_eq!(idx.len(), 1);
        assert_eq!(
            idx.resolve_for_footprint(
                "Package_QFP:LQFP-48_7x7mm_P0.5mm",
                Some("${KICAD8_3DMODEL_DIR}/Package_QFP.3dshapes/LQFP-48_7x7mm_P0.5mm.wrl")
            ),
            Some(model.as_path())
        );
        assert_eq!(
            idx.resolve_for_footprint("Package_QFP:LQFP-48_7x7mm_P0.5mm", None),
            Some(model.as_path())
        );
    }
}
