use iced::Task;

use super::super::*;
use crate::active_bar::SelectionFilter;

/// Return `true` iff the currently active filter set allows selecting the
/// given hit. When no filters are active (empty set), selection is blocked
/// entirely — that matches the Altium "unselect all categories" behaviour.
pub(crate) fn passes_filter(
    item: &oxide_types::schematic::SelectedItem,
    snapshot: &crate::schematic_runtime::SchematicRenderSnapshot,
    filters: &std::collections::HashSet<SelectionFilter>,
) -> bool {
    use oxide_types::schematic::SelectedKind;
    let required = match item.kind {
        SelectedKind::Symbol => {
            let is_power = snapshot
                .symbols
                .iter()
                .find(|s| s.uuid == item.uuid)
                .map(|s| s.is_power)
                .unwrap_or(false);
            if is_power {
                SelectionFilter::PowerPorts
            } else {
                SelectionFilter::Components
            }
        }
        SelectedKind::Wire => SelectionFilter::Wires,
        SelectedKind::Bus | SelectedKind::BusEntry => SelectionFilter::Buses,
        SelectedKind::ChildSheet | SelectedKind::SheetPin => SelectionFilter::SheetSymbols,
        SelectedKind::Label => SelectionFilter::NetLabels,
        SelectedKind::TextNote => SelectionFilter::Texts,
        SelectedKind::SymbolRefField | SelectedKind::SymbolValField => SelectionFilter::Parameters,
        SelectedKind::Drawing => SelectionFilter::DrawingObjects,
        SelectedKind::Junction | SelectedKind::NoConnect => SelectionFilter::Other,
    };
    filters.contains(&required)
}

fn all_selectable_items(
    snapshot: &crate::schematic_runtime::SchematicRenderSnapshot,
) -> Vec<oxide_types::schematic::SelectedItem> {
    use oxide_types::schematic::{SelectedItem, SelectedKind};

    let mut items = Vec::new();
    for symbol in &snapshot.symbols {
        items.push(SelectedItem::new(symbol.uuid, SelectedKind::Symbol));
    }
    for wire in &snapshot.wires {
        items.push(SelectedItem::new(wire.uuid, SelectedKind::Wire));
    }
    for bus in &snapshot.buses {
        items.push(SelectedItem::new(bus.uuid, SelectedKind::Bus));
    }
    for label in &snapshot.labels {
        items.push(SelectedItem::new(label.uuid, SelectedKind::Label));
    }
    for junction in &snapshot.junctions {
        items.push(SelectedItem::new(junction.uuid, SelectedKind::Junction));
    }
    for no_connect in &snapshot.no_connects {
        items.push(SelectedItem::new(no_connect.uuid, SelectedKind::NoConnect));
    }
    for text_note in &snapshot.text_notes {
        items.push(SelectedItem::new(text_note.uuid, SelectedKind::TextNote));
    }
    for child_sheet in &snapshot.child_sheets {
        items.push(SelectedItem::new(
            child_sheet.uuid,
            SelectedKind::ChildSheet,
        ));
        for sheet_pin in &child_sheet.pins {
            items.push(SelectedItem::new(sheet_pin.uuid, SelectedKind::SheetPin));
        }
    }
    for bus_entry in &snapshot.bus_entries {
        items.push(SelectedItem::new(bus_entry.uuid, SelectedKind::BusEntry));
    }
    for drawing in &snapshot.drawings {
        let uuid = match drawing {
            oxide_types::schematic::SchDrawing::Line { uuid, .. }
            | oxide_types::schematic::SchDrawing::Rect { uuid, .. }
            | oxide_types::schematic::SchDrawing::Circle { uuid, .. }
            | oxide_types::schematic::SchDrawing::Arc { uuid, .. }
            | oxide_types::schematic::SchDrawing::Polyline { uuid, .. } => *uuid,
        };
        items.push(SelectedItem::new(uuid, SelectedKind::Drawing));
    }

    items
}

fn valid_selection_items(
    snapshot: &crate::schematic_runtime::SchematicRenderSnapshot,
    items: &[oxide_types::schematic::SelectedItem],
) -> Vec<oxide_types::schematic::SelectedItem> {
    use oxide_types::schematic::SelectedKind;

    let valid_items: std::collections::HashSet<_> = all_selectable_items(snapshot)
        .into_iter()
        .flat_map(|item| match item.kind {
            SelectedKind::Symbol => vec![
                item,
                oxide_types::schematic::SelectedItem::new(item.uuid, SelectedKind::SymbolRefField),
                oxide_types::schematic::SelectedItem::new(item.uuid, SelectedKind::SymbolValField),
            ],
            _ => vec![item],
        })
        .collect();

    items
        .iter()
        .copied()
        .filter(|item| valid_items.contains(item))
        .collect()
}

