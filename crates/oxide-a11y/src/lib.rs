//! Out-of-tree OS accessibility semantic IR and Linux AT-SPI2 bridge for Oxide-EDA.
//!
//! `iced 0.14.1` ships no built-in AccessKit feature. Rather than forking `iced`
//! or duplicating `wgpu`, `oxide-a11y` maintains a lightweight, validated
//! semantic accessibility tree (`A11yTreeSnapshot`) that projects Oxide-EDA's
//! menus, tabs, toolbars, panels, DRC/ERC rows, Rules Modal, and active canvas
//! selection to platform accessibility backends (starting with Linux AT-SPI2).

pub mod atspi;

use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};

/// Semantic role mapped to AT-SPI2 / UIA / NSAccessibility equivalents.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum A11yRole {
    Application,
    Window,
    MenuBar,
    Menu,
    MenuItem,
    TabList,
    Tab,
    Toolbar,
    Button,
    CheckBox,
    TextInput,
    Panel,
    Tree,
    TreeItem,
    Table,
    TableRow,
    StatusBar,
    Canvas,
    Dialog,
    Label,
}

impl A11yRole {
    /// Canonical AT-SPI2 role name string.
    pub const fn atspi_name(self) -> &'static str {
        match self {
            Self::Application => "application",
            Self::Window => "frame",
            Self::MenuBar => "menu bar",
            Self::Menu => "menu",
            Self::MenuItem => "menu item",
            Self::TabList => "page tab list",
            Self::Tab => "page tab",
            Self::Toolbar => "tool bar",
            Self::Button => "push button",
            Self::CheckBox => "check box",
            Self::TextInput => "text",
            Self::Panel => "panel",
            Self::Tree => "tree",
            Self::TreeItem => "tree item",
            Self::Table => "table",
            Self::TableRow => "table row",
            Self::StatusBar => "status bar",
            Self::Canvas => "drawing area",
            Self::Dialog => "dialog",
            Self::Label => "label",
        }
    }
}

/// Accessible action an assistive client may invoke on a node.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct A11yAction {
    pub command_id: String,
    pub label: String,
}

/// Compact bit-flag state set for an accessible node.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct A11yStates {
    pub enabled: bool,
    pub visible: bool,
    pub focused: bool,
    pub selected: bool,
    pub checked: bool,
    pub expanded: bool,
}

impl A11yStates {
    pub const fn visible_enabled() -> Self {
        Self {
            enabled: true,
            visible: true,
            focused: false,
            selected: false,
            checked: false,
            expanded: false,
        }
    }
}

/// One node in the platform-agnostic accessibility tree.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct A11yNode {
    pub id: u64,
    pub parent: Option<u64>,
    pub role: A11yRole,
    pub name: String,
    pub value: Option<String>,
    /// `(x, y, width, height)` in logical pixels.
    pub bounds: (f32, f32, f32, f32),
    pub states: A11yStates,
    pub actions: Vec<A11yAction>,
}

/// Errors caught by [`A11yTreeSnapshot::validate`].
#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum A11yError {
    #[error("duplicate node id {0}")]
    DuplicateId(u64),
    #[error("node {node} references missing parent {parent}")]
    DanglingParent { node: u64, parent: u64 },
    #[error("cycle detected involving node {0}")]
    Cycle(u64),
}

/// Immutable, validated snapshot of Oxide-EDA's accessible UI tree.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct A11yTreeSnapshot {
    pub revision: u64,
    pub nodes: Vec<A11yNode>,
}

impl A11yTreeSnapshot {
    pub fn new(revision: u64, nodes: Vec<A11yNode>) -> Self {
        Self { revision, nodes }
    }

    /// Reject duplicate IDs, dangling parent references, and cycles.
    pub fn validate(&self) -> Result<(), A11yError> {
        let mut parent_map: HashMap<u64, Option<u64>> = HashMap::with_capacity(self.nodes.len());
        for node in &self.nodes {
            if parent_map.insert(node.id, node.parent).is_some() {
                return Err(A11yError::DuplicateId(node.id));
            }
        }
        for node in &self.nodes {
            if let Some(pid) = node.parent
                && !parent_map.contains_key(&pid)
            {
                return Err(A11yError::DanglingParent {
                    node: node.id,
                    parent: pid,
                });
            }
        }
        for node in &self.nodes {
            let mut seen = HashSet::new();
            let mut cur = Some(node.id);
            while let Some(id) = cur {
                if !seen.insert(id) {
                    return Err(A11yError::Cycle(id));
                }
                cur = parent_map.get(&id).copied().flatten();
            }
        }
        Ok(())
    }

    /// Lookup a node by stable ID.
    pub fn get(&self, id: u64) -> Option<&A11yNode> {
        self.nodes.iter().find(|n| n.id == id)
    }

    /// Return child IDs of `parent_id` in tree order.
    pub fn children_of(&self, parent_id: Option<u64>) -> Vec<u64> {
        self.nodes
            .iter()
            .filter(|n| n.parent == parent_id)
            .map(|n| n.id)
            .collect()
    }

    /// Return IDs of nodes added or changed compared to `prev`.
    pub fn changed_ids(&self, prev: &Self) -> Vec<u64> {
        let old: HashMap<u64, &A11yNode> = prev.nodes.iter().map(|n| (n.id, n)).collect();
        self.nodes
            .iter()
            .filter(|n| old.get(&n.id) != Some(n))
            .map(|n| n.id)
            .collect()
    }
}

/// Platform accessibility backend contract (AT-SPI2 on Linux; future UIA/NSAccessibility).
pub trait A11yBackend {
    fn backend_name(&self) -> &'static str;
    fn is_active(&self) -> bool;
    fn publish(&mut self, snapshot: &A11yTreeSnapshot) -> Result<(), String>;
}

