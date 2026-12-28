//! Phase 5 — Zones & pours completion: the re-pour-on-edit loop.
//!
//! Three pieces, one per plan task:
//!
//! 1. **Dirty-zone tracking** (task 1) — [`Oxide::note_copper_edit_for_zones`]
//!    runs behind every committed copper edit ([`Oxide::apply_pcb_command`])
//!    and marks the zones the edit overlaps dirty through the
//!    [`pcb_geom::dirty_zones::ZoneDirtyTracker`] tile map (the
//!    `dirty_tile_drc` pattern).
//! 2. **Debounced re-pour** (task 2) — dirty zones flow through a
//!    BOUNDED channel ([`REPOUR_QUEUE_CAP`]) into `finish_update`, which
//!    drains them into `Task::perform` + `spawn_blocking` pours. While a
//!    pour is in flight, edits only mark dirty (the debounce); the
//!    completion re-queues whatever stayed dirty. No guard is held
//!    across an `.await`: the job owns its board snapshot.
//! 3. **Verdicts + balance** (tasks 4–6) — the pour pass connects
//!    `CopperSliverRule` / `PolygonConnectRule` output to Messages-panel
//!    markers (click-to-zoom), orders fills plane-before-signal, defers
//!    over-budget zones to on-demand fill, and recomputes the per-layer
//!    copper-balance report after every re-pour.

use iced::Task;
use uuid::Uuid;

use super::super::*;

/// Bounded re-pour job channel capacity (Phase 5 task 2). A burst of
/// committed edits coalesces into at most this many queued jobs; the
/// dirty-zone set stays the source of truth, so a job dropped by a full
/// channel is re-queued by the next `finish_update` or pour completion.
pub const REPOUR_QUEUE_CAP: usize = 4;

/// Vertex budget for eager fill (Phase 5 task 5). A zone whose poured
/// outline exceeds this many vertices is filled ON DEMAND — its marker
/// click (or selection) is the demand — instead of eagerly, because the
/// 128-layer stackup ceiling is the design point: 128 eager fills of a
/// 4k-vertex outline would stall the canvas thread.
pub const ON_DEMAND_VERTEX_BUDGET: usize = 4096;

/// Minimum retained island area, µm² — 0.5 mm², the pour engine's own
/// default (`CopperZoneConfig::min_island_area_sq_microns`). Islands
/// below it are pruned and reported as [`PourVerdictKind::IslandRemoved`].
pub const MIN_ISLAND_AREA_SQ_MICRONS: i64 = 500_000;

/// Clearance halo (nm) added to a committed copper edit's AABB when
/// marking dirty zones: covers the pour clearance (200 µm) plus the
/// thermal-relief gap (300 µm) with margin, so near-miss edits still
/// reach the pour.
const DIRTY_HALO_NM: i64 = 600_000;

/// Millimetre → nanometre factor (board geometry is mm; the tile map
/// and DRC work in nm).
const MM_TO_NM: f64 = 1_000_000.0;

// ---------------------------------------------------------------------------
// Job / outcome types (cross the Task boundary)
// ---------------------------------------------------------------------------

/// One queued re-pour job: a board snapshot + the zone uuids whose
/// stored outline is stale. The snapshot is what makes the pour
/// lock-free across the `.await` — the job owns its geometry.
#[derive(Debug, Clone)]
pub struct PendingRepour {
    pub board: Box<oxide_types::pcb::PcbBoard>,
    pub zone_uuids: Vec<Uuid>,
    /// Engine generation at queue time. The completion keeps a zone
    /// dirty when the generation moved (an edit landed mid-pour), so
    /// the debounce re-pours it against the newer board.
    pub generation: u64,
}

/// A zone's poured result: the original zone plus every poured island
/// materialised as a `Zone` (islands beyond the first get fresh uuids —
/// the sync repour path's contract, kept). An empty `zones` deletes the
/// zone (every island was pruned).
#[derive(Debug, Clone)]
pub struct AppliedZone {
    pub original_uuid: Uuid,
    pub zones: Vec<oxide_types::pcb::Zone>,
}

/// What a pour pass found about one zone — surfaced as Messages-panel
/// markers with click-to-zoom (task 4).
#[derive(Debug, Clone, PartialEq)]
pub enum PourVerdictKind {
    /// An island below the minimum area was pruned.
    IslandRemoved {
        area_sq_microns: i64,
        min_area_sq_microns: i64,
    },
    /// A copper neck narrower than the resolved `CopperSliverRule`
    /// floor — the sliver that peels in fabrication.
    SliverTooNarrow {
        actual_microns: i64,
        min_microns: i64,
    },
    /// A same-net pad connected solid where the resolved
    /// `PolygonConnectRule` requires relief spokes.
    ReliefMissing { expected_spoke_count: usize },
    /// The poured outline exceeded [`ON_DEMAND_VERTEX_BUDGET`] — the
    /// zone keeps its previous fill until the marker is clicked
    /// (click-to-fill is the on-demand demand).
    FillDeferred { vertex_count: usize, budget: usize },
}

/// One Messages-panel pour marker. `location` is the world position
/// (mm) the click-to-zoom centres the camera on.
#[derive(Debug, Clone, PartialEq)]
pub struct PourVerdict {
    pub zone_uuid: Uuid,
    /// Human label, e.g. `"GND @ In1.Cu"` — the marker row's text.
    pub zone_label: String,
    pub kind: PourVerdictKind,
    pub location: (f64, f64),
    pub message: String,
}

/// Per-layer copper balance (task 6): copper area as a percentage of
/// the board area, recomputed after every re-pour. Copper counted =
/// poured zone islands + track strips + pad footprints on the layer.
#[derive(Debug, Clone, PartialEq)]
pub struct LayerBalance {
    pub layer: String,
    pub copper_pct: f64,
}