impl Oxide {
    pub(crate) fn handle_selection_request(
        &mut self,
        request: selection_request::SelectionRequest,
    ) -> Task<Message> {
        match request {
            selection_request::SelectionRequest::SelectAll => {
                if let Some(snapshot) = self.active_render_snapshot() {
                    self.interaction_state.active_canvas_mut().selected =
                        all_selectable_items(snapshot);
                    self.interaction_state
                        .active_canvas_mut()
                        .clear_overlay_cache();
                    self.update_selection_info();
                    self.mirror_cross_selection_from_schematic();
                }
            }
            selection_request::SelectionRequest::StoreSlot { slot } => {
                let selected = self.interaction_state.canvas.selected.clone();
                if let Some(selection_slot) = self.interaction_state.selection_slots.get_mut(slot) {
                    *selection_slot = selected;
                }
            }
            selection_request::SelectionRequest::RecallSlot { slot } => {
                if let Some(snapshot) = self.active_render_snapshot() {
                    let recalled = self
                        .interaction_state
                        .selection_slots
                        .get(slot)
                        .map(|items| valid_selection_items(snapshot, items))
                        .unwrap_or_default();
                    self.interaction_state.active_canvas_mut().selected = recalled;
                    self.interaction_state
                        .active_canvas_mut()
                        .clear_overlay_cache();
                    self.update_selection_info();
                    self.mirror_cross_selection_from_schematic();
                }
            }
            selection_request::SelectionRequest::HitAt { world_x, world_y } => {
                if let Some(snapshot) = self.active_render_snapshot() {
                    let hit =
                        crate::schematic_runtime::hit_test::hit_test(snapshot, world_x, world_y);
                    let filters = &self.interaction_state.selection_filters;
                    let hit = hit.filter(|h| passes_filter(h, snapshot, filters));
                    self.interaction_state.active_canvas_mut().selected = hit.into_iter().collect();
                    self.interaction_state
                        .active_canvas_mut()
                        .clear_overlay_cache();
                    self.update_selection_info();
                    self.mirror_cross_selection_from_schematic();
                }
            }
            selection_request::SelectionRequest::BoxSelect { x1, y1, x2, y2 } => {
                if let Some(snapshot) = self.active_render_snapshot() {
                    let rect = oxide_types::schematic::Aabb::new(x1, y1, x2, y2);
                    let filters = self.interaction_state.selection_filters.clone();
                    let mode = self.ui_state.selection_mode;
                    self.interaction_state.active_canvas_mut().selected =
                        crate::schematic_runtime::hit_test::hit_test_rect_mode(
                            snapshot, &rect, mode,
                        )
                        .into_iter()
                        .filter(|h| passes_filter(h, snapshot, &filters))
                        .collect();
                    self.interaction_state
                        .active_canvas_mut()
                        .clear_overlay_cache();
                    self.update_selection_info();
                    self.mirror_cross_selection_from_schematic();
                }
            }
            selection_request::SelectionRequest::SelectConnected { world_x, world_y } => {
                if let Some(snapshot) = self.active_render_snapshot() {
                    let hit =
                        crate::schematic_runtime::hit_test::hit_test(snapshot, world_x, world_y);
                    if let Some(item) = hit {
                        self.interaction_state.active_canvas_mut().selected =
                            expand_to_net(snapshot, &item);
                        self.interaction_state
                            .active_canvas_mut()
                            .clear_overlay_cache();
                        self.update_selection_info();
                        self.mirror_cross_selection_from_schematic();
                    }
                }
            }
            selection_request::SelectionRequest::ArmDrag => {
                // Placeholder — full immediate-drag requires shared state
                // across CanvasSlot and CanvasState (which are updated
                // in different phases). Deferred; for now the user can still
                // drag by clicking a selected item in the standard way.
                crate::diagnostics::log_info(
                    "Active Bar 'Drag' is deferred — click a selected item to drag",
                );
            }
            selection_request::SelectionRequest::FindSimilar => {
                // Phase 6.1 — Altium's Shift+F opens the Find Similar
                // Objects dialog seeded from the clicked pivot object
                // (every property facet checked = Altium's defaults).
                // The J4 direct-apply behaviour moved behind the
                // dialog's OK button. The pivot is the first selected
                // object: the PCB engine's selection when a PCB editor
                // is active, else the schematic canvas selection.
                let pivot_uuid = self
                    .active_pcb_engine()
                    .and_then(|e| e.selected_items().first().map(|i| i.uuid))
                    .or_else(|| {
                        self.interaction_state
                            .active_canvas()
                            .selected
                            .first()
                            .map(|s| s.uuid)
                    });
                let Some(pivot_uuid) = pivot_uuid else {
                    crate::diagnostics::log_info("Find Similar Objects: select an object first");
                    return Task::none();
                };
                let (pivot_kind, pivot_summary) = self.find_similar_pivot_info(pivot_uuid);
                self.ui_state.find_similar = Some(crate::app::contracts::FindSimilarDialog {
                    pivot_uuid,
                    pivot_kind,
                    pivot_summary,
                    // Altium's dialog defaults: Object Kind = Same,
                    // every other facet checked.
                    match_kind: true,
                    match_value: true,
                    match_footprint: true,
                    match_text: true,
                    select_matching: true,
                    zoom_matching: false,
                });
            }
            selection_request::SelectionRequest::CycleSelectionMemory => {
                let non_empty: Vec<usize> = (0..self.interaction_state.selection_slots.len())
                    .filter(|slot| {
                        self.interaction_state
                            .selection_slots
                            .get(*slot)
                            .is_some_and(|items| !items.is_empty())
                    })
                    .collect();
                if non_empty.is_empty() {
                    // Nothing stored yet: seed slot 1 with the current
                    // selection so the next invocation recalls it.
                    let selected = self.interaction_state.active_canvas().selected.clone();
                    if let Some(slot) = self.interaction_state.selection_slots.first_mut() {
                        *slot = selected;
                    }
                    self.interaction_state.selection_memory_cursor = 0;
                    crate::diagnostics::log_info(
                        "Selection memory: stored current selection in slot 1",
                    );
                } else {
                    let next = non_empty
                        .iter()
                        .copied()
                        .find(|slot| *slot > self.interaction_state.selection_memory_cursor)
                        .unwrap_or(non_empty[0]);
                    self.interaction_state.selection_memory_cursor = next;
                    return self.handle_selection_request(
                        selection_request::SelectionRequest::RecallSlot { slot: next },
                    );
                }
            }
            selection_request::SelectionRequest::SelectOverlapped => {
                // Altium `PCB:SelectNext » Select overlapped`
                // (Shift+Tab). Cycle the primary selection through
                // the stack of items under the LAST CLICK's world
                // position — the footprint editor's
                // `last_click_world_mm` contract. No anchor, or an
                // empty stack, is a silent no-op.
                let Some((wx, wy)) =
                    self.interaction_state.pcb_canvas.last_click_world.get()
                else {
                    return Task::none();
                };
                let Some(engine) = self.active_pcb_engine_mut() else {
                    return Task::none();
                };
                let stack = engine.hit_test_all(wx, wy);
                if stack.is_empty() {
                    return Task::none();
                }
                let current = engine.selected_items().first().map(|i| i.uuid);
                let next = match current.and_then(|u| stack.iter().position(|i| i.uuid == u)) {
                    Some(pos) => stack[(pos + 1) % stack.len()].clone(),
                    // Nothing selected (or the selection is outside
                    // the stack): start at the topmost item.
                    None => stack[0].clone(),
                };
                engine.set_selection(vec![next]);
                self.interaction_state.pcb_canvas.clear_content_cache();
                self.mirror_cross_selection_from_pcb();
            }
            selection_request::SelectionRequest::HighlightNetUnderCursor => {
                self.apply_net_highlight(false);
            }
            selection_request::SelectionRequest::HighlightRelatedNetObjects => {
                self.apply_net_highlight(true);
            }
            selection_request::SelectionRequest::ClearNetHighlight => {
                if self.ui_state.net_highlight.is_empty() {
                    crate::diagnostics::log_info("Net highlight: nothing to clear");
                } else {
                    let count = self.ui_state.net_highlight.len();
                    self.ui_state.net_highlight.clear();
                    self.interaction_state
                        .active_canvas_mut()
                        .clear_content_cache();
                    crate::diagnostics::log_info(format!(
                        "Net highlight: cleared {count} highlighted item(s)"
                    ));
                }
            }
            selection_request::SelectionRequest::NextHighlightedNetItem => {
                self.cycle_highlighted_net_item(true);
            }
            selection_request::SelectionRequest::PreviousHighlightedNetItem => {
                self.cycle_highlighted_net_item(false);
            }
            selection_request::SelectionRequest::ToggleCrossSelectMode => {
                self.ui_state.cross_select_mode = !self.ui_state.cross_select_mode;
                if self.ui_state.cross_select_mode {
                    crate::diagnostics::log_info(
                        "Cross Select Mode: enabled — schematic and PCB selections mirror",
                    );
                    let active_is_pcb = matches!(
                        self.document_state
                            .tabs
                            .get(self.document_state.active_tab)
                            .map(|t| &t.kind),
                        Some(crate::app::TabKind::Pcb)
                    );
                    if active_is_pcb {
                        self.mirror_cross_selection_from_pcb();
                    } else {
                        self.mirror_cross_selection_from_schematic();
                    }
                } else {
                    crate::diagnostics::log_info("Cross Select Mode: disabled");
                }
            }
        }

        Task::none()
    }

