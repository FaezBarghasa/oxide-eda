//! Canonical 15-file `.ox*` extension registry and hierarchical `@SUBPCB` link model (`S0.4` / `S4.1` / `S4.3`).

use std::collections::{HashMap, HashSet};

use crate::model::AspectKind;

/// The 18 canonical native `.ox*` file extensions matching `assets/icons/files/ox*.svg`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum OxExtension {
    OxPrj,
    OxSch,
    OxPcb,
    OxLib,
    OxSym,
    OxFpt,
    OxDoc,
    OxNet,
    OxRul,
    OxGbr,
    OxSim,
    OxThm,
    OxCam,
    OxTst,
    OxBom,
    OxMat,
    OxMod,
    OxPkg,
}

impl OxExtension {
    pub const ALL: [Self; 18] = [
        Self::OxPrj,
        Self::OxSch,
        Self::OxPcb,
        Self::OxLib,
        Self::OxSym,
        Self::OxFpt,
        Self::OxDoc,
        Self::OxNet,
        Self::OxRul,
        Self::OxGbr,
        Self::OxSim,
        Self::OxThm,
        Self::OxCam,
        Self::OxTst,
        Self::OxBom,
        Self::OxMat,
        Self::OxMod,
        Self::OxPkg,
    ];

    /// File extension without leading dot.
    pub const fn ext(self) -> &'static str {
        match self {
            Self::OxPrj => "oxprj",
            Self::OxSch => "oxsch",
            Self::OxPcb => "oxpcb",
            Self::OxLib => "oxlib",
            Self::OxSym => "oxsym",
            Self::OxFpt => "oxfpt",
            Self::OxDoc => "oxdoc",
            Self::OxNet => "oxnet",
            Self::OxRul => "oxrul",
            Self::OxGbr => "oxgbr",
            Self::OxSim => "oxsim",
            Self::OxThm => "oxthm",
            Self::OxCam => "oxcam",
            Self::OxTst => "oxtst",
            Self::OxBom => "oxbom",
            Self::OxMat => "oxmat",
            Self::OxMod => "oxmod",
            Self::OxPkg => "oxpkg",
        }
    }

    /// Default orthogonal ECS aspect roles associated with this `.ox*` extension.
    ///
    /// Note: `.oxthm` is preserved for UI themes; thermal simulation aspects live in
    /// `.oxsim` (`*.therm.oxsim`) and `.oxmat`.
    pub const fn default_aspects(self) -> &'static [AspectKind] {
        match self {
            Self::OxMat => &[AspectKind::Stackup],
            Self::OxMod => &[AspectKind::Interface, AspectKind::Topology],
            Self::OxNet => &[AspectKind::Topology],
            Self::OxSch => &[AspectKind::Schematic],
            Self::OxPcb => &[AspectKind::PcbGeometry],
            Self::OxFpt => &[AspectKind::Footprint],
            Self::OxSym => &[AspectKind::Symbol],
            Self::OxSim => &[AspectKind::Spice, AspectKind::Thermal, AspectKind::EmFea],
            Self::OxRul => &[AspectKind::Contracts],
            Self::OxTst => &[AspectKind::Test],
            Self::OxPrj
            | Self::OxLib
            | Self::OxPkg
            | Self::OxDoc
            | Self::OxGbr
            | Self::OxThm
            | Self::OxCam
            | Self::OxBom => &[],
        }
    }

    /// Infer aspect role from a compound filename suffix such as `*.spice.oxsim`,
    /// `*.therm.oxsim`, or `*.em.oxsim`.
    pub fn aspect_from_filename(name: &str) -> Option<AspectKind> {
        let lower = name.to_ascii_lowercase();
        if lower.ends_with(".spice.oxsim") {
            return Some(AspectKind::Spice);
        }
        if lower.ends_with(".therm.oxsim") {
            return Some(AspectKind::Thermal);
        }
        if lower.ends_with(".em.oxsim") {
            return Some(AspectKind::EmFea);
        }
        let (_, ext) = lower.rsplit_once('.')?;
        Self::from_ext(ext)?.default_aspects().first().copied()
    }

    pub fn from_ext(s: &str) -> Option<Self> {
        let norm = s.trim().trim_start_matches('.').to_ascii_lowercase();
        Self::ALL.into_iter().find(|e| e.ext() == norm)
    }

    /// Map legacy `.snx*` extensions to their canonical `.ox*` replacement.
    pub fn from_legacy_ext(s: &str) -> Option<Self> {
        let norm = s.trim().trim_start_matches('.').to_ascii_lowercase();
        match norm.as_str() {
            "snxprj" => Some(Self::OxPrj),
            "snxsch" => Some(Self::OxSch),
            "snxpcb" => Some(Self::OxPcb),
            "snxlib" => Some(Self::OxLib),
            "snxsym" => Some(Self::OxSym),
            "snxfpt" => Some(Self::OxFpt),
            "snxsim" => Some(Self::OxSim),
            "snxcfg" => Some(Self::OxRul),
            _ => Self::from_ext(&norm),
        }
    }
}