/// The result a re-pour job returns through the Task boundary.
#[derive(Debug, Clone)]
pub struct RepourOutcome {
    /// Engine generation at queue time — the completion compares it
    /// against the live generation before clearing dirty marks.
    pub generation: u64,
    pub applied: Vec<AppliedZone>,
    pub verdicts: Vec<PourVerdict>,
    pub balance: Vec<LayerBalance>,
    /// Set when the `spawn_blocking` join failed (a pour panic) — the
    /// completion logs it instead of applying nothing silently.
    pub error: Option<String>,
}

impl RepourOutcome {
    fn interrupted(error: String) -> Self {
        Self {
            generation: 0,
            applied: Vec::new(),
            verdicts: Vec::new(),
            balance: Vec::new(),
            error: Some(error),
        }
    }
}

// ---------------------------------------------------------------------------
// Rule resolution for the pour pass
// ---------------------------------------------------------------------------

/// Build the rule set the pour pass resolves verdicts against.
///
/// `standard_default` + the board's setup-derived clearance/width (the
/// same derivation `rules_from_board` uses), PLUS the two pour rules
/// the verdicts need:
///
/// * [`CopperSliverRule`](oxide_rules::CopperSliverRule) at 100 µm —
///   the same floor `standard_default`'s `SolderMaskRule.min_sliver`
///   carries; copper narrower than the mask bridge peels, so the
///   copper floor matches.
/// * [`PolygonConnectRule`](oxide_rules::PolygonConnectRule) demanding
///   4-spoke relief — Altium's default polygon-connect style is relief
///   spokes; a zone connecting solid against this rule is the relief
///   violation the fixture asserts.
fn pour_rules(board: &oxide_types::pcb::PcbBoard) -> oxide_rules::ConstraintManager {
    let mut cm = oxide_rules::ConstraintManager::standard_default();
    if let Some(setup) = &board.setup {
        if setup.clearance > 0.0 {
            let clr_um = (setup.clearance * 1000.0).round() as i64;
            cm.add_rule(oxide_rules::DesignRule::Clearance(
                oxide_rules::ClearanceRule::new(oxide_rules::RuleScope::Global, clr_um),
            ));
        }
        if setup.trace_width > 0.0 || setup.track_min_width > 0.0 {
            let min_w = ((setup.track_min_width.max(0.1)) * 1000.0).round() as i64;
            let pref_w = ((setup.trace_width.max(0.25)) * 1000.0).round() as i64;
            cm.add_rule(oxide_rules::DesignRule::Width(oxide_rules::WidthRule::new(
                oxide_rules::RuleScope::Global,
                min_w,
                pref_w,
                2000,
            )));
        }
    }
    cm.add_rule(oxide_rules::DesignRule::CopperSliver(
        oxide_rules::CopperSliverRule::new(oxide_rules::RuleScope::Global, 100),
    ));
    cm.add_rule(oxide_rules::DesignRule::PolygonConnect(
        oxide_rules::PolygonConnectRule {
            scope: oxide_rules::RuleScope::Global,
            direct_connect: false,
            spoke_count: 4,
            min_spoke_width: 250,
            air_gap: 300,
        },
    ));
    cm
}

// ---------------------------------------------------------------------------
// The pour pass (CPU body — runs inside spawn_blocking)
// ---------------------------------------------------------------------------

/// Fill priority (task 5): plane layers before signal pours; within a
/// class, ascending `priority`. Returns the zone uuids in pour order.
/// A layer not declared in `board.layers` counts as signal (the
/// conservative class — planes are the declared ones).
fn fill_order(board: &oxide_types::pcb::PcbBoard, zone_uuids: &[Uuid]) -> Vec<Uuid> {
    let is_plane = |layer: &str| -> bool {
        board.layers.iter().any(|l| {
            l.name.eq_ignore_ascii_case(layer)
                && l.layer_type.to_ascii_lowercase().contains("plane")
        })
    };
    let mut ordered: Vec<(bool, u32, Uuid)> = zone_uuids
        .iter()
        .filter_map(|uuid| {
            board
                .zones
                .iter()
                .find(|z| &z.uuid == uuid)
                .map(|z| (!is_plane(&z.layer), z.priority, *uuid))
        })
        .collect();
    ordered.sort_by_key(|(plane_first, priority, _)| (*plane_first, *priority));
    ordered.into_iter().map(|(_, _, uuid)| uuid).collect()
}

/// Shoelace polygon area, mm² (absolute).
fn polygon_area_mm2(outline: &[oxide_types::pcb::Point]) -> f64 {
    if outline.len() < 3 {
        return 0.0;
    }
    let mut twice = 0.0f64;
    for i in 0..outline.len() {
        let a = outline[i];
        let b = outline[(i + 1) % outline.len()];
        twice += a.x * b.y - b.x * a.y;
    }
    (twice.abs()) * 0.5
}

/// Polygon centroid, mm — the marker location for island verdicts.
fn polygon_centroid(outline: &[oxide_types::pcb::Point]) -> (f64, f64) {
    if outline.is_empty() {
        return (0.0, 0.0);
    }
    let sx: f64 = outline.iter().map(|p| p.x).sum();
    let sy: f64 = outline.iter().map(|p| p.y).sum();
    let n = outline.len() as f64;
    (sx / n, sy / n)
}

/// Ray-cast point-in-polygon test (mm).
fn point_in_outline(pt: oxide_types::pcb::Point, outline: &[oxide_types::pcb::Point]) -> bool {
    let mut inside = false;
    let n = outline.len();
    if n < 3 {
        return false;
    }
    let mut j = n - 1;
    for i in 0..n {
        let (xi, yi) = (outline[i].x, outline[i].y);
        let (xj, yj) = (outline[j].x, outline[j].y);
        if (yi > pt.y) != (yj > pt.y) && pt.x < (xj - xi) * (pt.y - yi) / (yj - yi) + xi {
            inside = !inside;
        }
        j = i;
    }
    inside
}

