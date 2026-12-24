//! Automatic xSignal topology extraction across two-pin passives (P3.1).
//!
//! Traverses series resistors/capacitors/inductors to form end-to-end signal paths
//! (e.g., DDR4/DDR5 fly-by or AC-coupled SerDes links) with exact delay budgets.

use std::collections::{BTreeMap, VecDeque};

/// Speed of light in vacuum (`mm / ps`).
pub const C0_MM_PER_PS: f64 = 0.299_792_458;

/// Directed or undirected segment belonging to a copper net.
#[derive(Debug, Clone, PartialEq)]
pub struct NetSpan {
    pub net_id: u32,
    pub length_mm: f64,
    pub er_eff: f64,
}

/// Two-pin series passive bridging `net_a <-> net_b` (e.g., `R1`, `C12`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SeriesPassive {
    pub refdes: String,
    pub net_a: u32,
    pub net_b: u32,
}

/// Extracted end-to-end xSignal path spanning one or more nets across series passives.
#[derive(Debug, Clone, PartialEq)]
pub struct XSignalPath {
    pub start_net: u32,
    pub end_net: u32,
    pub nets: Vec<u32>,
    pub passives: Vec<String>,
    pub total_length_mm: f64,
    pub flight_time_ps: f64,
}

/// Extract shortest passive-bridged xSignal path from `start_net` to `end_net`.
pub fn extract_xsignal(
    start_net: u32,
    end_net: u32,
    spans: &[NetSpan],
    passives: &[SeriesPassive],
) -> Option<XSignalPath> {
    let mut net_len: BTreeMap<u32, (f64, f64)> = BTreeMap::new();
    for s in spans {
        let e = net_len.entry(s.net_id).or_insert((0.0, s.er_eff.max(1.0)));
        e.0 += s.length_mm.max(0.0);
        e.1 = s.er_eff.max(1.0);
    }

    let mut adj: BTreeMap<u32, Vec<(u32, &str)>> = BTreeMap::new();
    for p in passives {
        adj.entry(p.net_a)
            .or_default()
            .push((p.net_b, p.refdes.as_str()));
        adj.entry(p.net_b)
            .or_default()
            .push((p.net_a, p.refdes.as_str()));
    }

    let mut queue: VecDeque<(u32, Vec<u32>, Vec<String>)> = VecDeque::new();
    let mut visited = std::collections::BTreeSet::new();
    queue.push_back((start_net, vec![start_net], Vec::new()));
    visited.insert(start_net);

    while let Some((cur, nets, refs)) = queue.pop_front() {
        if cur == end_net {
            let mut total_length_mm = 0.0;
            let mut flight_time_ps = 0.0;
            for &nid in &nets {
                if let Some(&(len, er)) = net_len.get(&nid) {
                    total_length_mm += len;
                    flight_time_ps += len * er.sqrt() / C0_MM_PER_PS;
                }
            }
            return Some(XSignalPath {
                start_net,
                end_net,
                nets,
                passives: refs,
                total_length_mm,
                flight_time_ps,
            });
        }
        if let Some(edges) = adj.get(&cur) {
            for &(next, refdes) in edges {
                if visited.insert(next) {
                    let mut next_nets = nets.clone();
                    next_nets.push(next);
                    let mut next_refs = refs.clone();
                    next_refs.push(refdes.to_string());
                    queue.push_back((next, next_nets, next_refs));
                }
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_ac_coupled_xsignal_flight_time() {
        let spans = vec![
            NetSpan {
                net_id: 1,
                length_mm: 10.0,
                er_eff: 4.0,
            },
            NetSpan {
                net_id: 2,
                length_mm: 5.0,
                er_eff: 4.0,
            },
        ];
        let passives = vec![SeriesPassive {
            refdes: "C10".into(),
            net_a: 1,
            net_b: 2,
        }];
        let xs = extract_xsignal(1, 2, &spans, &passives).unwrap();
        assert_eq!(xs.nets, vec![1, 2]);
        assert_eq!(xs.passives, vec!["C10"]);
        assert!((xs.total_length_mm - 15.0).abs() < 1e-9);
        // 15 mm * sqrt(4.0) / 0.299792458 mm/ps ≈ 100.069 ps
        assert!((xs.flight_time_ps - 100.069).abs() < 0.05);
    }
}
