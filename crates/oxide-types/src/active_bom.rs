//! ActiveBOM: PartChoices, SetRanks, lifecycle/stock/price, and CompactMode.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, Default)]
pub enum PartRank {
    #[default]
    Primary = 1,
    Secondary = 2,
    Tertiary = 3,
    Unranked = 99,
}

/// Vendor lifecycle status (Altium ActiveBOM's lifecycle model, F4).
/// Defaults to `Active` so pre-F4 payloads (no field) round-trip.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum PartLifecycle {
    #[default]
    Active,
    /// Vendor no longer recommends it for new designs.
    NotRecommendedForNewDesign,
    EndOfLife,
    Obsolete,
}

impl PartLifecycle {
    /// The lifecycle label the BOM preview renders (text, never a
    /// unicode pictograph — A5 convention).
    pub fn label(self) -> &'static str {
        match self {
            Self::Active => "Active",
            Self::NotRecommendedForNewDesign => "NRND",
            Self::EndOfLife => "EOL",
            Self::Obsolete => "Obsolete",
        }
    }
}

/// Per-line health verdict (F4): derived from the preferred choice's
/// lifecycle + stock — the BOM preview's health icon, as a label.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BomHealth {
    /// In stock, lifecycle Active — healthy.
    Healthy,
    /// In stock but past Active — review before new designs.
    ReviewLifecycle,
    /// Every choice is out of stock — sourcing risk.
    NoStock,
    /// No part choices at all — unrouted line.
    NoChoices,
}

impl BomHealth {
    pub fn label(self) -> &'static str {
        match self {
            Self::Healthy => "OK",
            Self::ReviewLifecycle => "REVIEW",
            Self::NoStock => "NO STOCK",
            Self::NoChoices => "NO CHOICES",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PartChoice {
    pub mpn: String,
    pub manufacturer: String,
    pub supplier: String,
    pub stock: u32,
    pub unit_price_usd: f64,
    pub rank: PartRank,
    #[serde(default)]
    pub lifecycle: PartLifecycle,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BomLineItem {
    pub designator: String,
    pub quantity: u32,
    pub choices: Vec<PartChoice>,
}

impl BomLineItem {
    /// Returns the highest-ranked (lowest `PartRank`) in-stock choice, or the highest-ranked choice.
    pub fn preferred_choice(&self) -> Option<&PartChoice> {
        self.choices
            .iter()
            .filter(|c| c.stock > 0)
            .min_by_key(|c| c.rank)
            .or_else(|| self.choices.iter().min_by_key(|c| c.rank))
    }

    /// F4 health verdict for the BOM preview's health column: pure,
    /// derived from the preferred choice only (never invented).
    pub fn health(&self) -> BomHealth {
        let Some(choice) = self.preferred_choice() else {
            return BomHealth::NoChoices;
        };
        if choice.stock == 0 {
            return BomHealth::NoStock;
        }
        match choice.lifecycle {
            PartLifecycle::Active => BomHealth::Healthy,
            _ => BomHealth::ReviewLifecycle,
        }
    }

    pub fn set_rank(&mut self, mpn: &str, rank: PartRank) -> bool {
        if let Some(choice) = self.choices.iter_mut().find(|c| c.mpn == mpn) {
            choice.rank = rank;
            true
        } else {
            false
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct CompactMode {
    pub enabled: bool,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn active_bom_set_rank_updates_preferred_choice() {
        let mut item = BomLineItem {
            designator: "R1".into(),
            quantity: 2,
            choices: vec![
                PartChoice {
                    mpn: "RC0805FR-0710KL".into(),
                    manufacturer: "Yageo".into(),
                    supplier: "LocalCache".into(),
                    stock: 500,
                    unit_price_usd: 0.02,
                    rank: PartRank::Secondary,
                    lifecycle: PartLifecycle::Active,
                },
                PartChoice {
                    mpn: "ERJ-6ENF1002V".into(),
                    manufacturer: "Panasonic".into(),
                    supplier: "LocalCache".into(),
                    stock: 100,
                    unit_price_usd: 0.03,
                    rank: PartRank::Primary,
                    lifecycle: PartLifecycle::Active,
                },
            ],
        };
        assert_eq!(item.preferred_choice().unwrap().mpn, "ERJ-6ENF1002V");
        assert!(item.set_rank("RC0805FR-0710KL", PartRank::Primary));
        assert!(item.set_rank("ERJ-6ENF1002V", PartRank::Secondary));
        assert_eq!(item.preferred_choice().unwrap().mpn, "RC0805FR-0710KL");
    }

    fn choice(mpn: &str, stock: u32, rank: PartRank, lifecycle: PartLifecycle) -> PartChoice {
        PartChoice {
            mpn: mpn.to_string(),
            manufacturer: "Mfr".to_string(),
            supplier: "LocalCache".to_string(),
            stock,
            unit_price_usd: 0.02,
            rank,
            lifecycle,
        }
    }

    #[test]
    fn health_verdicts_follow_stock_and_lifecycle() {
        let healthy = BomLineItem {
            designator: "R1".into(),
            quantity: 1,
            choices: vec![choice("A", 100, PartRank::Primary, PartLifecycle::Active)],
        };
        assert_eq!(healthy.health(), BomHealth::Healthy);
        assert_eq!(healthy.health().label(), "OK");

        let review = BomLineItem {
            designator: "R2".into(),
            quantity: 1,
            choices: vec![choice("B", 50, PartRank::Primary, PartLifecycle::EndOfLife)],
        };
        assert_eq!(review.health(), BomHealth::ReviewLifecycle);
        assert_eq!(review.health().label(), "REVIEW");

        let no_stock = BomLineItem {
            designator: "R3".into(),
            quantity: 1,
            choices: vec![choice("C", 0, PartRank::Primary, PartLifecycle::Active)],
        };
        assert_eq!(no_stock.health(), BomHealth::NoStock);

        let no_choices = BomLineItem {
            designator: "R4".into(),
            quantity: 1,
            choices: vec![],
        };
        assert_eq!(no_choices.health(), BomHealth::NoChoices);
    }

    #[test]
    fn pre_f4_payloads_without_lifecycle_round_trip_as_active() {
        // A serialized PartChoice from before F4 has no `lifecycle`
        // key; `#[serde(default)]` must read it as Active.
        let raw = r#"{"mpn":"X","manufacturer":"M","supplier":"S","stock":7,"unit_price_usd":0.1,"rank":"Primary"}"#;
        let parsed: PartChoice = serde_json::from_str(raw).unwrap();
        assert_eq!(parsed.lifecycle, PartLifecycle::Active);
        // And lifecycle labels are the BOM preview's text surface.
        assert_eq!(PartLifecycle::Obsolete.label(), "Obsolete");
        assert_eq!(PartLifecycle::NotRecommendedForNewDesign.label(), "NRND");
    }
}