/// Minimum distance between non-adjacent outline edges — the width of
/// the narrowest copper NECK in the island (the sliver a clearance cut
/// leaves behind). Returns `(distance_mm, midpoint_mm)`; `f64::MAX`
/// when the polygon has no non-adjacent edge pair (a triangle has
/// none — every edge pair shares a vertex).
///
/// This is the neck metric the area/perimeter proxy misses: a huge
/// island joined by a 50 µm tongue reads "wide" under the proxy but
/// 50 µm under neck distance — which is exactly the sliver the
/// `CopperSliverRule` exists for.
fn min_neck_distance_mm(outline: &[oxide_types::pcb::Point]) -> (f64, (f64, f64)) {
    let n = outline.len();
    if n < 4 {
        return (f64::MAX, (0.0, 0.0));
    }
    let edges: Vec<(oxide_types::pcb::Point, oxide_types::pcb::Point)> =
        (0..n).map(|i| (outline[i], outline[(i + 1) % n])).collect();

    let mut best = f64::MAX;
    let mut best_mid = (0.0, 0.0);
    for i in 0..n {
        for j in (i + 2)..n {
            // Adjacent edges share a vertex (the i==0/j==n-1 wrap too) —
            // their distance is 0 and says nothing about necks.
            if i == 0 && j == n - 1 {
                continue;
            }
            let (a0, a1) = edges[i];
            let (b0, b1) = edges[j];
            // AABB prefilter: bboxes must overlap for the exact
            // distance to be worth computing.
            let ax0 = a0.x.min(a1.x);
            let ax1 = a0.x.max(a1.x);
            let ay0 = a0.y.min(a1.y);
            let ay1 = a0.y.max(a1.y);
            let bx0 = b0.x.min(b1.x);
            let bx1 = b0.x.max(b1.x);
            let by0 = b0.y.min(b1.y);
            let by1 = b0.y.max(b1.y);
            if ax1 < bx0 || bx1 < ax0 || ay1 < by0 || by1 < ay0 {
                continue;
            }
            let d = segment_segment_distance_mm(a0, a1, b0, b1);
            if d < best {
                best = d;
                best_mid = (
                    (a0.x + a1.x + b0.x + b1.x) * 0.25,
                    (a0.y + a1.y + b0.y + b1.y) * 0.25,
                );
            }
        }
    }
    (best, best_mid)
}

/// Minimum Euclidean distance between two 2D segments (mm) — the
/// pcb-geom `segment_distance_mm` shape, local to keep the pour pass
/// free of cross-crate geometry imports.
fn segment_segment_distance_mm(
    a0: oxide_types::pcb::Point,
    a1: oxide_types::pcb::Point,
    b0: oxide_types::pcb::Point,
    b1: oxide_types::pcb::Point,
) -> f64 {
    let d =
        |p: oxide_types::pcb::Point, s0: oxide_types::pcb::Point, s1: oxide_types::pcb::Point| {
            let (vx, vy) = (s1.x - s0.x, s1.y - s0.y);
            let (wx, wy) = (p.x - s0.x, p.y - s0.y);
            let len_sq = vx * vx + vy * vy;
            if len_sq <= 1e-12 {
                return (wx * wx + wy * wy).sqrt();
            }
            let t = ((wx * vx + wy * vy) / len_sq).clamp(0.0, 1.0);
            let px = s0.x + t * vx;
            let py = s0.y + t * vy;
            ((p.x - px).powi(2) + (p.y - py).powi(2)).sqrt()
        };
    d(a0, b0, b1)
        .min(d(a1, b0, b1))
        .min(d(b0, a0, a1))
        .min(d(b1, a0, a1))
}

