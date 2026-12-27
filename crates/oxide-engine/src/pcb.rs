//! Authoritative transactional PCB layout document engine.
//!
//! Provides transactional mutations, reversible undo/redo journals,
//! and generation-tracked snapshots for PCB primitives (footprints, pads,
//! tracks, arcs, vias, and copper zones).

use oxide_types::pcb::{Footprint, PcbBoard, Point, Segment, Via, Zone};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use uuid::Uuid;

use crate::error::EngineError;

/// PCB entity category for selection.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum SelectedPcbKind {
    Footprint,
    Pad,
    Segment,
    Via,
    Zone,
    Graphic,
}

/// A selected PCB primitive item.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SelectedPcbItem {
    pub uuid: Uuid,
    pub kind: SelectedPcbKind,
    pub name: Option<String>,
}

/// Individual invertible PCB layout command.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum PcbCommand {
    ReplaceBoard {
        board: Box<PcbBoard>,
    },
    PlaceFootprint {
        footprint: Footprint,
    },
    MoveFootprint {
        uuid: Uuid,
        dx: f64,
        dy: f64,
    },
    RotateFootprint {
        uuid: Uuid,
        delta_deg: f64,
    },
    DeleteFootprint {
        uuid: Uuid,
    },
    AddSegment {
        segment: Segment,
    },
    MoveSegment {
        uuid: Uuid,
        new_start: Point,
        new_end: Point,
    },
    DeleteSegment {
        uuid: Uuid,
    },
    AddVia {
        via: Via,
    },
    MoveVia {
        uuid: Uuid,
        new_position: Point,
    },
    DeleteVia {
        uuid: Uuid,
    },
    AddZone {
        zone: Zone,
    },
    DeleteZone {
        uuid: Uuid,
    },
    MoveSelection {
        items: Vec<SelectedPcbItem>,
        dx: f64,
        dy: f64,
    },
    CommitRoute {
        segments: Vec<Segment>,
        vias: Vec<Via>,
    },
    UncommitRoute {
        segment_uuids: Vec<Uuid>,
        via_uuids: Vec<Uuid>,
    },
}

impl PcbCommand {
    /// S3 — human-readable step name for the Undo List panel (AD shows
    /// named undo steps, not bare arrows).
    pub fn display_name(&self) -> &'static str {
        match self {
            PcbCommand::ReplaceBoard { .. } => "Replace Board",
            PcbCommand::PlaceFootprint { .. } => "Place Footprint",
            PcbCommand::MoveFootprint { .. } => "Move Footprint",
            PcbCommand::RotateFootprint { .. } => "Rotate Footprint",
            PcbCommand::DeleteFootprint { .. } => "Delete Footprint",
            PcbCommand::AddSegment { .. } => "Add Track Segment",
            PcbCommand::MoveSegment { .. } => "Move Track Segment",
            PcbCommand::DeleteSegment { .. } => "Delete Track Segment",
            PcbCommand::AddVia { .. } => "Add Via",
            PcbCommand::MoveVia { .. } => "Move Via",
            PcbCommand::DeleteVia { .. } => "Delete Via",
            PcbCommand::AddZone { .. } => "Add Polygon Pour",
            PcbCommand::DeleteZone { .. } => "Delete Polygon Pour",
            PcbCommand::MoveSelection { .. } => "Move Selection",
            PcbCommand::CommitRoute { .. } => "Commit Route",
            PcbCommand::UncommitRoute { .. } => "Uncommit Route",
        }
    }
}

#[derive(Debug, Clone)]
struct PcbHistoryEntry {
    inverse_command: PcbCommand,
    /// S3 (seamless-UX plan) — the forward command's human-readable
    /// name, so the Undo List panel can show AD's named steps instead
    /// of bare undo arrows. Carried through undo→redo round-trips so
    /// the redo stack shows the same names.
    command_name: &'static str,
}

/// Transactional PCB layout engine.
#[derive(Debug, Clone)]
pub struct PcbEngine {
    board: PcbBoard,
    path: Option<PathBuf>,
    history: Vec<PcbHistoryEntry>,
    redo_stack: Vec<PcbHistoryEntry>,
    generation: u64,
    selected_items: Vec<SelectedPcbItem>,
}