    /// J5 net highlight. Seeds from the selected wire when there is one,
    /// otherwise from the wire under the schematic cursor (strict
    /// on-segment test, < 0.05 mm, like the Active-Bar net-colour
    /// flood). Membership comes from `oxide_net::flood_net_elements` —
    /// the same merged connectivity the netlist and ERC read — so the
    /// highlight follows the real net including same-name labels.
    fn apply_net_highlight(&mut self, select_items: bool) {
        let selected_wire = self
            .interaction_state
            .active_canvas()
            .selected
            .iter()
            .find(|item| item.kind == oxide_types::schematic::SelectedKind::Wire)
            .map(|item| item.uuid);

        let flooded = {
            let Some(snapshot) = self.active_render_snapshot() else {
                crate::diagnostics::log_info("Net highlight: no schematic document is active");
                return;
            };
            let seed = selected_wire.or_else(|| {
                let (x, y) = (self.ui_state.cursor_x, self.ui_state.cursor_y);
                snapshot.wires.iter().find_map(|w| {
                    point_on_segment(x, y, w.start.x, w.start.y, w.end.x, w.end.y).then_some(w.uuid)
                })
            });
            let Some(seed_uuid) = seed else {
                crate::diagnostics::log_info(
                    "Net highlight: select a wire or place the cursor on one",
                );
                return;
            };
            match oxide_net::flood_net_elements(snapshot, seed_uuid) {
                Some(f) => f,
                None => {
                    crate::diagnostics::log_info(
                        "Net highlight: the seed wire is no longer on the active sheet",
                    );
                    return;
                }
            }
        };

        let wire_count = flooded.wires.len();
        let junction_count = flooded.junctions.len();
        let mut highlight: std::collections::HashSet<uuid::Uuid> =
            flooded.wires.iter().copied().collect();
        highlight.extend(flooded.junctions.iter().copied());
        self.ui_state.net_highlight = highlight;

        if select_items {
            use oxide_types::schematic::{SelectedItem, SelectedKind};
            let mut items: Vec<SelectedItem> = flooded
                .wires
                .into_iter()
                .map(|uuid| SelectedItem::new(uuid, SelectedKind::Wire))
                .collect();
            items.extend(
                flooded
                    .junctions
                    .into_iter()
                    .map(|uuid| SelectedItem::new(uuid, SelectedKind::Junction)),
            );
            self.interaction_state.active_canvas_mut().selected = items;
            self.interaction_state
                .active_canvas_mut()
                .clear_overlay_cache();
            self.interaction_state
                .active_canvas_mut()
                .clear_content_cache();
            self.update_selection_info();
            self.mirror_cross_selection_from_schematic();
        } else {
            // The renderer content is a cached `canvas::Cache`; without
            // invalidating it the previous highlight colours stay on screen.
            self.interaction_state
                .active_canvas_mut()
                .clear_content_cache();
        }

        crate::diagnostics::log_info(format!(
            "Net highlight: {wire_count} wire(s) + {junction_count} junction(s) highlighted"
        ));
    }