/// Run one re-pour pass: pour every listed zone in fill-priority order,
/// prune + verdict islands, apply the vertex budget, and recompute the
/// per-layer copper balance. Pure — the caller (`drain_pending_repours`)
/// moves it into `spawn_blocking`.
fn run_repour_pass(
    board: &oxide_types::pcb::PcbBoard,
    zone_uuids: &[Uuid],
    cm: &oxide_rules::ConstraintManager,
) -> RepourOutcome {
    let mut applied: Vec<AppliedZone> = Vec::new();
    let mut verdicts: Vec<PourVerdict> = Vec::new();

    let zone_label = |zone: &oxide_types::pcb::Zone| -> String {
        let net = if zone.net_name.is_empty() {
            format!("NET_{}", zone.net)
        } else {
            zone.net_name.clone()
        };
        format!("{net} @ {}", zone.layer)
    };
    let net_name_of = |net: u32| -> String {
        board
            .nets
            .iter()
            .find(|n| n.number == net)
            .map(|n| n.name.clone())
            .unwrap_or_default()
    };

    for uuid in fill_order(board, zone_uuids) {
        let Some(zone) = board.zones.iter().find(|z| z.uuid == uuid) else {
            continue;
        };
        let label = zone_label(zone);

        // ── Boolean pour (the oxide-router engine, unchanged) ──
        let islands = oxide_router::copper_pour::CopperPourEngine::pour_zone(board, zone);

        // ── Island removal + sliver verdicts per poured island ──
        let mut poured_zones: Vec<oxide_types::pcb::Zone> = Vec::new();
        let mut total_vertices = 0usize;
        for island in &islands {
            if island.len() < 3 {
                continue;
            }
            let pts: Vec<oxide_router::geometry::Point2D> = island
                .iter()
                .map(|p| oxide_router::geometry::Point2D::from_mm(p.x, p.y))
                .collect();
            if !oxide_router::copper_pour::CopperPourEngine::is_valid_island(
                &pts,
                MIN_ISLAND_AREA_SQ_MICRONS,
            ) {
                let area_sq_microns =
                    (polygon_area_mm2(island) * MM_TO_NM * MM_TO_NM / 1_000_000.0).round() as i64;
                let (cx, cy) = polygon_centroid(island);
                verdicts.push(PourVerdict {
                    zone_uuid: uuid,
                    zone_label: label.clone(),
                    kind: PourVerdictKind::IslandRemoved {
                        area_sq_microns,
                        min_area_sq_microns: MIN_ISLAND_AREA_SQ_MICRONS,
                    },
                    location: (cx, cy),
                    message: format!(
                        "{label}: pruned {area_sq_microns} µm² island (< {MIN_ISLAND_AREA_SQ_MICRONS} µm² minimum)"
                    ),
                });
                continue;
            }

            // Sliver verdict (task 4): the narrowest neck in this island
            // against the resolved CopperSliverRule.
            let net_name = net_name_of(zone.net);
            if let Some(rule) = cm.resolve_copper_sliver_rule(&net_name, None, None) {
                let (neck_mm, (nx, ny)) = min_neck_distance_mm(island);
                let neck_um = (neck_mm * 1000.0).round() as i64;
                if neck_um < rule.min_sliver_width {
                    verdicts.push(PourVerdict {
                        zone_uuid: uuid,
                        zone_label: label.clone(),
                        kind: PourVerdictKind::SliverTooNarrow {
                            actual_microns: neck_um,
                            min_microns: rule.min_sliver_width,
                        },
                        location: (nx, ny),
                        message: format!(
                            "{label}: copper neck {neck_um} µm < {} µm sliver rule",
                            rule.min_sliver_width
                        ),
                    });
                }
            }

            total_vertices += island.len();
            let mut poured = zone.clone();
            poured.outline = island.clone();
            if poured.fill_type.is_empty() {
                poured.fill_type = "solid".to_string();
            }
            if poured.thermal_gap <= 0.0 {
                poured.thermal_gap = 0.25;
            }
            if poured.thermal_width <= 0.0 {
                poured.thermal_width = 0.25;
            }
            poured_zones.push(poured);
        }

        // Islands beyond the first get fresh uuids (the sync path's
        // contract): the first keeps the original uuid.
        for pz in poured_zones.iter_mut().skip(1) {
            pz.uuid = Uuid::new_v4();
        }

        // ── On-demand fill (task 5): over-budget zones keep their
        //    previous fill until the marker is clicked. ──
        if total_vertices > ON_DEMAND_VERTEX_BUDGET {
            verdicts.push(PourVerdict {
                zone_uuid: uuid,
                zone_label: label.clone(),
                kind: PourVerdictKind::FillDeferred {
                    vertex_count: total_vertices,
                    budget: ON_DEMAND_VERTEX_BUDGET,
                },
                location: polygon_centroid(&zone.outline),
                message: format!(
                    "{label}: poured outline {total_vertices} vertices > {ON_DEMAND_VERTEX_BUDGET} budget — fill deferred to demand"
                ),
            });
            continue;
        }

        applied.push(AppliedZone {
            original_uuid: uuid,
            zones: poured_zones,
        });

        // ── Relief verdict (task 4): same-net pads connected solid
        //    where the resolved PolygonConnectRule requires relief. ──
        if !zone.thermal_relief {
            let net_name = net_name_of(zone.net);
            if let Some(rule) = cm.resolve_polygon_connect_rule(&net_name, None, None)
                && !rule.direct_connect
            {
                for fp in &board.footprints {
                    let rad = fp.rotation.to_radians();
                    let (cos_r, sin_r) = (rad.cos(), rad.sin());
                    for pad in &fp.pads {
                        if pad.net.as_ref().map(|n| n.number) != Some(zone.net) {
                            continue;
                        }
                        let on_layer = pad.pad_type == oxide_types::pcb::PadType::Thru
                            || pad
                                .layers
                                .iter()
                                .any(|l| l.eq_ignore_ascii_case(&zone.layer));
                        if !on_layer {
                            continue;
                        }
                        let px = fp.position.x + pad.position.x * cos_r - pad.position.y * sin_r;
                        let py = fp.position.y + pad.position.x * sin_r + pad.position.y * cos_r;
                        if !point_in_outline(oxide_types::pcb::Point::new(px, py), &zone.outline) {
                            continue;
                        }
                        verdicts.push(PourVerdict {
                            zone_uuid: uuid,
                            zone_label: label.clone(),
                            kind: PourVerdictKind::ReliefMissing {
                                expected_spoke_count: rule.spoke_count,
                            },
                            location: (px, py),
                            message: format!(
                                "{label}: pad {} connects solid — rule requires {}-spoke relief",
                                pad.number, rule.spoke_count
                            ),
                        });
                    }
                }
            }
        }
    }

    let balance = copper_balance(board, &applied);
    RepourOutcome {
        generation: 0, // filled by the caller (queue site)
        applied,
        verdicts,
        balance,
        error: None,
    }
}

