//! Native `oxide-physics` MCAD co-design API backed by vendored `sculta-{print,sheet,fem}`.

/// Re-export vendored material catalogs and solvers directly inside `oxide-physics`.
pub fn sheet_material_names() -> Vec<&'static str> {
    oxide_cad_sheet::list_materials()
        .iter()
        .map(|m| m.id)
        .collect()
}

pub fn fem_material_names() -> Vec<&'static str> {
    oxide_cad_fem::list_materials().iter().map(|m| m.id).collect()
}

/// Result of a native sheet-metal bend-allowance calculation for an RF shield or chassis.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BendAllowanceResult {
    pub bend_allowance_mm: f64,
    pub bend_deduction_mm: f64,
    pub k_factor: f64,
}

/// Compute sheet-metal bend allowance & deduction via `oxide_cad_sheet::compute_bend`.
pub fn rf_shield_bend_allowance(
    thickness_mm: f64,
    inner_radius_mm: f64,
    bend_angle_deg: f64,
    k_factor: f64,
) -> Result<BendAllowanceResult, String> {
    let k = k_factor.clamp(0.0, 1.0);
    let res = oxide_cad_sheet::compute_bend(thickness_mm, inner_radius_mm, bend_angle_deg, k)
        .map_err(|e| e.to_string())?;
    Ok(BendAllowanceResult {
        bend_allowance_mm: res.bend_allowance,
        bend_deduction_mm: res.bend_deduction,
        k_factor: k,
    })
}

/// Audit a 3D mesh for printability DFM violations via `oxide_cad_print::dfm::audit_mesh`.
pub fn audit_mesh_printability(
    mesh: &oxide_cad_core::PolyMesh,
    printer_id: &str,
) -> Result<oxide_cad_print::dfm::DfmReport, String> {
    let printer = oxide_cad_print::profiles::get_printer(printer_id)
        .ok_or_else(|| format!("unknown printer profile: {printer_id}"))?;
    let material = oxide_cad_print::profiles::default_material_for_printer(printer);
    let opts = oxide_cad_print::dfm::DfmOptions::default();
    Ok(oxide_cad_print::dfm::audit_mesh(
        mesh, printer, material, &opts,
    ))
}

/// Look up a standard metric fastener (e.g. `"M2"`, `"M2.5"`, `"M3"`) via `oxide_cad::fits`.
pub fn lookup_metric_fastener_spec(
    name: &str,
) -> Result<&'static oxide_cad::fits::MetricFastenerSpec, String> {
    oxide_cad::fits::lookup_metric_fastener(name).map_err(|e| e.to_string())
}

/// Compute an ISO 286 shaft/hole fit (e.g. `("H7", "g6")`) via `oxide_cad::fits`.
pub fn iso_mounting_hole_fit(
    nominal_mm: f64,
    hole_class: &str,
    shaft_class: &str,
) -> Result<oxide_cad::fits::IsoFitResult, String> {
    oxide_cad::fits::compute_iso_fit(nominal_mm, hole_class, shaft_class)
        .map_err(|e| e.to_string())
}

/// Audit a 3D enclosure mesh for 3-axis CNC machinability via `oxide_cad::cnc_dfm`.
pub fn audit_enclosure_cnc(
    part_name: &str,
    mesh: &oxide_cad_core::PolyMesh,
    opts: oxide_cad::cnc_dfm::CncOptions,
) -> Result<oxide_cad::cnc_dfm::CncReport, String> {
    oxide_cad::cnc_dfm::audit_cnc_mesh(part_name, mesh, opts).map_err(|e| e.to_string())
}

/// Evaluate hinged/sliding enclosure joint motion for PCB interference via `oxide_cad::joints`.
#[allow(clippy::too_many_arguments)]
pub fn check_enclosure_joint_motion(
    moving: &oxide_cad_core::PolyMesh,
    joint: &oxide_cad::joints::JointSpec,
    obstacles: &[(String, &oxide_cad_core::PolyMesh)],
    start: f64,
    end: f64,
    steps: usize,
    clearance_tol: f64,
    bearing_parts: &[String],
) -> Result<oxide_cad::joints::JointMotionReport, String> {
    oxide_cad::joints::evaluate_joint_motion(
        moving,
        joint,
        obstacles,
        start,
        end,
        steps,
        clearance_tol,
        bearing_parts,
    )
    .map_err(|e| e.to_string())
}

