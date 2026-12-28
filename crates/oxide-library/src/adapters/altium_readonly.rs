//! Read-only in-memory [`LibraryAdapter`] for imported Altium `.SchLib`,
//! `.PcbLib`, and `.IntLib` containers.

use std::path::{Path, PathBuf};

use uuid::Uuid;

use crate::adapter::{LibraryAdapter, LibraryError, PrimitiveSummary};
use crate::manifest::{LibraryMeta, LibraryMode, Manifest, UsersConfig, WorkflowConfig};
use crate::primitive::{Footprint, PrimitiveKind, Symbol};

/// Read-only adapter mounted into [`crate::adapters::library_set::LibrarySet`]
/// when opening an Altium library file.
pub struct AltiumReadOnlyAdapter {
    manifest: Manifest,
    file_path: PathBuf,
    symbols: Vec<Symbol>,
    footprints: Vec<Footprint>,
}

impl AltiumReadOnlyAdapter {
    pub fn new(
        name: String,
        file_path: PathBuf,
        symbols: Vec<Symbol>,
        footprints: Vec<Footprint>,
    ) -> Self {
        let library_id = Uuid::new_v5(
            &Uuid::NAMESPACE_OID,
            format!("oxide-altium-lib:{}", file_path.display()).as_bytes(),
        );
        let manifest = Manifest {
            library: LibraryMeta {
                name,
                library_id,
                description: Some("Read-only imported Altium library".to_string()),
            },
            mode: LibraryMode::LocalGit,
            workflow: WorkflowConfig::default(),
            users: UsersConfig::default(),
            tables: Vec::new(),
        };
        Self {
            manifest,
            file_path,
            symbols,
            footprints,
        }
    }

    pub fn symbol_count(&self) -> usize {
        self.symbols.len()
    }

    pub fn footprint_count(&self) -> usize {
        self.footprints.len()
    }
}

impl LibraryAdapter for AltiumReadOnlyAdapter {
    fn manifest(&self) -> &Manifest {
        &self.manifest
    }

    fn library_file_path(&self) -> Option<&Path> {
        Some(&self.file_path)
    }

    fn list_tables(&self) -> Result<Vec<String>, LibraryError> {
        Ok(Vec::new())
    }

    fn list_symbols(&self) -> Result<Vec<PrimitiveSummary>, LibraryError> {
        Ok(self
            .symbols
            .iter()
            .map(|s| PrimitiveSummary {
                uuid: s.uuid,
                name: s.name.clone(),
                kind: PrimitiveKind::Symbol,
                used_by_count: 0,
            })
            .collect())
    }

    fn list_footprints(&self) -> Result<Vec<PrimitiveSummary>, LibraryError> {
        Ok(self
            .footprints
            .iter()
            .map(|f| PrimitiveSummary {
                uuid: f.uuid,
                name: f.name.clone(),
                kind: PrimitiveKind::Footprint,
                used_by_count: 0,
            })
            .collect())
    }

    fn get_symbol(&self, uuid: Uuid) -> Result<Symbol, LibraryError> {
        self.symbols
            .iter()
            .find(|s| s.uuid == uuid)
            .cloned()
            .ok_or_else(|| LibraryError::NotFound(format!("symbol {uuid}")))
    }

    fn get_footprint(&self, uuid: Uuid) -> Result<Footprint, LibraryError> {
        self.footprints
            .iter()
            .find(|f| f.uuid == uuid)
            .cloned()
            .ok_or_else(|| LibraryError::NotFound(format!("footprint {uuid}")))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mounts_and_lists_altium_footprints_read_only() {
        let mut set = crate::adapters::library_set::LibrarySet::new();
        let fp = Footprint::empty("HDR2X20".to_string());
        let fp_id = fp.uuid;
        let adapter = AltiumReadOnlyAdapter::new(
            "Connectors".to_string(),
            PathBuf::from("/tmp/Connectors.PcbLib"),
            Vec::new(),
            vec![fp],
        );
        let lib_id = adapter.library_id();
        set.mount(Box::new(adapter)).expect("mount altium lib");
        let pref = crate::primitive::PrimitiveRef {
            library_id: lib_id,
            uuid: fp_id,
        };
        assert!(matches!(set.resolve_footprint(&pref), Ok(Some(_))));
    }
}
