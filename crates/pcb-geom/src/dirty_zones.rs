//! Tile-map dirty-zone tracker (Phase 5 task 1 — re-pour-on-edit).
//!
//! When a committed copper edit (track segment, via) lands, every zone
//! whose copper the edit overlaps is stale: its stored outline no longer
//! matches the boolean pour of the live board. This tracker answers
//! "which zones does this edit dirty?" with the same spatial-hash shape
//! as [`crate::dirty_tile_drc`]: each zone outline is hashed into the
//! tiles its bbox covers, and an edit only queries the tiles its own
//! (halo-expanded) AABB covers — O(tiles touched), never O(zones × edits).
//!
//! The dirty set is the source of truth for the debounced re-pour
//! (`oxide-app` handlers/zones): a zone stays dirty until its re-pour
//! has applied, so edits landing mid-pour are re-queued, not lost.

use std::collections::{BTreeSet, HashMap};

use oxide_types::pcb::Point;
use uuid::Uuid;

/// Default tile edge: 2 mm in nanometres — the same tile size
/// [`crate::dirty_tile_drc`] uses, so a zone and the DRC capsules agree
/// on tile boundaries.
pub const DEFAULT_TILE_NM: i64 = 2_000_000;

/// One zone as the tracker indexes it: identity + layer name + outline
/// (world mm). The layer name is matched case-insensitively, because
/// the codebase carries three naming families for the same layer.
pub struct ZoneIndex<'a> {
    pub uuid: Uuid,
    pub layer: &'a str,
    pub outline: &'a [Point],
}

#[derive(Debug, Clone)]
struct ZoneRecord {
    layer_lower: String,
    /// Outline bbox in nm — the tile-hash input.
    min_x_nm: i64,
    min_y_nm: i64,
    max_x_nm: i64,
    max_y_nm: i64,
}

/// Tile-map dirty-zone tracker. Build one per board (the app keeps it
/// on `DocumentState`), [`ZoneDirtyTracker::rebuild`] it whenever the
/// zone set changes, and query it with
/// [`ZoneDirtyTracker::mark_dirty_aabb`] on every committed copper edit.
#[derive(Debug, Clone, Default)]
pub struct ZoneDirtyTracker {
    tile_nm: i64,
    /// `(layer, tx, ty)` → zone ids whose outline bbox covers the tile
    /// (the `dirty_tile_drc` tiles-bucket pattern).
    zone_tiles: HashMap<(String, i64, i64), Vec<Uuid>>,
    /// Per-zone record used to answer dirty queries against the live
    /// outline (layer + bbox in nm).
    zones: HashMap<Uuid, ZoneRecord>,
    /// Zones whose stored outline is stale — awaiting a re-pour.
    /// `BTreeSet` for deterministic drain order (the re-pour pass is
    /// order-stable across runs).
    dirty: BTreeSet<Uuid>,
}

impl ZoneDirtyTracker {
    /// New tracker with the default 2 mm tile edge.
    pub fn new() -> Self {
        Self::with_tile_nm(DEFAULT_TILE_NM)
    }

    /// New tracker with an explicit tile edge in nm (clamped ≥ 1 nm).
    pub fn with_tile_nm(tile_nm: i64) -> Self {
        Self {
            tile_nm: tile_nm.max(1),
            zone_tiles: HashMap::new(),
            zones: HashMap::new(),
            dirty: BTreeSet::new(),
        }
    }

