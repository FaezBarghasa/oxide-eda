//! P18 — multi-board logical system: the manifest that links several
//! board targets into one system, inter-board net propagation
//! (`BoardA::J1.TX_P → BoardB::J3.RX_P`), and cross-board probing.
//!
//! Altium's `multi-board-design/` reference (logical-system +
//! physical-assembly) had **0 hits** in all crates before this module.
//! The MCAD mating side (`MultiBoardAssembly`, offsets/rotations,
//! harness connections) lives in [`super::multiboard_mcad`]; this is
//! the *logical* side: which boards belong to one system, and how nets
//! flow between them.
//!
//! # Model
//!
//! * [`BoardTarget`] — one board in the system (id + label + source
//!   document: a `.snxprj` project path or an embedded board id).
//! * [`BoardNetLink`] — one inter-board net link: `from` endpoint →
//!   `to` endpoint, optionally carrying the propagated net name.
//! * [`MultiBoardSystem`] — the manifest itself; [`propagate_nets`]
//!   unions linked endpoints (union-find) so a signal that leaves
//!   `BoardA::J1.TX_P` continues on `BoardB::J3.RX_P` as one net, and
//!   [`probe`] answers "what is this pin connected to on the other
//!   board?" (cross-board probing).

use std::collections::{BTreeMap, BTreeSet, HashSet};

use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// One board target inside a logical system.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BoardTarget {
    /// Stable identifier referenced by endpoints (e.g. `"LcdKey2V1"`).
    pub board_id: String,
    /// Human-readable label for the system manifest UI.
    pub label: String,
    /// Board source: a `.snxprj` project path or an embedded board id.
    pub source: String,
}

/// One end of an inter-board link: `board::reference.pin`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct BoardEndpoint {
    pub board_id: String,
    /// Component reference designator (e.g. `"J1"`).
    pub reference: String,
    /// Pin name or number (e.g. `"TX_P"`, `"3"`).
    pub pin: String,
}

impl BoardEndpoint {
    pub fn new(board_id: &str, reference: &str, pin: &str) -> Self {
        Self {
            board_id: board_id.to_string(),
            reference: reference.to_string(),
            pin: pin.to_string(),
        }
    }

    /// Canonical `board::ref.pin` key — union-find and probe lookups
    /// key on this.
    pub fn key(&self) -> String {
        format!("{}::{}.{}", self.board_id, self.reference, self.pin)
    }

    /// Parse the Altium-style notation `"BoardA::J1.TX_P"`. The pin is
    /// the last dot-separated segment; the reference is the segment
    /// before it.
    pub fn parse(notation: &str) -> Option<Self> {
        let (board_id, rest) = notation.split_once("::")?;
        let (reference, pin) = rest.rsplit_once('.')?;
        if board_id.is_empty() || reference.is_empty() || pin.is_empty() {
            return None;
        }
        Some(Self {
            board_id: board_id.to_string(),
            reference: reference.to_string(),
            pin: pin.to_string(),
        })
    }
}

/// One inter-board net link with an optional propagated net name.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BoardNetLink {
    pub from: BoardEndpoint,
    pub to: BoardEndpoint,
    /// Logical net name propagated across the link (`None` = unnamed —
    /// the propagated net stays unnamed rather than inventing one).
    #[serde(default)]
    pub net_name: Option<String>,
}

/// The logical multi-board system manifest.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MultiBoardSystem {
    pub uuid: Uuid,
    pub name: String,
    pub boards: Vec<BoardTarget>,
    pub links: Vec<BoardNetLink>,
}

impl MultiBoardSystem {
    pub fn new(name: &str) -> Self {
        Self {
            uuid: Uuid::now_v7(),
            name: name.to_string(),
            boards: Vec::new(),
            links: Vec::new(),
        }
    }

    pub fn add_board(&mut self, target: BoardTarget) {
        self.boards.push(target);
    }

    pub fn add_link(&mut self, link: BoardNetLink) {
        self.links.push(link);
    }

    /// Cross-board probe: resolve an endpoint to its linked
    /// counterpart. Works in both directions (from → to and to →
    /// from); `None` when the endpoint is unlinked.
    pub fn probe(&self, endpoint: &BoardEndpoint) -> Option<BoardEndpoint> {
        let key = endpoint.key();
        self.links.iter().find_map(|l| {
            if l.from.key() == key {
                Some(l.to.clone())
            } else if l.to.key() == key {
                Some(l.from.clone())
            } else {
                None
            }
        })
    }