    /// J5 `next/previous_highlighted_net_item`: step through the wires and
    /// junctions on the highlighted net in sheet order, wrapping at the
    /// ends. Honest scope: only the wires + junctions stored in
    /// `net_highlight` are visited (symbols/pins are not part of the
    /// temporary highlight set).
    fn cycle_highlighted_net_item(&mut self, forward: bool) {
        if self.ui_state.net_highlight.is_empty() {
            crate::diagnostics::log_info("Net highlight: no highlighted net to cycle");
            return;
        }

        let ordered: Vec<oxide_types::schematic::SelectedItem> = {
            let Some(snapshot) = self.active_render_snapshot() else {
                crate::diagnostics::log_info("Net highlight: no schematic document is active");
                return;
            };
            use oxide_types::schematic::{SelectedItem, SelectedKind};
            let mut items: Vec<SelectedItem> = snapshot
                .wires
                .iter()
                .filter(|w| self.ui_state.net_highlight.contains(&w.uuid))
                .map(|w| SelectedItem::new(w.uuid, SelectedKind::Wire))
                .collect();
            items.extend(
                snapshot
                    .junctions
                    .iter()
                    .filter(|j| self.ui_state.net_highlight.contains(&j.uuid))
                    .map(|j| SelectedItem::new(j.uuid, SelectedKind::Junction)),
            );
            items
        };

        if ordered.is_empty() {
            crate::diagnostics::log_info(
                "Net highlight: the highlighted items are no longer on the active sheet",
            );
            return;
        }

        let current = self
            .interaction_state
            .active_canvas()
            .selected
            .first()
            .map(|item| item.uuid);
        let current_idx = current.and_then(|uuid| ordered.iter().position(|i| i.uuid == uuid));
        let len = ordered.len();
        let next_idx = match (current_idx, forward) {
            (Some(i), true) => (i + 1) % len,
            (Some(i), false) => (i + len - 1) % len,
            (None, true) => 0,
            (None, false) => len - 1,
        };
        let item = ordered[next_idx];
        self.interaction_state.active_canvas_mut().selected = vec![item];
        self.interaction_state
            .active_canvas_mut()
            .clear_overlay_cache();
        self.update_selection_info();
        crate::diagnostics::log_info(format!(
            "Net highlight: selected item {}/{} on the highlighted net",
            next_idx + 1,
            len
        ));
    }

