//! IPC-D-356-A bare-board netlist import and compare (C2 — Altium
//! `Tools → Netlist → Extract + Compare`, the `Netlist-Compare.rpt`
//! equivalent).
//!
//! Two directions:
//! - **Import**: parse an IPC-D-356-A reference file (fab bare-board test
//!   netlist) into [`Ipcd356Netlist`].
//! - **Compare**: extract connectivity from a placed board
//!   ([`extract_connectivity`]) and diff it against the reference
//!   ([`compare_netlists`]), producing a [`NetlistCompareReport`].
//!
//! Altium invariant honoured here: single-pin nets surface as *unnamed
//! "missing nets"* in the report — never silently dropped.

use oxide_types::net::{Net, NetId, Netlist, Terminal};
use oxide_types::pcb::PcbBoard;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeSet, HashMap};
use std::path::Path;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum Ipcd356Error {
    #[error("I/O error reading IPC-D-356 file: {0}")]
    Io(#[from] std::io::Error),
    #[error("IPC-D-356 parse error at line {line}: {message}")]
    Parse { line: usize, message: String },
}

/// One net in an IPC-D-356-A reference file.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Ipcd356Net {
    /// Net name. Empty for unnamed nets — single-pin nets with no name are
    /// Altium's "missing nets", reported but never dropped.
    pub name: String,
    /// Connected terminals as `(reference designator, pin)`.
    pub terminals: Vec<(String, String)>,
}

/// Parsed IPC-D-356-A reference.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Ipcd356Netlist {
    pub nets: Vec<Ipcd356Net>,
}

impl Ipcd356Netlist {
    /// Parses IPC-D-356-A text.
    ///
    /// Record grammar (whitespace/tab separated):
    /// - `*...` lines are comments, `%` lines are metadata headers — skipped.
    /// - A net record is `<net-name> <terminal>...` where each terminal is
    ///   either a `REF-PIN` token (`R1-1`) or a `REF PIN` pair (`R1 1`).
    /// - A record whose first field is empty (line starts with whitespace)
    ///   is an unnamed net — the Altium missing-net case.
    pub fn parse(text: &str) -> Result<Self, Ipcd356Error> {
        let mut nets = Vec::new();
        for (idx, raw_line) in text.lines().enumerate() {
            let line_no = idx + 1;
            let line = raw_line.trim_end();
            let trimmed = line.trim_start();
            if trimmed.is_empty() || trimmed.starts_with('*') || trimmed.starts_with('%') {
                continue;
            }
            if trimmed.starts_with('!') {
                continue; // alternate comment marker
            }

            let fields: Vec<&str> = if line.starts_with(|c: char| c.is_whitespace()) {
                // Unnamed net: leading whitespace preserves the empty name.
                let mut f: Vec<&str> = line.split_whitespace().collect();
                f.insert(0, "");
                f
            } else {
                line.split_whitespace().collect()
            };

            let name = fields[0].to_string();
            let mut terminals = Vec::new();
            let mut i = 1;
            while i < fields.len() {
                let token = fields[i];
                if let Some((pre, post)) = token.split_once('-') {
                    // REF-PIN combined token.
                    terminals.push((pre.to_string(), post.to_string()));
                    i += 1;
                } else if i + 1 < fields.len() && !fields[i + 1].contains('-') {
                    // REF PIN pair.
                    terminals.push((token.to_string(), fields[i + 1].to_string()));
                    i += 2;
                } else {
                    return Err(Ipcd356Error::Parse {
                        line: line_no,
                        message: format!(
                            "dangling terminal field `{token}` (expected `REF-PIN` or `REF PIN`)"
                        ),
                    });
                }
            }
            nets.push(Ipcd356Net { name, terminals });
        }
        Ok(Self { nets })
    }

    /// Parses an IPC-D-356-A file from disk.
    pub fn parse_file(path: &Path) -> Result<Self, Ipcd356Error> {
        let text = std::fs::read_to_string(path)?;
        Self::parse(&text)
    }
}

/// One terminal-set disagreement inside a name-matched net.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TerminalMismatch {
    pub net: String,
    /// Terminals only the reference netlist has.
    pub reference_only: Vec<(String, String)>,
    /// Terminals only the extracted board connectivity has.
    pub extraction_only: Vec<(String, String)>,
}