    /// Inter-board net propagation: union-find over linked endpoints —
    /// every connected component becomes one [`PropagatedNet`]. A named
    /// link names its component's net (first name wins, deterministic
    /// by link order); unnamed links leave the net unnamed.
    pub fn propagate_nets(&self) -> Vec<PropagatedNet> {
        if self.links.is_empty() {
            return Vec::new();
        }
        let mut parent: BTreeMap<String, String> = BTreeMap::new();
        for l in &self.links {
            parent.entry(l.from.key()).or_insert_with(|| l.from.key());
            parent.entry(l.to.key()).or_insert_with(|| l.to.key());
        }
        for l in &self.links {
            uf_union(&mut parent, &l.from.key(), &l.to.key());
        }

        // Collect endpoints, de-duplicated by key.
        let mut seen = BTreeSet::new();
        let mut components: BTreeMap<String, Vec<BoardEndpoint>> = BTreeMap::new();
        for l in &self.links {
            for ep in [&l.from, &l.to] {
                if seen.insert(ep.key()) {
                    let root = uf_find(&mut parent, &ep.key());
                    components.entry(root).or_default().push(ep.clone());
                }
            }
        }
        // Deterministic endpoint order within each net.
        for endpoints in components.values_mut() {
            endpoints.sort_by(|a, b| a.key().cmp(&b.key()));
        }

        // Name each component from its first named link.
        let mut names: BTreeMap<String, String> = BTreeMap::new();
        for l in &self.links {
            if let Some(name) = &l.net_name {
                let root = uf_find(&mut parent, &l.from.key());
                names.entry(root).or_insert_with(|| name.clone());
            }
        }

        components
            .into_iter()
            .map(|(root, endpoints)| PropagatedNet {
                name: names.get(&root).cloned(),
                endpoints,
            })
            .collect()
    }

    /// Every link endpoint must reference a declared board — the
    /// manifest's structural integrity check.
    pub fn validate(&self) -> Result<(), String> {
        let ids: HashSet<&str> = self.boards.iter().map(|b| b.board_id.as_str()).collect();
        for l in &self.links {
            for ep in [&l.from, &l.to] {
                if !ids.contains(ep.board_id.as_str()) {
                    return Err(format!(
                        "link endpoint {} references undeclared board '{}'",
                        ep.key(),
                        ep.board_id
                    ));
                }
            }
        }
        Ok(())
    }
}

/// One propagated (possibly spanning several boards) net.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PropagatedNet {
    /// `None` when no link in the component carried a name.
    pub name: Option<String>,
    /// Every endpoint in the connected component, sorted by key.
    pub endpoints: Vec<BoardEndpoint>,
}

fn uf_find(parent: &mut BTreeMap<String, String>, k: &str) -> String {
    let root = {
        let mut cur = k.to_string();
        while parent.get(&cur).map(|p| p != &cur).unwrap_or(false) {
            cur = parent[&cur].clone();
        }
        cur
    };
    // Path compression.
    let mut cur = k.to_string();
    while cur != root {
        let next = parent.get(&cur).cloned().unwrap_or_else(|| cur.clone());
        parent.insert(cur, root.clone());
        cur = next;
    }
    root
}

