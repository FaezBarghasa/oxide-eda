//! `oxide-aeda` — AEDA v2.0 (`#!aeda/2`) canonical neuro-symbolic EDA codec.
//!
//! Unifies Oxide-EDA's file formats under `.ox*` (`.oxprj`, `.oxsch`, `.oxpcb`,
//! `.oxblk`, `.oxsym`, `.oxfp`, `.oxlib`, `.oxbom`, `.oxrule`, `.oxdraft`, `.oxwv`)
//! and `.aeda` single-file bundles, with zero-copy SIMD `memchr` parsing,
//! `u=100um` BPE-aligned integer coordinates, `@H` Merkle digests, atomic
//! keyed-delta patching, and `.jsonl` provenance ledgers.

pub mod canonical;
pub mod delta;
pub mod expand;
pub mod ledger;
pub mod migration;
pub mod model;
pub mod parser;

pub use canonical::{canonicalize, compute_merkle_digests, deterministic_uuid_v5, emit_aeda};
pub use delta::{DeltaBatch, DeltaOp, apply_delta_batch, parse_delta_text};
pub use expand::{expand_modules, parse_range_id};
pub use ledger::{ProvenanceEvent, append_ledger_event, read_ledger_events, render_design_log_md};
pub use migration::{aeda_to_sheet, board_to_aeda, sheet_to_aeda};
pub use model::{
    AedaDocument, AedaError, BoardHeader, ConstraintEntry, DrcDefaults, FootprintOntology,
    GridScalar, MerkleDigests, ModuleDef, NetEntry, OxideFileKind, PartEntry, PinRole,
    PlacementEntry, RouteEntry, SimEntry, ZoneEntry,
};
pub use parser::{expand_stride_values, mmap_load_aeda, parse_aeda_bytes};

/// Atomically write an [`AedaDocument`] in canonical `#!aeda/2` format.
pub fn write_aeda_atomic(path: &std::path::Path, doc: &AedaDocument) -> Result<(), AedaError> {
    let mut canonical = doc.clone();
    canonicalize(&mut canonical);
    let text = emit_aeda(&canonical);
    let parent = path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or_else(|| std::path::Path::new("."));
    std::fs::create_dir_all(parent)?;
    let tmp = path.with_extension("aeda.tmp");
    std::fs::write(&tmp, text.as_bytes())?;
    std::fs::rename(&tmp, path)?;
    Ok(())
}