/// Altium `Netlist-Compare.rpt` style comparison result.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct NetlistCompareReport {
    /// Nets present in both reference and extraction, terminal sets equal.
    pub matched: Vec<String>,
    /// Nets present in the reference but missing from the extraction
    /// (the compare report's headline list).
    pub missing_nets: Vec<String>,
    /// Nets present in the extraction but not in the reference.
    pub extra_nets: Vec<String>,
    /// Single-pin nets, surfaced as unnamed "missing nets" (Altium's
    /// documented behaviour — never silently dropped).
    pub single_pin_nets: Vec<String>,
    /// Name-matched nets whose terminal sets differ.
    pub terminal_mismatches: Vec<TerminalMismatch>,
}

impl NetlistCompareReport {
    /// True when nothing is missing, extra, or mismatched.
    pub fn is_clean(&self) -> bool {
        self.missing_nets.is_empty()
            && self.extra_nets.is_empty()
            && self.terminal_mismatches.is_empty()
    }

    /// Renders the report in Altium `Netlist-Compare.rpt` style.
    pub fn format_report(&self) -> String {
        let mut out = String::new();
        out.push_str(
            "Netlist Compare Report (IPC-D-356 reference vs extracted board connectivity)\n",
        );
        out.push_str(
            "===========================================================================\n",
        );
        out.push_str(&format!("Matched nets:        {}\n", self.matched.len()));
        out.push_str(&format!(
            "Missing nets:        {}\n",
            self.missing_nets.len()
        ));
        out.push_str(&format!("Extra nets:          {}\n", self.extra_nets.len()));
        out.push_str(&format!(
            "Missing (1-pin):     {}\n",
            self.single_pin_nets.len()
        ));
        out.push_str(&format!(
            "Terminal mismatches: {}\n\n",
            self.terminal_mismatches.len()
        ));
        if !self.missing_nets.is_empty() {
            out.push_str("--- Nets in reference, missing from extraction ---\n");
            for name in &self.missing_nets {
                out.push_str(&format!("  {name}\n"));
            }
            out.push('\n');
        }
        if !self.single_pin_nets.is_empty() {
            out.push_str("--- Single-pin nets (unnamed missing nets) ---\n");
            for name in &self.single_pin_nets {
                out.push_str(&format!("  {name}\n"));
            }
            out.push('\n');
        }
        if !self.extra_nets.is_empty() {
            out.push_str("--- Nets in extraction, absent from reference ---\n");
            for name in &self.extra_nets {
                out.push_str(&format!("  {name}\n"));
            }
            out.push('\n');
        }
        if !self.terminal_mismatches.is_empty() {
            out.push_str("--- Terminal mismatches ---\n");
            for m in &self.terminal_mismatches {
                out.push_str(&format!("  net {}\n", m.net));
                for (r, p) in &m.reference_only {
                    out.push_str(&format!("    reference only: {r}.{p}\n"));
                }
                for (r, p) in &m.extraction_only {
                    out.push_str(&format!("    extraction only: {r}.{p}\n"));
                }
            }
            out.push('\n');
        }
        out.push_str(if self.is_clean() {
            "RESULT: CLEAN — extracted connectivity matches the IPC-D-356 reference.\n"
        } else {
            "RESULT: DIFFERENCES FOUND — see lists above.\n"
        });
        out
    }
}

/// Extracts the connectivity netlist from a placed board: pads grouped by
/// their assigned net. This is the "extraction" side of the compare — what
/// Altium's *Netlist → Extract* produces from the physical board (with NC
/// drill cross-layer connectivity supplied by the C1 importer).
pub fn extract_connectivity(board: &PcbBoard) -> Netlist {
    let mut by_net: HashMap<&str, Vec<Terminal>> = HashMap::new();
    let mut order: Vec<&str> = Vec::new();
    for fp in &board.footprints {
        for pad in &fp.pads {
            if let Some(net) = &pad.net {
                let entry = by_net.entry(net.name.as_str()).or_default();
                if entry.is_empty() && !order.contains(&net.name.as_str()) {
                    order.push(net.name.as_str());
                }
                entry.push(Terminal::new(
                    fp.uuid,
                    fp.reference.clone(),
                    pad.number.clone(),
                ));
            }
        }
    }
    let mut nets = Vec::new();
    for (name, terminals) in by_net {
        nets.push(Net {
            id: NetId(nets.len() as u32),
            name: name.to_string(),
            class: None,
            wires: Vec::new(),
            junctions: Vec::new(),
            terminals,
        });
    }
    // Deterministic order: follow board net definition order where known.
    nets.sort_by_key(|n| {
        board
            .nets
            .iter()
            .position(|d| d.name == n.name)
            .unwrap_or(usize::MAX)
    });
    Netlist::from_nets(nets)
}

