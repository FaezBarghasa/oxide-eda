use std::path::PathBuf;

use clap::{Args, Subcommand};
use oxide_aeda::{
    ProvenanceEvent, append_ledger_event, apply_delta_batch, expand_modules, mmap_load_aeda,
    parse_delta_text, write_aeda_atomic,
};
use oxide_ai::aeda_session::KvCachePrefix;
use oxide_erc::aeda_oracle::evaluate_aeda_oracle;
use oxide_sim::aeda_spice::compile_aeda_to_ngspice;
use pcb_geom::dirty_tile_drc::{CapsuleNm, DirtyTileDrc};

#[derive(Args)]
pub struct AedaArgs {
    #[command(subcommand)]
    pub action: AedaAction,
}

#[derive(Subcommand)]
pub enum AedaAction {
    /// Verify an AEDA v2.0 file (expand @M -> 5-layer ERC -> dirty-tile DRC -> @S SPICE).
    Verify { file: PathBuf },
    /// Apply an atomic keyed-delta file to an AEDA v2.0 file, log provenance, and verify.
    Patch {
        file: PathBuf,
        #[arg(short, long)]
        delta: PathBuf,
        #[arg(short, long, default_value = "agent")]
        actor: String,
        #[arg(short, long, default_value = "keyed delta update")]
        rationale: String,
    },
}

pub fn run_aeda_command(args: AedaArgs) -> Result<(), Box<dyn std::error::Error>> {
    match args.action {
        AedaAction::Verify { file } => {
            let doc = mmap_load_aeda(&file)?;
            let verdict = verify_doc(&doc);
            println!("{verdict}");
            Ok(())
        }
        AedaAction::Patch {
            file,
            delta,
            actor,
            rationale,
        } => {
            let mut doc = mmap_load_aeda(&file)?;
            let base_root = doc.hashes.root.clone();
            let delta_txt = std::fs::read_to_string(&delta)?;
            let batch = parse_delta_text(&delta_txt)?;
            let new_root = apply_delta_batch(&mut doc, &batch)?;
            write_aeda_atomic(&file, &doc)?;

            let verdict = verify_doc(&doc);
            let ledger_path = file.with_extension("jsonl");
            let ev = ProvenanceEvent {
                timestamp: chrono::Utc::now().to_rfc3339(),
                event_id: uuid::Uuid::new_v4().to_string(),
                actor,
                action_type: "aeda_patch".to_string(),
                rationale,
                requirement_id: None,
                base_root,
                new_root,
                delta: delta_txt.trim().to_string(),
                validation_status: verdict.clone(),
                datasheet_sha256: None,
                override_flag: false,
            };
            append_ledger_event(&ledger_path, &ev)?;
            println!("{verdict}");
            Ok(())
        }
    }
}

fn verify_doc(doc: &oxide_aeda::AedaDocument) -> String {
    let expanded = expand_modules(doc);
    let erc = evaluate_aeda_oracle(&expanded);

    // Build dirty-tile DRC segments from expanded @T routes (fallback to placement bounding boxes if no routes)
    let mut capsules = Vec::new();
    for (idx, r) in expanded.routes.iter().enumerate() {
        let pts: Vec<&str> = r.path.split_whitespace().collect();
        if pts.len() >= 2
            && let (Some((x1s, y1s)), Some((x2s, y2s))) =
                (pts[0].split_once(','), pts[1].split_once(','))
            && let (Ok(x1), Ok(y1), Ok(x2), Ok(y2)) = (
                oxide_aeda::GridScalar::parse_grid(x1s),
                oxide_aeda::GridScalar::parse_grid(y1s),
                oxide_aeda::GridScalar::parse_grid(x2s),
                oxide_aeda::GridScalar::parse_grid(y2s),
            )
        {
            capsules.push(CapsuleNm {
                id: idx as u32,
                net_id: idx as u32,
                layer: 0,
                ax: x1.to_nm(expanded.unit_um),
                ay: y1.to_nm(expanded.unit_um),
                bx: x2.to_nm(expanded.unit_um),
                by: y2.to_nm(expanded.unit_um),
                radius_nm: 75_000,
            });
        }
    }
    let mut drc = DirtyTileDrc::new(2_000_000, 150_000);
    drc.build(&capsules);

    let sim_status = match compile_aeda_to_ngspice(&expanded) {
        Ok(deck) => format!("SIM:ready({})", deck.testbench_names.len()),
        Err(e) => format!("SIM:{e}"),
    };

    let root_hash = if doc.hashes.root.is_empty() {
        oxide_aeda::compute_merkle_digests(doc).root
    } else {
        doc.hashes.root.clone()
    };

    KvCachePrefix::format_verdict(
        &root_hash,
        drc.violations().len(),
        erc.reward,
        Some(&sim_status),
    )
}