impl PcbEngine {
    pub fn new(board: PcbBoard) -> Self {
        Self {
            board,
            path: None,
            history: Vec::new(),
            redo_stack: Vec::new(),
            generation: 1,
            selected_items: Vec::new(),
        }
    }

    pub fn new_with_path(board: PcbBoard, path: Option<PathBuf>) -> Self {
        Self {
            board,
            path,
            history: Vec::new(),
            redo_stack: Vec::new(),
            generation: 1,
            selected_items: Vec::new(),
        }
    }

    pub fn selected_items(&self) -> &[SelectedPcbItem] {
        &self.selected_items
    }

    pub fn selected_items_mut(&mut self) -> &mut Vec<SelectedPcbItem> {
        &mut self.selected_items
    }

    pub fn clear_selection(&mut self) {
        self.selected_items.clear();
    }

    pub fn set_selection(&mut self, items: Vec<SelectedPcbItem>) {
        self.selected_items = items;
    }

    pub fn toggle_selection(&mut self, item: SelectedPcbItem) {
        if let Some(pos) = self.selected_items.iter().position(|s| s.uuid == item.uuid) {
            self.selected_items.remove(pos);
        } else {
            self.selected_items.push(item);
        }
    }

    /// Fast geometric hit-test for PCB primitives at the given world coordinates (in mm).
    ///
    /// The topmost item under the point — priority order: vias, then
    /// footprint pads (first matching pad), footprint origins,
    /// segments, zones. Equivalent to `hit_test_all(x, y).next()`.
    pub fn hit_test(&self, x: f64, y: f64) -> Option<SelectedPcbItem> {
        self.hit_test_all(x, y).into_iter().next()
    }

    /// EVERY item under (x, y) in hit-priority order — the overlap
    /// stack `select_overlapped` (Shift+Tab) cycles through. Same
    /// priority order as [`Self::hit_test`]: vias, footprint pads
    /// (the first matching pad per footprint — a pad hit outranks
    /// that footprint's origin proximity), footprint origins,
    /// segments, zones.
    pub fn hit_test_all(&self, x: f64, y: f64) -> Vec<SelectedPcbItem> {
        let mut out: Vec<SelectedPcbItem> = Vec::new();

        // 1. Vias (topmost point primitives)
        for via in &self.board.vias {
            let diam = if via.diameter > 0.0 {
                via.diameter
            } else {
                0.6
            };
            let radius = (diam / 2.0).max(0.4);
            let dx = x - via.position.x;
            let dy = y - via.position.y;
            if dx * dx + dy * dy <= radius * radius {
                out.push(SelectedPcbItem {
                    uuid: via.uuid,
                    kind: SelectedPcbKind::Via,
                    name: Some(format!("Net {}", via.net)),
                });
            }
        }

        // 2. Footprints & their Pads
        for fp in &self.board.footprints {
            // Check pads — the first matching pad represents the
            // footprint (hit_test's early-return semantics), and a
            // pad hit outranks the origin-proximity fallback.
            let mut pad_hit: Option<SelectedPcbItem> = None;
            for pad in &fp.pads {
                let (w, h) = if pad.size.x > 0.0 && pad.size.y > 0.0 {
                    (pad.size.x, pad.size.y)
                } else {
                    (1.0, 1.0)
                };
                let dx = (x - pad.position.x).abs();
                let dy = (y - pad.position.y).abs();
                if dx <= w / 2.0 + 0.2 && dy <= h / 2.0 + 0.2 {
                    pad_hit = Some(SelectedPcbItem {
                        uuid: fp.uuid,
                        kind: SelectedPcbKind::Footprint,
                        name: Some(format!("{}:{}", fp.reference, pad.number)),
                    });
                    break;
                }
            }
            if let Some(item) = pad_hit {
                out.push(item);
                continue;
            }

            // Check footprint origin/body proximity
            let dx = x - fp.position.x;
            let dy = y - fp.position.y;
            if dx * dx + dy * dy <= 2.5 * 2.5 {
                out.push(SelectedPcbItem {
                    uuid: fp.uuid,
                    kind: SelectedPcbKind::Footprint,
                    name: Some(fp.reference.clone()),
                });
            }
        }

        // 3. Segments (tracks)
        for seg in &self.board.segments {
            let half_width = (seg.width / 2.0).max(0.2);
            let dist_sq =
                point_to_segment_dist_sq(x, y, seg.start.x, seg.start.y, seg.end.x, seg.end.y);
            if dist_sq <= half_width * half_width {
                out.push(SelectedPcbItem {
                    uuid: seg.uuid,
                    kind: SelectedPcbKind::Segment,
                    name: Some(format!("Net {}", seg.net)),
                });
            }
        }

        // 4. Zones
        for zone in &self.board.zones {
            if point_in_polygon(x, y, &zone.outline) {
                out.push(SelectedPcbItem {
                    uuid: zone.uuid,
                    kind: SelectedPcbKind::Zone,
                    name: if zone.net_name.is_empty() {
                        Some(format!("Net {}", zone.net))
                    } else {
                        Some(zone.net_name.clone())
                    },
                });
            }
        }

        out
    }