fn terminal_set(terms: &[(String, String)]) -> BTreeSet<(String, String)> {
    terms.iter().cloned().collect()
}

/// Compares a reference IPC-D-356 netlist against extracted board
/// connectivity (Altium `Netlist → Compare`).
///
/// Matching is name-first, then connectivity-first: a reference net whose
/// name is absent from the extraction still matches when its terminal set
/// is identical (net renames are not "missing nets"). Single-pin nets are
/// collected into [`NetlistCompareReport::single_pin_nets`] as unnamed
/// missing nets, per Altium's documented behaviour.
pub fn compare_netlists(reference: &Ipcd356Netlist, extracted: &Netlist) -> NetlistCompareReport {
    let mut report = NetlistCompareReport::default();

    let ext_by_name: HashMap<&str, &Net> = extracted
        .nets
        .iter()
        .map(|n| (n.name.as_str(), n))
        .collect();
    let mut ext_unmatched: Vec<&Net> = Vec::new();
    let mut ref_unmatched: Vec<&Ipcd356Net> = Vec::new();

    // Pass 1: match by name.
    for ref_net in &reference.nets {
        match ext_by_name.get(ref_net.name.as_str()) {
            Some(ext_net) => {
                let ref_set = terminal_set(&ref_net.terminals);
                let ext_set: BTreeSet<(String, String)> = ext_net
                    .terminals
                    .iter()
                    .map(|t| (t.reference.clone(), t.pin.clone()))
                    .collect();
                if ref_set == ext_set {
                    report.matched.push(ref_net.name.clone());
                } else {
                    report.terminal_mismatches.push(TerminalMismatch {
                        net: ref_net.name.clone(),
                        reference_only: ref_set.difference(&ext_set).cloned().collect(),
                        extraction_only: ext_set.difference(&ref_set).cloned().collect(),
                    });
                }
            }
            None => ref_unmatched.push(ref_net),
        }
    }
    let matched_ext_names: BTreeSet<&str> = report.matched.iter().map(|s| s.as_str()).collect();
    for ext_net in &extracted.nets {
        if !matched_ext_names.contains(ext_net.name.as_str()) {
            ext_unmatched.push(ext_net);
        }
    }

    // Pass 2: match remaining by terminal-set equality (net renames).
    let mut still_ref: Vec<&Ipcd356Net> = Vec::new();
    for ref_net in ref_unmatched {
        let ref_set = terminal_set(&ref_net.terminals);
        let hit = ext_unmatched.iter().position(|ext| {
            let ext_set: BTreeSet<(String, String)> = ext
                .terminals
                .iter()
                .map(|t| (t.reference.clone(), t.pin.clone()))
                .collect();
            ext_set == ref_set && !ref_set.is_empty()
        });
        match hit {
            Some(pos) => {
                report.matched.push(ref_net.name.clone());
                ext_unmatched.remove(pos);
            }
            None => still_ref.push(ref_net),
        }
    }

    // Single-pin nets (Altium unnamed missing nets) come first.
    for ref_net in &still_ref {
        if ref_net.terminals.len() == 1 {
            let label = if ref_net.name.is_empty() {
                format!("<unnamed>.{}", ref_net.terminals[0].0)
            } else {
                ref_net.name.clone()
            };
            report.single_pin_nets.push(label);
        } else {
            report.missing_nets.push(ref_net.name.clone());
        }
    }
    for ext_net in &ext_unmatched {
        if ext_net.terminals.len() == 1 {
            report.single_pin_nets.push(if ext_net.name.is_empty() {
                format!("<unnamed>.{}", ext_net.terminals[0].reference)
            } else {
                ext_net.name.clone()
            });
        } else {
            report.extra_nets.push(ext_net.name.clone());
        }
    }

    report.matched.sort();
    report.missing_nets.sort();
    report.extra_nets.sort();
    report.single_pin_nets.sort();
    report
}

