//! Spatial `4 mm × 4 mm` tiled copper pour cache with dirty-tile invalidation
//! and two-stage fallback (fast live preview during drag, exact commit on release).

use std::collections::{BTreeMap, BTreeSet};

/// Tile edge length in nanometers (`4 mm = 4_000_000 nm`).
pub const TILE_SIZE_NM: i64 = 4_000_000;

/// Obstacle cutout count above which a tile switches to two-stage preview/commit.
pub const DEGENERATE_TILE_OBSTACLES: usize = 512;

/// Integer tile coordinate `(tx, ty)`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct TileCoord {
    pub tx: i32,
    pub ty: i32,
}

impl TileCoord {
    #[inline]
    pub fn from_nm(x_nm: i64, y_nm: i64) -> Self {
        Self {
            tx: x_nm.div_euclid(TILE_SIZE_NM) as i32,
            ty: y_nm.div_euclid(TILE_SIZE_NM) as i32,
        }
    }

    #[inline]
    pub fn bounds_nm(self) -> (i64, i64, i64, i64) {
        let min_x = (self.tx as i64) * TILE_SIZE_NM;
        let min_y = (self.ty as i64) * TILE_SIZE_NM;
        (min_x, min_y, min_x + TILE_SIZE_NM, min_y + TILE_SIZE_NM)
    }
}

/// Pour resolution state for a single `4 mm × 4 mm` tile.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TilePourState {
    CleanExact,
    PreviewOnly,
    Dirty,
}

/// Cached tile metadata and clipped cutout count.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PourTile {
    pub coord: TileCoord,
    pub layer: u8,
    pub net_id: u32,
    pub state: TilePourState,
    pub obstacle_count: usize,
    pub revision: u64,
}

/// Manages incremental dirty-tile tracking across board layers.
#[derive(Debug, Default)]
pub struct TiledPourCache {
    tiles: BTreeMap<(u8, TileCoord), PourTile>,
    dirty: BTreeSet<(u8, TileCoord)>,
    revision: u64,
}

impl TiledPourCache {
    pub fn new() -> Self {
        Self::default()
    }

    /// Mark every tile overlapping an edited AABB (expanded by clearance halo) as dirty.
    pub fn mark_dirty_aabb_nm(
        &mut self,
        layer: u8,
        min_x_nm: i64,
        min_y_nm: i64,
        max_x_nm: i64,
        max_y_nm: i64,
        halo_nm: i64,
    ) -> usize {
        let c0 = TileCoord::from_nm(
            min_x_nm.saturating_sub(halo_nm),
            min_y_nm.saturating_sub(halo_nm),
        );
        let c1 = TileCoord::from_nm(
            max_x_nm.saturating_add(halo_nm),
            max_y_nm.saturating_add(halo_nm),
        );
        let mut marked = 0usize;
        for ty in c0.ty..=c1.ty {
            for tx in c0.tx..=c1.tx {
                let key = (layer, TileCoord { tx, ty });
                self.dirty.insert(key);
                if let Some(tile) = self.tiles.get_mut(&key) {
                    tile.state = TilePourState::Dirty;
                }
                marked += 1;
            }
        }
        marked
    }

    #[inline]
    pub fn dirty_count(&self) -> usize {
        self.dirty.len()
    }

    /// Rebuild only dirty tiles. During live drag (`interactive = true`), tiles exceeding
    /// [`DEGENERATE_TILE_OBSTACLES`] drop to `PreviewOnly` so the frame loop never stalls.
    pub fn rebuild_dirty<F>(
        &mut self,
        net_id: u32,
        interactive: bool,
        mut obstacle_counter: F,
    ) -> usize
    where
        F: FnMut(u8, (i64, i64, i64, i64)) -> usize,
    {
        let pending: Vec<(u8, TileCoord)> = core::mem::take(&mut self.dirty).into_iter().collect();
        self.revision = self.revision.wrapping_add(1);
        let rev = self.revision;
        let mut rebuilt = 0usize;
        for (layer, coord) in pending {
            let obstacle_count = obstacle_counter(layer, coord.bounds_nm());
            let state = if interactive && obstacle_count > DEGENERATE_TILE_OBSTACLES {
                TilePourState::PreviewOnly
            } else {
                TilePourState::CleanExact
            };
            self.tiles.insert(
                (layer, coord),
                PourTile {
                    coord,
                    layer,
                    net_id,
                    state,
                    obstacle_count,
                    revision: rev,
                },
            );
            if state == TilePourState::PreviewOnly {
                self.dirty.insert((layer, coord));
            }
            rebuilt += 1;
        }
        rebuilt
    }

    #[inline]
    pub fn get(&self, layer: u8, coord: TileCoord) -> Option<&PourTile> {
        self.tiles.get(&(layer, coord))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dirty_tile_bounds_and_two_stage_fallback() {
        let mut cache = TiledPourCache::new();
        // Edit near 1 mm, 1 mm with 0.2 mm halo touches exactly 1 tile (0,0).
        let n = cache.mark_dirty_aabb_nm(0, 1_000_000, 1_000_000, 1_500_000, 1_500_000, 200_000);
        assert_eq!(n, 1);

        // Degenerate tile during interactive drag stays PreviewOnly and remains queued.
        cache.rebuild_dirty(1, true, |_, _| DEGENERATE_TILE_OBSTACLES + 10);
        let t = cache.get(0, TileCoord { tx: 0, ty: 0 }).unwrap();
        assert_eq!(t.state, TilePourState::PreviewOnly);
        assert_eq!(cache.dirty_count(), 1);

        // Pointer release commits exact pour and clears dirty queue.
        cache.rebuild_dirty(1, false, |_, _| DEGENERATE_TILE_OBSTACLES + 10);
        let t = cache.get(0, TileCoord { tx: 0, ty: 0 }).unwrap();
        assert_eq!(t.state, TilePourState::CleanExact);
        assert_eq!(cache.dirty_count(), 0);
    }
}
