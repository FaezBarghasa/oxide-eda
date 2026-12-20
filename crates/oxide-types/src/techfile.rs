//! OrCAD technology files (H2H-PLAN D8): a reusable, versioned
//! container of design technology — pin delays, XNets, and notes —
//! that travels between designs so constraint reuse does not mean
//! re-typing tables.
//!
//! Format note (honest scope): this is Oxide's typed technology
//! container (serde JSON/TOML via the enclosing project files), not
//! a parser for OrCAD's proprietary binary `.tech` grammar — which
//! is not in the reference mirror. Pin-delay CSV import
//! ([`crate::xnet::parse_pin_delay_csv`]) and XNet definitions are
//! the documented ingestion paths.

use serde::{Deserialize, Serialize};

use crate::xnet::{PinDelayEntry, XNet};

/// A reusable technology definition set.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TechnologyFile {
    pub name: String,
    #[serde(default = "default_tech_version")]
    pub version: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub pin_delays: Vec<PinDelayEntry>,
    #[serde(default)]
    pub xnets: Vec<XNet>,
}

fn default_tech_version() -> String {
    "1".to_string()
}

impl TechnologyFile {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            version: default_tech_version(),
            description: String::new(),
            pin_delays: Vec::new(),
            xnets: Vec::new(),
        }
    }

    /// Package delay for one pin from this technology file.
    pub fn pin_delay(&self, component: &str, pin: &str) -> Option<f64> {
        self.pin_delays
            .iter()
            .find(|e| e.component == component && e.pin == pin)
            .map(|e| e.delay_ps)
    }

    /// The XNet containing a physical sub-net, if any.
    pub fn xnet_of(&self, sub_net: &str) -> Option<&XNet> {
        self.xnets.iter().find(|x| x.contains(sub_net))
    }

    /// Merge another technology file into this one (later files win
    /// on duplicate component+pin delays; XNets append by name,
    /// replacing same-named definitions). Returns how many pin
    /// delays were replaced.
    pub fn absorb(&mut self, other: TechnologyFile) -> usize {
        let mut replaced = 0;
        for entry in other.pin_delays {
            if let Some(existing) = self
                .pin_delays
                .iter_mut()
                .find(|e| e.component == entry.component && e.pin == entry.pin)
            {
                *existing = entry;
                replaced += 1;
            } else {
                self.pin_delays.push(entry);
            }
        }
        for xnet in other.xnets {
            if let Some(existing) = self.xnets.iter_mut().find(|x| x.name == xnet.name) {
                *existing = xnet;
            } else {
                self.xnets.push(xnet);
            }
        }
        replaced
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip_and_lookup() {
        let mut tech = TechnologyFile::new("USB3-Tech");
        tech.pin_delays.push(PinDelayEntry {
            component: "U1".to_string(),
            pin: "3".to_string(),
            net: "USB_DP".to_string(),
            delay_ps: 120.5,
        });
        tech.xnets.push(XNet::new(
            "USB_DP",
            vec!["U1_DP".to_string(), "J1_DP".to_string()],
        ));
        let json = serde_json::to_string(&tech).unwrap();
        let back: TechnologyFile = serde_json::from_str(&json).unwrap();
        assert_eq!(back, tech);
        assert_eq!(back.pin_delay("U1", "3"), Some(120.5));
        assert_eq!(back.pin_delay("U1", "9"), None);
        assert_eq!(back.xnet_of("J1_DP").unwrap().name, "USB_DP");
    }

    #[test]
    fn absorb_replaces_duplicate_pins_and_xnets() {
        let mut base = TechnologyFile::new("Base");
        base.pin_delays.push(PinDelayEntry {
            component: "U1".to_string(),
            pin: "3".to_string(),
            net: String::new(),
            delay_ps: 100.0,
        });
        let mut overlay = TechnologyFile::new("Overlay");
        overlay.pin_delays.push(PinDelayEntry {
            component: "U1".to_string(),
            pin: "3".to_string(),
            net: String::new(),
            delay_ps: 250.0,
        });
        overlay.pin_delays.push(PinDelayEntry {
            component: "U2".to_string(),
            pin: "1".to_string(),
            net: String::new(),
            delay_ps: 40.0,
        });
        let replaced = base.absorb(overlay);
        assert_eq!(replaced, 1);
        assert_eq!(base.pin_delay("U1", "3"), Some(250.0), "later file wins");
        assert_eq!(base.pin_delay("U2", "1"), Some(40.0));
        assert_eq!(base.pin_delays.len(), 2);
    }
}