/// Hierarchical linked Sub-PCB record (`@SUBPCB[N]{id|path|x|y|rot|side|stride|net_prefix|layer_map|hash}`).
#[derive(Debug, Clone, PartialEq)]
pub struct SubPcbLink {
    pub count: usize,
    pub id: String,
    pub path: String,
    pub x_nm: i64,
    pub y_nm: i64,
    pub rot_deg: f64,
    pub side: String,
    pub stride: String,
    pub net_prefix: String,
    pub layer_map: Vec<(String, String)>,
    pub hash: String,
}

impl SubPcbLink {
    pub fn format_line(&self) -> String {
        let lmap = self
            .layer_map
            .iter()
            .map(|(c, p)| format!("{c}:{p}"))
            .collect::<Vec<_>>()
            .join(",");
        format!(
            "@SUBPCB[{}]{{{}|{}|{}|{}|{}|{}|{}|{}|{}|{}}}",
            self.count,
            self.id,
            self.path,
            self.x_nm,
            self.y_nm,
            self.rot_deg,
            self.side,
            self.stride,
            self.net_prefix,
            lmap,
            self.hash,
        )
    }

    pub fn parse_line(line: &str) -> Result<Self, String> {
        let rest = line
            .trim()
            .strip_prefix("@SUBPCB[")
            .ok_or_else(|| "missing @SUBPCB[ prefix".to_string())?;
        let (count_str, after_count) = rest
            .split_once("]{")
            .ok_or_else(|| "missing ]{ delimiter".to_string())?;
        let count = count_str
            .parse::<usize>()
            .map_err(|_| format!("invalid @SUBPCB count: {count_str}"))?;
        let body = after_count
            .strip_suffix('}')
            .ok_or_else(|| "missing closing }".to_string())?;
        let cols: Vec<&str> = body.split('|').collect();
        if cols.len() != 10 {
            return Err(format!(
                "expected 10 pipe-delimited fields, got {}",
                cols.len()
            ));
        }
        let x_nm = cols[2]
            .parse::<i64>()
            .map_err(|_| format!("invalid x_nm: {}", cols[2]))?;
        let y_nm = cols[3]
            .parse::<i64>()
            .map_err(|_| format!("invalid y_nm: {}", cols[3]))?;
        let rot_deg = cols[4]
            .parse::<f64>()
            .map_err(|_| format!("invalid rot_deg: {}", cols[4]))?;
        let layer_map = if cols[8].is_empty() {
            Vec::new()
        } else {
            cols[8]
                .split(',')
                .filter_map(|pair| {
                    pair.split_once(':')
                        .map(|(c, p)| (c.trim().to_string(), p.trim().to_string()))
                })
                .collect()
        };
        Ok(Self {
            count,
            id: cols[0].to_string(),
            path: cols[1].to_string(),
            x_nm,
            y_nm,
            rot_deg,
            side: cols[5].to_string(),
            stride: cols[6].to_string(),
            net_prefix: cols[7].to_string(),
            layer_map,
            hash: cols[9].to_string(),
        })
    }
}