    /// J5 Cross Select Mode (schematic → PCB): mirror the selected symbols'
    /// reference designators into every open PCB engine's selection, by
    /// matching `footprint.reference`. Does nothing unless the mode is on.
    pub(crate) fn mirror_cross_selection_from_schematic(&mut self) {
        if !self.ui_state.cross_select_mode {
            return;
        }
        let refs: Vec<String> = {
            let Some(snapshot) = self.active_render_snapshot() else {
                return;
            };
            let selected: Vec<uuid::Uuid> = self
                .interaction_state
                .active_canvas()
                .selected
                .iter()
                .filter(|item| item.kind == oxide_types::schematic::SelectedKind::Symbol)
                .map(|item| item.uuid)
                .collect();
            if selected.is_empty() {
                Vec::new()
            } else {
                snapshot
                    .symbols
                    .iter()
                    .filter(|s| selected.contains(&s.uuid))
                    .map(|s| s.reference.clone())
                    .collect()
            }
        };

        let mut changed = false;
        for engine in self.document_state.pcb_engines.values_mut() {
            let selected_items: Vec<oxide_engine::pcb::SelectedPcbItem> = engine
                .board()
                .footprints
                .iter()
                .filter(|f| refs.iter().any(|r| r.eq_ignore_ascii_case(&f.reference)))
                .map(|f| oxide_engine::pcb::SelectedPcbItem {
                    uuid: f.uuid,
                    kind: oxide_engine::pcb::SelectedPcbKind::Footprint,
                    name: Some(f.reference.clone()),
                })
                .collect();
            let same = engine.selected_items().len() == selected_items.len()
                && engine
                    .selected_items()
                    .iter()
                    .zip(selected_items.iter())
                    .all(|(a, b)| a.uuid == b.uuid);
            if !same {
                engine.set_selection(selected_items);
                changed = true;
            }
        }
        if changed {
            self.interaction_state.pcb_canvas.clear_content_cache();
        }
    }