    pub fn path(&self) -> Option<&std::path::Path> {
        self.path.as_deref()
    }

    pub fn set_path(&mut self, path: Option<PathBuf>) {
        self.path = path;
    }

    pub fn board(&self) -> &PcbBoard {
        &self.board
    }

    pub fn board_mut(&mut self) -> &mut PcbBoard {
        self.generation = self.generation.wrapping_add(1);
        &mut self.board
    }

    /// Find copper element (pad, via, or segment) at world coordinates (in mm).
    /// Returns (net_id, net_name, layer_name, layer_id).
    pub fn find_copper_at(&self, x: f64, y: f64) -> Option<(u32, String, String, u8)> {
        // 1. Check pads first (footprints)
        for fp in &self.board.footprints {
            let fp_rot = fp.rotation;
            let fp_pos = fp.position;
            let is_bottom = fp.layer.to_ascii_lowercase().contains("bottom")
                || fp.layer.eq_ignore_ascii_case("b.cu");

            for pad in &fp.pads {
                let mut local_x = pad.position.x;
                let local_y = pad.position.y;
                if is_bottom {
                    local_x = -local_x;
                }
                let rad = fp_rot.to_radians();
                let cos_t = rad.cos();
                let sin_t = rad.sin();
                let abs_x = fp_pos.x + (local_x * cos_t - local_y * sin_t);
                let abs_y = fp_pos.y + (local_x * sin_t + local_y * cos_t);

                let (w, h) = if pad.size.x > 0.0 && pad.size.y > 0.0 {
                    (pad.size.x, pad.size.y)
                } else {
                    (1.0, 1.0)
                };
                let dx = (x - abs_x).abs();
                let dy = (y - abs_y).abs();
                if dx <= (w / 2.0).max(0.3)
                    && dy <= (h / 2.0).max(0.3)
                    && let Some(net) = &pad.net
                {
                    let layer_name = pad
                        .layers
                        .first()
                        .cloned()
                        .unwrap_or_else(|| fp.layer.clone());
                    let layer_id = if layer_name.to_ascii_lowercase().contains("bottom")
                        || layer_name.eq_ignore_ascii_case("b.cu")
                    {
                        1
                    } else {
                        0
                    };
                    return Some((net.number, net.name.clone(), layer_name, layer_id));
                }
            }
        }

        // 2. Check vias
        for via in &self.board.vias {
            let diam = if via.diameter > 0.0 {
                via.diameter
            } else {
                0.6
            };
            let radius = (diam / 2.0).max(0.3);
            let dx = x - via.position.x;
            let dy = y - via.position.y;
            if dx * dx + dy * dy <= radius * radius {
                let layer_name = via
                    .layers
                    .first()
                    .cloned()
                    .unwrap_or_else(|| "F.Cu".to_string());
                let layer_id = if layer_name.to_ascii_lowercase().contains("bottom")
                    || layer_name.eq_ignore_ascii_case("b.cu")
                {
                    1
                } else {
                    0
                };
                let net_name = self
                    .board
                    .nets
                    .iter()
                    .find(|n| n.number == via.net)
                    .map(|n| n.name.clone())
                    .unwrap_or_else(|| format!("Net {}", via.net));
                return Some((via.net, net_name, layer_name, layer_id));
            }
        }

        // 3. Check segments
        for seg in &self.board.segments {
            let half_width = (seg.width / 2.0).max(0.25);
            let dist_sq =
                point_to_segment_dist_sq(x, y, seg.start.x, seg.start.y, seg.end.x, seg.end.y);
            if dist_sq <= half_width * half_width {
                let layer_name = seg.layer.clone();
                let layer_id = if layer_name.to_ascii_lowercase().contains("bottom")
                    || layer_name.eq_ignore_ascii_case("b.cu")
                {
                    1
                } else {
                    0
                };
                let net_name = self
                    .board
                    .nets
                    .iter()
                    .find(|n| n.number == seg.net)
                    .map(|n| n.name.clone())
                    .unwrap_or_else(|| format!("Net {}", seg.net));
                return Some((seg.net, net_name, layer_name, layer_id));
            }
        }

        None
    }