/// Detect cycles in a hierarchical `.oxpcb` dependency graph (`parent -> children`).
pub fn detect_subpcb_cycle(
    root: &str,
    edges: &HashMap<String, Vec<String>>,
) -> Option<Vec<String>> {
    let mut visiting = HashSet::new();
    let mut visited = HashSet::new();
    let mut stack = Vec::new();
    fn dfs(
        node: &str,
        edges: &HashMap<String, Vec<String>>,
        visiting: &mut HashSet<String>,
        visited: &mut HashSet<String>,
        stack: &mut Vec<String>,
    ) -> Option<Vec<String>> {
        if visiting.contains(node) {
            let start = stack.iter().position(|n| n == node).unwrap_or(0);
            let mut cycle = stack[start..].to_vec();
            cycle.push(node.to_string());
            return Some(cycle);
        }
        if visited.contains(node) {
            return None;
        }
        visiting.insert(node.to_string());
        stack.push(node.to_string());
        if let Some(children) = edges.get(node) {
            for child in children {
                if let Some(c) = dfs(child, edges, visiting, visited, stack) {
                    return Some(c);
                }
            }
        }
        stack.pop();
        visiting.remove(node);
        visited.insert(node.to_string());
        None
    }
    dfs(root, edges, &mut visiting, &mut visited, &mut stack)
}

/// Ensure every required child copper layer is mapped to a known parent layer.
pub fn validate_layer_map(
    child_layers: &[&str],
    parent_layers: &[&str],
    link: &SubPcbLink,
) -> Result<(), String> {
    for &cl in child_layers {
        let Some((_, pl)) = link.layer_map.iter().find(|(c, _)| c == cl) else {
            return Err(format!("subpcb '{}': unmapped child layer '{cl}'", link.id));
        };
        if !parent_layers.contains(&pl.as_str()) {
            return Err(format!(
                "subpcb '{}': mapped parent layer '{pl}' not in parent stackup",
                link.id
            ));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_18_ox_extensions_round_trip() {
        assert_eq!(OxExtension::ALL.len(), 18);
        for ext in OxExtension::ALL {
            assert_eq!(OxExtension::from_ext(ext.ext()), Some(ext));
        }
        assert_eq!(
            OxExtension::aspect_from_filename("buck_5v.therm.oxsim"),
            Some(AspectKind::Thermal)
        );
        assert_eq!(
            OxExtension::aspect_from_filename("buck_5v.spice.oxsim"),
            Some(AspectKind::Spice)
        );
        assert_eq!(
            OxExtension::aspect_from_filename("buck_5v.em.oxsim"),
            Some(AspectKind::EmFea)
        );
        assert_eq!(OxExtension::OxThm.default_aspects(), &[]);
        assert_eq!(
            OxExtension::from_legacy_ext(".snxfpt"),
            Some(OxExtension::OxFpt)
        );
        assert_eq!(
            OxExtension::from_legacy_ext("snxpcb"),
            Some(OxExtension::OxPcb)
        );
    }

    #[test]
    fn subpcb_line_round_trips() {
        let link = SubPcbLink {
            count: 16,
            id: "amp_array".into(),
            path: "modules/amp_ch.oxpcb".into(),
            x_nm: 10_000_000,
            y_nm: 25_000_000,
            rot_deg: 90.0,
            side: "Top".into(),
            stride: "dx=250".into(),
            net_prefix: "CH[0..15]_".into(),
            layer_map: vec![
                ("F.Cu".into(), "F.Cu".into()),
                ("B.Cu".into(), "B.Cu".into()),
            ],
            hash: "deadbeef".into(),
        };
        let encoded = link.format_line();
        let decoded = SubPcbLink::parse_line(&encoded).expect("parse ok");
        assert_eq!(decoded, link);
        assert!(
            validate_layer_map(&["F.Cu", "B.Cu"], &["F.Cu", "In1.Cu", "B.Cu"], &decoded).is_ok()
        );
        assert!(validate_layer_map(&["In1.Cu"], &["F.Cu", "B.Cu"], &decoded).is_err());
    }

    #[test]
    fn detects_subpcb_cycle() {
        let mut edges = HashMap::new();
        edges.insert("top.oxpcb".into(), vec!["a.oxpcb".into()]);
        edges.insert("a.oxpcb".into(), vec!["b.oxpcb".into()]);
        edges.insert("b.oxpcb".into(), vec!["a.oxpcb".into()]);
        let cycle = detect_subpcb_cycle("top.oxpcb", &edges).expect("cycle expected");
        assert_eq!(cycle, vec!["a.oxpcb", "b.oxpcb", "a.oxpcb"]);
    }
}
