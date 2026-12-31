//! Unified `oxide-cli import-lib` & `oxide-cli import-3d` dispatchers (R16 Phase 5).
//!
//! Connects all R12–R15 library/3D importers (`oxide-library::importers`,
//! `oxide-sexpr-importer::footprint`, `oxide-3d-model-importer`) into the live CLI.

use std::path::Path;

/// Dispatch any supported 2D footprint/symbol library file or `.pretty` directory.
pub fn run_import_lib(input: &Path) -> Result<(), Box<dyn std::error::Error>> {
    if input.is_dir() && input.extension().and_then(|e| e.to_str()) == Some("pretty") {
        let (fps, sibling_3d) = oxide_sexpr_importer::footprint::scan_pretty_folder(input)?;
        println!(
            "Imported KiCad .pretty library: {} footprints, sibling .3dshapes = {}",
            fps.len(),
            sibling_3d
                .as_ref()
                .map(|p| p.display().to_string())
                .unwrap_or_else(|| "none".into())
        );
        return Ok(());
    }

    let ext = input
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    let bytes = std::fs::read(input)?;
    let text = String::from_utf8_lossy(&bytes);

    match ext.as_str() {
        "kicad_mod" => {
            let fp = oxide_sexpr_importer::footprint::parse_kicad_mod(&text)?;
            println!(
                "Imported .kicad_mod '{}': {} pads, {} 3D models",
                fp.name,
                fp.pads.len(),
                fp.models.len()
            );
        }
        "fpx" => {
            let parts = oxide_library::importers::fpx::parse_fpx(&text)?;
            println!("Imported Footprint Expert .fpx: {} parts", parts.len());
        }
        "lbr" => {
            let parts = oxide_library::importers::eagle_lbr::parse_eagle_lbr(&text)?;
            println!("Imported EAGLE .lbr: {} packages", parts.len());
        }
        "xml" => {
            let parts = oxide_library::importers::diptrace_xml::parse_diptrace_xml(&text)?;
            println!("Imported DipTrace XML: {} patterns", parts.len());
        }
        "mod" => {
            let parts = oxide_library::importers::kicad_legacy::parse_kicad_legacy_mod(&text)?;
            println!("Imported KiCad legacy .mod: {} modules", parts.len());
        }
        "fp" => {
            let part = oxide_library::importers::geda_fp::parse_geda_fp(&text)?;
            println!(
                "Imported gEDA/Lepton .fp '{}': {} pads",
                part.name,
                part.pads.len()
            );
        }
        "hkp" => {
            let parts = oxide_library::importers::mentor_hkp::parse_mentor_hkp(&text)?;
            println!("Imported Mentor Xpedition .hkp: {} cells", parts.len());
        }
        "ftf" => {
            let parts = oxide_library::importers::zuken_ftf::parse_zuken_ftf(&text)?;
            println!("Imported Zuken .FTF: {} footprints", parts.len());
        }
        _ => {
            let bundle = oxide_library::importers::binary_probe::probe_file_to_bundle(input, &bytes);
            println!(
                "Probed '{}' (format={}, sha256={}): {:?}",
                input.display(),
                bundle.source_format,
                &bundle.source_sha256[..12],
                bundle.parts[0].format_support
            );
            for w in &bundle.warnings {
                println!("  warning: {w}");
            }
        }
    }
    Ok(())
}

/// Dispatch any supported 3D ECAD↔MCAD model file (or scan a STEP directory).
pub fn run_import_3d(input: &Path) -> Result<(), Box<dyn std::error::Error>> {
    if input.is_dir() {
        let idx = oxide_3d_model_importer::step_library::StepLibraryIndex::scan(&[input.to_path_buf()]);
        println!("Indexed STEP library directory '{}': {} files", input.display(), idx.len());
        return Ok(());
    }

    let ext = input
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    let bytes = std::fs::read(input)?;
    let text = String::from_utf8_lossy(&bytes);

    match ext.as_str() {
        "emn" => {
            let emp_path = input.with_extension("emp");
            let emp = std::fs::read_to_string(&emp_path).ok();
            let board = oxide_3d_model_importer::idf::parse_idf(&text, emp.as_deref());
            println!(
                "Imported IDF 3.0 '{}': thickness={:.2}mm, outline={} pts, placements={}, packages={}",
                input.display(),
                board.thickness_mm,
                board.outline_xy_mm.len(),
                board.placements.len(),
                board.packages.len()
            );
        }
        "stl" => {
            let tris = oxide_3d_model_importer::stl::parse_stl(&bytes)?;
            println!("Imported STL '{}': {} triangles", input.display(), tris.len());
        }
        "ply" => {
            let mesh = oxide_3d_model_importer::ply::parse_ply_ascii(&text)?;
            println!(
                "Imported PLY '{}': {} vertices, {} faces",
                input.display(),
                mesh.vertices.len(),
                mesh.faces.len()
            );
        }
        "igs" | "iges" => {
            let doc = oxide_3d_model_importer::iges_3d::parse_iges_3d(&text)?;
            println!(
                "Imported IGES 3D '{}': {} entities",
                input.display(),
                doc.entities.len()
            );
        }
        "xao" => {
            let doc = oxide_3d_model_importer::xao::parse_xao(&text)?;
            println!(
                "Imported XAO '{}': geometry='{}', brep={:?}, groups={}",
                input.display(),
                doc.geometry_name,
                doc.brep_file,
                doc.groups.len()
            );
        }
        "wrl" => {
            let sub = oxide_3d_model_importer::resolver::substitute_vrml_with_step(input);
            println!(
                "VRML '{}' STEP sibling substitution: {}",
                input.display(),
                sub.map(|p| p.display().to_string())
                    .unwrap_or_else(|| "none".into())
            );
        }
        _ => {
            let bundle = oxide_library::importers::binary_probe::probe_file_to_bundle(input, &bytes);
            println!(
                "Probed 3D '{}' (sha256={}): {:?}",
                input.display(),
                &bundle.source_sha256[..12],
                bundle.parts[0].format_support
            );
        }
    }
    Ok(())
}
