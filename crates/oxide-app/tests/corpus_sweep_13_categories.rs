//! Phase 10 automated headless sweep covering all 13 `examples/corpus/by-category/` tiers.
//!
//! Picks the first real `.kicad_pcb`, `.kicad_sch`, `.PcbDoc`, or `.SchDoc` in each
//! category directory, parses it cleanly with zero panics, prints latency + entity
//! counts, and reports overall parse success honestly.

use std::path::{Path, PathBuf};
use std::time::Instant;

fn find_first_eda(dir: &Path) -> Option<PathBuf> {
    let mut entries: Vec<PathBuf> = std::fs::read_dir(dir)
        .ok()?
        .filter_map(|e| e.ok().map(|x| x.path()))
        .collect();
    entries.sort();
    for p in &entries {
        if p.is_file()
            && let Some(ext) = p.extension().and_then(|s| s.to_str())
        {
            let lc = ext.to_ascii_lowercase();
            if matches!(lc.as_str(), "kicad_pcb" | "kicad_sch" | "pcbdoc" | "schdoc") {
                return Some(p.clone());
            }
        }
    }
    for p in &entries {
        if p.is_dir()
            && let Some(found) = find_first_eda(p)
        {
            return Some(found);
        }
    }
    None
}

#[test]
fn sweep_all_13_corpus_categories() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join("examples/corpus/by-category");
    if !root.exists() {
        eprintln!("skipping sweep_all_13_corpus_categories: corpus absent");
        return;
    }

    let mut cats: Vec<PathBuf> = std::fs::read_dir(&root)
        .expect("read corpus root")
        .filter_map(|e| e.ok().map(|x| x.path()))
        .filter(|p| p.is_dir())
        .collect();
    cats.sort();
    assert_eq!(cats.len(), 13, "expected 13 corpus categories");

    let mut ok = 0usize;
    let mut failed: Vec<String> = Vec::new();
    println!(
        "{:<26} {:<38} {:>7}  {:<6}",
        "CATEGORY", "FILE", "MS", "RESULT"
    );
    for cat in &cats {
        let cat_name = cat.file_name().unwrap().to_string_lossy();
        let Some(file) = find_first_eda(cat) else {
            failed.push(format!("{cat_name}: no EDA file found"));
            continue;
        };
        let fname = file.file_name().unwrap().to_string_lossy();
        let ext = file
            .extension()
            .and_then(|s| s.to_str())
            .unwrap_or("")
            .to_ascii_lowercase();
        let t0 = Instant::now();
        let outcome = match ext.as_str() {
            "kicad_pcb" => std::fs::read_to_string(&file)
                .map_err(|e| e.to_string())
                .and_then(|s| oxide_sexpr_importer::parse_sexpr_pcb(&s).map_err(|e| format!("{e}")))
                .map(|b| {
                    format!(
                        "OK fp={} seg={} via={} layers={}",
                        b.footprints.len(),
                        b.segments.len(),
                        b.vias.len(),
                        b.layers.len()
                    )
                }),
            "kicad_sch" => std::fs::read_to_string(&file)
                .map_err(|e| e.to_string())
                .and_then(|s| {
                    oxide_sexpr_importer::parse_sexpr_schematic(&s).map_err(|e| format!("{e}"))
                })
                .map(|s| {
                    format!(
                        "OK sym={} wire={} label={}",
                        s.symbols.len(),
                        s.wires.len(),
                        s.labels.len()
                    )
                }),
            "pcbdoc" => std::fs::read(&file)
                .map_err(|e| e.to_string())
                .and_then(|b| {
                    oxide_altium_importer::pcb_importer::import_pcbdoc_bytes(&b)
                        .map_err(|e| format!("{e}"))
                })
                .map(|b| {
                    format!(
                        "OK fp={} seg={} via={} layers={}",
                        b.footprints.len(),
                        b.segments.len(),
                        b.vias.len(),
                        b.layers.len()
                    )
                }),
            "schdoc" => std::fs::read(&file)
                .map_err(|e| e.to_string())
                .and_then(|b| {
                    oxide_altium_importer::sch_importer::import_schdoc_bytes(&b)
                        .map_err(|e| format!("{e}"))
                })
                .map(|s| {
                    format!(
                        "OK sym={} wire={} label={}",
                        s.symbols.len(),
                        s.wires.len(),
                        s.labels.len()
                    )
                }),
            other => Err(format!("unsupported ext {other}")),
        };
        let ms = t0.elapsed().as_millis();
        match outcome {
            Ok(summary) => {
                ok += 1;
                println!("{cat_name:<26} {fname:<38} {ms:>7}  {summary}");
            }
            Err(err) => {
                println!("{cat_name:<26} {fname:<38} {ms:>7}  ERR {err}");
                failed.push(format!("{cat_name}/{fname}: {err}"));
            }
        }
    }
    println!("\nCORPUS SWEEP: {ok}/{} categories passed", cats.len());
    assert!(
        failed.is_empty(),
        "corpus sweep failures:\n{}",
        failed.join("\n")
    );
}