    pub fn generation(&self) -> u64 {
        self.generation
    }

    pub fn can_undo(&self) -> bool {
        !self.history.is_empty()
    }

    pub fn can_redo(&self) -> bool {
        !self.redo_stack.is_empty()
    }

    /// Execute a PCB command and push its inverse to the undo stack.
    pub fn execute(&mut self, command: PcbCommand) -> Result<(), EngineError> {
        let name = command.display_name();
        let inverse = self.apply_command(command)?;
        if let Some(inv) = inverse {
            self.history.push(PcbHistoryEntry {
                inverse_command: inv,
                command_name: name,
            });
            self.redo_stack.clear();
        }
        self.generation = self.generation.wrapping_add(1);
        Ok(())
    }

    /// Undo the last PCB layout transaction.
    pub fn undo(&mut self) -> Result<bool, EngineError> {
        let Some(entry) = self.history.pop() else {
            return Ok(false);
        };

        let inverse_for_redo = self.apply_command(entry.inverse_command)?;
        if let Some(redo_cmd) = inverse_for_redo {
            self.redo_stack.push(PcbHistoryEntry {
                inverse_command: redo_cmd,
                // Carry the original name so the Undo List shows the
                // same step label on both stacks.
                command_name: entry.command_name,
            });
        }
        self.generation = self.generation.wrapping_add(1);
        Ok(true)
    }

    /// Redo the last undone PCB layout transaction.
    pub fn redo(&mut self) -> Result<bool, EngineError> {
        let Some(entry) = self.redo_stack.pop() else {
            return Ok(false);
        };

        let inverse_for_undo = self.apply_command(entry.inverse_command)?;
        if let Some(undo_cmd) = inverse_for_undo {
            self.history.push(PcbHistoryEntry {
                inverse_command: undo_cmd,
                command_name: entry.command_name,
            });
        }
        self.generation = self.generation.wrapping_add(1);
        Ok(true)
    }