    /// Phase 6.1 — the pivot's kind label + summary for the Find
    /// Similar Objects dialog's header rows. The PCB engine's
    /// selection is authoritative when a PCB editor is active (its
    /// kinds include Pad/Track/Via/Zone); otherwise the schematic
    /// canvas selection. Falls back to a generic "Object" label when
    /// the uuid matches nothing (the pivot was deleted while the
    /// dialog was open).
    pub(crate) fn find_similar_pivot_info(&self, uuid: uuid::Uuid) -> (String, String) {
        if let Some(engine) = self.active_pcb_engine()
            && let Some(item) = engine.selected_items().iter().find(|i| i.uuid == uuid)
        {
            let kind = match item.kind {
                oxide_engine::SelectedPcbKind::Footprint => "Footprint",
                oxide_engine::SelectedPcbKind::Pad => "Pad",
                oxide_engine::SelectedPcbKind::Segment => "Track",
                oxide_engine::SelectedPcbKind::Via => "Via",
                oxide_engine::SelectedPcbKind::Zone => "Polygon Pour",
                oxide_engine::SelectedPcbKind::Graphic => "Graphic",
            };
            let summary = item.name.clone().unwrap_or_default();
            return (kind.to_string(), summary);
        }
        if let Some(snapshot) = self.active_render_snapshot() {
            if let Some(sym) = snapshot.symbols.iter().find(|s| s.uuid == uuid) {
                let summary = [sym.reference.as_str(), sym.value.as_str()]
                    .iter()
                    .filter(|s| !s.is_empty())
                    .map(|s| s.to_string())
                    .collect::<Vec<_>>()
                    .join(" — ");
                return ("Symbol".to_string(), summary);
            }
            if snapshot.wires.iter().any(|w| w.uuid == uuid) {
                return ("Wire".to_string(), String::new());
            }
        }
        ("Object".to_string(), String::new())
    }

    /// J5 Cross Select Mode (PCB → schematic): mirror the selected PCB
    /// footprints' reference designators into the schematic selection.
    pub(crate) fn mirror_cross_selection_from_pcb(&mut self) {
        if !self.ui_state.cross_select_mode {
            return;
        }
        let refs: Vec<String> = match self.active_pcb_engine() {
            Some(engine) => {
                let selected_uuids: Vec<uuid::Uuid> = engine
                    .selected_items()
                    .iter()
                    .map(|item| item.uuid)
                    .collect();
                if selected_uuids.is_empty() {
                    Vec::new()
                } else {
                    engine
                        .board()
                        .footprints
                        .iter()
                        .filter(|f| selected_uuids.contains(&f.uuid))
                        .map(|f| f.reference.clone())
                        .collect()
                }
            }
            None => return,
        };

        // Schematic engines stay resident while a PCB tab is active (the
        // canvas render cache is cleared then), so mirror by scanning the
        // engine documents rather than the active render snapshot.
        let mut matched: Vec<(String, oxide_types::schematic::SelectedItem)> = Vec::new();
        for engine in self.document_state.engines.values() {
            for symbol in &engine.document().symbols {
                if refs
                    .iter()
                    .any(|r| r.eq_ignore_ascii_case(&symbol.reference))
                {
                    matched.push((
                        symbol.reference.clone(),
                        oxide_types::schematic::SelectedItem::new(
                            symbol.uuid,
                            oxide_types::schematic::SelectedKind::Symbol,
                        ),
                    ));
                }
            }
        }
        matched.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.uuid.cmp(&b.1.uuid)));
        let mirrored: Vec<oxide_types::schematic::SelectedItem> =
            matched.into_iter().map(|(_, item)| item).collect();

        if self.interaction_state.canvas.selected != mirrored {
            self.interaction_state.active_canvas_mut().selected = mirrored;
            self.interaction_state
                .active_canvas_mut()
                .clear_overlay_cache();
            self.update_selection_info();
        }
    }

    /// J3 QuickNav — select the object a QuickNav instance row names.
    ///
    /// A schematic class key selects on the canvas (`SelectedItem` with
    /// the mapped [`SelectedKind`](oxide_types::schematic::SelectedKind));
    /// a PCB class key selects on the PCB engine (`SelectedPcbItem`).
    /// Footprint selections also carry the reference as `name` so the
    /// Variant Manager's selection-driven DNP toggle keeps working.
    /// Camera focus is not auto-driven (honest scope: the canvas centres
    /// on demand, like every other selection path).
    pub(crate) fn handle_quicknav_select(&mut self, class_key: &str, uuid: uuid::Uuid) {
        use oxide_types::schematic::SelectedItem;

        if let Some(kind) = crate::panels::quicknav::schematic_selected_kind(class_key)
            && self.has_active_schematic()
        {
            self.interaction_state.active_canvas_mut().selected =
                vec![SelectedItem::new(uuid, kind)];
            self.interaction_state
                .active_canvas_mut()
                .clear_overlay_cache();
            self.update_selection_info();
            self.mirror_cross_selection_from_schematic();
            self.center_camera_on_selected();
            return;
        }

        if let Some(kind) = crate::panels::quicknav::pcb_selected_kind(class_key)
            && let Some(engine) = self.active_pcb_engine_mut()
        {
            // Footprints carry their reference as `name` so the
            // Variant Manager's `VariantToggleDnpSelected` (which
            // reads `item.name`) works on QuickNav-selected pads.
            let name = if kind == oxide_engine::pcb::SelectedPcbKind::Footprint {
                engine
                    .board()
                    .footprints
                    .iter()
                    .find(|f| f.uuid == uuid)
                    .map(|f| f.reference.clone())
            } else {
                None
            };
            engine.set_selection(vec![oxide_engine::pcb::SelectedPcbItem {
                uuid,
                kind,
                name,
            }]);
            self.interaction_state.pcb_canvas.clear_content_cache();
            self.mirror_cross_selection_from_pcb();
            self.center_camera_on_selected();
            return;
        }

        crate::diagnostics::log_info(format!(
            "QuickNav: no active document to select '{class_key}' {} in",
            uuid
        ));
    }

    /// Phase 6.4 — centre the active canvas camera on the first
    /// selected object (Altium's Navigator/QuickNav jumps to the
    /// object it selects). Layer-less geometry falls through: an
    /// unknown uuid simply does not move the camera.
    pub(crate) fn center_camera_on_selected(&mut self) {
        if let Some(engine) = self.active_pcb_engine() {
            let Some(item) = engine.selected_items().first().cloned() else {
                return;
            };
            if let Some(board) = self.active_pcb() {
                use oxide_engine::pcb::SelectedPcbKind;
                let pos: Option<(f64, f64)> = match item.kind {
                    SelectedPcbKind::Footprint => board
                        .footprints
                        .iter()
                        .find(|f| f.uuid == item.uuid)
                        .map(|f| (f.position.x, f.position.y)),
                    SelectedPcbKind::Pad => board.footprints.iter().find_map(|f| {
                        f.pads.iter().find(|p| p.uuid == item.uuid).map(|pad| {
                            let a = f.rotation.to_radians();
                            (
                                f.position.x + pad.position.x * a.cos() - pad.position.y * a.sin(),
                                f.position.y + pad.position.x * a.sin() + pad.position.y * a.cos(),
                            )
                        })
                    }),
                    SelectedPcbKind::Via => board
                        .vias
                        .iter()
                        .find(|v| v.uuid == item.uuid)
                        .map(|v| (v.position.x, v.position.y)),
                    _ => None,
                };
                if let Some((x, y)) = pos {
                    self.interaction_state
                        .pcb_canvas
                        .center_on_world(x as f32, y as f32);
                    self.interaction_state.pcb_canvas.clear_bg_cache();
                    self.interaction_state.pcb_canvas.clear_content_cache();
                }
            }
            return;
        }
        if let Some(sheet) = self.active_render_snapshot() {
            let Some(sel) = self
                .interaction_state
                .active_canvas()
                .selected
                .first()
                .copied()
            else {
                return;
            };
            use oxide_types::schematic::SelectedKind;
            let pos: Option<(f64, f64)> = match sel.kind {
                SelectedKind::Symbol => sheet
                    .symbols
                    .iter()
                    .find(|s| s.uuid == sel.uuid)
                    .map(|s| (s.position.x, s.position.y)),
                SelectedKind::Wire => sheet
                    .wires
                    .iter()
                    .find(|w| w.uuid == sel.uuid)
                    .map(|w| ((w.start.x + w.end.x) * 0.5, (w.start.y + w.end.y) * 0.5)),
                _ => None,
            };
            if let Some((x, y)) = pos {
                self.interaction_state
                    .active_canvas_mut()
                    .center_on_world(x as f32, y as f32);
            }
        }
    }
}