#[cfg(test)]
mod tests {
    use super::*;
    use oxide_types::net::Terminal;
    use uuid::Uuid;

    const SAMPLE_D356: &str = "\
* IPC-D-356-A sample
%
%F7559 FILE / demo.d356
GND\tR1-2\tU1-3
SIG_A U1-1 R1-1
SIG_B\tU1-2
";

    #[test]
    fn test_parse_ipc_d_356() {
        let nl = Ipcd356Netlist::parse(SAMPLE_D356).unwrap();
        assert_eq!(nl.nets.len(), 3);

        let gnd = nl.nets.iter().find(|n| n.name == "GND").unwrap();
        assert_eq!(
            gnd.terminals,
            vec![
                ("R1".to_string(), "2".to_string()),
                ("U1".to_string(), "3".to_string())
            ]
        );

        let sig_a = nl.nets.iter().find(|n| n.name == "SIG_A").unwrap();
        assert_eq!(sig_a.terminals.len(), 2);

        let sig_b = nl.nets.iter().find(|n| n.name == "SIG_B").unwrap();
        assert_eq!(sig_b.terminals, vec![("U1".to_string(), "2".to_string())]);
    }

    #[test]
    fn test_parse_unnamed_single_pin_net() {
        // A line starting with whitespace is an unnamed net (Altium missing net).
        let nl = Ipcd356Netlist::parse("  J1-1\n").unwrap();
        assert_eq!(nl.nets.len(), 1);
        assert_eq!(nl.nets[0].name, "");
        assert_eq!(
            nl.nets[0].terminals,
            vec![("J1".to_string(), "1".to_string())]
        );
    }

    #[test]
    fn test_parse_dangling_terminal_errors() {
        let err = Ipcd356Netlist::parse("SIG_A U1\n").unwrap_err();
        assert!(matches!(err, Ipcd356Error::Parse { line: 1, .. }));
    }

    fn net(name: &str, terms: &[(&str, &str)]) -> Net {
        Net {
            id: NetId(0),
            name: name.to_string(),
            class: None,
            wires: Vec::new(),
            junctions: Vec::new(),
            terminals: terms
                .iter()
                .map(|(r, p)| Terminal::new(Uuid::new_v4(), *r, *p))
                .collect(),
        }
    }

    #[test]
    fn test_compare_clean() {
        let reference = Ipcd356Netlist::parse(SAMPLE_D356).unwrap();
        let extracted = Netlist::from_nets(vec![
            net("GND", &[("R1", "2"), ("U1", "3")]),
            net("SIG_A", &[("U1", "1"), ("R1", "1")]), // order swapped — same set
            net("SIG_B", &[("U1", "2")]),
        ]);
        let report = compare_netlists(&reference, &extracted);
        assert!(report.is_clean(), "{}", report.format_report());
        assert_eq!(report.matched.len(), 3);
        assert!(report.missing_nets.is_empty());
        assert!(report.single_pin_nets.is_empty());
    }

    #[test]
    fn test_compare_reports_missing_nets() {
        // Proof bar: nets in the reference but missing from the extraction
        // are listed by name.
        let reference = Ipcd356Netlist::parse(
            "GND\tR1-2\nSIG_A U1-1 R1-1\nSIG_C\tU1-4 U2-4\nSIG_D U2-1 U3-1\n",
        )
        .unwrap();
        let extracted = Netlist::from_nets(vec![
            net("GND", &[("R1", "2")]),
            net("SIG_A", &[("U1", "1"), ("R1", "1")]),
        ]);
        let report = compare_netlists(&reference, &extracted);
        assert!(!report.is_clean());
        assert_eq!(report.missing_nets, vec!["SIG_C", "SIG_D"]);
        let rendered = report.format_report();
        assert!(rendered.contains("SIG_C"));
        assert!(rendered.contains("SIG_D"));
    }

