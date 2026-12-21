use std::fmt::Write as _;

use oxide_aeda::{AedaDocument, GridScalar};
use oxide_physics::analytical::microstrip_z0_and_diff;
use thiserror::Error;

#[derive(Debug, Error, PartialEq, Eq)]
pub enum SpiceCompileError {
    /// AnalogPortBench Tier-T4 Infeasibility Protocol: spec violates physical bounds.
    #[error("INFEASIBLE: {0}")]
    Infeasible(String),
    #[error("invalid @S expression: {0}")]
    InvalidExpr(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CompiledSpiceDeck {
    pub title: String,
    pub netlist: String,
    pub testbench_names: Vec<String>,
}

/// Compile `@P`, `@N`, `@S`, and `@T` from an [`AedaDocument`] into a compact ngspice `.meas` deck.
/// Checks Tier-T4 physical feasibility and computes microstrip RLC parasitics via `oxide-physics`.
pub fn compile_aeda_to_ngspice(doc: &AedaDocument) -> Result<CompiledSpiceDeck, SpiceCompileError> {
    let mut netlist = String::with_capacity(1024);
    let _ = writeln!(
        netlist,
        "* AEDA v2.0 auto-compiled SPICE deck: {}",
        doc.board.name
    );

    for s in &doc.sim {
        if s.kind == "mod" {
            let params = parse_kv_params(&s.expr);
            if s.expr.starts_with("LDO(") {
                let vout = params.get("v").copied().unwrap_or(3.3);
                let vdo = params.get("vdo").copied().unwrap_or(0.25);
                let vin = params.get("vin").copied().unwrap_or(5.0);
                if vin - vdo < vout {
                    return Err(SpiceCompileError::Infeasible(format!(
                        "{} LDO headroom violated: vin({vin}V) - vdo({vdo}V) < vout({vout}V)",
                        s.target
                    )));
                }
                let _ = writeln!(
                    netlist,
                    "* Behavioral LDO {} vout={vout} vdo={vdo}",
                    s.target
                );
                let _ = writeln!(netlist, "V_{} {} 0 DC {vout}", s.target, s.target);
            }
        }
    }

    // Extract analytical microstrip RLGC parasitics from @T width and @B stackup (H=0.11mm, T=35um, er=4.2 defaults)
    for (idx, t) in doc.routes.iter().enumerate() {
        let w_mm = GridScalar::parse_grid(&t.width)
            .map(|g| (g.to_nm(doc.unit_um) as f64 / 1_000_000.0).max(0.05))
            .unwrap_or(0.15);
        let len_mm = parse_route_length_mm(&t.path, doc.unit_um).unwrap_or(10.0);
        let ms = microstrip_z0_and_diff(w_mm, w_mm, 0.11, 0.035, 4.2);
        // R_dc = rho * L / (w * t) with rho_cu = 1.72e-5 ohm*mm
        let r_ohm = (1.72e-5 * len_mm / (w_mm * 0.035)).max(1e-4);
        // L' = Z0 * t_pd, C' = t_pd / Z0 (t_pd in ps/mm -> ns/mm = 1e-3)
        let t_pd_ns_per_mm = ms.t_pd_ps_per_mm * 1e-3;
        let l_nh = ms.z0_ohm * t_pd_ns_per_mm * len_mm;
        let c_pf = (t_pd_ns_per_mm / ms.z0_ohm) * 1000.0 * len_mm;
        let _ = writeln!(
            netlist,
            "R_tr{idx} {net}_a {net}_b {r_ohm:.4}\nL_tr{idx} {net}_b {net}_c {l_nh:.3}n\nC_tr{idx} {net}_c 0 {c_pf:.3}p",
            net = t.net
        );
    }

    let mut testbench_names = Vec::new();
    for s in &doc.sim {
        if s.kind == "tb" {
            testbench_names.push(s.target.clone());
            let node = extract_voltage_node(&s.expr).unwrap_or("V3V3");
            let _ = writeln!(netlist, "* Testbench {} : {}", s.target, s.expr);
            let _ = writeln!(netlist, ".tran 1u 100u");
            let _ = writeln!(netlist, ".meas tran v_min MIN V({node})");
            let _ = writeln!(netlist, ".meas tran v_max MAX V({node})");
        }
    }

    let _ = writeln!(netlist, ".end");
    Ok(CompiledSpiceDeck {
        title: doc.board.name.clone(),
        netlist,
        testbench_names,
    })
}

/// Format `.meas` scalar margins into a single compact line for the LLM verdict tail.
pub fn format_meas_summary(
    tb_name: &str,
    min_v: f64,
    max_v: f64,
    spec_min_v: f64,
    spec_max_v: f64,
) -> String {
    let pass = min_v >= spec_min_v && max_v <= spec_max_v;
    let margin_lo_mv = ((min_v - spec_min_v) * 1000.0).round() as i64;
    let margin_hi_mv = ((spec_max_v - max_v) * 1000.0).round() as i64;
    let status = if pass { "PASS" } else { "FAIL" };
    format!(
        "SIM {tb_name}: {status} min={min_v:.2}V({margin_lo_mv:+}mV) max={max_v:.2}V({margin_hi_mv:+}mV)"
    )
}

fn extract_voltage_node(expr: &str) -> Option<&str> {
    let (_, after) = expr.split_once("V(")?;
    let (node, _) = after.split_once(')')?;
    let node = node.trim();
    if node.is_empty() { None } else { Some(node) }
}

fn parse_route_length_mm(path: &str, unit_um: u32) -> Option<f64> {
    let mut total_mm = 0.0;
    for tok in path.split_whitespace() {
        if let Some(h_val) = tok.strip_prefix('h')
            && let Ok(g) = GridScalar::parse_grid(h_val)
        {
            total_mm += g.to_nm(unit_um) as f64 / 1_000_000.0;
        }
    }
    if total_mm > 0.0 { Some(total_mm) } else { None }
}

fn parse_kv_params(expr: &str) -> std::collections::HashMap<&str, f64> {
    let mut map = std::collections::HashMap::new();
    if let Some((_, inner)) = expr.split_once('(') {
        let inner = inner.trim_end_matches(')');
        for part in inner.split(',') {
            if let Some((k, v)) = part.split_once('=')
                && let Ok(num) = v
                    .trim()
                    .trim_end_matches(['u', 'm', 'V', 'A'])
                    .parse::<f64>()
            {
                map.insert(k.trim(), num);
            }
        }
    }
    map
}