/// Strict point-to-segment test used by the net-highlight seed (the general
/// `hit_test` tolerance is 1.5 mm, which is too wide to pick one wire when
/// parallel wires run on adjacent grid points). 0.05 mm matches the
/// Active-Bar net-colour flood.
fn point_on_segment(px: f64, py: f64, ax: f64, ay: f64, bx: f64, by: f64) -> bool {
    let dx = bx - ax;
    let dy = by - ay;
    let len2 = dx * dx + dy * dy;
    if len2 == 0.0 {
        let ddx = px - ax;
        let ddy = py - ay;
        return (ddx * ddx + ddy * ddy).sqrt() < 0.05;
    }
    let t = (((px - ax) * dx + (py - ay) * dy) / len2).clamp(0.0, 1.0);
    let cx = ax + t * dx;
    let cy = ay + t * dy;
    let ddx = px - cx;
    let ddy = py - cy;
    (ddx * ddx + ddy * ddy).sqrt() < 0.05
}

/// Given a hit on a wire/bus/junction/label, return the full set of net-geom
/// items (wires, buses, junctions, labels) reachable by shared endpoints.
/// Symbols and their pins are intentionally excluded — this matches Altium's
/// "Select » Connection" behaviour which picks net geometry only.
///
/// Endpoints are quantised to 0.001 mm (1 nm in Standard-space integer units)
/// and stored in a HashSet — lookup is O(1), so the overall walk is
/// O(N · passes) instead of the naive O(P²·N²). Critical for power nets
/// with hundreds of wires.
fn expand_to_net(
    snapshot: &crate::schematic_runtime::SchematicRenderSnapshot,
    seed: &oxide_types::schematic::SelectedItem,
) -> Vec<oxide_types::schematic::SelectedItem> {
    use oxide_types::schematic::{Point, SelectedItem, SelectedKind};
    use std::collections::HashSet;

    // Quantise to 0.001 mm so endpoints compare as exact integer keys.
    // Standard schematic coordinates are multiples of 0.01 mm at worst, so
    // a 0.001 mm bucket is tight enough to avoid false unions.
    let key = |p: &Point| -> (i64, i64) {
        ((p.x * 1000.0).round() as i64, (p.y * 1000.0).round() as i64)
    };

    let mut net_keys: HashSet<(i64, i64)> = HashSet::new();
    match seed.kind {
        SelectedKind::Wire => {
            if let Some(w) = snapshot.wires.iter().find(|w| w.uuid == seed.uuid) {
                net_keys.insert(key(&w.start));
                net_keys.insert(key(&w.end));
            } else {
                return vec![*seed];
            }
        }
        SelectedKind::Bus => {
            if let Some(b) = snapshot.buses.iter().find(|b| b.uuid == seed.uuid) {
                net_keys.insert(key(&b.start));
                net_keys.insert(key(&b.end));
            } else {
                return vec![*seed];
            }
        }
        SelectedKind::Junction => {
            if let Some(j) = snapshot.junctions.iter().find(|j| j.uuid == seed.uuid) {
                net_keys.insert(key(&j.position));
            } else {
                return vec![*seed];
            }
        }
        SelectedKind::Label => {
            if let Some(l) = snapshot.labels.iter().find(|l| l.uuid == seed.uuid) {
                net_keys.insert(key(&l.position));
            } else {
                return vec![*seed];
            }
        }
        _ => return vec![*seed],
    }

    let mut out: Vec<SelectedItem> = Vec::new();
    let mut used_wires: HashSet<uuid::Uuid> = HashSet::new();
    let mut used_buses: HashSet<uuid::Uuid> = HashSet::new();
    let mut used_junctions: HashSet<uuid::Uuid> = HashSet::new();
    let mut used_labels: HashSet<uuid::Uuid> = HashSet::new();

    loop {
        let before = net_keys.len();
        for w in &snapshot.wires {
            if used_wires.contains(&w.uuid) {
                continue;
            }
            let (ks, ke) = (key(&w.start), key(&w.end));
            if net_keys.contains(&ks) || net_keys.contains(&ke) {
                used_wires.insert(w.uuid);
                out.push(SelectedItem::new(w.uuid, SelectedKind::Wire));
                net_keys.insert(ks);
                net_keys.insert(ke);
            }
        }
        for b in &snapshot.buses {
            if used_buses.contains(&b.uuid) {
                continue;
            }
            let (ks, ke) = (key(&b.start), key(&b.end));
            if net_keys.contains(&ks) || net_keys.contains(&ke) {
                used_buses.insert(b.uuid);
                out.push(SelectedItem::new(b.uuid, SelectedKind::Bus));
                net_keys.insert(ks);
                net_keys.insert(ke);
            }
        }
        for j in &snapshot.junctions {
            if used_junctions.contains(&j.uuid) {
                continue;
            }
            if net_keys.contains(&key(&j.position)) {
                used_junctions.insert(j.uuid);
                out.push(SelectedItem::new(j.uuid, SelectedKind::Junction));
                // Junctions sit at shared points we already know about;
                // nothing new to add to net_keys.
            }
        }
        for l in &snapshot.labels {
            if used_labels.contains(&l.uuid) {
                continue;
            }
            if net_keys.contains(&key(&l.position)) {
                used_labels.insert(l.uuid);
                out.push(SelectedItem::new(l.uuid, SelectedKind::Label));
            }
        }
        if net_keys.len() == before {
            break;
        }
    }

    // Make sure the seed is in the result (in case no shared endpoints
    // matched it, e.g. an isolated label).
    if !out.iter().any(|i| i.uuid == seed.uuid) {
        out.push(*seed);
    }
    out
}
