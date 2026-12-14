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

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PartChoice {
    pub mpn: String,
    pub manufacturer: String,
    pub supplier: String,
    pub stock: u32,
    pub unit_price_usd: f64,
    pub rank: PartRank,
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
                },
                PartChoice {
                    mpn: "ERJ-6ENF1002V".into(),
                    manufacturer: "Panasonic".into(),
                    supplier: "LocalCache".into(),
                    stock: 100,
                    unit_price_usd: 0.03,
                    rank: PartRank::Primary,
                },
            ],
        };
        assert_eq!(item.preferred_choice().unwrap().mpn, "ERJ-6ENF1002V");
        assert!(item.set_rank("RC0805FR-0710KL", PartRank::Primary));
        assert!(item.set_rank("ERJ-6ENF1002V", PartRank::Secondary));
        assert_eq!(item.preferred_choice().unwrap().mpn, "RC0805FR-0710KL");
    }
}
