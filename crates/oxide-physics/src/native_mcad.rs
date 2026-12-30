//! Native `oxide-physics` MCAD co-design API backed by vendored `sculta-{print,sheet,fem}`.

/// Re-export vendored material catalogs and solvers directly inside `oxide-physics`.
pub fn sheet_material_names() -> Vec<&'static str> {
    sculta_sheet::list_materials()
        .iter()
        .map(|m| m.id)
        .collect()
}

pub fn fem_material_names() -> Vec<&'static str> {
    sculta_fem::list_materials().iter().map(|m| m.id).collect()
}

/// Result of a native sheet-metal bend-allowance calculation for an RF shield or chassis.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BendAllowanceResult {
    pub bend_allowance_mm: f64,
    pub bend_deduction_mm: f64,
    pub k_factor: f64,
}

/// Compute sheet-metal bend allowance & deduction via `sculta_sheet::compute_bend`.
pub fn rf_shield_bend_allowance(
    thickness_mm: f64,
    inner_radius_mm: f64,
    bend_angle_deg: f64,
    k_factor: f64,
) -> Result<BendAllowanceResult, String> {
    let k = k_factor.clamp(0.0, 1.0);
    let res = sculta_sheet::compute_bend(thickness_mm, inner_radius_mm, bend_angle_deg, k)
        .map_err(|e| e.to_string())?;
    Ok(BendAllowanceResult {
        bend_allowance_mm: res.bend_allowance,
        bend_deduction_mm: res.bend_deduction,
        k_factor: k,
    })
}

/// Audit a 3D mesh for printability DFM violations via `sculta_print::dfm::audit_mesh`.
pub fn audit_mesh_printability(
    mesh: &sculta_core::PolyMesh,
    printer_id: &str,
) -> Result<sculta_print::dfm::DfmReport, String> {
    let printer = sculta_print::profiles::get_printer(printer_id)
        .ok_or_else(|| format!("unknown printer profile: {printer_id}"))?;
    let material = sculta_print::profiles::default_material_for_printer(printer);
    let opts = sculta_print::dfm::DfmOptions::default();
    Ok(sculta_print::dfm::audit_mesh(
        mesh, printer, material, &opts,
    ))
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
    fn rf_shield_90deg_bend_uses_sculta_sheet_kernel() {
        let res = rf_shield_bend_allowance(1.0, 1.0, 90.0, 0.4).expect("valid bend");
        let expected_ba = std::f64::consts::FRAC_PI_2 * (1.0 + 0.4 * 1.0);
        assert!((res.bend_allowance_mm - expected_ba).abs() < 1e-6);
    }
}