/// Copper-balance report (task 6): per layer, copper area (poured zone
/// islands + track strips + pad footprints) as a percentage of the
/// board area. Board area = the board outline's polygon area when one
/// exists, else the copper bbox — the documented approximation for
/// outline-less boards.
fn copper_balance(
    board: &oxide_types::pcb::PcbBoard,
    applied: &[AppliedZone],
) -> Vec<LayerBalance> {
    let mut copper_by_layer: std::collections::BTreeMap<String, f64> =
        std::collections::BTreeMap::new();

    // Poured zone copper (the re-poured result — the report reflects
    // the pour, not the stale stored outline).
    for applied_zone in applied {
        for zone in &applied_zone.zones {
            let area = polygon_area_mm2(&zone.outline);
            *copper_by_layer.entry(zone.layer.clone()).or_insert(0.0) += area;
        }
    }
    // Track copper on the live board.
    for seg in &board.segments {
        let len = ((seg.end.x - seg.start.x).powi(2) + (seg.end.y - seg.start.y).powi(2)).sqrt();
        if len > 1e-9 && seg.width > 0.0 {
            *copper_by_layer.entry(seg.layer.clone()).or_insert(0.0) += seg.width * len;
        }
    }
    // Pad copper (bbox approximation — pads are small vs zones/tracks).
    for fp in &board.footprints {
        for pad in &fp.pads {
            if pad.size.x > 0.0 && pad.size.y > 0.0 {
                let layer = if pad.layers.is_empty() {
                    fp.layer.clone()
                } else {
                    pad.layers.first().cloned().unwrap_or_default()
                };
                if !layer.is_empty() {
                    *copper_by_layer.entry(layer).or_insert(0.0) += pad.size.x * pad.size.y;
                }
            }
        }
    }

    let board_area_mm2 = if board.outline.len() >= 3 {
        polygon_area_mm2(&board.outline)
    } else {
        // Outline-less fallback: the copper bbox area — coverage of the
        // copper's own extent.
        copper_bbox_area_mm2(board, applied)
    };
    let denominator = board_area_mm2.max(1e-9);

    copper_by_layer
        .into_iter()
        .map(|(layer, copper)| LayerBalance {
            layer,
            copper_pct: (100.0 * copper / denominator).min(999.0),
        })
        .collect()
}

/// Bbox area (mm²) of every copper point on the board + poured zones —
/// the outline-less denominator for [`copper_balance`].
fn copper_bbox_area_mm2(board: &oxide_types::pcb::PcbBoard, applied: &[AppliedZone]) -> f64 {
    let mut min_x = f64::MAX;
    let mut min_y = f64::MAX;
    let mut max_x = f64::MIN;
    let mut max_y = f64::MIN;
    let mut push = |x: f64, y: f64| {
        min_x = min_x.min(x);
        min_y = min_y.min(y);
        max_x = max_x.max(x);
        max_y = max_y.max(y);
    };
    for applied_zone in applied {
        for zone in &applied_zone.zones {
            for p in &zone.outline {
                push(p.x, p.y);
            }
        }
    }
    for seg in &board.segments {
        push(seg.start.x, seg.start.y);
        push(seg.end.x, seg.end.y);
    }
    if max_x <= min_x || max_y <= min_y {
        return 0.0;
    }
    (max_x - min_x) * (max_y - min_y)
}

// ---------------------------------------------------------------------------
// Oxide integration — the dirty-marking hook, the queue, the completion
// ---------------------------------------------------------------------------

/// One edit's dirty-mark query: `(layer, x0, y0, x1, y1)` in mm — the
/// edit's copper bbox, halo-expanded at query time.
type EditAabb = (String, f64, f64, f64, f64);

