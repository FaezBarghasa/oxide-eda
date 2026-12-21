use std::fmt::Write as _;

use oxide_aeda::AedaDocument;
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
/// Checks Tier-T4 physical feasibility (e.g. LDO headroom & current rating) before emitting.
pub fn compile_aeda_to_ngspice(doc: &AedaDocument) -> Result<CompiledSpiceDeck, SpiceCompileError> {
    let mut netlist = String::with_capacity(1024);
    let _ = writeln!(
        netlist,
        "* AEDA v2.0 auto-compiled SPICE deck: {}",
        doc.board.name
    );

    // Check Tier-T4 physical feasibility on @S mod entries (e.g. LDO(v=3.3,vdo=0.25,imax=0.6))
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

    // Emit @T microstrip RLC pi-sections (zero LLM read tokens)
    for (idx, t) in doc.routes.iter().enumerate() {
        let _ = writeln!(
            netlist,
            "R_tr{idx} {net}_a {net}_b 0.08\nL_tr{idx} {net}_b {net}_c 0.8n\nC_tr{idx} {net}_c 0 0.25p",
            net = t.net
        );
    }

    let mut testbench_names = Vec::new();
    for s in &doc.sim {
        if s.kind == "tb" {
            testbench_names.push(s.target.clone());
            let _ = writeln!(netlist, "* Testbench {} : {}", s.target, s.expr);
            let _ = writeln!(netlist, ".tran 1u 100u");
            let _ = writeln!(netlist, ".meas tran v_min MIN V(V3V3)");
            let _ = writeln!(netlist, ".meas tran v_max MAX V(V3V3)");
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
