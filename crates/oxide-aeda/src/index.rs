//! Tier-0 semantic navigation index (`.oxide/eda/index.json`).
//!
//! Keeps LLM/agent navigation context compact (~400–600 tokens for a mid-sized
//! board) and supports `< 50 ms` cold builds and `< 5 ms` incremental single-shard
//! updates without colliding with `oxide-embed`'s top-level `.oxide/manifest.json`
//! or `.oxide/ledger.json`.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::canonical::full_sha256_hex;
use crate::contracts::{ContractDiagnostic, check_tier_a};
use crate::ledger::{ShardLedger, save_shard_ledger};
use crate::model::{AedaDocument, AedaError, AspectKind};
use crate::ox_formats::OxExtension;
use crate::parser::parse_aeda_bytes;

/// Relative path under a project directory for `oxide-eda`'s namespaced state.
pub const EDA_STATE_DIR: &str = ".oxide/eda";
pub const INDEX_FILE_NAME: &str = "index.json";
pub const LEDGER_FILE_NAME: &str = "ledger.json";

/// Compact per-shard entry stored in `.oxide/eda/index.json`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ShardIndexEntry {
    pub path: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<AspectKind>,
    pub hash8: String,
    pub lines: usize,
    pub est_tokens: usize,
    pub sids: Vec<String>,
    pub status: String,
}

/// Compact module summary inside Tier-0 index.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ModuleIndexEntry {
    pub sid: String,
    pub ports: Vec<String>,
    pub shard_paths: Vec<String>,
}

/// Tier-0 LLM navigation index written to `.oxide/eda/index.json`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Tier0Index {
    pub schema_version: u32,
    pub root_hash: String,
    pub modules: Vec<ModuleIndexEntry>,
    pub shards: BTreeMap<String, ShardIndexEntry>,
    pub diagnostics: Vec<ContractDiagnostic>,
}

impl Tier0Index {
    pub fn estimated_tokens(&self) -> usize {
        serde_json::to_string(self)
            .map(|s| s.len() / 4)
            .unwrap_or(0)
    }

    /// Build a fresh Tier-0 index by walking `.ox*` shards inside `project_dir`.
    pub fn build_cold(project_dir: &Path) -> Result<(Self, ShardLedger), AedaError> {
        let mut index = Self {
            schema_version: 1,
            root_hash: String::new(),
            modules: Vec::new(),
            shards: BTreeMap::new(),
            diagnostics: Vec::new(),
        };
        let mut ledger = ShardLedger::default();
        let mut files = Vec::new();
        collect_ox_files(project_dir, project_dir, &mut files)?;
        files.sort();

        for rel in files {
            let abs = project_dir.join(&rel);
            index_single_shard(project_dir, &abs, &rel, &mut index, &mut ledger)?;
        }

        recompute_root_hash(&mut index);
        rebuild_modules(&mut index, project_dir);
        Ok((index, ledger))
    }

    /// Incrementally re-index a single modified shard (`< 5 ms`).
    pub fn update_shard(
        &mut self,
        ledger: &mut ShardLedger,
        project_dir: &Path,
        rel_path: &str,
    ) -> Result<(), AedaError> {
        let abs = project_dir.join(rel_path);
        self.diagnostics.retain(|d| d.file != rel_path);
        if !abs.exists() {
            self.shards.remove(rel_path);
            ledger.shard_hashes.remove(rel_path);
            ledger.sid_edges.remove(rel_path);
            recompute_root_hash(self);
            rebuild_modules(self, project_dir);
            return Ok(());
        }
        index_single_shard(project_dir, &abs, rel_path, self, ledger)?;
        recompute_root_hash(self);
        rebuild_modules(self, project_dir);
        Ok(())
    }

    /// Query shards by substring match on path/SID and optional aspect filter.
    pub fn query(
        &self,
        text: Option<&str>,
        aspect_filter: Option<AspectKind>,
    ) -> Vec<&ShardIndexEntry> {
        let q = text
            .map(|s| s.trim().to_ascii_lowercase())
            .unwrap_or_default();
        self.shards
            .values()
            .filter(|entry| {
                if let Some(af) = aspect_filter
                    && entry.kind != Some(af)
                {
                    return false;
                }
                if q.is_empty() {
                    return true;
                }
                entry.path.to_ascii_lowercase().contains(&q)
                    || entry
                        .sids
                        .iter()
                        .any(|s| s.to_ascii_lowercase().contains(&q))
            })
            .collect()
    }

    /// Persist index and ledger atomically into `<project_dir>/.oxide/eda/`.
    pub fn save(&self, project_dir: &Path, ledger: &ShardLedger) -> Result<PathBuf, AedaError> {
        let dir = project_dir.join(EDA_STATE_DIR);
        let index_path = dir.join(INDEX_FILE_NAME);
        let bytes = serde_json::to_vec_pretty(self)
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;
        oxide_types::atomic_io::atomic_write(&index_path, &bytes)?;
        save_shard_ledger(&dir.join(LEDGER_FILE_NAME), ledger)?;
        Ok(index_path)
    }

    /// Load index from `<project_dir>/.oxide/eda/index.json`.
    pub fn load(project_dir: &Path) -> Result<Self, AedaError> {
        let path = project_dir.join(EDA_STATE_DIR).join(INDEX_FILE_NAME);
        let bytes = std::fs::read(&path)?;
        let idx: Self = serde_json::from_slice(&bytes)
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;
        Ok(idx)
    }
}

