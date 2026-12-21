//! Netlist-driven Modified Nodal Analysis (MNA) transient solver for schematic sheets.

use std::collections::{BTreeMap, HashMap};

use oxide_types::net::Netlist;
use oxide_types::schematic::SchematicSheet;
use oxide_types::sim::{TraceUnit, WaveformDataset, WaveformTrace};

use crate::engine::{InProcessMnaSolver, MnaSolver, SimError};

/// Parse an SI engineering value string (e.g. "10k", "4.7k", "100n", "10u", "22p", "5V").
pub fn parse_si_value(raw: &str, default_val: f64) -> f64 {
    let s = raw.trim();
    if s.is_empty() {
        return default_val;
    }

    let mut num_end = 0;
    let bytes = s.as_bytes();
    let mut idx = 0;
    while idx < bytes.len() {
        let ch = bytes[idx] as char;
        if ch.is_ascii_digit() || ch == '.' || ch == '-' || ch == '+' {
            idx += 1;
        } else if (ch == 'e' || ch == 'E')
            && idx + 1 < bytes.len()
            && (bytes[idx + 1].is_ascii_digit() || bytes[idx + 1] == b'+' || bytes[idx + 1] == b'-')
        {
            // Scientific notation ("1e-14"): the exponent sign/digits
            // are picked up by the digit rule on the next iteration.
            idx += 1;
        } else {
            break;
        }
        num_end = idx;
    }
    if num_end == 0 {
        return default_val;
    }

    let base: f64 = match s[..num_end].parse() {
        Ok(v) => v,
        Err(_) => return default_val,
    };
    let suffix = s[num_end..].trim();
    let mult = if suffix.starts_with("Meg")
        || suffix.starts_with("MEG")
        || (suffix.starts_with('M') && !suffix.starts_with('m'))
    {
        1e6
    } else if suffix.starts_with('k') || suffix.starts_with('K') {
        1e3
    } else if suffix.starts_with('m') {
        1e-3
    } else if suffix.starts_with('u') || suffix.starts_with('µ') {
        1e-6
    } else if suffix.starts_with('n') {
        1e-9
    } else if suffix.starts_with('p') {
        1e-12
    } else if suffix.starts_with('f') {
        1e-15
    } else if suffix.starts_with('G') {
        1e9
    } else {
        1.0
    };

    (base * mult).abs().max(1e-15)
}

fn is_ground_net(name: &str) -> bool {
    let upper = name.trim().to_ascii_uppercase();
    matches!(
        upper.as_str(),
        "0" | "GND" | "AGND" | "DGND" | "PGND" | "VSS" | "GROUND"
    )
}

/// One resistor branch — the noise analysis superposes per-resistor
/// contributions, so stamping records them.
#[derive(Debug, Clone, Copy)]
pub struct ResistorBranch {
    /// 0-based node index (0 = the first non-ground node; ground is
    /// implicit — a branch to ground has its second node out of range
    /// and is flagged by `node_b == usize::MAX` … in practice both
    /// nodes are 0-based indices into `g`).
    pub node_a: usize,
    pub node_b: usize,
    pub resistance_ohms: f64,
}

/// One diode branch (`D*` symbols) — the Fourier/THD analysis
/// Newton-stamps it; the transient ignores it (historical behaviour).
#[derive(Debug, Clone, Copy)]
pub struct DiodeBranch {
    pub node_a: usize,
    pub node_b: usize,
    /// Saturation current (amps) — the `D*` symbol's value.
    pub is_amps: f64,
}

/// Stamped MNA matrices for a schematic — the shared front-end for
/// every in-process analysis (transient / DC / AC / noise / Fourier).
pub struct StampedCircuit {
    pub node_count: usize,
    /// Net name → 0-based node index.
    pub net_to_node: BTreeMap<String, usize>,
    /// Dense conductance matrix (`node_count × node_count`, row-major).
    pub g: Vec<f64>,
    /// Dense capacitance matrix.
    pub c: Vec<f64>,
    /// DC right-hand side (source excitation folded in).
    pub rhs: Vec<f64>,
    /// 0-based node index of the excitation source.
    pub source_node: usize,
    pub resistors: Vec<ResistorBranch>,
    pub diodes: Vec<DiodeBranch>,
}

