//! Headless MCAD / STEP / DFM / PBR-oracle CLI subcommands (ADR-0001 vertical slice).

use clap::Subcommand;
use std::path::PathBuf;

#[derive(Subcommand)]
pub enum McadCommand {
    /// Export an analytic B-Rep STEP solid (`sculta-core::step_brep` via `native_step`).
    StepExport {
        #[arg(long, default_value_t = 80.0)]
        width: f64,
        #[arg(long, default_value_t = 50.0)]
        length: f64,
        #[arg(long, default_value_t = 1.6)]
        thickness: f64,
        #[arg(long)]
        out: PathBuf,
        #[arg(long)]
        holes: bool,
    },
    /// Inspect an ISO 10303-21 STEP file (`native_step::import_step_native`).
    StepInspect { file: PathBuf },
    /// Audit a 3D PCB substrate mesh for 3D-print DFM (`native_mcad::audit_mesh_printability`).
    McadDfm {
        #[arg(long, default_value = "bambu_p1s")]
        printer: String,
        #[arg(long, default_value_t = 60.0)]
        width: f64,
        #[arg(long, default_value_t = 40.0)]
        length: f64,
        #[arg(long, default_value_t = 1.6)]
        thickness: f64,
    },
    /// Compute RF-shield sheet-metal bend allowance & deduction (`native_mcad`).
    SheetBend {
        #[arg(long)]
        thickness: f64,
        #[arg(long)]
        radius: f64,
        #[arg(long)]
        angle: f64,
        #[arg(long, default_value_t = 0.4)]
        k: f64,
    },
    /// Run deterministic headless CPU PBR oracle (`cpu_pbr_oracle::render_ortho_pbr`).
    PbrOracle {
        #[arg(long, default_value_t = 128)]
        width: usize,
        #[arg(long, default_value_t = 128)]
        height: usize,
    },
}

pub fn run_mcad_command(cmd: McadCommand) -> Result<(), Box<dyn std::error::Error>> {
    match cmd {
        McadCommand::StepExport {
            width,
            length,
            thickness,
            out,
            holes,
        } => {
            let bytes = if holes {
                let dx = (width * 0.5 - 4.0).max(1.0);
                let dy = (length * 0.5 - 4.0).max(1.0);
                let specs = [(-dx, -dy), (dx, -dy), (-dx, dy), (dx, dy)].map(|(cx_mm, cy_mm)| {
                    pcb_geom::native_cad::MountingHoleSpec {
                        cx_mm,
                        cy_mm,
                        radius_mm: 1.6,
                        segments: 20,
                    }
                });
                let solid = pcb_geom::native_cad::build_pcb_solid_with_holes(
                    width, length, thickness, &specs,
                )
                .map_err(|e| format!("boolean PCB solid failed: {e}"))?;
                oxide_3d_model_importer::native_step::export_mesh_step(&solid)
                    .map_err(|e| format!("STEP export failed: {e}"))?
            } else {
                oxide_3d_model_importer::native_step::export_pcb_substrate_step(
                    width, length, thickness,
                )
                .map_err(|e| format!("STEP export failed: {e}"))?
            };
            oxide_types::atomic_io::atomic_write(&out, &bytes)?;
            println!(
                "step_export ok out={} bytes={} holes={holes}",
                out.display(),
                bytes.len()
            );
        }
        McadCommand::StepInspect { file } => {
            let bytes = std::fs::read(&file)?;
            let (summary, _scene) =
                oxide_3d_model_importer::native_step::import_step_native(&bytes)
                    .map_err(|e| format!("STEP import failed: {e}"))?;
            let json = serde_json::json!({
                "schema": summary.schema,
                "unit": summary.unit,
                "parts": summary.part_names,
                "entity_count": summary.entity_count,
                "is_watertight": summary.is_watertight,
                "defect_summary": summary.defect_summary,
            });
            println!("{}", serde_json::to_string_pretty(&json)?);
        }
        McadCommand::McadDfm {
            printer,
            width,
            length,
            thickness,
        } => {
            let solid =
                pcb_geom::native_cad::build_pcb_solid_with_holes(width, length, thickness, &[])
                    .map_err(|e| format!("solid build failed: {e}"))?;
            let report = oxide_physics::native_mcad::audit_mesh_printability(&solid, &printer)
                .map_err(|e| format!("DFM audit failed: {e}"))?;
            println!("{}", serde_json::to_string_pretty(&report)?);
        }
        McadCommand::SheetBend {
            thickness,
            radius,
            angle,
            k,
        } => {
            let res =
                oxide_physics::native_mcad::rf_shield_bend_allowance(thickness, radius, angle, k)
                    .map_err(|e| format!("sheet bend failed: {e}"))?;
            println!(
                "bend_allowance_mm={:.6} bend_deduction_mm={:.6} k_factor={:.3}",
                res.bend_allowance_mm, res.bend_deduction_mm, res.k_factor
            );
        }
        McadCommand::PbrOracle { width, height } => {
            use oxide_renderer::pcb3d::cpu_pbr_oracle::{OracleTri, render_ortho_pbr};
            let tris = [
                OracleTri {
                    v: [[0.0, 0.0, 1.6], [80.0, 0.0, 1.6], [80.0, 50.0, 1.6]],
                    color: [0.10, 0.45, 0.24],
                },
                OracleTri {
                    v: [[0.0, 0.0, 1.6], [80.0, 50.0, 1.6], [0.0, 50.0, 1.6]],
                    color: [0.10, 0.45, 0.24],
                },
            ];
            let fb = render_ortho_pbr(
                &tris,
                width,
                height,
                [-5.0, -5.0],
                [85.0, 55.0],
                [30, 35, 42],
            );
            println!(
                "pbr_oracle width={} height={} fnv1a=0x{:016x}",
                fb.width,
                fb.height,
                fb.checksum_fnv1a()
            );
        }
    }
    Ok(())
}
