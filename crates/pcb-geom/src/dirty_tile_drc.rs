use std::collections::{BTreeSet, HashMap, HashSet};

/// Fixed-point 64-bit integer nanometer copper capsule segment.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CapsuleNm {
    pub id: u32,
    pub net_id: u32,
    pub layer: u8,
    pub ax: i64,
    pub ay: i64,
    pub bx: i64,
    pub by: i64,
    pub radius_nm: i64,
}

impl CapsuleNm {
    #[inline]
    pub fn aabb_expanded(&self, pad_nm: i64) -> (i64, i64, i64, i64) {
        let r = self.radius_nm + pad_nm;
        (
            self.ax.min(self.bx) - r,
            self.ay.min(self.by) - r,
            self.ax.max(self.bx) + r,
            self.ay.max(self.by) + r,
        )
    }
}

/// Ordered pair of violating segment IDs `(min_id, max_id)`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct DrcViolationPair {
    pub a: u32,
    pub b: u32,
}

impl DrcViolationPair {
    #[inline]
    pub fn ordered(x: u32, y: u32) -> Self {
        if x <= y {
            Self { a: x, b: y }
        } else {
            Self { a: y, b: x }
        }
    }
}

/// Exact integer `i128` squared distance between point `(px, py)` and segment `(ax, ay)-(bx, by)`.
#[inline]
fn point_to_segment_dist_sq_i128(px: i64, py: i64, ax: i64, ay: i64, bx: i64, by: i64) -> i128 {
    let vx = (bx - ax) as i128;
    let vy = (by - ay) as i128;
    let wx = (px - ax) as i128;
    let wy = (py - ay) as i128;
    let len_sq = vx * vx + vy * vy;
    if len_sq == 0 {
        return wx * wx + wy * wy;
    }
    let dot = wx * vx + wy * vy;
    if dot <= 0 {
        return wx * wx + wy * wy;
    }
    if dot >= len_sq {
        let dx = (px - bx) as i128;
        let dy = (py - by) as i128;
        return dx * dx + dy * dy;
    }
    // Perpendicular distance squared = |w x v|^2 / |v|^2; compare using exact integer cross product:
    // Use (px*len_sq - (ax*len_sq + dot*vx))^2 + ... scaled by len_sq^2? Simpler:
    // Exact distance squared as ceil-safe rational:
    // dist_sq = (|w|^2 * len_sq - dot^2) / len_sq.
    // Since we compare against req^2, compute floor/exact via i128.
    let cross = wx * vy - wy * vx;
    (cross * cross) / len_sq
}

/// Exact `i128` capsule-to-capsule clearance check: returns `true` if clearance < `clearance_nm`.
#[inline]
pub fn capsules_violate_clearance(a: &CapsuleNm, b: &CapsuleNm, clearance_nm: i64) -> bool {
    if a.layer != b.layer || a.net_id == b.net_id {
        return false;
    }
    let req = (a.radius_nm + b.radius_nm + clearance_nm) as i128;
    // O(1) AABB early rejection
    if a.ax.max(a.bx) + (a.radius_nm + clearance_nm) < b.ax.min(b.bx) - b.radius_nm
        || b.ax.max(b.bx) + (b.radius_nm + clearance_nm) < a.ax.min(a.bx) - a.radius_nm
        || a.ay.max(a.by) + (a.radius_nm + clearance_nm) < b.ay.min(b.by) - b.radius_nm
        || b.ay.max(b.by) + (b.radius_nm + clearance_nm) < a.ay.min(a.by) - a.radius_nm
    {
        return false;
    }

    let req_sq = req * req;
    // Check 4 endpoint-to-segment distances using exact integer arithmetic.
    // Note: if two segments intersect, one endpoint-to-segment or cross check catches it.
    if segments_intersect_i128(a, b) {
        return true;
    }
    let d1 = point_to_segment_dist_sq_i128(a.ax, a.ay, b.ax, b.ay, b.bx, b.by);
    if d1 < req_sq {
        return true;
    }
    let d2 = point_to_segment_dist_sq_i128(a.bx, a.by, b.ax, b.ay, b.bx, b.by);
    if d2 < req_sq {
        return true;
    }
    let d3 = point_to_segment_dist_sq_i128(b.ax, b.ay, a.ax, a.ay, a.bx, a.by);
    if d3 < req_sq {
        return true;
    }
    let d4 = point_to_segment_dist_sq_i128(b.bx, b.by, a.ax, a.ay, a.bx, a.by);
    d4 < req_sq
}

#[inline]
fn orient_i128(ax: i64, ay: i64, bx: i64, by: i64, cx: i64, cy: i64) -> i128 {
    ((bx - ax) as i128) * ((cy - ay) as i128) - ((by - ay) as i128) * ((cx - ax) as i128)
}

#[inline]
fn segments_intersect_i128(a: &CapsuleNm, b: &CapsuleNm) -> bool {
    let o1 = orient_i128(a.ax, a.ay, a.bx, a.by, b.ax, b.ay);
    let o2 = orient_i128(a.ax, a.ay, a.bx, a.by, b.bx, b.by);
    let o3 = orient_i128(b.ax, b.ay, b.bx, b.by, a.ax, a.ay);
    let o4 = orient_i128(b.ax, b.ay, b.bx, b.by, a.bx, a.by);
    (o1.signum() * o2.signum() < 0) && (o3.signum() * o4.signum() < 0)
}

