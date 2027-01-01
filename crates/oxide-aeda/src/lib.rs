//! `oxide-aeda` — AEDA v2.0 (`#!aeda/2`) canonical neuro-symbolic EDA codec.
//!
//! Unifies Oxide-EDA's 15 canonical file formats under `.ox*` (`.oxprj`,
//! `.oxsch`, `.oxpcb`, `.oxlib`, `.oxsym`, `.oxfpt`, `.oxdoc`, `.oxnet`,
//! `.oxrul`, `.oxgbr`, `.oxsim`, `.oxthm`, `.oxcam`, `.oxtst`, `.oxbom`)
//! and `.aeda` single-file bundles, with zero-copy SIMD `memchr` parsing,
//! `u=100um` BPE-aligned integer coordinates, `@H` Merkle digests, atomic
//! keyed-delta patching, and `.jsonl` provenance ledgers.

pub mod canonical;
pub mod contracts;
pub mod delta;
pub mod expand;
pub mod index;
pub mod ledger;
pub mod migration;
pub mod model;
pub mod ox_formats;
pub mod parser;
pub mod units;

pub use canonical::{
    canonicalize, compute_merkle_digests, deterministic_uuid_v5, emit_aeda, full_sha256_hex,
};
pub use contracts::{
    CachedVerify, ContractDiagnostic, DiagnosticSeverity, ExtractedImpedanceQuery,
    ExtractedThermalQuery, RepairHint, StackupContext, VerifyCache, check_tier_a,
    extract_impedance_queries, extract_impedance_queries_with_stackup, extract_thermal_queries,
    extract_thermal_queries_with_stackup,
};
pub use delta::{
    DeltaBatch, DeltaOp, ShardDelta, ShardDeltaOp, apply_delta_batch, apply_shard_delta,
    parse_delta_text, patch_param_literal_in_text,
};
pub use expand::{
    ExpandedGeometry, Primitive2d, Solid3dDescriptor, expand_modules, expand_parametric_primitives,
    offset_polyline_band_edges, parse_range_id, polygon_signed_area_mm2,
};
pub use index::{EDA_STATE_DIR, ModuleIndexEntry, ShardIndexEntry, Tier0Index};
pub use ledger::{
    ProvenanceEvent, ShardLedger, append_ledger_event, load_shard_ledger, read_ledger_events,
    render_design_log_md, save_shard_ledger,
};
pub use migration::{
    aeda_to_board, aeda_to_sheet, board_to_aeda, pack_module_inline, shard_document, sheet_to_aeda,
};
pub use model::{
    AedaDocument, AedaError, AnisotropicTensor, AspectBlock, AspectKind, BoardHeader,
    ConstraintEntry, ContractOp, DrcDefaults, FootprintOntology, FreqTable, GridScalar,
    InvariantRule, MerkleDigests, ModuleDef, NetEntry, OxideFileKind, ParametricGeom, PartEntry,
    PinRole, PlacementEntry, RouteEntry, Sid, SimEntry, SourceSpan, ZoneEntry,
};
pub use parser::{expand_stride_values, mmap_load_aeda, parse_aeda_bytes};
pub use units::{
    DecimalVal, Dimension, Quantity, Tolerance, Unit, UnitDiagnostic, check_dimensions,
    parse_quantity,
};

/// Atomically write an [`AedaDocument`] in canonical `#!aeda/2` format.
///
/// F4: delegates to [`oxide_types::atomic_io::atomic_write`] so the AEDA
/// writer honours the same crash-safety contract as every other save
/// path — unique per-writer temp sibling, `fsync` before rename, and a
/// durable parent-directory fsync. A crash mid-write leaves the prior
/// file intact; the old fixed `.aeda.tmp` name could collide between
/// concurrent writers to the same target.
pub fn write_aeda_atomic(path: &std::path::Path, doc: &AedaDocument) -> Result<(), AedaError> {
    let mut canonical = doc.clone();
    canonicalize(&mut canonical);
    let text = emit_aeda(&canonical);
    oxide_types::atomic_io::atomic_write(path, text.as_bytes())?;
    Ok(())
}

/// Speed Save (`P3.5`): skip disk I/O when the document's canonical `@H`
/// Merkle root matches `last_root`; otherwise atomically persist and return
/// the new root hash.
pub fn write_aeda_if_dirty(
    path: &std::path::Path,
    doc: &AedaDocument,
    last_root: Option<&str>,
) -> Result<Option<String>, AedaError> {
    let mut canonical = doc.clone();
    canonicalize(&mut canonical);
    let root = compute_merkle_digests(&canonical).root;
    if last_root == Some(root.as_str()) {
        return Ok(None);
    }
    let text = emit_aeda(&canonical);
    oxide_types::atomic_io::atomic_write(path, text.as_bytes())?;
    Ok(Some(root))
}

#[cfg(test)]
mod speed_save_tests {
    use super::*;

    #[test]
    fn speed_save_skips_unchanged_root_and_writes_on_change() {
        let dir =
            std::env::temp_dir().join(format!("oxide_aeda_speed_save_{}", std::process::id()));
        let _ = std::fs::create_dir_all(&dir);
        let path = dir.join("test.oxpcb");

        let mut doc = AedaDocument::default();
        let root1 = write_aeda_if_dirty(&path, &doc, None)
            .expect("initial write")
            .expect("should write when last_root is None");
        assert!(path.exists());

        // Same document -> skipped.
        let skipped = write_aeda_if_dirty(&path, &doc, Some(&root1)).expect("skip check");
        assert!(skipped.is_none());

        // Mutate document -> new root written atomically.
        doc.board.name = "speed_save_v2".to_string();
        let root2 = write_aeda_if_dirty(&path, &doc, Some(&root1))
            .expect("dirty write")
            .expect("should write on changed root");
        assert_ne!(root1, root2);

        let _ = std::fs::remove_dir_all(&dir);
    }
}
