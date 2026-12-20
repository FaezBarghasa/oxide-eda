//! OrCAD XNETs + pin-delay import (H2H-PLAN D8).
//!
//! An **XNet** (extended net) stitches sub-nets across a component
//! into one logical net — e.g. `USB_DP` = `U1.USB_DP` ↔ `J1.DP`
//! through a series element. Pin delays (package internal bond-wire
//! / die propagation delays) attach per component pin and feed the
//! xSignals delay accounting in the router.
//!
//! Pin-delay import accepts the OrCAD-style CSV: an optional header
//! row, then `component,pin,net,delay_ps` rows (3-column form
//! `component,pin,delay_ps` also accepted). Validation collects
//! *all* row errors instead of failing on the first.

use serde::{Deserialize, Serialize};

/// An extended net spanning sub-nets across components/pins.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct XNet {
    /// Logical (extended) net name, e.g. `USB_DP`.
    pub name: String,
    /// Physical sub-nets this XNet connects, e.g. `["U1_DP", "J1_DP"]`.
    pub sub_nets: Vec<String>,
    /// Pin-level mapping through the stitching component:
    /// `(from_pin, to_pin)` e.g. `("U1.3", "J1.A6")`.
    #[serde(default)]
    pub mapping: Vec<(String, String)>,
}

impl XNet {
    pub fn new(name: impl Into<String>, sub_nets: Vec<String>) -> Self {
        Self {
            name: name.into(),
            sub_nets,
            mapping: Vec::new(),
        }
    }

    /// Is `net` one of this XNet's physical sub-nets?
    pub fn contains(&self, net: &str) -> bool {
        self.sub_nets.iter().any(|n| n == net)
    }

    /// The partner sub-net reached from `net` through the mapping
    /// (the first other sub-net). `None` when `net` is not part of
    /// this XNet or it has a single sub-net.
    pub fn partner_of(&self, net: &str) -> Option<&str> {
        if !self.contains(net) {
            return None;
        }
        self.sub_nets
            .iter()
            .find(|n| n.as_str() != net)
            .map(|s| s.as_str())
    }
}

/// A validated pin-delay row. Component/pin/net are owned strings;
/// `delay_ps` is the package propagation delay for that pin.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PinDelayEntry {
    pub component: String,
    pub pin: String,
    #[serde(default)]
    pub net: String,
    pub delay_ps: f64,
}

/// Parse pin-delay CSV text. Rows: `component,pin,delay_ps` or
/// `component,pin,net,delay_ps`. An optional first-row header
/// (`component,pin,...`) is skipped. Returns all valid entries plus
/// every row error found (line-numbered); parsing never panics.
pub fn parse_pin_delay_csv(src: &str) -> (Vec<PinDelayEntry>, Vec<String>) {
    let mut entries = Vec::new();
    let mut errors = Vec::new();
    let mut seen: Vec<(String, String)> = Vec::new();

    for (idx, raw_line) in src.lines().enumerate() {
        let line_no = idx + 1;
        let line = raw_line.trim().trim_end_matches(',');
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let cols: Vec<String> = line
            .split(',')
            .map(|c| c.trim().trim_matches('"').to_string())
            .collect();
        // Header row.
        if idx == 0
            && cols
                .first()
                .is_some_and(|c| c.eq_ignore_ascii_case("component"))
        {
            continue;
        }
        let (component, pin, net, delay_text) = match cols.len() {
            3 => (
                cols[0].clone(),
                cols[1].clone(),
                String::new(),
                cols[2].clone(),
            ),
            4 => (
                cols[0].clone(),
                cols[1].clone(),
                cols[2].clone(),
                cols[3].clone(),
            ),
            n => {
                errors.push(format!("line {line_no}: expected 3 or 4 columns, got {n}"));
                continue;
            }
        };
        if component.is_empty() || pin.is_empty() {
            errors.push(format!("line {line_no}: empty component or pin"));
            continue;
        }
        let delay_ps: f64 = match delay_text.parse::<f64>() {
            Ok(v) if v >= 0.0 && v.is_finite() => v,
            _ => {
                errors.push(format!(
                    "line {line_no}: invalid delay '{delay_text}' (need a finite number ≥ 0)"
                ));
                continue;
            }
        };
        let key = (component.clone(), pin.clone());
        if seen.contains(&key) {
            errors.push(format!(
                "line {line_no}: duplicate pin delay for {component}.{pin}"
            ));
            continue;
        }
        seen.push(key);
        entries.push(PinDelayEntry {
            component,
            pin,
            net,
            delay_ps,
        });
    }
    (entries, errors)
}

/// Total delay for one component pin from an imported table
/// (`None` when the pin has no imported delay).
pub fn pin_delay_for<'a>(
    entries: &'a [PinDelayEntry],
    component: &str,
    pin: &str,
) -> Option<&'a PinDelayEntry> {
    entries
        .iter()
        .find(|e| e.component == component && e.pin == pin)
}

#[cfg(test)]
mod tests {
    use super::*;

    const CSV: &str = "component,pin,net,delay_ps\n\
        U1,3,USB_DP,120.5\n\
        U1,4,USB_DM,118.0\n\
        J1,A6,USB_DP,40\n";

    #[test]
    fn parses_header_and_four_column_rows() {
        let (entries, errors) = parse_pin_delay_csv(CSV);
        assert!(errors.is_empty(), "errors: {errors:?}");
        assert_eq!(entries.len(), 3);
        assert_eq!(entries[0].component, "U1");
        assert_eq!(entries[0].pin, "3");
        assert!((entries[0].delay_ps - 120.5).abs() < 1e-9);
    }

    #[test]
    fn three_column_form_and_lookup() {
        let (entries, errors) = parse_pin_delay_csv("U1,3,99.5\n");
        assert!(errors.is_empty());
        let e = pin_delay_for(&entries, "U1", "3").expect("lookup hits");
        assert!((e.delay_ps - 99.5).abs() < 1e-9);
        assert!(pin_delay_for(&entries, "U1", "9").is_none());
    }

    #[test]
    fn validation_collects_all_errors() {
        let bad = "component,pin,net,delay_ps\n\
            U1,3,USB_DP,120\n\
            U1,3,USB_DP,130\n\
            U2,,NET,50\n\
            U3,1,NET,abc\n\
            U4,2,NET,-5\n\
            U5,1\n";
        let (entries, errors) = parse_pin_delay_csv(bad);
        assert_eq!(entries.len(), 1, "only the first valid row survives");
        assert_eq!(
            errors.len(),
            5,
            "duplicate + empty + bad delay ×2 + column count: {errors:?}"
        );
        assert!(errors.iter().any(|e| e.contains("duplicate")));
        assert!(errors.iter().any(|e| e.contains("invalid delay")));
    }

    #[test]
    fn xnet_contains_and_partner() {
        let x = XNet {
            name: "USB_DP".to_string(),
            sub_nets: vec!["U1_DP".to_string(), "J1_DP".to_string()],
            mapping: vec![("U1.3".to_string(), "J1.A6".to_string())],
        };
        assert!(x.contains("J1_DP"));
        assert!(!x.contains("GND"));
        assert_eq!(x.partner_of("U1_DP"), Some("J1_DP"));
        assert_eq!(x.partner_of("GND"), None);
    }
}