impl Oxide {
    /// Phase 5 task 1 — a committed copper edit marks the zones it
    /// overlaps dirty (tile-map query) and queues a debounced re-pour.
    ///
    /// Runs behind [`Oxide::apply_pcb_command`], the single funnel every
    /// PCB mutation passes through. The tile index is rebuilt from the
    /// LIVE zone set first (the tracker always mirrors current
    /// outlines); only the query is edit-specific.
    ///
    /// Two phases on purpose: the read-only pass collects the query
    /// data while the engine borrow is alive, then the borrow ends and
    /// the tracker is mutated — no `&self`/`&mut self` overlap.
    pub(crate) fn note_copper_edit_for_zones(&mut self, command: &oxide_engine::PcbCommand) {
        // ── Phase 1: read-only pass over the live board ──
        let (zone_copies, edits, point_marks, mark_all, new_zone) = {
            let Some(engine) = self.active_pcb_engine() else {
                return;
            };
            let board = engine.board();

            let zone_copies: Vec<(Uuid, String, Vec<oxide_types::pcb::Point>)> = board
                .zones
                .iter()
                .map(|z| (z.uuid, z.layer.clone(), z.outline.clone()))
                .collect();

            let mut edits: Vec<EditAabb> = Vec::new();
            let mut point_marks: Vec<(String, f64, f64)> = Vec::new();
            let mut mark_all = false;
            let mut new_zone = None;

            match command {
                oxide_engine::PcbCommand::AddSegment { segment } => {
                    let half = segment.width * 0.5;
                    edits.push((
                        segment.layer.clone(),
                        segment.start.x - half,
                        segment.start.y - half,
                        segment.end.x + half,
                        segment.end.y + half,
                    ));
                }
                oxide_engine::PcbCommand::MoveSegment {
                    uuid,
                    new_start,
                    new_end,
                } => {
                    // The segment is already at its new position
                    // post-execute: mark the new bbox with the live
                    // segment's own layer/width.
                    if let Some(s) = board.segments.iter().find(|s| s.uuid == *uuid) {
                        let half = s.width * 0.5;
                        edits.push((
                            s.layer.clone(),
                            new_start.x - half,
                            new_start.y - half,
                            new_end.x + half,
                            new_end.y + half,
                        ));
                    }
                }
                oxide_engine::PcbCommand::CommitRoute { segments, vias } => {
                    for segment in segments {
                        let half = segment.width * 0.5;
                        edits.push((
                            segment.layer.clone(),
                            segment.start.x - half,
                            segment.start.y - half,
                            segment.end.x + half,
                            segment.end.y + half,
                        ));
                    }
                    for via in vias {
                        let r = via.diameter * 0.5;
                        let layer = via
                            .layers
                            .first()
                            .cloned()
                            .unwrap_or_else(|| "F.Cu".to_string());
                        edits.push((
                            layer,
                            via.position.x - r,
                            via.position.y - r,
                            via.position.x + r,
                            via.position.y + r,
                        ));
                    }
                }
                oxide_engine::PcbCommand::AddVia { via } => {
                    let r = via.diameter * 0.5;
                    let layer = via
                        .layers
                        .first()
                        .cloned()
                        .unwrap_or_else(|| "F.Cu".to_string());
                    edits.push((
                        layer,
                        via.position.x - r,
                        via.position.y - r,
                        via.position.x + r,
                        via.position.y + r,
                    ));
                }
                oxide_engine::PcbCommand::MoveVia { uuid, new_position } => {
                    if let Some(via) = board.vias.iter().find(|v| v.uuid == *uuid) {
                        let r = via.diameter * 0.5;
                        let layer = via
                            .layers
                            .first()
                            .cloned()
                            .unwrap_or_else(|| "F.Cu".to_string());
                        edits.push((
                            layer,
                            new_position.x - r,
                            new_position.y - r,
                            new_position.x + r,
                            new_position.y + r,
                        ));
                    }
                }
                // Copper removal (segment/via/footprint/route): the zone
                // may have gained area the old outline never covered —
                // every zone re-pours. The layer is unknown post-execute
                // for Delete*, so mark all (conservative).
                oxide_engine::PcbCommand::DeleteSegment { .. }
                | oxide_engine::PcbCommand::DeleteVia { .. }
                | oxide_engine::PcbCommand::DeleteFootprint { .. }
                | oxide_engine::PcbCommand::UncommitRoute { .. } => {
                    mark_all = true;
                }
                // A footprint moved/rotated: mark the zones it lands on
                // (old + new position).
                oxide_engine::PcbCommand::MoveFootprint { uuid, dx, dy } => {
                    if let Some(fp) = board.footprints.iter().find(|f| f.uuid == *uuid) {
                        point_marks.push((
                            fp.layer.clone(),
                            fp.position.x - *dx,
                            fp.position.y - *dy,
                        ));
                        point_marks.push((fp.layer.clone(), fp.position.x, fp.position.y));
                    }
                }
                oxide_engine::PcbCommand::RotateFootprint { uuid, .. } => {
                    if let Some(fp) = board.footprints.iter().find(|f| f.uuid == *uuid) {
                        point_marks.push((fp.layer.clone(), fp.position.x, fp.position.y));
                    }
                }
                // A newly placed zone pours from its as-placed outline.
                oxide_engine::PcbCommand::AddZone { zone } => {
                    new_zone = Some(zone.uuid);
                }
                // Zone deleted / board replaced wholesale: the rebuild
                // below already re-indexed; nothing to mark (the
                // replacement path that needs a full re-pour calls
                // `mark_all_zones_dirty_and_repour` itself).
                oxide_engine::PcbCommand::DeleteZone { .. }
                | oxide_engine::PcbCommand::ReplaceBoard { .. } => {}
                oxide_engine::PcbCommand::PlaceFootprint { .. }
                | oxide_engine::PcbCommand::MoveSelection { .. } => {
                    mark_all = true;
                }
            }
            (zone_copies, edits, point_marks, mark_all, new_zone)
        };
        // Engine borrow ends here.

        // ── Phase 2: mutate the tracker ──
        {
            let tracker = &mut self.document_state.zone_tracker;
            tracker.rebuild(zone_copies.iter().map(|(uuid, layer, outline)| {
                pcb_geom::dirty_zones::ZoneIndex {
                    uuid: *uuid,
                    layer,
                    outline,
                }
            }));
            for (layer, x0, y0, x1, y1) in &edits {
                tracker.mark_dirty_aabb(
                    layer,
                    ((x0.min(*x1)) * MM_TO_NM).round() as i64,
                    ((y0.min(*y1)) * MM_TO_NM).round() as i64,
                    ((x0.max(*x1)) * MM_TO_NM).round() as i64,
                    ((y0.max(*y1)) * MM_TO_NM).round() as i64,
                    DIRTY_HALO_NM,
                );
            }
            for (layer, x, y) in &point_marks {
                tracker.mark_dirty_containing_point(
                    layer,
                    (x * MM_TO_NM).round() as i64,
                    (y * MM_TO_NM).round() as i64,
                );
            }
            if mark_all {
                tracker.mark_dirty_all();
            }
            if let Some(uuid) = new_zone {
                tracker.mark_dirty(uuid);
            }
        }

        if self.document_state.zone_tracker.dirty_count() > 0 {
            self.queue_repour();
        }
    }

    /// Mark every zone dirty and queue a re-pour — the new-board /
    /// undo / redo path (the tracker cannot know what moved, so
    /// everything re-pours).
    pub(crate) fn mark_all_zones_dirty_and_repour(&mut self) {
        let Some(engine) = self.active_pcb_engine() else {
            return;
        };
        let board = engine.board();
        let zone_copies: Vec<(Uuid, String, Vec<oxide_types::pcb::Point>)> = board
            .zones
            .iter()
            .map(|z| (z.uuid, z.layer.clone(), z.outline.clone()))
            .collect();
        drop(engine);
        let tracker = &mut self.document_state.zone_tracker;
        tracker.rebuild(zone_copies.iter().map(|(uuid, layer, outline)| {
            pcb_geom::dirty_zones::ZoneIndex {
                uuid: *uuid,
                layer,
                outline,
            }
        }));
        tracker.mark_dirty_all();
        if tracker.dirty_count() > 0 {
            self.queue_repour();
        }
    }