/// Solve a static linear-elastic 3D FEM check on a PCB or enclosure mesh via `oxide_cad_fem`.
pub fn solve_static_enclosure_fem(
    mesh: &oxide_cad_core::PolyMesh,
    material_id: &str,
    force_n: [f64; 3],
) -> Result<oxide_cad_fem::FemReport, String> {
    let opts = oxide_cad_fem::FemOptions {
        material: material_id.to_string(),
        fixed: oxide_cad_fem::BoundaryPlane::MinX,
        load_face: oxide_cad_fem::BoundaryPlane::MaxX,
        force_n,
        max_grid_cells: 16,
        min_grid_cells: 2,
        scale_to_mm: 1.0,
        target_safety_factor: 2.0,
        displacement_limit_mm: None,
    };
    oxide_cad_fem::solve_static_fem(mesh, &opts).map_err(|e| e.to_string())
}

/// Export a 3D PCB or enclosure mesh as a multi-part `.3mf` archive via `oxide_cad_print::export_3mf`.
pub fn export_mesh_3mf(
    mesh: &oxide_cad_core::PolyMesh,
    printer_id: &str,
    part_name: &str,
) -> Result<Vec<u8>, String> {
    let printer = oxide_cad_print::profiles::get_printer(printer_id)
        .ok_or_else(|| format!("unknown printer profile: {printer_id}"))?;
    let material = oxide_cad_print::profiles::default_material_for_printer(printer);
    let opts = oxide_cad_print::export_3mf::Export3mfOptions {
        part_name: part_name.to_string(),
        ..Default::default()
    };
    oxide_cad_print::export_3mf::export_3mf_bytes(mesh, printer, material, &opts)
        .map_err(|e| e.to_string())
}

/// Automatically choose the minimal-support 3D-print orientation via `oxide_cad_print::orient`.
pub fn auto_orient_for_printing(
    mesh: &oxide_cad_core::PolyMesh,
    printer_id: &str,
) -> Result<oxide_cad_print::orient::OrientResult, String> {
    let printer = oxide_cad_print::profiles::get_printer(printer_id)
        .ok_or_else(|| format!("unknown printer profile: {printer_id}"))?;
    let material = oxide_cad_print::profiles::default_material_for_printer(printer);
    let opts = oxide_cad_print::dfm::DfmOptions::default();
    oxide_cad_print::orient::auto_orient(mesh, printer, material, &opts).map_err(|e| e.to_string())
}

/// Render a color-coded visual PNG DFM defect heatmap via `oxide_cad_print::heatmap`.
pub fn render_dfm_heatmap_png(
    mesh: &oxide_cad_core::PolyMesh,
    report: &oxide_cad_print::dfm::DfmReport,
    size_px: usize,
) -> Result<Vec<u8>, String> {
    oxide_cad_print::heatmap::render_report_heatmap_png(mesh, report, size_px)
        .map_err(|e| e.to_string())
}

/// Extract named numeric parameters from a `oxide-cad-lang` enclosure script via `oxide_cad::params`.
pub fn extract_cad_params(script: &str) -> oxide_cad::params::ParamSchema {
    oxide_cad::params::extract_params(script)
}

/// Compute parameter deltas between a baseline schema and overrides via `oxide_cad::params`.
pub fn diff_cad_params(
    baseline: &oxide_cad::params::ParamSchema,
    overrides: &std::collections::BTreeMap<String, f64>,
) -> Vec<oxide_cad::params::ParamDelta> {
    oxide_cad::params::diff_params(baseline, overrides)
}

/// Evaluate a dimensional/feature spec contract against a mm-scaled 3D mesh
/// via `oxide_cad_print::gate::verify_spec_on_mesh`.
pub fn verify_mcad_spec_on_mesh(
    mesh: &oxide_cad_core::PolyMesh,
    contract: &oxide_cad_print::gate::SpecContract,
) -> oxide_cad_print::gate::SpecReport {
    oxide_cad_print::gate::verify_spec_on_mesh(mesh, contract, None)
}

/// Unfold a sheet-metal RF shield or chassis into a 2D flat pattern via `oxide_cad_sheet::unfold`.
pub fn unfold_sheet_metal(
    part: &oxide_cad_sheet::SheetPart,
) -> Result<oxide_cad_sheet::FlatPattern, String> {
    oxide_cad_sheet::unfold(part).map_err(|e| e.to_string())
}