    /// S3 — named undo-step labels, oldest first. The Undo List panel
    /// reverses this for AD's newest-first display.
    pub fn history_names(&self) -> Vec<&'static str> {
        self.history.iter().map(|e| e.command_name).collect()
    }

    /// S3 — redo-stack labels, oldest first.
    pub fn redo_names(&self) -> Vec<&'static str> {
        self.redo_stack.iter().map(|e| e.command_name).collect()
    }

    /// S3 — AD Undo-List "undo to here": pop entries until the history
    /// holds exactly `keep` steps (everything after the clicked step is
    /// undone). Returns the number of undo transactions applied.
    pub fn undo_to_step(&mut self, keep: usize) -> usize {
        let mut applied = 0;
        while self.history.len() > keep {
            match self.undo() {
                Ok(true) => applied += 1,
                _ => break,
            }
        }
        applied
    }

    /// Internal command applier, returns the inverse command for undo/redo.
    fn apply_command(&mut self, command: PcbCommand) -> Result<Option<PcbCommand>, EngineError> {
        match command {
            PcbCommand::ReplaceBoard { board } => {
                let old_board = std::mem::replace(&mut self.board, *board);
                Ok(Some(PcbCommand::ReplaceBoard {
                    board: Box::new(old_board),
                }))
            }
            PcbCommand::PlaceFootprint { footprint } => {
                let uuid = footprint.uuid;
                self.board.footprints.push(footprint);
                Ok(Some(PcbCommand::DeleteFootprint { uuid }))
            }
            PcbCommand::MoveFootprint { uuid, dx, dy } => {
                if let Some(fp) = self.board.footprints.iter_mut().find(|f| f.uuid == uuid) {
                    fp.position.x += dx;
                    fp.position.y += dy;
                    for pad in &mut fp.pads {
                        pad.position.x += dx;
                        pad.position.y += dy;
                    }
                    Ok(Some(PcbCommand::MoveFootprint {
                        uuid,
                        dx: -dx,
                        dy: -dy,
                    }))
                } else {
                    Ok(None)
                }
            }
            PcbCommand::RotateFootprint { uuid, delta_deg } => {
                if let Some(fp) = self.board.footprints.iter_mut().find(|f| f.uuid == uuid) {
                    fp.rotation = (fp.rotation + delta_deg).rem_euclid(360.0);
                    Ok(Some(PcbCommand::RotateFootprint {
                        uuid,
                        delta_deg: -delta_deg,
                    }))
                } else {
                    Ok(None)
                }
            }
            PcbCommand::DeleteFootprint { uuid } => {
                if let Some(idx) = self.board.footprints.iter().position(|f| f.uuid == uuid) {
                    let old_fp = self.board.footprints.remove(idx);
                    Ok(Some(PcbCommand::PlaceFootprint { footprint: old_fp }))
                } else {
                    Ok(None)
                }
            }
            PcbCommand::AddSegment { segment } => {
                let uuid = segment.uuid;
                self.board.segments.push(segment);
                Ok(Some(PcbCommand::DeleteSegment { uuid }))
            }
            PcbCommand::MoveSegment {
                uuid,
                new_start,
                new_end,
            } => {
                if let Some(seg) = self.board.segments.iter_mut().find(|s| s.uuid == uuid) {
                    let old_start = seg.start;
                    let old_end = seg.end;
                    seg.start = new_start;
                    seg.end = new_end;
                    Ok(Some(PcbCommand::MoveSegment {
                        uuid,
                        new_start: old_start,
                        new_end: old_end,
                    }))
                } else {
                    Ok(None)
                }
            }
            PcbCommand::DeleteSegment { uuid } => {
                if let Some(idx) = self.board.segments.iter().position(|s| s.uuid == uuid) {
                    let old_seg = self.board.segments.remove(idx);
                    Ok(Some(PcbCommand::AddSegment { segment: old_seg }))
                } else {
                    Ok(None)
                }
            }
            PcbCommand::AddVia { via } => {
                let uuid = via.uuid;
                self.board.vias.push(via);
                Ok(Some(PcbCommand::DeleteVia { uuid }))
            }
            PcbCommand::CommitRoute { segments, vias } => {
                let segment_uuids = segments.iter().map(|s| s.uuid).collect();
                let via_uuids = vias.iter().map(|v| v.uuid).collect();
                self.board.segments.extend(segments);
                self.board.vias.extend(vias);
                Ok(Some(PcbCommand::UncommitRoute {
                    segment_uuids,
                    via_uuids,
                }))
            }
            PcbCommand::UncommitRoute {
                segment_uuids,
                via_uuids,
            } => {
                let mut removed_segs = Vec::new();
                let mut i = 0;
                while i < self.board.segments.len() {
                    if segment_uuids.contains(&self.board.segments[i].uuid) {
                        removed_segs.push(self.board.segments.remove(i));
                    } else {
                        i += 1;
                    }
                }
                let mut removed_vias = Vec::new();
                let mut j = 0;
                while j < self.board.vias.len() {
                    if via_uuids.contains(&self.board.vias[j].uuid) {
                        removed_vias.push(self.board.vias.remove(j));
                    } else {
                        j += 1;
                    }
                }
                Ok(Some(PcbCommand::CommitRoute {
                    segments: removed_segs,
                    vias: removed_vias,
                }))
            }
            PcbCommand::MoveVia { uuid, new_position } => {
                if let Some(via) = self.board.vias.iter_mut().find(|v| v.uuid == uuid) {
                    let old_pos = via.position;
                    via.position = new_position;
                    Ok(Some(PcbCommand::MoveVia {
                        uuid,
                        new_position: old_pos,
                    }))
                } else {
                    Ok(None)
                }
            }
            PcbCommand::DeleteVia { uuid } => {
                if let Some(idx) = self.board.vias.iter().position(|v| v.uuid == uuid) {
                    let old_via = self.board.vias.remove(idx);
                    Ok(Some(PcbCommand::AddVia { via: old_via }))
                } else {
                    Ok(None)
                }
            }
            PcbCommand::AddZone { zone } => {
                let uuid = zone.uuid;
                self.board.zones.push(zone);
                Ok(Some(PcbCommand::DeleteZone { uuid }))
            }
            PcbCommand::DeleteZone { uuid } => {
                if let Some(idx) = self.board.zones.iter().position(|z| z.uuid == uuid) {
                    let old_zone = self.board.zones.remove(idx);
                    Ok(Some(PcbCommand::AddZone { zone: old_zone }))
                } else {
                    Ok(None)
                }
            }
            PcbCommand::MoveSelection { items, dx, dy } => {
                for item in &items {
                    match item.kind {
                        SelectedPcbKind::Footprint => {
                            if let Some(fp) = self
                                .board
                                .footprints
                                .iter_mut()
                                .find(|f| f.uuid == item.uuid)
                            {
                                fp.position.x += dx;
                                fp.position.y += dy;
                            }
                        }
                        SelectedPcbKind::Segment => {
                            if let Some(seg) =
                                self.board.segments.iter_mut().find(|s| s.uuid == item.uuid)
                            {
                                seg.start.x += dx;
                                seg.start.y += dy;
                                seg.end.x += dx;
                                seg.end.y += dy;
                            }
                        }
                        SelectedPcbKind::Via => {
                            if let Some(via) =
                                self.board.vias.iter_mut().find(|v| v.uuid == item.uuid)
                            {
                                via.position.x += dx;
                                via.position.y += dy;
                            }
                        }
                        SelectedPcbKind::Zone => {
                            if let Some(zone) =
                                self.board.zones.iter_mut().find(|z| z.uuid == item.uuid)
                            {
                                for pt in &mut zone.outline {
                                    pt.x += dx;
                                    pt.y += dy;
                                }
                            }
                        }
                        _ => {}
                    }
                }
                Ok(Some(PcbCommand::MoveSelection {
                    items,
                    dx: -dx,
                    dy: -dy,
                }))
            }
        }
    }
}

fn point_to_segment_dist_sq(px: f64, py: f64, ax: f64, ay: f64, bx: f64, by: f64) -> f64 {
    let dx = bx - ax;
    let dy = by - ay;
    let len_sq = dx * dx + dy * dy;
    if len_sq <= 1e-9 {
        return (px - ax) * (px - ax) + (py - ay) * (py - ay);
    }
    let t = (((px - ax) * dx + (py - ay) * dy) / len_sq).clamp(0.0, 1.0);
    let proj_x = ax + t * dx;
    let proj_y = ay + t * dy;
    (px - proj_x) * (px - proj_x) + (py - proj_y) * (py - proj_y)
}

fn point_in_polygon(px: f64, py: f64, poly: &[Point]) -> bool {
    if poly.len() < 3 {
        return false;
    }
    let mut inside = false;
    let mut j = poly.len() - 1;
    for i in 0..poly.len() {
        let (xi, yi) = (poly[i].x, poly[i].y);
        let (xj, yj) = (poly[j].x, poly[j].y);
        let intersect =
            ((yi > py) != (yj > py)) && (px < (xj - xi) * (py - yi) / (yj - yi + 1e-12) + xi);
        if intersect {
            inside = !inside;
        }
        j = i;
    }
    inside
}
