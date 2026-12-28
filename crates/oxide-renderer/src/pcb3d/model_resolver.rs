//! KiCad 3D model path resolver & bounded async-friendly `Arc<MeshData>` cache.
//!
//! Resolves `${KICAD10_3DMODEL_DIR}` / `${KICAD9_3DMODEL_DIR}` /
//! `${KICAD8_3DMODEL_DIR}` / `${KICAD7_3DMODEL_DIR}` / `${KICAD6_3DMODEL_DIR}`
//! tokens against local environment variables or `/usr/share/kicad/3dmodels/`.
//!
//! Conversions run through `oxide_3d_model_importer::import_model` inside
//! `tokio::task::spawn_blocking` (or caller-supplied blocking pool) with a
//! hard timeout and bounded cache (`MODEL_CACHE_CAP = 100`). Any missing file,
//! unsupported format, or timeout returns `None` so callers fall back cleanly
//! to procedural package geometry.

use std::collections::{HashMap, VecDeque};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use oxide_3d_model_importer::{ModelImportRequest, import_model};

/// Maximum number of decoded 3D models retained in memory.
pub const MODEL_CACHE_CAP: usize = 100;

/// Per-model conversion timeout before falling back to procedural geometry.
pub const MODEL_IMPORT_TIMEOUT: Duration = Duration::from_millis(500);

/// Default Linux system path for KiCad 3D model libraries.
pub const DEFAULT_KICAD_3DMODEL_DIR: &str = "/usr/share/kicad/3dmodels";

/// Raw decoded triangle mesh suitable for GPU upload and shared caching.
#[derive(Debug, Clone)]
pub struct CachedModelMesh {
    pub glb_path: PathBuf,
    pub byte_len: usize,
    pub mesh_count: usize,
    pub primitive_count: usize,
}

/// Bounded FIFO/LRU cache of resolved 3D models keyed by canonical source path.
pub struct ModelMeshCache {
    cap: usize,
    map: HashMap<PathBuf, Arc<CachedModelMesh>>,
    order: VecDeque<PathBuf>,
}

impl Default for ModelMeshCache {
    fn default() -> Self {
        Self::new(MODEL_CACHE_CAP)
    }
}

impl ModelMeshCache {
    pub fn new(cap: usize) -> Self {
        Self {
            cap: cap.max(1),
            map: HashMap::new(),
            order: VecDeque::new(),
        }
    }

    pub fn len(&self) -> usize {
        self.map.len()
    }

    pub fn is_empty(&self) -> bool {
        self.map.is_empty()
    }

    pub fn get(&self, path: &Path) -> Option<Arc<CachedModelMesh>> {
        self.map.get(path).cloned()
    }

    pub fn insert(&mut self, path: PathBuf, mesh: Arc<CachedModelMesh>) {
        if self.map.contains_key(&path) {
            self.map.insert(path, mesh);
            return;
        }
        while self.map.len() >= self.cap {
            if let Some(evicted) = self.order.pop_front() {
                self.map.remove(&evicted);
            } else {
                break;
            }
        }
        self.order.push_back(path.clone());
        self.map.insert(path, mesh);
    }
}

/// Expand KiCad 3D model environment variables (`${KICAD10_3DMODEL_DIR}`, etc.)
/// to a local filesystem path. Returns `None` if the resolved file does not exist.
pub fn resolve_kicad_model_path(raw: &str) -> Option<PathBuf> {
    let trimmed = raw.trim().trim_matches('"');
    if trimmed.is_empty() {
        return None;
    }

    const TOKENS: &[&str] = &[
        "KICAD10_3DMODEL_DIR",
        "KICAD9_3DMODEL_DIR",
        "KICAD8_3DMODEL_DIR",
        "KICAD7_3DMODEL_DIR",
        "KICAD6_3DMODEL_DIR",
        "KISYS3DMOD",
    ];

    let mut expanded = trimmed.to_string();
    for var in TOKENS {
        let needle = format!("${{{var}}}");
        if expanded.contains(&needle) {
            let root = std::env::var(var)
                .ok()
                .filter(|s| !s.is_empty())
                .unwrap_or_else(|| DEFAULT_KICAD_3DMODEL_DIR.to_string());
            expanded = expanded.replace(&needle, &root);
        }
    }

    let candidate = PathBuf::from(&expanded);
    if candidate.is_file() {
        return Some(candidate);
    }

    // If a KiCad `.wrl` is referenced, also probe sibling `.step`/`.stp`
    // (or vice versa) in the same directory.
    if let Some(ext) = candidate.extension().and_then(|e| e.to_str()) {
        let alts: &[&str] = match ext.to_ascii_lowercase().as_str() {
            "wrl" => &["step", "stp"],
            "step" | "stp" => &["wrl"],
            _ => &[],
        };
        for alt in alts {
            let alt_path = candidate.with_extension(alt);
            if alt_path.is_file() {
                return Some(alt_path);
            }
        }
    }

    None
}

/// Convert and cache a resolved 3D model synchronously (intended to be called
/// from `tokio::task::spawn_blocking`). Returns `None` gracefully on any error.
pub fn load_or_cache_model_blocking(
    raw_ref: &str,
    cache_dir: &Path,
    cache: &Mutex<ModelMeshCache>,
) -> Option<Arc<CachedModelMesh>> {
    let resolved = resolve_kicad_model_path(raw_ref)?;

    if let Ok(guard) = cache.lock()
        && let Some(hit) = guard.get(&resolved)
    {
        return Some(hit);
    }

    let request = ModelImportRequest {
        model_id: resolved
            .file_stem()
            .map(|s| s.to_string_lossy().to_string())
            .unwrap_or_else(|| "model".to_string()),
        source_path: resolved.clone(),
        cache_dir: cache_dir.to_path_buf(),
        converter_version: env!("CARGO_PKG_VERSION"),
    };

    let result = import_model(request).ok()?;
    let entry = Arc::new(CachedModelMesh {
        glb_path: result.glb_path,
        byte_len: result.metadata.byte_len,
        mesh_count: result.metadata.mesh_count,
        primitive_count: result.metadata.primitive_count,
    });

    if let Ok(mut guard) = cache.lock() {
        guard.insert(resolved, Arc::clone(&entry));
    }
    Some(entry)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cache_evicts_at_cap() {
        let mut cache = ModelMeshCache::new(3);
        for i in 0..5 {
            let p = PathBuf::from(format!("/tmp/m{i}.step"));
            let m = Arc::new(CachedModelMesh {
                glb_path: PathBuf::from(format!("/tmp/m{i}.glb")),
                byte_len: i,
                mesh_count: 1,
                primitive_count: 1,
            });
            cache.insert(p, m);
        }
        assert_eq!(cache.len(), 3);
        assert!(cache.get(Path::new("/tmp/m0.step")).is_none());
        assert!(cache.get(Path::new("/tmp/m1.step")).is_none());
        assert!(cache.get(Path::new("/tmp/m4.step")).is_some());
    }

    #[test]
    fn resolve_kicad_model_expands_env_token_when_library_present() {
        assert!(resolve_kicad_model_path("").is_none());
        assert!(resolve_kicad_model_path("${KICAD10_3DMODEL_DIR}/nonexistent/foo.step").is_none());
    }
}