    /// Phase 5 task 2 — queue a debounced re-pour of every dirty zone.
    ///
    /// The job channel is BOUNDED ([`REPOUR_QUEUE_CAP`]): a burst of
    /// edits coalesces into at most that many queued jobs, and a job
    /// dropped by a full channel stays dirty (the dirty set is the
    /// source of truth) for the next `finish_update` or pour completion
    /// to re-queue. While a pour is in flight (`repour_in_flight > 0`)
    /// this is a no-op — edits accumulate in the dirty set and the
    /// completion re-pours them: that is the debounce.
    pub(crate) fn queue_repour(&mut self) {
        if self.document_state.repour_in_flight > 0 {
            return;
        }
        let dirty: Vec<Uuid> = self
            .document_state
            .zone_tracker
            .dirty_zones()
            .iter()
            .copied()
            .collect();
        if dirty.is_empty() {
            return;
        }
        let Some(engine) = self.active_pcb_engine() else {
            return;
        };
        let generation = engine.generation();
        let Some(board) = self.active_pcb().cloned() else {
            return;
        };
        let job = PendingRepour {
            board: Box::new(board),
            zone_uuids: dirty,
            generation,
        };
        // Bounded: full ⇒ the job is dropped and stays dirty — the next
        // finish_update or pour completion re-queues it.
        if self.document_state.repour_tx.try_send(job).is_ok() {
            self.document_state.repour_in_flight += 1;
        }
    }

    /// Phase 5 task 2 — drain the bounded re-pour channel into
    /// `Task::perform` + `spawn_blocking` pours. Called from
    /// `finish_update` (the same drain point the git-commit queue
    /// uses): each job's CPU body (boolean pour + verdict pass +
    /// balance) runs off the canvas thread; the result returns as
    /// `Message::ZonesRepoured`.
    pub(crate) fn drain_pending_repours(&mut self) -> Task<Message> {
        let mut tasks: Vec<Task<Message>> = Vec::new();
        while let Ok(job) = self.document_state.repour_rx.try_recv() {
            tasks.push(Task::perform(
                async move {
                    // No guard is held across the `.await` below: the job
                    // owns its board snapshot (ASYNC_POLICY §4.1), and the
                    // pour body is CPU-bound, so it goes to spawn_blocking
                    // (§4.2 — classified in docs/ASYNC_POLICY.md §1.1).
                    let outcome = tokio::task::spawn_blocking(move || {
                        let cm = pour_rules(&job.board);
                        let mut outcome = run_repour_pass(&job.board, &job.zone_uuids, &cm);
                        outcome.generation = job.generation;
                        outcome
                    })
                    .await
                    .unwrap_or_else(|e| RepourOutcome::interrupted(e.to_string()));
                    Message::ZonesRepoured(Box::new(outcome))
                },
                |msg| msg,
            ));
        }
        if tasks.is_empty() {
            Task::none()
        } else {
            Task::batch(tasks)
        }
    }

    /// Phase 5 — apply a completed re-pour: merge the poured outlines
    /// into the LIVE board (edits committed mid-pour survive the
    /// apply), clear the applied zones' dirty marks (unless the
    /// generation moved — an edit landed mid-pour, so the zone stays
    /// dirty and is re-queued below), republish the verdicts + copper
    /// balance, and re-queue anything still dirty (the debounce).
    pub(crate) fn handle_zones_repoured(&mut self, outcome: RepourOutcome) {
        self.document_state.repour_in_flight =
            self.document_state.repour_in_flight.saturating_sub(1);

        if let Some(error) = &outcome.error {
            crate::diagnostics::log_warning(format!("Copper re-pour failed: {error}"));
        }

        // Generation check BEFORE the apply (the apply's own execute
        // bumps the generation).
        let generation_stable = self
            .active_pcb_engine()
            .is_some_and(|e| e.generation() == outcome.generation);

        if !outcome.applied.is_empty() {
            if let Some(engine) = self.active_pcb_engine_mut() {
                let mut board = engine.board().clone();
                for applied in &outcome.applied {
                    if let Some(pos) = board
                        .zones
                        .iter()
                        .position(|z| z.uuid == applied.original_uuid)
                    {
                        if applied.zones.is_empty() {
                            // Every island pruned — the zone is gone.
                            board.zones.remove(pos);
                        } else {
                            board.zones[pos] = applied.zones[0].clone();
                            board.zones.extend(applied.zones[1..].iter().cloned());
                        }
                    }
                }
                // Direct engine execute (NOT apply_pcb_command): the
                // ReplaceBoard here must not re-trigger the dirty hook,
                // or the apply would re-dirty every zone and loop.
                drop(engine.execute(oxide_engine::PcbCommand::ReplaceBoard {
                    board: Box::new(board),
                }));
            }
            self.mark_active_pcb_dirty();
            self.sync_pcb_canvas_from_visible_board();
        }

        // Clear applied dirty marks — only when no edit landed mid-pour.
        if generation_stable {
            for applied in &outcome.applied {
                self.document_state
                    .zone_tracker
                    .clear_dirty(applied.original_uuid);
            }
        }

        // Verdicts + balance to the Messages panel (tasks 4 + 6).
        self.document_state.panel_ctx.pour_verdicts = outcome.verdicts.clone();
        self.document_state.panel_ctx.copper_balance = outcome.balance.clone();
        if !outcome.balance.is_empty() {
            let report = outcome
                .balance
                .iter()
                .map(|b| format!("{} {:.1}%", b.layer, b.copper_pct))
                .collect::<Vec<_>>()
                .join(" · ");
            crate::diagnostics::log_info(format!("Copper balance after re-pour: {report}"));
        }
        if !outcome.verdicts.is_empty() {
            crate::diagnostics::log_info(format!(
                "Pour verdicts: {} marker(s) in the Messages panel.",
                outcome.verdicts.len()
            ));
        }

        // Debounce: edits during the pour left zones dirty — re-pour.
        if self.document_state.zone_tracker.dirty_count() > 0 {
            self.queue_repour();
        }
        self.refresh_panel_ctx();
    }