    #[test]
    fn test_compare_single_pin_nets_are_unnamed_missing_nets() {
        // Altium invariant: single-pin nets surface as unnamed missing nets.
        let reference = Ipcd356Netlist::parse("  J1-1\nTP_STUB J2 5\n").unwrap();
        let extracted = Netlist::from_nets(vec![]);
        let report = compare_netlists(&reference, &extracted);
        assert!(report.missing_nets.is_empty());
        assert_eq!(report.single_pin_nets.len(), 2);
        assert!(
            report
                .single_pin_nets
                .iter()
                .any(|n| n.starts_with("<unnamed>"))
        );
        assert!(report.single_pin_nets.iter().any(|n| n == "TP_STUB"));
    }

    #[test]
    fn test_compare_terminal_mismatch_and_rename() {
        let reference = Ipcd356Netlist::parse("OLD_NAME U1-1 R1-1\n").unwrap();
        // Extraction has the same terminals under a new name, plus a stray.
        let extracted = Netlist::from_nets(vec![
            net("NEW_NAME", &[("U1", "1"), ("R1", "1")]),
            net("STRAY", &[("U9", "1"), ("U9", "2")]),
        ]);
        let report = compare_netlists(&reference, &extracted);
        // Rename matches by connectivity.
        assert!(report.matched.contains(&"OLD_NAME".to_string()));
        assert!(report.missing_nets.is_empty());
        assert_eq!(report.extra_nets, vec!["STRAY"]);

        // Terminal-set difference under the same name is a mismatch.
        let reference2 = Ipcd356Netlist::parse("SIG U1-1 U1-2\n").unwrap();
        let extracted2 = Netlist::from_nets(vec![net("SIG", &[("U1", "1")])]);
        let report2 = compare_netlists(&reference2, &extracted2);
        assert_eq!(report2.terminal_mismatches.len(), 1);
        assert_eq!(report2.terminal_mismatches[0].net, "SIG");
        assert_eq!(
            report2.terminal_mismatches[0].reference_only,
            vec![("U1".to_string(), "2".to_string())]
        );
    }

    #[test]
    fn test_extract_connectivity_from_board() {
        use oxide_types::pcb::{Footprint, Pad, PadShape, PadType, Point};
        let mut board = PcbBoard::default();
        let fp = Footprint {
            uuid: Uuid::new_v4(),
            reference: "R1".to_string(),
            pads: vec![
                Pad {
                    uuid: Uuid::new_v4(),
                    number: "1".to_string(),
                    pad_type: PadType::Smd,
                    shape: PadShape::Rect,
                    position: Point::new(0.0, 0.0),
                    size: Point::new(0.6, 0.8),
                    drill: None,
                    layers: vec!["TopCopper".to_string()],
                    net: Some(oxide_types::pcb::PadNet {
                        number: 1,
                        name: "SIG_A".to_string(),
                    }),
                    roundrect_ratio: 0.0,
                    testpoint: oxide_types::pcb::TestpointKind::None,
                },
                Pad {
                    uuid: Uuid::new_v4(),
                    number: "2".to_string(),
                    pad_type: PadType::Smd,
                    shape: PadShape::Rect,
                    position: Point::new(0.0, 0.0),
                    size: Point::new(0.6, 0.8),
                    drill: None,
                    layers: vec!["TopCopper".to_string()],
                    net: Some(oxide_types::pcb::PadNet {
                        number: 1,
                        name: "SIG_A".to_string(),
                    }),
                    roundrect_ratio: 0.0,
                    testpoint: oxide_types::pcb::TestpointKind::None,
                },
                Pad {
                    uuid: Uuid::new_v4(),
                    number: "2".to_string(),
                    pad_type: PadType::Smd,
                    shape: PadShape::Rect,
                    position: Point::new(1.0, 0.0),
                    size: Point::new(0.6, 0.8),
                    drill: None,
                    layers: vec!["TopCopper".to_string()],
                    net: Some(oxide_types::pcb::PadNet {
                        number: 2,
                        name: "GND".to_string(),
                    }),
                    roundrect_ratio: 0.0,
                    testpoint: oxide_types::pcb::TestpointKind::None,
                },
            ],
            ..Default::default()
        };
        board.footprints.push(fp);

        let extracted = extract_connectivity(&board);
        assert_eq!(extracted.nets.len(), 2);
        let names: BTreeSet<&str> = extracted.nets.iter().map(|n| n.name.as_str()).collect();
        assert!(names.contains("SIG_A"));
        assert!(names.contains("GND"));
    }
}
