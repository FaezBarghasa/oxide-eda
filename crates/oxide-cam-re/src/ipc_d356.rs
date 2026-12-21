//! IPC-D-356-A test-netlist parser.
//!
//! Record grammar (whitespace/tab separated), matching the reference
//! implementation in `oxide-net`:
//! - `*…` lines are comments, `%` lines are metadata headers — skipped.
//! - `!` is the alternate comment marker — skipped.
//! - A net record is `<net-name> <terminal>…` where each terminal is
//!   either a `REF-PIN` token (`R1-1`) or a `REF PIN` pair (`R1 1`).
//! - A record whose first field is empty (line starts with whitespace) is
//!   an unnamed net — the Altium "missing nets" case, reported but kept.
//!
//! `total_length_nm` on the produced [`ExtractedNet`] is 0: the test
//! netlist carries connectivity, not geometry — trace lengths come from
//! the copper layers (see [`crate::gerber`]).

use serde::{Deserialize, Serialize};

use crate::{CamReError, ExtractedNet};

/// One parsed IPC-D-356 net record.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Ipcd356Record {
    /// Net name; empty for unnamed (Altium missing-net) records.
    pub name: String,
    /// Connected terminals as `(reference designator, pin)`.
    pub terminals: Vec<(String, String)>,
}

impl Ipcd356Record {
    /// Convert to the crate-level [`ExtractedNet`] summary. `node_count`
    /// and `single_pin` carry the connectivity facts; `total_length_nm`
    /// stays 0 (geometry lives in the Gerber layers).
    pub fn to_extracted(&self) -> ExtractedNet {
        ExtractedNet {
            name: self.name.clone(),
            total_length_nm: 0,
            node_count: self.terminals.len(),
            single_pin: self.terminals.len() == 1,
        }
    }
}

/// Parse IPC-D-356-A text into net records.
pub fn parse_ipc_d356(text: &str) -> Result<Vec<Ipcd356Record>, CamReError> {
    let mut records = Vec::new();
    for (line_no, raw_line) in text.lines().enumerate() {
        let line = raw_line.trim_end();
        let trimmed = line.trim_start();
        if trimmed.is_empty() || trimmed.starts_with('*') || trimmed.starts_with('%') {
            continue;
        }
        if trimmed.starts_with('!') {
            continue; // alternate comment marker
        }
        let line_no = line_no + 1;

        // Unnamed nets keep their empty name via the leading whitespace.
        let fields: Vec<&str> = if line.starts_with(|c: char| c.is_whitespace()) {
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
            } else if i + 1 < fields.len() {
                // REF PIN pair (the PIN may itself contain characters).
                terminals.push((token.to_string(), fields[i + 1].to_string()));
                i += 2;
            } else {
                return Err(CamReError::Parse {
                    format: "ipc-d-356",
                    line: line_no,
                    message: format!(
                        "dangling terminal field `{token}` (expected `REF-PIN` or `REF PIN`)"
                    ),
                });
            }
        }
        records.push(Ipcd356Record { name, terminals });
    }
    Ok(records)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_named_and_unnamed_nets() {
        let text = concat!(
            "%356-NETLIST*\n",
            "* comment line\n",
            "! alternate comment\n",
            "GND R1-1 R2-2 U1-7\n",
            "/RESET U1-1 J3-1\n",
            " SOLO U5-3\n",
        );
        let records = parse_ipc_d356(text).expect("parse");
        assert_eq!(records.len(), 3);
        assert_eq!(records[0].name, "GND");
        assert_eq!(
            records[0].terminals,
            vec![
                ("R1".to_string(), "1".to_string()),
                ("R2".to_string(), "2".to_string()),
                ("U1".to_string(), "7".to_string()),
            ]
        );
        assert_eq!(records[1].name, "/RESET");
        // Altium missing-net case: leading whitespace → empty net name,
        // kept not dropped.
        assert_eq!(records[2].name, "");
        assert_eq!(records[2].terminals.len(), 1);
        let extracted = records[2].to_extracted();
        assert!(extracted.single_pin);
        assert_eq!(extracted.node_count, 1);
        assert_eq!(extracted.total_length_nm, 0);
    }

    #[test]
    fn ref_pin_pair_tokens() {
        let text = "NET_A R1 1 R2 2\n";
        let records = parse_ipc_d356(text).expect("parse");
        assert_eq!(records[0].terminals.len(), 2);
        assert_eq!(records[0].terminals[0], ("R1".to_string(), "1".to_string()));
    }

    #[test]
    fn dangling_terminal_errors() {
        // A bare REF with no PIN and no following pair is dangling.
        let text = "NET_B R1\n";
        let err = parse_ipc_d356(text).unwrap_err();
        assert!(matches!(err, CamReError::Parse { .. }));
    }
}