/// Build a canonical IDE root snapshot covering window, menu bar, tabs, canvas, and status bar.
pub fn build_ide_snapshot(
    revision: u64,
    active_doc_title: &str,
    menu_roots: &[&str],
    open_tabs: &[&str],
    status_text: &str,
) -> A11yTreeSnapshot {
    let mut nodes = Vec::new();
    nodes.push(A11yNode {
        id: 1,
        parent: None,
        role: A11yRole::Application,
        name: "Oxide-EDA".to_string(),
        value: None,
        bounds: (0.0, 0.0, 1600.0, 1000.0),
        states: A11yStates::visible_enabled(),
        actions: Vec::new(),
    });
    nodes.push(A11yNode {
        id: 2,
        parent: Some(1),
        role: A11yRole::Window,
        name: format!("Oxide-EDA — {active_doc_title}"),
        value: None,
        bounds: (0.0, 0.0, 1600.0, 1000.0),
        states: A11yStates::visible_enabled(),
        actions: Vec::new(),
    });
    nodes.push(A11yNode {
        id: 10,
        parent: Some(2),
        role: A11yRole::MenuBar,
        name: "Main Menu".to_string(),
        value: None,
        bounds: (0.0, 0.0, 1600.0, 28.0),
        states: A11yStates::visible_enabled(),
        actions: Vec::new(),
    });
    for (i, label) in menu_roots.iter().enumerate() {
        nodes.push(A11yNode {
            id: 100 + i as u64,
            parent: Some(10),
            role: A11yRole::Menu,
            name: (*label).to_string(),
            value: None,
            bounds: (i as f32 * 52.0, 0.0, 50.0, 28.0),
            states: A11yStates::visible_enabled(),
            actions: vec![A11yAction {
                command_id: format!("menu_open:{}", label.to_ascii_lowercase()),
                label: "Open".to_string(),
            }],
        });
    }
    nodes.push(A11yNode {
        id: 20,
        parent: Some(2),
        role: A11yRole::TabList,
        name: "Open Documents".to_string(),
        value: None,
        bounds: (0.0, 28.0, 1600.0, 28.0),
        states: A11yStates::visible_enabled(),
        actions: Vec::new(),
    });
    for (i, tab) in open_tabs.iter().enumerate() {
        nodes.push(A11yNode {
            id: 200 + i as u64,
            parent: Some(20),
            role: A11yRole::Tab,
            name: (*tab).to_string(),
            value: None,
            bounds: (i as f32 * 140.0, 28.0, 136.0, 26.0),
            states: A11yStates {
                selected: *tab == active_doc_title,
                ..A11yStates::visible_enabled()
            },
            actions: vec![A11yAction {
                command_id: format!("tab_activate:{tab}"),
                label: "Activate".to_string(),
            }],
        });
    }
    nodes.push(A11yNode {
        id: 30,
        parent: Some(2),
        role: A11yRole::Canvas,
        name: active_doc_title.to_string(),
        value: None,
        bounds: (260.0, 56.0, 1080.0, 880.0),
        states: A11yStates::visible_enabled(),
        actions: Vec::new(),
    });
    nodes.push(A11yNode {
        id: 40,
        parent: Some(2),
        role: A11yRole::StatusBar,
        name: "Status Bar".to_string(),
        value: Some(status_text.to_string()),
        bounds: (0.0, 972.0, 1600.0, 28.0),
        states: A11yStates::visible_enabled(),
        actions: Vec::new(),
    });
    A11yTreeSnapshot::new(revision, nodes)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ide_snapshot_validates_and_diffs_cleanly() {
        let s1 = build_ide_snapshot(
            1,
            "Easyduino_ESP32.kicad_pcb",
            &["File", "Edit", "View", "Route"],
            &["Easyduino_ESP32.kicad_pcb"],
            "DRC: —",
        );
        s1.validate().expect("valid snapshot");
        assert_eq!(s1.children_of(Some(10)).len(), 4);
        assert_eq!(s1.get(100).unwrap().role.atspi_name(), "menu");

        let s2 = build_ide_snapshot(
            2,
            "Easyduino_ESP32.kicad_pcb",
            &["File", "Edit", "View", "Route"],
            &["Easyduino_ESP32.kicad_pcb"],
            "DRC: 4 violations",
        );
        assert_eq!(s2.changed_ids(&s1), vec![40]);
    }

    #[test]
    fn validator_rejects_dangling_parent_and_cycles() {
        let bad_parent = A11yTreeSnapshot::new(
            1,
            vec![A11yNode {
                id: 1,
                parent: Some(99),
                role: A11yRole::Button,
                name: "Ghost".into(),
                value: None,
                bounds: (0.0, 0.0, 10.0, 10.0),
                states: A11yStates::visible_enabled(),
                actions: vec![],
            }],
        );
        assert_eq!(
            bad_parent.validate(),
            Err(A11yError::DanglingParent {
                node: 1,
                parent: 99
            })
        );

        let cycle = A11yTreeSnapshot::new(
            1,
            vec![
                A11yNode {
                    id: 1,
                    parent: Some(2),
                    role: A11yRole::Panel,
                    name: "A".into(),
                    value: None,
                    bounds: (0.0, 0.0, 10.0, 10.0),
                    states: A11yStates::visible_enabled(),
                    actions: vec![],
                },
                A11yNode {
                    id: 2,
                    parent: Some(1),
                    role: A11yRole::Panel,
                    name: "B".into(),
                    value: None,
                    bounds: (0.0, 0.0, 10.0, 10.0),
                    states: A11yStates::visible_enabled(),
                    actions: vec![],
                },
            ],
        );
        assert!(matches!(cycle.validate(), Err(A11yError::Cycle(_))));
    }
}