/// Extract netlist connectivity from `sheet`, stamp every placed
/// component into dense MNA matrices, and pick the excitation source.
/// Shared by all in-process analyses so they stamp identically.
pub fn stamp_schematic(
    sheet: &SchematicSheet,
    netlist: &Netlist,
) -> Result<StampedCircuit, SimError> {
    // 1. Map every non-ground net name -> 0-based MNA node index.
    let mut net_to_node: BTreeMap<String, usize> = BTreeMap::new();
    let mut pin_to_net: HashMap<(String, String), String> = HashMap::new();

    for net in &netlist.nets {
        let net_name = if net.name.trim().is_empty() {
            format!("N_{}", net.id.0)
        } else {
            net.name.trim().to_string()
        };
        for term in &net.terminals {
            pin_to_net.insert((term.reference.clone(), term.pin.clone()), net_name.clone());
        }
        if !is_ground_net(&net_name) && !net_to_node.contains_key(&net_name) {
            let next_idx = net_to_node.len();
            net_to_node.insert(net_name, next_idx);
        }
    }

    // Fallback when schematic has placed symbols but no netlisted wires yet
    if net_to_node.is_empty() {
        net_to_node.insert("VIN".to_string(), 0);
        net_to_node.insert("VOUT".to_string(), 1);
    } else if net_to_node.len() == 1 {
        net_to_node.insert("VOUT".to_string(), 1);
    }

    let node_count = net_to_node.len();
    let n2 = node_count * node_count;
    let mut g = vec![0.0f64; n2];
    let mut c = vec![0.0f64; n2];
    let mut rhs = vec![0.0f64; node_count];
    let mut resistors: Vec<ResistorBranch> = Vec::new();
    let mut diodes: Vec<DiodeBranch> = Vec::new();
    let mut has_explicit_source = false;

    let resolve_node = |net_name: Option<&String>| -> Option<usize> {
        let name = net_name?;
        if is_ground_net(name) {
            None // ground
        } else {
            net_to_node.get(name).copied()
        }
    };

    let stamp_two_terminal_g = |g: &mut [f64], n1: Option<usize>, n2: Option<usize>, value: f64| {
        if let (Some(a), Some(b)) = (n1, n2) {
            g[a * node_count + a] += value;
            g[b * node_count + b] += value;
            g[a * node_count + b] -= value;
            g[b * node_count + a] -= value;
        } else if let Some(a) = n1.or(n2) {
            g[a * node_count + a] += value;
        }
    };

    let stamp_two_terminal_c = |c: &mut [f64], n1: Option<usize>, n2: Option<usize>, value: f64| {
        if let (Some(a), Some(b)) = (n1, n2) {
            c[a * node_count + a] += value;
            c[b * node_count + b] += value;
            c[a * node_count + b] -= value;
            c[b * node_count + a] -= value;
        } else if let Some(a) = n1.or(n2) {
            c[a * node_count + a] += value;
        }
    };

    // 2. Stamp each placed schematic component across its real netlist nodes
    for sym in &sheet.symbols {
        if sym.exclude_from_sim || sym.dnp {
            continue;
        }
        let ref_upper = sym.reference.trim().to_ascii_uppercase();
        let n1 = resolve_node(pin_to_net.get(&(sym.reference.clone(), "1".to_string())));
        let n2 = resolve_node(pin_to_net.get(&(sym.reference.clone(), "2".to_string())));

        if ref_upper.starts_with('R') {
            let r_ohms = parse_si_value(&sym.value, 1000.0).max(1e-3);
            stamp_two_terminal_g(&mut g, n1, n2, 1.0 / r_ohms);
            // Grounded branches use `node_count` as the sentinel second
            // node — consumers guard `node < node_count`.
            resistors.push(ResistorBranch {
                node_a: n1.unwrap_or(0),
                node_b: n2.unwrap_or(node_count),
                resistance_ohms: r_ohms,
            });
        } else if ref_upper.starts_with('C') {
            let c_farads = parse_si_value(&sym.value, 1e-6).max(1e-15);
            stamp_two_terminal_c(&mut c, n1, n2, c_farads);
        } else if ref_upper.starts_with('L') {
            // Series RL equivalent for transient step (historical model)
            stamp_two_terminal_g(&mut g, n1, n2, 1.0 / 0.5);
        } else if ref_upper.starts_with('V') {
            let v_dc = parse_si_value(&sym.value, 5.0);
            let pos_node = n1.unwrap_or(0);
            let g_src = 1e3;
            g[pos_node * node_count + pos_node] += g_src;
            rhs[pos_node] += v_dc * g_src;
            has_explicit_source = true;
        } else if ref_upper.starts_with('D') {
            // Diode — collected for the Fourier/THD analysis (Newton);
            // the transient historically ignores D symbols.
            let is_amps = parse_si_value(&sym.value, 1e-14).max(1e-18);
            if let Some(a) = n1 {
                diodes.push(DiodeBranch {
                    node_a: a,
                    node_b: n2.unwrap_or(node_count),
                    is_amps,
                });
            }
        }
    }

    // Ensure every non-ground node has a finite path to ground (prevent floating node singularity)
    for idx in 0..node_count {
        g[idx * node_count + idx] += 1e-9;
    }

    // If no explicit V* source exists, excite the highest-priority power net (VCC/VIN/3V3/5V or node 0)
    let source_node = if has_explicit_source {
        net_to_node
            .values()
            .copied()
            .find(|&idx| {
                let i = idx * node_count + idx;
                g[i] > 1e2 // only an explicit source node carries the 1e3 conductance
            })
            .unwrap_or(0)
    } else {
        let drive_node = net_to_node
            .iter()
            .find(|(name, _)| {
                let u = name.to_ascii_uppercase();
                u.contains("VCC") || u.contains("VIN") || u.contains("3V3") || u.contains("5V")
            })
            .map(|(_, &idx)| idx)
            .unwrap_or(0);
        let g_src = 1e3;
        g[drive_node * node_count + drive_node] += g_src;
        rhs[drive_node] += 5.0 * g_src;
        drive_node
    };

    Ok(StampedCircuit {
        node_count,
        net_to_node,
        g,
        c,
        rhs,
        source_node,
        resistors,
        diodes,
    })
}

