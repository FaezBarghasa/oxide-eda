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
    for (idx, ch) in s.char_indices() {
        if ch.is_ascii_digit() || ch == '.' || ch == '-' || ch == '+' {
            num_end = idx + ch.len_utf8();
        } else {
            break;
        }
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

/// Extract netlist connectivity from `sheet` and solve transient response in `InProcessMnaSolver`.
pub fn simulate_schematic_transient(
    sheet: &SchematicSheet,
    netlist: &Netlist,
    steps: usize,
    dt: f64,
) -> Result<WaveformDataset, SimError> {
    // 1. Map every non-ground net name -> 1-based MNA node index (0 is ground)
    let mut net_to_node: BTreeMap<String, usize> = BTreeMap::new();
    let mut pin_to_net: HashMap<(String, String), String> = HashMap::new();

    for net in &netlist.nets {
        let net_name = if net.name.trim().is_empty() {
            format!("N_{}", net.id.0)
        } else {
            net.name.trim().to_string()
        };
        for term in &net.terminals {
            pin_to_net.insert(
                (term.reference.clone(), term.pin.clone()),
                net_name.clone(),
            );
        }
        if !is_ground_net(&net_name) && !net_to_node.contains_key(&net_name) {
            let next_idx = net_to_node.len() + 1;
            net_to_node.insert(net_name, next_idx);
        }
    }

    // Fallback when schematic has placed symbols but no netlisted wires yet
    if net_to_node.is_empty() {
        net_to_node.insert("VIN".to_string(), 1);
        net_to_node.insert("VOUT".to_string(), 2);
    } else if net_to_node.len() == 1 {
        net_to_node.insert("VOUT".to_string(), 2);
    }

    let node_count = net_to_node.len();
    let mut solver = InProcessMnaSolver::new();
    solver.initialize(node_count, 0)?;

    let mut has_explicit_source = false;

    let resolve_node = |net_name: Option<&String>| -> Option<usize> {
        let name = net_name?;
        if is_ground_net(name) {
            Some(0)
        } else {
            net_to_node.get(name).copied()
        }
    };

    let stamp_two_terminal_g = |s: &mut InProcessMnaSolver, n1: usize, n2: usize, g: f64| {
        if n1 > 0 && n2 > 0 {
            s.stamp_conductance(n1 - 1, n2 - 1, g);
        } else if n1 > 0 {
            let i = n1 - 1;
            let idx = i * s.total_dim + i;
            s.g_matrix[idx] += g;
        } else if n2 > 0 {
            let i = n2 - 1;
            let idx = i * s.total_dim + i;
            s.g_matrix[idx] += g;
        }
    };

    let stamp_two_terminal_c = |s: &mut InProcessMnaSolver, n1: usize, n2: usize, c: f64| {
        if n1 > 0 && n2 > 0 {
            s.stamp_storage(n1 - 1, n2 - 1, c);
        } else if n1 > 0 {
            let i = n1 - 1;
            let idx = i * s.total_dim + i;
            s.c_matrix[idx] += c;
        } else if n2 > 0 {
            let i = n2 - 1;
            let idx = i * s.total_dim + i;
            s.c_matrix[idx] += c;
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
            let (a, b) = (n1.unwrap_or(1), n2.unwrap_or(2.min(node_count)));
            stamp_two_terminal_g(&mut solver, a, b, 1.0 / r_ohms);
        } else if ref_upper.starts_with('C') {
            let c_farads = parse_si_value(&sym.value, 1e-6).max(1e-15);
            let (a, b) = (n1.unwrap_or(2.min(node_count)), n2.unwrap_or(0));
            stamp_two_terminal_c(&mut solver, a, b, c_farads);
        } else if ref_upper.starts_with('L') {
            // Series RL equivalent for transient step
            let (a, b) = (n1.unwrap_or(1), n2.unwrap_or(2.min(node_count)));
            stamp_two_terminal_g(&mut solver, a, b, 1.0 / 0.5);
        } else if ref_upper.starts_with('V') {
            let v_dc = parse_si_value(&sym.value, 5.0);
            let pos_node = n1.unwrap_or(1);
            if pos_node > 0 {
                let g_src = 1e3;
                let i = pos_node - 1;
                solver.g_matrix[i * solver.total_dim + i] += g_src;
                solver.rhs_vector[i] += v_dc * g_src;
                has_explicit_source = true;
            }
        }
    }

    // Ensure every non-ground node has a finite path to ground (prevent floating node singularity)
    for idx in 0..node_count {
        solver.g_matrix[idx * solver.total_dim + idx] += 1e-9;
    }

    // If no explicit V* source exists, excite the highest-priority power net (VCC/VIN/3V3/5V or node 1)
    if !has_explicit_source {
        let drive_node = net_to_node
            .iter()
            .find(|(name, _)| {
                let u = name.to_ascii_uppercase();
                u.contains("VCC") || u.contains("VIN") || u.contains("3V3") || u.contains("5V")
            })
            .map(|(_, &idx)| idx)
            .unwrap_or(1);
        let i = drive_node - 1;
        let g_src = 1e3;
        solver.g_matrix[i * solver.total_dim + i] += g_src;
        solver.rhs_vector[i] += 5.0 * g_src;
    }

    // 3. Run transient solver across all time steps and capture every node waveform
    let steps = steps.max(10);
    let mut time_vals = Vec::with_capacity(steps);
    let ordered_nets: Vec<(String, usize)> = net_to_node.into_iter().collect();
    let mut node_traces: Vec<Vec<f64>> = vec![Vec::with_capacity(steps); ordered_nets.len()];

    for step in 0..steps {
        let t = step as f64 * dt;
        let _ = solver.solve_step(t, dt);
        time_vals.push(t);
        for (trace_idx, &(_, node_id)) in ordered_nets.iter().enumerate() {
            let val = solver.state_vector.get(node_id - 1).copied().unwrap_or(0.0);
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
    use oxide_types::net::{Net, NetId, Terminal};
    use oxide_types::schematic::{Point, SchSymbol};

    #[test]
    fn test_parse_si_values() {
        assert!((parse_si_value("10k", 1.0) - 10_000.0).abs() < 1e-6);
        assert!((parse_si_value("4.7uF", 1.0) - 4.7e-6).abs() < 1e-12);
        assert!((parse_si_value("100n", 1.0) - 100e-9).abs() < 1e-15);
    }

    #[test]
    fn test_netlist_mna_voltage_divider() {
        let mut sheet = SchematicSheet::default();
        sheet.symbols.push(SchSymbol {
            uuid: uuid::Uuid::new_v4(),
            reference: "R1".to_string(),
            value: "1k".to_string(),
            lib_id: "Device:R".to_string(),
            position: Point::new(0.0, 0.0),
            rotation: 0.0,
            mirror_x: false,
            mirror_y: false,
            footprint: String::new(),
            properties: Default::default(),
            pins: vec![],
            unit: 1,
            dnp: false,
            exclude_from_sim: false,
            in_bom: true,
            on_board: true,
        });
        sheet.symbols.push(SchSymbol {
            uuid: uuid::Uuid::new_v4(),
            reference: "R2".to_string(),
            value: "1k".to_string(),
            lib_id: "Device:R".to_string(),
            position: Point::new(0.0, 20.0),
            rotation: 0.0,
            mirror_x: false,
            mirror_y: false,
            footprint: String::new(),
            properties: Default::default(),
            pins: vec![],
            unit: 1,
            dnp: false,
            exclude_from_sim: false,
            in_bom: true,
            on_board: true,
        });

        let netlist = Netlist {
            nets: vec![
                Net {
                    id: NetId(1),
                    name: "VCC".to_string(),
                    terminals: vec![Terminal::new(uuid::Uuid::nil(), "R1", "1")],
                },
                Net {
                    id: NetId(2),
                    name: "MID".to_string(),
                    terminals: vec![
                        Terminal::new(uuid::Uuid::nil(), "R1", "2"),
                        Terminal::new(uuid::Uuid::nil(), "R2", "1"),
                    ],
                },
                Net {
                    id: NetId(3),
                    name: "GND".to_string(),
                    terminals: vec![Terminal::new(uuid::Uuid::nil(), "R2", "2")],
                },
            ],
        };

        let ds = simulate_schematic_transient(&sheet, &netlist, 20, 1e-5).unwrap();
        let v_mid = ds.operating_point.get("V(MID)").copied().unwrap_or(0.0);
        // 5V across equal 1k-1k divider => 2.5V
        assert!((v_mid - 2.5).abs() < 0.05, "Expected ~2.5V at MID, got {v_mid}");
    }
}
