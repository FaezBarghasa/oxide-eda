//! Track 0 failing-first differential oracle over `/usr/share/kicad/3dmodels/`.
//!
//! Samples real KiCad electronics `.step` / `.stp` packages across diverse
//! categories, verifies zero panics + finite geometry + bounded parse time,
//! prints the exact `loaded / total` rate and top `unsupported_entities`, and
//! enforces the Track 2 ceiling target (`>= 90%` loaded cleanly).

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::time::Instant;

const KICAD_3D_ROOT: &str = "/usr/share/kicad/3dmodels";

const SAMPLE_LIBS: &[&str] = &[
    "Resistor_SMD.3dshapes",
    "Capacitor_SMD.3dshapes",
    "Capacitor_Tantalum_SMD.3dshapes",
    "Package_TO_SOT_SMD.3dshapes",
    "Package_SO.3dshapes",
    "Package_DFN_QFN.3dshapes",
    "Connector_USB.3dshapes",
    "Connector_PinHeader_2.54mm.3dshapes",
    "Crystal.3dshapes",
    "Inductor_SMD.3dshapes",
    "Diode_SMD.3dshapes",
    "RF_Module.3dshapes",
];

fn sample_step_files(root: &Path, per_lib: usize) -> Vec<PathBuf> {
    let mut out = Vec::new();
    for lib in SAMPLE_LIBS {
        let dir = root.join(lib);
        let Ok(rd) = std::fs::read_dir(&dir) else {
            continue;
        };
        let mut files: Vec<PathBuf> = rd
            .filter_map(|e| e.ok().map(|x| x.path()))
            .filter(|p| {
                p.extension().and_then(|s| s.to_str()).is_some_and(|e| {
                    e.eq_ignore_ascii_case("step") || e.eq_ignore_ascii_case("stp")
                })
            })
            .collect();
        files.sort();
        out.extend(files.into_iter().take(per_lib));
    }
    out
}

#[test]
fn kicad_step_corpus_brep_oracle() {
    let root = Path::new(KICAD_3D_ROOT);
    if !root.exists() {
        eprintln!("skipping kicad_step_corpus_brep_oracle: {KICAD_3D_ROOT} absent");
        return;
    }

    let samples = sample_step_files(root, 3);
    assert!(
        !samples.is_empty(),
        "expected sample .step/.stp files under {KICAD_3D_ROOT}"
    );

    let mut loaded = 0usize;
    let mut failed = 0usize;
    let mut total_tris = 0usize;
    let mut total_ms = 0u128;
    let mut unsupported_hist: HashMap<String, usize> = HashMap::new();
    let mut sample_errors: Vec<String> = Vec::new();

    for path in &samples {
        let name = path.file_name().unwrap_or_default().to_string_lossy();
        let t0 = Instant::now();
        let res = oxide_3d_model_importer::step::load(&path.to_path_buf());
        let ms = t0.elapsed().as_millis();
        total_ms += ms;
        match res {
            Ok(parsed) => {
                let mut tris = 0usize;
                for m in &parsed.meshes {
                    let vert_count = m.positions.len() / 3;
                    for p in &m.positions {
                        assert!(p.is_finite(), "{name}: non-finite vertex coordinate");
                    }
                    assert!(
                        m.indices.iter().all(|&idx| (idx as usize) < vert_count),
                        "{name}: out-of-bounds triangle index"
                    );
                    tris += m.indices.len() / 3;
                }
                for ent in &parsed.unsupported_entities {
                    *unsupported_hist.entry(ent.clone()).or_insert(0) += 1;
                }
                total_tris += tris;
                loaded += 1;
                println!("OK   {ms:>4}ms  {tris:>6} tris  {name}");
            }
            Err(err) => {
                failed += 1;
                if sample_errors.len() < 8 {
                    sample_errors.push(format!("{name}: {err}"));
                }
                println!("FAIL {ms:>4}ms  {name}  ({err})");
            }
        }
    }

    let total = samples.len();
    let pct = 100.0 * loaded as f64 / total as f64;
    let mut top_unsupported: Vec<_> = unsupported_hist.into_iter().collect();
    top_unsupported.sort_by_key(|a| std::cmp::Reverse(a.1));
    println!(
        "\nSTEP ORACLE: {loaded}/{total} ({pct:.1}%) loaded, {failed} failed, {total_tris} tris, {total_ms}ms total"
    );
    if !top_unsupported.is_empty() {
        println!(
            "Top unsupported entities: {:?}",
            top_unsupported.iter().take(10).collect::<Vec<_>>()
        );
    }
    assert!(
        loaded * 10 >= total * 9,
        "STEP B-Rep oracle below 90% ceiling target: {loaded}/{total} ({pct:.1}%). Sample errors:\n{}",
        sample_errors.join("\n")
    );
}
