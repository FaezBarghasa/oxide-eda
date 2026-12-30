//! CLI handlers for Draftsman 2D drawings and 17-format vector conversion.

use std::path::Path;

pub fn run_draftsman(board: &Path, out: &Path) -> Result<(), String> {
    println!("Oxide EDA Draftsman Export (ASME Y14.5 / ISO 128)");
    let pcb = crate::load_board(board).map_err(|e| e.to_string())?;
    let name = board
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("Oxide EDA");
    let mut draftsman = oxide_output::draftsman::DraftsmanDocument::new(name);
    draftsman.sync_with_board(&pcb);
    let svg = draftsman
        .generate_sheet_svg(0, &pcb)
        .map_err(|e| format!("draftsman svg: {e}"))?;
    oxide_types::atomic_io::atomic_write(out, svg.as_bytes()).map_err(|e| e.to_string())?;
    let asm_path = out.with_extension("assembly.svg");
    if let Ok(asm_svg) = draftsman.generate_sheet_svg(1, &pcb) {
        let _ = oxide_types::atomic_io::atomic_write(&asm_path, asm_svg.as_bytes());
    }
    let report = oxide_output::draftsman::audit_draftsman_document(&draftsman, &pcb);
    let audit_path = out.with_extension("audit.json");
    if let Ok(json) = serde_json::to_string_pretty(&report) {
        let _ = oxide_types::atomic_io::atomic_write(&audit_path, json.as_bytes());
    }
    println!(
        "  sheet 0: {} ({} bytes, {} GD&T frame(s))",
        out.display(),
        svg.len(),
        draftsman.sheets[0].gdt_frames.len()
    );
    println!("  sheet 1: {}", asm_path.display());
    println!("  audit  : {} ({})", audit_path.display(), report.summary);
    for g in &report.gates {
        let tag = if g.passed { "PASS" } else { "FAIL" };
        println!("    [{tag}] {:02} {:22} {}", g.id, g.name, g.message);
    }
    Ok(())
}

pub fn run_vector_formats() {
    for f in oxide_output::vector2d::supported_formats() {
        println!(
            ".{:<4} {:<28} imp={:<5} exp={:<5} {}",
            f.ext, f.name, f.can_import, f.can_export, f.fidelity
        );
    }
}

pub fn run_vector_convert(input: &Path, output: &Path) -> Result<(), String> {
    let in_ext = input
        .extension()
        .and_then(|e| e.to_str())
        .ok_or("missing input ext")?;
    let out_ext = output
        .extension()
        .and_then(|e| e.to_str())
        .ok_or("missing output ext")?;
    let in_fmt = oxide_output::vector2d::VectorFormat::from_extension(in_ext)
        .ok_or_else(|| format!("unsupported input format: .{in_ext}"))?;
    let out_fmt = oxide_output::vector2d::VectorFormat::from_extension(out_ext)
        .ok_or_else(|| format!("unsupported output format: .{out_ext}"))?;
    let bytes = std::fs::read(input).map_err(|e| format!("read {}: {e}", input.display()))?;
    let doc = oxide_output::vector2d::read_vector2d(&bytes, in_fmt)?;
    let out_bytes = oxide_output::vector2d::write_vector2d(&doc, out_fmt)?;
    oxide_types::atomic_io::atomic_write(output, &out_bytes).map_err(|e| e.to_string())?;
    println!(
        "Converted {} ({} prims) -> {} ({} bytes)",
        input.display(),
        doc.primitives.len(),
        output.display(),
        out_bytes.len()
    );
    Ok(())
}