    /// Re-index every zone from the live board. Call after any change
    /// to the zone set (open, add/delete zone, replace board, undo /
    /// redo) — the tile map always mirrors the CURRENT outlines, while
    /// the dirty set survives across rebuilds (a zone dirty before the
    /// rebuild stays dirty after it).
    pub fn rebuild<'a>(&mut self, zones: impl IntoIterator<Item = ZoneIndex<'a>>) {
        self.zone_tiles.clear();
        self.zones.clear();

        for zone in zones {
            if zone.outline.len() < 3 {
                // Degenerate outline: nothing to tile. Still track it so
                // `mark_dirty_containing_point` can find it, but with an
                // empty bbox it only ever matches its own uuid.
                self.zones.insert(
                    zone.uuid,
                    ZoneRecord {
                        layer_lower: zone.layer.to_ascii_lowercase(),
                        min_x_nm: 0,
                        min_y_nm: 0,
                        max_x_nm: 0,
                        max_y_nm: 0,
                    },
                );
                continue;
            }
            let (mut min_x, mut min_y) = (f64::MAX, f64::MAX);
            let (mut max_x, mut max_y) = (f64::MIN, f64::MIN);
            for p in zone.outline {
                min_x = min_x.min(p.x);
                min_y = min_y.min(p.y);
                max_x = max_x.max(p.x);
                max_y = max_y.max(p.y);
            }
            let min_x_nm = (min_x * 1_000_000.0).round() as i64;
            let min_y_nm = (min_y * 1_000_000.0).round() as i64;
            let max_x_nm = (max_x * 1_000_000.0).round() as i64;
            let max_y_nm = (max_y * 1_000_000.0).round() as i64;

            let tx0 = min_x_nm.div_euclid(self.tile_nm);
            let tx1 = max_x_nm.div_euclid(self.tile_nm);
            let ty0 = min_y_nm.div_euclid(self.tile_nm);
            let ty1 = max_y_nm.div_euclid(self.tile_nm);
            let layer_lower = zone.layer.to_ascii_lowercase();
            for tx in tx0..=tx1 {
                for ty in ty0..=ty1 {
                    self.zone_tiles
                        .entry((layer_lower.clone(), tx, ty))
                        .or_default()
                        .push(zone.uuid);
                }
            }
            self.zones.insert(
                zone.uuid,
                ZoneRecord {
                    layer_lower,
                    min_x_nm,
                    min_y_nm,
                    max_x_nm,
                    max_y_nm,
                },
            );
        }
    }

    /// Mark every zone whose tiles intersect the halo-expanded edit
    /// AABB dirty. `min_*_nm` / `max_*_nm` are the edit's world bbox in
    /// nanometres; `halo_nm` expands it (the pour clearance + thermal
    /// gap — copper near the edit changes what the pour must clip).
    /// Returns the number of NEWLY-dirty zones (re-dirtying an already
    /// dirty zone counts 0, so callers can detect "first dirty mark").
    pub fn mark_dirty_aabb(
        &mut self,
        layer: &str,
        min_x_nm: i64,
        min_y_nm: i64,
        max_x_nm: i64,
        max_y_nm: i64,
        halo_nm: i64,
    ) -> usize {
        let layer_lower = layer.to_ascii_lowercase();
        let tx0 = (min_x_nm - halo_nm).div_euclid(self.tile_nm);
        let tx1 = (max_x_nm + halo_nm).div_euclid(self.tile_nm);
        let ty0 = (min_y_nm - halo_nm).div_euclid(self.tile_nm);
        let ty1 = (max_y_nm + halo_nm).div_euclid(self.tile_nm);

        let mut newly = 0;
        for tx in tx0..=tx1 {
            for ty in ty0..=ty1 {
                let Some(ids) = self.zone_tiles.get(&(layer_lower.clone(), tx, ty)) else {
                    continue;
                };
                for &uuid in ids {
                    if self.dirty.insert(uuid) {
                        newly += 1;
                    }
                }
            }
        }
        newly
    }

    /// Mark one zone dirty by uuid (its geometry was edited in place).
    pub fn mark_dirty(&mut self, uuid: Uuid) {
        self.dirty.insert(uuid);
    }

    /// Mark every zone on `layer` dirty (copper removed — the zone may
    /// have gained area the old outline never covered).
    pub fn mark_dirty_layer(&mut self, layer: &str) {
        let layer_lower = layer.to_ascii_lowercase();
        for (uuid, record) in &self.zones {
            if record.layer_lower == layer_lower {
                self.dirty.insert(*uuid);
            }
        }
    }

    /// Mark every zone dirty (undo / redo / wholesale board replace —
    /// the tracker cannot know what moved, so everything re-pours).
    pub fn mark_dirty_all(&mut self) {
        for &uuid in self.zones.keys() {
            self.dirty.insert(uuid);
        }
    }

    /// Mark every zone whose bbox contains the world point dirty
    /// (a footprint moved/rotated onto zone copper). bbox containment,
    /// not polygon containment — conservative by design: an outside
    /// mark costs one extra pour, a missed mark leaves stale copper.
    pub fn mark_dirty_containing_point(&mut self, layer: &str, x_nm: i64, y_nm: i64) {
        let layer_lower = layer.to_ascii_lowercase();
        for (uuid, record) in &self.zones {
            if record.layer_lower == layer_lower
                && x_nm >= record.min_x_nm
                && x_nm <= record.max_x_nm
                && y_nm >= record.min_y_nm
                && y_nm <= record.max_y_nm
            {
                self.dirty.insert(*uuid);
            }
        }
    }

    /// Whether `uuid` is awaiting a re-pour.
    pub fn is_dirty(&self, uuid: Uuid) -> bool {
        self.dirty.contains(&uuid)
    }

    /// The dirty set — zones whose stored outline is stale. Deterministic
    /// (ordered) drain order for the re-pour queue.
    pub fn dirty_zones(&self) -> &BTreeSet<Uuid> {
        &self.dirty
    }

    /// Number of zones awaiting a re-pour.
    pub fn dirty_count(&self) -> usize {
        self.dirty.len()
    }

    /// Clear one zone's dirty mark (its re-pour has applied).
    pub fn clear_dirty(&mut self, uuid: Uuid) {
        self.dirty.remove(&uuid);
    }

    /// Clear every dirty mark (board closed / replaced wholesale).
    pub fn clear_all_dirty(&mut self) {
        self.dirty.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rect(x0: f64, y0: f64, x1: f64, y1: f64) -> Vec<Point> {
        vec![
            Point::new(x0, y0),
            Point::new(x1, y0),
            Point::new(x1, y1),
            Point::new(x0, y1),
        ]
    }

    #[test]
    fn edit_inside_a_zone_marks_it_dirty() {
        let mut tracker = ZoneDirtyTracker::new();
        let uuid = Uuid::new_v4();
        tracker.rebuild([ZoneIndex {
            uuid,
            layer: "In1.Cu",
            outline: &rect(10.0, 10.0, 60.0, 50.0),
        }]);

        // Track at (35, 30) — inside the zone.
        let newly = tracker.mark_dirty_aabb(
            "In1.Cu",
            34_750_000,
            29_750_000, // 35mm - 0.25mm half-width
            35_250_000,
            30_250_000,
            200_000,
        );
        assert_eq!(newly, 1, "an edit inside the zone must dirty it");
        assert!(tracker.is_dirty(uuid));
    }

    #[test]
    fn edit_on_another_layer_leaves_the_zone_clean() {
        let mut tracker = ZoneDirtyTracker::new();
        let uuid = Uuid::new_v4();
        tracker.rebuild([ZoneIndex {
            uuid,
            layer: "In1.Cu",
            outline: &rect(10.0, 10.0, 60.0, 50.0),
        }]);

        // Same world position, different layer family.
        let newly =
            tracker.mark_dirty_aabb("F.Cu", 30_000_000, 30_000_000, 31_000_000, 31_000_000, 0);
        assert_eq!(newly, 0);
        assert!(!tracker.is_dirty(uuid));
    }

    #[test]
    fn halo_reaches_zones_the_edit_does_not_quite_touch() {
        let mut tracker = ZoneDirtyTracker::new();
        let uuid = Uuid::new_v4();
        tracker.rebuild([ZoneIndex {
            uuid,
            layer: "F.Cu",
            outline: &rect(10.0, 10.0, 60.0, 50.0),
        }]);

        // Edit 1 mm outside the zone's right edge, halo 2 mm: the
        // clearance cut still reaches the pour, so it must dirty.
        let newly = tracker.mark_dirty_aabb(
            "F.Cu",
            60_500_000,
            30_000_000,
            61_000_000,
            31_000_000,
            2_000_000,
        );
        assert_eq!(newly, 1, "the halo must pull near-miss edits in");
    }

    #[test]
    fn re_dirtying_a_dirty_zone_counts_zero() {
        let mut tracker = ZoneDirtyTracker::new();
        let uuid = Uuid::new_v4();
        tracker.rebuild([ZoneIndex {
            uuid,
            layer: "F.Cu",
            outline: &rect(0.0, 0.0, 10.0, 10.0),
        }]);

        let first = tracker.mark_dirty_aabb("F.Cu", 0, 0, 1_000_000, 1_000_000, 0);
        let second = tracker.mark_dirty_aabb("F.Cu", 0, 0, 1_000_000, 1_000_000, 0);
        assert_eq!(first, 1);
        assert_eq!(second, 0, "an already-dirty zone must not re-count");
    }

    #[test]
    fn dirty_survives_rebuild_and_clears_on_apply() {
        let mut tracker = ZoneDirtyTracker::new();
        let uuid = Uuid::new_v4();
        tracker.rebuild([ZoneIndex {
            uuid,
            layer: "F.Cu",
            outline: &rect(0.0, 0.0, 10.0, 10.0),
        }]);
        tracker.mark_dirty(uuid);
        assert_eq!(tracker.dirty_count(), 1);

        // Rebuild (zone set changed elsewhere) — the dirty mark persists.
        tracker.rebuild([ZoneIndex {
            uuid,
            layer: "F.Cu",
            outline: &rect(0.0, 0.0, 12.0, 12.0),
        }]);
        assert!(tracker.is_dirty(uuid), "rebuild must not drop dirty marks");

        tracker.clear_dirty(uuid);
        assert_eq!(tracker.dirty_count(), 0);
    }

    #[test]
    fn layer_and_point_queries() {
        let mut tracker = ZoneDirtyTracker::new();
        let uuid = Uuid::new_v4();
        tracker.rebuild([ZoneIndex {
            uuid,
            layer: "In1.Cu",
            outline: &rect(10.0, 10.0, 60.0, 50.0),
        }]);

        tracker.mark_dirty_layer("in1.cu"); // case-insensitive family match
        assert!(tracker.is_dirty(uuid));
        tracker.clear_dirty(uuid);

        tracker.mark_dirty_containing_point("In1.Cu", 35_000_000, 30_000_000);
        assert!(tracker.is_dirty(uuid));
        tracker.clear_dirty(uuid);

        tracker.mark_dirty_containing_point("In1.Cu", 5_000_000, 5_000_000);
        assert!(!tracker.is_dirty(uuid), "outside the bbox → clean");
    }
}