fn uf_union(parent: &mut BTreeMap<String, String>, a: &str, b: &str) {
    let ra = uf_find(parent, a);
    let rb = uf_find(parent, b);
    if ra != rb {
        // Deterministic: the lexicographically smaller root wins.
        if ra < rb {
            parent.insert(rb, ra);
        } else {
            parent.insert(ra, rb);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_system() -> MultiBoardSystem {
        let mut sys = MultiBoardSystem::new("LcdKey2 + Titan SBC");
        sys.add_board(BoardTarget {
            board_id: "LcdKey2V1".into(),
            label: "LCD/Key board".into(),
            source: "boards/lcdkey2.snxprj".into(),
        });
        sys.add_board(BoardTarget {
            board_id: "TitanSbc".into(),
            label: "Titan SBC".into(),
            source: "boards/titan.snxprj".into(),
        });
        sys
    }

    /// P18 judge — the manifest round-trips through serde with links
    /// and names intact.
    #[test]
    fn multiboard_manifest_round_trips() {
        let mut sys = sample_system();
        sys.add_link(BoardNetLink {
            from: BoardEndpoint::new("LcdKey2V1", "J1", "TX_P"),
            to: BoardEndpoint::new("TitanSbc", "J3", "RX_P"),
            net_name: Some("UART_TX".into()),
        });
        let json = serde_json::to_string(&sys).expect("serialize");
        let back: MultiBoardSystem = serde_json::from_str(&json).expect("deserialize");
        assert_eq!(back, sys, "manifest must round-trip exactly");
        assert_eq!(back.links.len(), 1);
        assert_eq!(back.links[0].net_name.as_deref(), Some("UART_TX"));
        assert!(back.validate().is_ok());
    }

    /// P18 judge — inter-board net propagation: a link unions its
    /// endpoints; a chain A→B→C becomes ONE net spanning all three
    /// boards, named by the first named link.
    #[test]
    fn interboard_net_propagation_unions_chains() {
        let mut sys = MultiBoardSystem::new("chain");
        for id in ["A", "B", "C"] {
            sys.add_board(BoardTarget {
                board_id: id.into(),
                label: id.into(),
                source: format!("{id}.snxprj"),
            });
        }
        // A::J1.TX_P → B::J3.RX_P (named), then the SAME endpoint
        // continues B::J3.RX_P → C::J3.RX_P: the net traverses all
        // three boards as one logical net.
        sys.add_link(BoardNetLink {
            from: BoardEndpoint::new("A", "J1", "TX_P"),
            to: BoardEndpoint::new("B", "J3", "RX_P"),
            net_name: Some("SERIAL".into()),
        });
        sys.add_link(BoardNetLink {
            from: BoardEndpoint::new("B", "J3", "RX_P"),
            to: BoardEndpoint::new("C", "J3", "RX_P"),
            net_name: None,
        });

        let nets = sys.propagate_nets();
        assert_eq!(nets.len(), 1, "a chain must propagate as ONE net: {nets:?}");
        let net = &nets[0];
        assert_eq!(net.name.as_deref(), Some("SERIAL"));
        let keys: Vec<String> = net.endpoints.iter().map(|e| e.key()).collect();
        assert_eq!(
            keys,
            vec!["A::J1.TX_P", "B::J3.RX_P", "C::J3.RX_P"],
            "the propagated net spans all three boards"
        );
    }

    /// Two independent links = two independent nets.
    #[test]
    fn separate_links_stay_separate_nets() {
        let mut sys = sample_system();
        sys.add_link(BoardNetLink {
            from: BoardEndpoint::new("LcdKey2V1", "J1", "TX_P"),
            to: BoardEndpoint::new("TitanSbc", "J3", "RX_P"),
            net_name: Some("UART_TX".into()),
        });
        sys.add_link(BoardNetLink {
            from: BoardEndpoint::new("LcdKey2V1", "J2", "SCL"),
            to: BoardEndpoint::new("TitanSbc", "J4", "SDA"),
            net_name: None,
        });
        let nets = sys.propagate_nets();
        assert_eq!(nets.len(), 2);
        let named: Vec<_> = nets.iter().filter(|n| n.name.is_some()).collect();
        assert_eq!(named.len(), 1);
        assert_eq!(named[0].name.as_deref(), Some("UART_TX"));
        assert_eq!(named[0].endpoints.len(), 2);
    }

    /// P18 judge — cross-board probing: both directions resolve the
    /// counterpart; an unlinked endpoint probes to `None`.
    #[test]
    fn cross_board_probe_finds_counterpart() {
        let mut sys = sample_system();
        sys.add_link(BoardNetLink {
            from: BoardEndpoint::new("LcdKey2V1", "J1", "TX_P"),
            to: BoardEndpoint::new("TitanSbc", "J3", "RX_P"),
            net_name: None,
        });

        let fwd = sys.probe(&BoardEndpoint::new("LcdKey2V1", "J1", "TX_P"));
        assert_eq!(
            fwd,
            Some(BoardEndpoint::new("TitanSbc", "J3", "RX_P")),
            "probe must cross from board A to board B"
        );
        let rev = sys.probe(&BoardEndpoint::new("TitanSbc", "J3", "RX_P"));
        assert_eq!(
            rev,
            Some(BoardEndpoint::new("LcdKey2V1", "J1", "TX_P")),
            "probe works in both directions"
        );
        assert_eq!(
            sys.probe(&BoardEndpoint::new("LcdKey2V1", "J9", "NC")),
            None,
            "an unlinked endpoint probes to None"
        );
    }

    /// Endpoint notation parses to the same key it was written from.
    #[test]
    fn endpoint_parse_round_trips_key() {
        let ep = BoardEndpoint::parse("BoardA::J1.TX_P").expect("parse notation");
        assert_eq!(ep.board_id, "BoardA");
        assert_eq!(ep.reference, "J1");
        assert_eq!(ep.pin, "TX_P");
        assert_eq!(ep.key(), "BoardA::J1.TX_P");
        assert_eq!(BoardEndpoint::parse("garbage"), None);
        assert_eq!(BoardEndpoint::parse("B::J1"), None, "pin segment required");
    }

    /// Structural integrity: every link endpoint must reference a
    /// declared board.
    #[test]
    fn validate_rejects_undeclared_board() {
        let mut sys = sample_system();
        sys.add_link(BoardNetLink {
            from: BoardEndpoint::new("LcdKey2V1", "J1", "TX_P"),
            to: BoardEndpoint::new("GhostBoard", "J3", "RX_P"),
            net_name: None,
        });
        let err = sys.validate().expect_err("GhostBoard is undeclared");
        assert!(err.contains("GhostBoard"), "error names the board: {err}");
        assert!(err.contains("J3.RX_P"), "error names the endpoint: {err}");
    }
}