/// 2.5D dirty-tile spatial hash DRC engine (2 mm tiles per copper layer by default).
#[derive(Debug, Clone)]
pub struct DirtyTileDrc {
    tile_nm: i64,
    clearance_nm: i64,
    segments: HashMap<u32, CapsuleNm>,
    by_net: HashMap<u32, Vec<u32>>,
    seg_tiles: HashMap<u32, Vec<(u8, i64, i64)>>,
    tiles: HashMap<(u8, i64, i64), Vec<u32>>,
    violations: BTreeSet<DrcViolationPair>,
    seg_violations: HashMap<u32, Vec<DrcViolationPair>>,
}

impl DirtyTileDrc {
    /// Create a new dirty-tile DRC engine with `tile_nm` (e.g. `2_000_000` for 2 mm) and `clearance_nm`.
    pub fn new(tile_nm: i64, clearance_nm: i64) -> Self {
        Self {
            tile_nm: tile_nm.max(1),
            clearance_nm,
            segments: HashMap::new(),
            by_net: HashMap::new(),
            seg_tiles: HashMap::new(),
            tiles: HashMap::new(),
            violations: BTreeSet::new(),
            seg_violations: HashMap::new(),
        }
    }

    /// Bulk-insert initial segments and build the spatial hash.
    pub fn build(&mut self, initial: &[CapsuleNm]) {
        self.segments.clear();
        self.by_net.clear();
        self.seg_tiles.clear();
        self.tiles.clear();
        self.violations.clear();
        self.seg_violations.clear();

        for &seg in initial {
            self.insert_seg(seg);
        }
        let all_tiles: Vec<(u8, i64, i64)> = self.tiles.keys().copied().collect();
        self.eval_tiles(&all_tiles);
    }

    /// Incrementally replace all segments belonging to `net_id`, scanning only dirty tiles.
    /// Returns the number of dirty tiles evaluated.
    pub fn update_net(&mut self, net_id: u32, new_segments: &[CapsuleNm]) -> usize {
        let mut dirty_tiles: HashSet<(u8, i64, i64)> = HashSet::new();

        if let Some(old_ids) = self.by_net.remove(&net_id) {
            for id in old_ids {
                if let Some(pairs) = self.seg_violations.remove(&id) {
                    for pair in pairs {
                        self.violations.remove(&pair);
                    }
                }
                if let Some(tlist) = self.seg_tiles.remove(&id) {
                    for tile in tlist {
                        if let Some(bucket) = self.tiles.get_mut(&tile) {
                            bucket.retain(|&x| x != id);
                        }
                        dirty_tiles.insert(tile);
                    }
                }
                self.segments.remove(&id);
            }
        }

        for &seg in new_segments {
            self.insert_seg(seg);
            if let Some(tlist) = self.seg_tiles.get(&seg.id) {
                for &tile in tlist {
                    dirty_tiles.insert(tile);
                }
            }
        }

        let dirty_vec: Vec<(u8, i64, i64)> = dirty_tiles.into_iter().collect();
        self.eval_tiles(&dirty_vec);
        dirty_vec.len()
    }

    pub fn violations(&self) -> &BTreeSet<DrcViolationPair> {
        &self.violations
    }

    fn insert_seg(&mut self, seg: CapsuleNm) {
        let (min_x, min_y, max_x, max_y) = seg.aabb_expanded(self.clearance_nm);
        let tx0 = min_x.div_euclid(self.tile_nm);
        let tx1 = max_x.div_euclid(self.tile_nm);
        let ty0 = min_y.div_euclid(self.tile_nm);
        let ty1 = max_y.div_euclid(self.tile_nm);

        let mut covered = Vec::with_capacity(((tx1 - tx0 + 1) * (ty1 - ty0 + 1)) as usize);
        for tx in tx0..=tx1 {
            for ty in ty0..=ty1 {
                let key = (seg.layer, tx, ty);
                self.tiles.entry(key).or_default().push(seg.id);
                covered.push(key);
            }
        }
        self.seg_tiles.insert(seg.id, covered);
        self.by_net.entry(seg.net_id).or_default().push(seg.id);
        self.segments.insert(seg.id, seg);
    }

    fn eval_tiles(&mut self, tile_keys: &[(u8, i64, i64)]) {
        for key in tile_keys {
            let Some(ids) = self.tiles.get(key) else {
                continue;
            };
            for (i, &id_a) in ids.iter().enumerate() {
                let a = &self.segments[&id_a];
                for &id_b in ids.iter().skip(i + 1) {
                    let b = &self.segments[&id_b];
                    if capsules_violate_clearance(a, b, self.clearance_nm) {
                        let pair = DrcViolationPair::ordered(a.id, b.id);
                        if self.violations.insert(pair) {
                            self.seg_violations.entry(a.id).or_default().push(pair);
                            self.seg_violations.entry(b.id).or_default().push(pair);
                        }
                    }
                }
            }
        }
    }
}

/// Reference `O(N^2)` brute-force DRC oracle for differential fuzz parity testing.
pub fn brute_force_drc(segments: &[CapsuleNm], clearance_nm: i64) -> BTreeSet<DrcViolationPair> {
    let mut out = BTreeSet::new();
    for i in 0..segments.len() {
        for j in (i + 1)..segments.len() {
            if capsules_violate_clearance(&segments[i], &segments[j], clearance_nm) {
                out.insert(DrcViolationPair::ordered(segments[i].id, segments[j].id));
            }
        }
    }
    out
}