    /// On-demand fill (task 5): pour + apply ONE zone synchronously —
    /// the Messages-panel marker click is the demand that fills an
    /// over-budget (deferred) zone now.
    pub(crate) fn fill_zone_on_demand(&mut self, uuid: Uuid) {
        let Some(engine) = self.active_pcb_engine() else {
            return;
        };
        let board = engine.board().clone();
        let generation = engine.generation();
        drop(engine);
        let cm = pour_rules(&board);
        let mut outcome = run_repour_pass(&board, std::slice::from_ref(&uuid), &cm);
        outcome.generation = generation;
        self.handle_zones_repoured(outcome);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rect(x0: f64, y0: f64, x1: f64, y1: f64) -> Vec<oxide_types::pcb::Point> {
        vec![
            oxide_types::pcb::Point::new(x0, y0),
            oxide_types::pcb::Point::new(x1, y0),
            oxide_types::pcb::Point::new(x1, y1),
            oxide_types::pcb::Point::new(x0, y1),
        ]
    }

    fn test_board() -> oxide_types::pcb::PcbBoard {
        let mut board = oxide_types::pcb::PcbBoard::default();
        board.layers = vec![
            oxide_types::pcb::LayerDef {
                id: 0,
                name: "F.Cu".to_string(),
                layer_type: "signal".to_string(),
            },
            oxide_types::pcb::LayerDef {
                id: 1,
                name: "In1.Cu".to_string(),
                layer_type: "plane".to_string(),
            },
        ];
        board.nets = vec![
            oxide_types::pcb::NetDef {
                number: 1,
                name: "GND".to_string(),
            },
            oxide_types::pcb::NetDef {
                number: 2,
                name: "SIG".to_string(),
            },
        ];
        board
    }

    #[test]
    fn fill_order_puts_plane_layers_before_signal_pours() {
        let mut board = test_board();
        let signal_uuid = Uuid::new_v4();
        let plane_uuid = Uuid::new_v4();
        board.zones = vec![
            oxide_types::pcb::Zone {
                uuid: signal_uuid,
                net: 2,
                net_name: "SIG".to_string(),
                layer: "F.Cu".to_string(),
                outline: rect(0.0, 0.0, 10.0, 10.0),
                priority: 0,
                fill_type: "solid".to_string(),
                thermal_relief: false,
                thermal_gap: 0.0,
                thermal_width: 0.0,
                clearance: 0.2,
                min_thickness: 0.2,
            },
            oxide_types::pcb::Zone {
                uuid: plane_uuid,
                net: 1,
                net_name: "GND".to_string(),
                layer: "In1.Cu".to_string(),
                outline: rect(0.0, 0.0, 10.0, 10.0),
                priority: 9,
                fill_type: "plane".to_string(),
                thermal_relief: true,
                thermal_gap: 0.25,
                thermal_width: 0.25,
                clearance: 0.2,
                min_thickness: 0.2,
            },
        ];

        // Signal first in the request list, higher priority — the plane
        // still pours first (plane-before-signal outranks priority).
        let order = fill_order(&board, &[signal_uuid, plane_uuid]);
        assert_eq!(
            order,
            vec![plane_uuid, signal_uuid],
            "plane layers pour before signal pours regardless of priority"
        );
    }

    #[test]
    fn neck_distance_finds_the_sliver_tongue() {
        // A rectangle joined by a 0.05 mm tongue: the tongue's edges
        // are 0.05 mm apart and non-adjacent → the sliver neck.
        let outline = vec![
            oxide_types::pcb::Point::new(0.0, 0.0),
            oxide_types::pcb::Point::new(10.0, 0.0),
            oxide_types::pcb::Point::new(10.0, 5.0),
            oxide_types::pcb::Point::new(5.025, 5.0),
            oxide_types::pcb::Point::new(5.025, 5.05),
            oxide_types::pcb::Point::new(4.975, 5.05),
            oxide_types::pcb::Point::new(4.975, 5.0),
            oxide_types::pcb::Point::new(0.0, 5.0),
        ];
        let (neck, _) = min_neck_distance_mm(&outline);
        assert!(
            (neck - 0.05).abs() < 1e-6,
            "the 50 µm tongue must read as a 50 µm neck, got {neck}"
        );
    }

    #[test]
    fn pour_rules_carry_the_sliver_and_polygon_connect_rules() {
        let board = test_board();
        let cm = pour_rules(&board);
        assert!(
            cm.resolve_copper_sliver_rule("GND", None, None).is_some(),
            "the pour pass must resolve a CopperSliverRule for verdicts"
        );
        let rule = cm
            .resolve_polygon_connect_rule("SIG", None, None)
            .expect("polygon connect rule");
        assert!(!rule.direct_connect, "the default demands relief spokes");
        assert_eq!(rule.spoke_count, 4);
    }

    #[test]
    fn copper_balance_reports_pct_per_layer() {
        let mut board = test_board();
        board.outline = rect(0.0, 0.0, 10.0, 10.0); // 100 mm²
        let zone_uuid = Uuid::new_v4();
        board.zones = vec![oxide_types::pcb::Zone {
            uuid: zone_uuid,
            net: 1,
            net_name: "GND".to_string(),
            layer: "In1.Cu".to_string(),
            outline: rect(0.0, 0.0, 5.0, 10.0), // 50 mm² poured
            priority: 0,
            fill_type: "plane".to_string(),
            thermal_relief: true,
            thermal_gap: 0.25,
            thermal_width: 0.25,
            clearance: 0.2,
            min_thickness: 0.2,
        }];
        let applied = vec![AppliedZone {
            original_uuid: zone_uuid,
            zones: vec![board.zones[0].clone()],
        }];
        let balance = copper_balance(&board, &applied);
        let entry = balance
            .iter()
            .find(|b| b.layer == "In1.Cu")
            .expect("In1.Cu balance row");
        assert!(
            (entry.copper_pct - 50.0).abs() < 0.01,
            "50 mm² of 100 mm² = 50%, got {}",
            entry.copper_pct
        );
    }
}
