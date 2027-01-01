use std::path::PathBuf;

use clap::{Args, Subcommand};
use oxide_aeda::{
    AspectKind, ProvenanceEvent, append_ledger_event, apply_delta_batch, expand_modules,
    mmap_load_aeda, pack_module_inline, parse_delta_text, shard_document, write_aeda_atomic,
};
use oxide_ai::aeda_session::{KvCachePrefix, ShardSession};
use oxide_ai::harness::{EnvConfig, OxideEnv};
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
    /// Build or refresh `.oxide/eda/index.json` for a sharded `.ox*` project.
    Index { project_dir: PathBuf },
    /// Query the Tier-0 index by SID/path substring and optional aspect kind.
    Query {
        project_dir: PathBuf,
        #[arg(short, long)]
        text: Option<String>,
        #[arg(short, long)]
        aspect: Option<String>,
    },
    /// Read a single shard (optionally filtered to one `aspect` SID block).
    Read {
        project_dir: PathBuf,
        shard: String,
        #[arg(short, long)]
        sid: Option<String>,
    },
    /// Patch a parameter literal in-place, run Tier-A/B checks, and log RL/SFT trajectory.
    PatchParam {
        project_dir: PathBuf,
        shard: String,
        #[arg(long)]
        sid: String,
        #[arg(long)]
        key: String,
        #[arg(long)]
        value: String,
        #[arg(short, long, default_value = "agent")]
        actor: String,
    },
    /// Run native Tier-A/B multiphysics verification on a sharded project (JSON counterexamples).
    VerifyProject {
        project_dir: PathBuf,
        #[arg(short, long)]
        scope: Option<String>,
    },
    /// Split a monolithic `.ox*`/`.aeda` document into orthogonal aspect shards.
    Shard {
        file: PathBuf,
        #[arg(short, long)]
        out_dir: PathBuf,
        #[arg(long, default_value_t = 80)]
        threshold: usize,
    },
    /// Pack a module directory's shards inline into a single `.oxmod` bundle.
    Pack {
        module_dir: PathBuf,
        #[arg(short, long)]
        out: PathBuf,
    },
    /// Show `git2` working-tree status for a sharded project.
    GitStatus { project_dir: PathBuf },
    /// Show unified `git2` patch diff between two commit OIDs.
    GitDiff {
        project_dir: PathBuf,
        from: String,
        to: String,
    },
    /// Create/checkout a `git2` branch for isolated AI rollouts.
    GitBranch { project_dir: PathBuf, name: String },
    /// Emit the dynamic constrained-decoding `ActionMask` (JSON Schema or GBNF) from `OxideEnv`.
    EnvMask {
        project_dir: PathBuf,
        /// Output format: `mask` (default), `json-schema`, or `gbnf`.
        #[arg(long, default_value = "mask")]
        format: String,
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
        AedaAction::Index { project_dir } => {
            let mut session = ShardSession::open(&project_dir)?;
            let tokens = session.rebuild_index()?;
            println!(
                "{}",
                serde_json::json!({
                    "root_hash": session.index.root_hash,
                    "shards": session.index.shards.len(),
                    "est_tokens": tokens
                })
            );
            Ok(())
        }
        AedaAction::Query {
            project_dir,
            text,
            aspect,
        } => {
            let session = ShardSession::open(&project_dir)?;
            let kind = aspect.as_deref().and_then(AspectKind::parse);
            let hits = session.query(text.as_deref(), kind);
            println!("{}", serde_json::to_string_pretty(&hits)?);
            Ok(())
        }
        AedaAction::Read {
            project_dir,
            shard,
            sid,
        } => {
            let session = ShardSession::open(&project_dir)?;
            let content = session.read_shard(&shard, sid.as_deref())?;
            print!("{content}");
            Ok(())
        }
        AedaAction::PatchParam {
            project_dir,
            shard,
            sid,
            key,
            value,
            actor,
        } => {
            let mut session = ShardSession::open(&project_dir)?;
            let outcome = session.patch_shard_param(&shard, &sid, &key, &value, &actor)?;
            println!("{}", serde_json::to_string_pretty(&outcome)?);
            Ok(())
        }
        AedaAction::VerifyProject { project_dir, scope } => {
            let session = ShardSession::open(&project_dir)?;
            let report = session.verify_tier_a_b(scope.as_deref())?;
            println!("{}", serde_json::to_string_pretty(&report)?);
            Ok(())
        }
        AedaAction::Shard {
            file,
            out_dir,
            threshold,
        } => {
            let doc = mmap_load_aeda(&file)?;
            let paths = shard_document(&doc, &out_dir, threshold)?;
            println!("{}", serde_json::to_string_pretty(&paths)?);
            Ok(())
        }
        AedaAction::Pack { module_dir, out } => {
            let merged = pack_module_inline(&module_dir, &out)?;
            println!(
                "{}",
                serde_json::json!({
                    "out": out,
                    "root_hash": merged.hashes.root,
                    "aspects": merged.aspects.len()
                })
            );
            Ok(())
        }
        AedaAction::GitStatus { project_dir } => {
            let session = ShardSession::open(&project_dir)?;
            let git = session.git_adapter()?;
            let status = git.repo_status()?;
            println!("{}", serde_json::to_string_pretty(&status)?);
            Ok(())
        }
        AedaAction::GitDiff {
            project_dir,
            from,
            to,
        } => {
            let session = ShardSession::open(&project_dir)?;
            let git = session.git_adapter()?;
            let diff = git.diff_between(&from, &to)?;
            print!("{diff}");
            Ok(())
        }
        AedaAction::GitBranch { project_dir, name } => {
            let session = ShardSession::open(&project_dir)?;
            let git = session.git_adapter()?;
            git.create_or_checkout_branch(&name)?;
            println!("{}", serde_json::json!({ "branch": name }));
            Ok(())
        }
        AedaAction::EnvMask {
            project_dir,
            format,
        } => {
            let env = OxideEnv::open(&project_dir, EnvConfig::default())?;
            let mask = env.valid_action_mask();
            match format.as_str() {
                "gbnf" => println!("{}", mask.to_gbnf_grammar()),
                "json-schema" => {
                    println!("{}", serde_json::to_string_pretty(&mask.to_json_schema())?)
                }
                _ => println!("{}", serde_json::to_string_pretty(&mask)?),
            }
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
