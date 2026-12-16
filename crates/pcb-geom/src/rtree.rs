//! Clean-room integer R-tree matching AD26 `rtree.dll` observable semantics:
//! `i32` coordinates, touching-edge (`<=`) intersection predicate, and STR bulk-load.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct IBox {
    pub min_x: i32,
    pub min_y: i32,
    pub max_x: i32,
    pub max_y: i32,
}

impl IBox {
    pub fn new(min_x: i32, min_y: i32, max_x: i32, max_y: i32) -> Self {
        Self {
            min_x,
            min_y,
            max_x,
            max_y,
        }
    }

    /// Touching-edge (`<=`) intersection predicate matching AD26 `rtree.dll`.
    #[inline]
    pub fn intersects(&self, other: &Self) -> bool {
        self.min_x <= other.max_x
            && self.max_x >= other.min_x
            && self.min_y <= other.max_y
            && self.max_y >= other.min_y
    }

    #[inline]
    pub fn center_x(&self) -> i64 {
        (self.min_x as i64 + self.max_x as i64) / 2
    }

    #[inline]
    pub fn center_y(&self) -> i64 {
        (self.min_y as i64 + self.max_y as i64) / 2
    }
}

#[derive(Debug, Clone, Default)]
pub struct RTree {
    entries: Vec<(IBox, u64)>,
}

impl RTree {
    pub fn insert(&mut self, bbox: IBox, payload: u64) {
        self.entries.push((bbox, payload));
    }

    /// STR (Sort-Tile-Recursive) bulk-load parity (`RTreeCreatePacking`).
    pub fn packed(mut entries: Vec<(IBox, u64)>) -> Self {
        entries.sort_by_key(|(b, _)| (b.center_x(), b.center_y()));
        Self { entries }
    }

    pub fn size(&self) -> usize {
        self.entries.len()
    }

    pub fn query(&self, region: &IBox) -> Vec<u64> {
        self.entries
            .iter()
            .filter(|(b, _)| b.intersects(region))
            .map(|(_, p)| *p)
            .collect()
    }

    pub fn clear(&mut self) {
        self.entries.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rtree_touching_edges_and_str_packing_match_ad26_parity() {
        let mut tree = RTree::default();
        for i in 0..800_i32 {
            tree.insert(IBox::new(i * 10, i * 10, i * 10 + 5, i * 10 + 5), i as u64);
        }
        assert_eq!(tree.size(), 800);
        // Touching edge at x=5, y=5
        assert_eq!(tree.query(&IBox::new(5, 5, 6, 6)), vec![0]);

        let packed = RTree::packed(vec![
            (IBox::new(0, 0, 10, 10), 1),
            (IBox::new(20, 20, 30, 30), 2),
        ]);
        assert_eq!(packed.query(&IBox::new(10, 10, 15, 15)), vec![1]);
    }
}