/// Fold a sheet-metal part definition into a 3D mesh assembly via `oxide_cad_sheet::fold`.
pub fn fold_sheet_metal(
    part: &oxide_cad_sheet::SheetPart,
) -> Result<oxide_cad_sheet::FoldedSheet, String> {
    oxide_cad_sheet::fold(part).map_err(|e| e.to_string())
}

/// Solve a constrained parametric 2D sketch via `oxide_cad::sketch_solver::solve_sketch`.
pub fn solve_parametric_sketch(
    spec: &oxide_cad::sketch_solver::SketchSpec,
) -> Result<oxide_cad::sketch_solver::SketchSolveResult, String> {
    oxide_cad::sketch_solver::solve_sketch(spec).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vendored_sheet_and_fem_material_catalogs_are_live() {
        assert!(!sheet_material_names().is_empty());
        assert!(!fem_material_names().is_empty());
    }

    #[test]
    fn rf_shield_90deg_bend_uses_oxide_cad_sheet_kernel() {
        let res = rf_shield_bend_allowance(1.0, 1.0, 90.0, 0.4).expect("valid bend");
        let expected_ba = std::f64::consts::FRAC_PI_2 * (1.0 + 0.4 * 1.0);
        assert!((res.bend_allowance_mm - expected_ba).abs() < 1e-6);
    }

    #[test]
    fn m3_fastener_and_iso_fit_use_oxide_cad() {
        let m3 = lookup_metric_fastener_spec("M3").expect("M3 spec present");
        assert!(m3.nominal_mm > 2.9 && m3.nominal_mm < 3.1);
        let fit = iso_mounting_hole_fit(3.0, "H7", "g6").expect("valid ISO fit");
        assert!(fit.min_clearance_um >= 0.0);
    }

    #[test]
    fn static_enclosure_fem_solves_cantilever_pcb_box() {
        let mesh = oxide_cad_core::primitives::make_box(60.0, 20.0, 1.6, 1);
        let mat_id = fem_material_names()[0];
        let report =
            solve_static_enclosure_fem(&mesh, mat_id, [0.0, 0.0, -5.0]).expect("FEM solve");
        assert!(report.max_displacement_mm > 0.0);
        assert!(report.max_von_mises_mpa > 0.0);
    }

    #[test]
    fn exports_3mf_auto_orients_and_renders_heatmap_png() {
        let mesh = oxide_cad_core::primitives::make_box(40.0, 30.0, 1.6, 1);
        let mf3 = export_mesh_3mf(&mesh, "bambu_p1s", "pcb_sub").expect("3mf export");
        assert!(mf3.starts_with(b"PK"), "3MF must be a valid zip archive");

        let oriented = auto_orient_for_printing(&mesh, "bambu_p1s").expect("auto orient");
        let png = render_dfm_heatmap_png(&mesh, &oriented.report, 64).expect("heatmap png");
        assert!(png.starts_with(&[0x89, b'P', b'N', b'G']), "expected PNG header");
    }

    #[test]
    fn extracts_and_diffs_parametric_cad_script_values() {
        let script = "width = 80.0\nheight = 50.0\n";
        let schema = extract_cad_params(script);
        let mut overrides = std::collections::BTreeMap::new();
        overrides.insert("width".to_string(), 100.0);
        let deltas = diff_cad_params(&schema, &overrides);
        assert!(!deltas.is_empty());
    }

    #[test]
    fn unfolds_and_folds_flat_sheet_metal_part() {
        let part = oxide_cad_sheet::SheetPart {
            name: "rf_shield".to_string(),
            width: 40.0,
            depth: 30.0,
            thickness: 0.8,
            bend_radius: 1.0,
            material: None,
            k_factor: Some(0.4),
            flanges: Vec::new(),
            holes: Vec::new(),
        };
        let flat = unfold_sheet_metal(&part).expect("unfold succeeds");
        assert!(flat.flat_width >= 40.0 && flat.flat_depth >= 30.0);
        let folded = fold_sheet_metal(&part).expect("fold succeeds");
        assert!(!folded.mesh.faces.is_empty());
    }

    #[test]
    fn solves_empty_parametric_sketch_cleanly() {
        let spec = oxide_cad::sketch_solver::SketchSpec {
            entities: Vec::new(),
            constraints: Vec::new(),
        };
        let res = solve_parametric_sketch(&spec).expect("sketch solver runs");
        assert!(matches!(
            res.status,
            oxide_cad::sketch_solver::SketchStatus::FullyConstrained
                | oxide_cad::sketch_solver::SketchStatus::UnderConstrained
        ));
    }
}
