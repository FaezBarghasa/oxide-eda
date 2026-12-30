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
    /// Look up a metric fastener and compute an ISO 286 hole/shaft fit (`sculta-cad::fits`).
    IsoFit {
        #[arg(long, default_value = "M3")]
        fastener: String,
        #[arg(long, default_value = "H7")]
        hole_class: String,
        #[arg(long, default_value = "g6")]
        shaft_class: String,
    },
    /// Evaluate a parametric `sculta-lang` CAD script for RF shields / enclosures.
    CadPipe {
        #[arg(long)]
        script: String,
    },
    /// Print the formal GBNF grammar for zero-syntax-error LLM CAD decoding (`sculta-lang`).
    CadGrammar,
    /// List available isotropic linear-elastic FEM materials (`sculta-fem`).
    FemMaterials,
    /// Run a static linear-elastic FEM stress/deflection solve on a PCB substrate (`sculta-fem`).
    FemSolve {
        #[arg(long, default_value = "al_6061_t6")]
        material: String,
        #[arg(long, default_value_t = 60.0)]
        width: f64,
        #[arg(long, default_value_t = 20.0)]
        length: f64,
        #[arg(long, default_value_t = 1.6)]
        thickness: f64,
        #[arg(long, default_value_t = -5.0)]
        fz_n: f64,
    },
    /// Export a PCB substrate as a slicer-ready `.3mf` archive (`sculta-print::export_3mf`).
    Export3mf {
        #[arg(long, default_value = "bambu_p1s")]
        printer: String,
        #[arg(long, default_value_t = 60.0)]
        width: f64,
        #[arg(long, default_value_t = 40.0)]
        length: f64,
        #[arg(long, default_value_t = 1.6)]
        thickness: f64,
        #[arg(long)]
        out: PathBuf,
    },
    /// Auto-orient a PCB substrate for minimal 3D-print supports (`sculta-print::orient`).
    AutoOrient {
        #[arg(long, default_value = "bambu_p1s")]
        printer: String,
        #[arg(long, default_value_t = 60.0)]
        width: f64,
        #[arg(long, default_value_t = 40.0)]
        length: f64,
        #[arg(long, default_value_t = 1.6)]
        thickness: f64,
    },
    /// Render a visual PNG DFM defect heatmap (`sculta-print::heatmap`).
    DfmHeatmap {
        #[arg(long, default_value = "bambu_p1s")]
        printer: String,
        #[arg(long, default_value_t = 60.0)]
        width: f64,
        #[arg(long, default_value_t = 40.0)]
        length: f64,
        #[arg(long, default_value_t = 1.6)]
        thickness: f64,
        #[arg(long, default_value_t = 256)]
        size: usize,
        #[arg(long)]
        out: PathBuf,
    },
    /// Extract named numeric parameters from a `sculta-lang` CAD script (`sculta-cad::params`).
    CadParams {
        #[arg(long)]
        script: String,
    },
    /// Evaluate a unit-aware EDA length expression into millimetres (`ocs_expr`).
    EvalExpr { expr: String },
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
        McadCommand::IsoFit {
            fastener,
            hole_class,
            shaft_class,
        } => {
            let spec = oxide_physics::native_mcad::lookup_metric_fastener_spec(&fastener)
                .map_err(|e| format!("fastener lookup failed: {e}"))?;
            let fit = oxide_physics::native_mcad::iso_mounting_hole_fit(
                spec.nominal_mm,
                &hole_class,
                &shaft_class,
            )
            .map_err(|e| format!("ISO fit failed: {e}"))?;
            println!(
                "fastener={} nominal_mm={:.2} tap_drill_mm={:.2} clearance_normal_mm={:.2} fit={} min_cl_um={:.1} max_cl_um={:.1} class={:?}",
                spec.size,
                spec.nominal_mm,
                spec.tap_drill_mm,
                spec.clearance_normal_mm,
                fit.fit_designation,
                fit.min_clearance_um,
                fit.max_clearance_um,
                fit.fit_class
            );
        }
        McadCommand::CadPipe { script } => {
            let mut scene = sculta_core::Scene::new();
            let obs = sculta_lang::eval_script(&mut scene, sculta_lang::Dialect::Pipe, &script)
                .map_err(|e| format!("sculta-lang eval failed: {e}"))?;
            println!("{obs:?}");
        }
        McadCommand::CadGrammar => {
            print!("{}", sculta_lang::SPEC_PIPE_GBNF);
        }
        McadCommand::FemMaterials => {
            let names = oxide_physics::native_mcad::fem_material_names();
            println!("{}", serde_json::to_string_pretty(&names)?);
        }
        McadCommand::FemSolve {
            material,
            width,
            length,
            thickness,
            fz_n,
        } => {
            let solid =
                pcb_geom::native_cad::build_pcb_solid_with_holes(width, length, thickness, &[])
                    .map_err(|e| format!("solid build failed: {e}"))?;
            let report = oxide_physics::native_mcad::solve_static_enclosure_fem(
                &solid,
                &material,
                [0.0, 0.0, fz_n],
            )
            .map_err(|e| format!("FEM solve failed: {e}"))?;
            println!("{}", serde_json::to_string_pretty(&report)?);
        }
        McadCommand::Export3mf {
            printer,
            width,
            length,
            thickness,
            out,
        } => {
            let solid =
                pcb_geom::native_cad::build_pcb_solid_with_holes(width, length, thickness, &[])
                    .map_err(|e| format!("solid build failed: {e}"))?;
            let bytes = oxide_physics::native_mcad::export_mesh_3mf(&solid, &printer, "pcb_board")
                .map_err(|e| format!("3MF export failed: {e}"))?;
            oxide_types::atomic_io::atomic_write(&out, &bytes)?;
            println!("export_3mf ok out={} bytes={}", out.display(), bytes.len());
        }
        McadCommand::AutoOrient {
            printer,
            width,
            length,
            thickness,
        } => {
            let solid =
                pcb_geom::native_cad::build_pcb_solid_with_holes(width, length, thickness, &[])
                    .map_err(|e| format!("solid build failed: {e}"))?;
            let res = oxide_physics::native_mcad::auto_orient_for_printing(&solid, &printer)
                .map_err(|e| format!("auto orient failed: {e}"))?;
            println!("{}", serde_json::to_string_pretty(&res)?);
        }
        McadCommand::DfmHeatmap {
            printer,
            width,
            length,
            thickness,
            size,
            out,
        } => {
            let solid =
                pcb_geom::native_cad::build_pcb_solid_with_holes(width, length, thickness, &[])
                    .map_err(|e| format!("solid build failed: {e}"))?;
            let report = oxide_physics::native_mcad::audit_mesh_printability(&solid, &printer)
                .map_err(|e| format!("DFM audit failed: {e}"))?;
            let png = oxide_physics::native_mcad::render_dfm_heatmap_png(&solid, &report, size)
                .map_err(|e| format!("heatmap render failed: {e}"))?;
            oxide_types::atomic_io::atomic_write(&out, &png)?;
            println!("dfm_heatmap ok out={} bytes={}", out.display(), png.len());
        }
        McadCommand::CadParams { script } => {
            let schema = oxide_physics::native_mcad::extract_cad_params(&script);
            println!("{}", serde_json::to_string_pretty(&schema)?);
        }
        McadCommand::EvalExpr { expr } => {
            let mm = pcb_geom::expr_eval::eval_length_mm(&expr)
                .map_err(|e| format!("eval_length_mm failed: {e}"))?;
            println!("{mm:.6}");
        }
    }
    Ok(())
}