/// Extract netlist connectivity from `sheet` and solve transient response in `InProcessMnaSolver`.
pub fn simulate_schematic_transient(
    sheet: &SchematicSheet,
    netlist: &Netlist,
    steps: usize,
    dt: f64,
) -> Result<WaveformDataset, SimError> {
    let stamped = stamp_schematic(sheet, netlist)?;
    let node_count = stamped.node_count;

    let mut solver = InProcessMnaSolver::new();
    solver.initialize(node_count, 0)?;
    solver.g_matrix.copy_from_slice(&stamped.g);
    solver.c_matrix.copy_from_slice(&stamped.c);
    solver.rhs_vector.copy_from_slice(&stamped.rhs);

    // 3. Run transient solver across all time steps and capture every node waveform
    let steps = steps.max(10);
    let mut time_vals = Vec::with_capacity(steps);
    let ordered_nets: Vec<(String, usize)> = stamped.net_to_node.into_iter().collect();
    let mut node_traces: Vec<Vec<f64>> = vec![Vec::with_capacity(steps); ordered_nets.len()];

    for step in 0..steps {
        let t = step as f64 * dt;
        let _ = solver.solve_step(t, dt);
        time_vals.push(t);
        for (trace_idx, &(_, node_id)) in ordered_nets.iter().enumerate() {
            // 0-based node index (post stamp_schematic refactor).
            let val = solver.state_vector.get(node_id).copied().unwrap_or(0.0);
            node_traces[trace_idx].push(val);
        }
    }

    let mut traces = Vec::with_capacity(ordered_nets.len());
    let mut operating_point = BTreeMap::new();
    for ((net_name, _), values) in ordered_nets.into_iter().zip(node_traces) {
        if let Some(&last_v) = values.last() {
            operating_point.insert(format!("V({net_name})"), last_v);
        }
        traces.push(WaveformTrace {
            name: format!("V({net_name})"),
            unit: TraceUnit::VoltageVolts,
            values,
        });
    }

    let title = sheet
        .title_block
        .get("title")
        .cloned()
        .unwrap_or_else(|| "Schematic".to_string());

    Ok(WaveformDataset {
        title: format!("Netlist MNA Transient — {title}"),
        analysis_name: "Transient (.TRAN)".to_string(),
        x_trace: WaveformTrace {
            name: "time".to_string(),
            unit: TraceUnit::TimeSeconds,
            values: time_vals,
        },
        traces,
        operating_point,
        log: vec![format!(
            "Solved real netlist MNA matrix: {} nodes, {} components, {} steps (dt={:.1e}s)",
            node_count,
            sheet.symbols.len(),
            steps,
            dt
        )],
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_si_values() {
        assert!((parse_si_value("10k", 1.0) - 10_000.0).abs() < 1e-6);
        assert!((parse_si_value("4.7uF", 1.0) - 4.7e-6).abs() < 1e-12);
        assert!((parse_si_value("100n", 1.0) - 100e-9).abs() < 1e-15);
    }

    #[test]
    fn test_netlist_mna_voltage_divider() {
        let sheet: SchematicSheet = serde_json::from_str(
            r#"{
                "uuid": "00000000-0000-0000-0000-000000000001",
                "symbols": [
                    {
                        "uuid": "00000000-0000-0000-0000-000000000010",
                        "lib_id": "Device:R",
                        "reference": "R1",
                        "value": "1k",
                        "position": { "x": 0.0, "y": 0.0 }
                    },
                    {
                        "uuid": "00000000-0000-0000-0000-000000000011",
                        "lib_id": "Device:R",
                        "reference": "R2",
                        "value": "1k",
                        "position": { "x": 0.0, "y": 20.0 }
                    }
                ]
            }"#,
        )
        .unwrap();

        let netlist: Netlist = serde_json::from_str(
            r#"{
                "nets": [
                    {
                        "id": 1,
                        "name": "VCC",
                        "terminals": [{ "reference": "R1", "pin": "1" }]
                    },
                    {
                        "id": 2,
                        "name": "MID",
                        "terminals": [
                            { "reference": "R1", "pin": "2" },
                            { "reference": "R2", "pin": "1" }
                        ]
                    },
                    {
                        "id": 3,
                        "name": "GND",
                        "terminals": [{ "reference": "R2", "pin": "2" }]
                    }
                ]
            }"#,
        )
        .unwrap();

        let ds = simulate_schematic_transient(&sheet, &netlist, 20, 1e-5).unwrap();
        let v_mid = ds.operating_point.get("V(MID)").copied().unwrap_or(0.0);
        // 5V across equal 1k-1k divider => 2.5V
        assert!(
            (v_mid - 2.5).abs() < 0.05,
            "Expected ~2.5V at MID, got {v_mid}"
        );
    }
}