fn index_single_shard(
    _project_dir: &Path,
    abs: &Path,
    rel: &str,
    index: &mut Tier0Index,
    ledger: &mut ShardLedger,
) -> Result<(), AedaError> {
    let raw = std::fs::read(abs)?;
    let full_hash = full_sha256_hex(&raw);
    let hash8 = full_hash[..8].to_string();
    let lines = raw.iter().filter(|&&b| b == b'\n').count() + usize::from(!raw.is_empty());
    let est_tokens = raw.len() / 4;
    let kind = OxExtension::aspect_from_filename(rel);

    let (sids, refs, diags, status) = match parse_aeda_bytes(&raw) {
        Ok(doc) => collect_doc_summary(&doc, rel),
        Err(AedaError::LegacyTomlFormat(_)) => (
            Vec::new(),
            Vec::new(),
            Vec::new(),
            "legacy_toml".to_string(),
        ),
        Err(_) => (Vec::new(), Vec::new(), Vec::new(), "unparsed".to_string()),
    };

    ledger.shard_hashes.insert(rel.to_string(), full_hash);
    if !refs.is_empty() {
        ledger.sid_edges.insert(rel.to_string(), refs);
    } else {
        ledger.sid_edges.remove(rel);
    }
    index.diagnostics.extend(diags);
    index.shards.insert(
        rel.to_string(),
        ShardIndexEntry {
            path: rel.to_string(),
            kind,
            hash8,
            lines,
            est_tokens,
            sids,
            status,
        },
    );
    Ok(())
}

fn collect_doc_summary(
    doc: &AedaDocument,
    rel: &str,
) -> (Vec<String>, Vec<String>, Vec<ContractDiagnostic>, String) {
    let mut sids = BTreeSet::new();
    let mut refs = BTreeSet::new();
    for a in &doc.aspects {
        sids.insert(a.target.0.clone());
        if let Some(r) = a.params.get("ref") {
            refs.insert(r.clone());
        }
    }
    for m in &doc.modules {
        sids.insert(m.name.clone());
    }
    for p in &doc.parts {
        sids.insert(p.id.clone());
    }
    let diags = check_tier_a(doc, rel);
    let has_err = diags
        .iter()
        .any(|d| d.severity == crate::contracts::DiagnosticSeverity::Error);
    let status = if has_err { "error" } else { "ok" }.to_string();
    (
        sids.into_iter().collect(),
        refs.into_iter().collect(),
        diags,
        status,
    )
}

fn collect_ox_files(root: &Path, dir: &Path, out: &mut Vec<String>) -> Result<(), AedaError> {
    if !dir.is_dir() {
        return Ok(());
    }
    for entry in std::fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().to_string();
        if name.starts_with('.') || name == "target" {
            continue;
        }
        if path.is_dir() {
            collect_ox_files(root, &path, out)?;
        } else if let Some(ext) = path.extension().and_then(|e| e.to_str())
            && OxExtension::from_ext(ext).is_some()
            && let Ok(rel) = path.strip_prefix(root)
        {
            out.push(rel.to_string_lossy().replace('\\', "/"));
        }
    }
    Ok(())
}

fn recompute_root_hash(index: &mut Tier0Index) {
    let mut buf = String::new();
    for (path, entry) in &index.shards {
        buf.push_str(path);
        buf.push(':');
        buf.push_str(&entry.hash8);
        buf.push('\n');
    }
    index.root_hash = full_sha256_hex(buf.as_bytes())[..8].to_string();
}

/// Populate `index.modules` from `AspectKind::Interface` blocks and sibling shards (F-08).
fn rebuild_modules(index: &mut Tier0Index, project_dir: &Path) {
    let mut modules = Vec::new();
    for (rel, entry) in &index.shards {
        if entry.kind != Some(AspectKind::Interface) {
            continue;
        }
        let abs = project_dir.join(rel);
        let Ok(bytes) = std::fs::read(&abs) else {
            continue;
        };
        let Ok(doc) = parse_aeda_bytes(&bytes) else {
            continue;
        };
        let parent_dir = Path::new(rel)
            .parent()
            .map(|p| p.to_string_lossy().replace('\\', "/"))
            .unwrap_or_default();
        for a in doc
            .aspects
            .iter()
            .filter(|a| a.kind == AspectKind::Interface)
        {
            if !a.target.0.starts_with("module.") {
                continue;
            }
            let ports = a
                .params
                .get("ports")
                .map(|p| {
                    p.split(',')
                        .map(|s| s.trim().to_string())
                        .filter(|s| !s.is_empty())
                        .collect()
                })
                .unwrap_or_default();
            let shard_paths: Vec<String> = index
                .shards
                .keys()
                .filter(|k| {
                    if parent_dir.is_empty() {
                        true
                    } else {
                        k.starts_with(&format!("{parent_dir}/"))
                    }
                })
                .cloned()
                .collect();
            modules.push(ModuleIndexEntry {
                sid: a.target.0.clone(),
                ports,
                shard_paths,
            });
        }
    }
    modules.sort_by(|a, b| a.sid.cmp(&b.sid));
    index.modules = modules;
}
