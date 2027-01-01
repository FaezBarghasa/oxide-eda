use crate::app::*;

impl Oxide {
    /// S4.7 — build the P18 logical-system manifest from every loaded
    /// project that carries a PCB file, and store it for the panel.
    pub(super) fn handle_multiboard_link_open_boards(&mut self) {
        let mut system =
            oxide_types::multiboard_system::MultiBoardSystem::new("Open-boards system");
        for project in &self.document_state.projects {
            if let Some(pcb) = project.data.pcb_file.as_ref() {
                let path = std::path::Path::new(&project.data.dir).join(pcb);
                system.add_board(oxide_types::multiboard_system::BoardTarget {
                    board_id: project.data.name.clone(),
                    label: project.data.name.clone(),
                    source: path.display().to_string(),
                });
            }
        }
        let count = system.boards.len();
        self.document_state.multiboard_system = Some(system);
        crate::diagnostics::log_info(format!(
            "MultiBoard: linked {count} board(s) into one logical system \
             (inter-board net links + cross-board probing available)."
        ));
        self.refresh_panel_ctx();
    }

    /// S4.7 — cross-board probe: validate the manifest, propagate nets
    /// through the links, and report the result to the Messages panel.
    pub(super) fn handle_multiboard_probe(&mut self) {
        let Some(system) = self.document_state.multiboard_system.as_ref() else {
            return;
        };
        let nets = system.propagate_nets();
        let status = match system.validate() {
            Ok(()) => format!(
                "MultiBoard probe: manifest valid — {} board(s), {} link(s), \
                 {} propagated net(s).",
                system.boards.len(),
                system.links.len(),
                nets.len()
            ),
            Err(e) => format!("MultiBoard probe: invalid manifest — {e}"),
        };
        crate::diagnostics::log_info(&status);
        self.refresh_panel_ctx();
    }

    /// S4.8 — testpoint row click: select the pad's footprint and
    /// centre the camera on the pad position.
    pub(super) fn handle_testpoint_focus(&mut self, uuid: uuid::Uuid) {
        let position: Option<(f64, f64)> = {
            let Some(engine) = self.active_pcb_engine() else {
                return;
            };
            engine.board().footprints.iter().find_map(|fp| {
                fp.pads
                    .iter()
                    .find(|p| p.uuid == uuid)
                    .map(|p| (p.position.x, p.position.y))
            })
        };
        if let Some(engine) = self.active_pcb_engine_mut() {
            let item = oxide_engine::SelectedPcbItem {
                uuid,
                kind: oxide_engine::SelectedPcbKind::Pad,
                name: None,
            };
            engine.set_selection(vec![item]);
        }
        if let Some((x, y)) = position {
            let mut cam = self.interaction_state.pcb_canvas.camera.borrow_mut();
            cam.center_on_world(x as f32, y as f32);
            drop(cam);
            self.interaction_state.pcb_canvas.clear_content_cache();
            self.interaction_state.pcb_canvas.clear_bg_cache();
        }
        self.refresh_panel_ctx();
    }

    /// S2 — PCB panel row click: select the object in the engine and
    /// centre the camera on it (AD's panel semantics — the list drives
    /// the canvas, never the other way round).
    pub(super) fn handle_pcb_focus_item(&mut self, kind: &str, uuid: uuid::Uuid) {
        // Position lookup + engine selection, in two borrows.
        let position: Option<(f64, f64)> = {
            let Some(engine) = self.active_pcb_engine() else {
                return;
            };
            let board = engine.board();
            match kind {
                "component" => board
                    .footprints
                    .iter()
                    .find(|f| f.uuid == uuid)
                    .map(|f| (f.position.x, f.position.y)),
                "zone" => board.zones.iter().find(|z| z.uuid == uuid).map(|z| {
                    let (sx, sy) = z
                        .outline
                        .iter()
                        .fold((0.0, 0.0), |(ax, ay), p| (ax + p.x, ay + p.y));
                    let n = z.outline.len().max(1) as f64;
                    (sx / n, sy / n)
                }),
                _ => None,
            }
        };
        if let Some(engine) = self.active_pcb_engine_mut() {
            let item = oxide_engine::SelectedPcbItem {
                uuid,
                kind: match kind {
                    "component" => oxide_engine::SelectedPcbKind::Footprint,
                    "zone" => oxide_engine::SelectedPcbKind::Zone,
                    "via" => oxide_engine::SelectedPcbKind::Via,
                    "segment" => oxide_engine::SelectedPcbKind::Segment,
                    _ => oxide_engine::SelectedPcbKind::Graphic,
                },
                name: None,
            };
            engine.set_selection(vec![item]);
        }
        if let Some((x, y)) = position {
            let mut cam = self.interaction_state.pcb_canvas.camera.borrow_mut();
            cam.center_on_world(x as f32, y as f32);
            drop(cam);
            self.interaction_state.pcb_canvas.clear_content_cache();
            self.interaction_state.pcb_canvas.clear_bg_cache();
        }
        self.refresh_panel_ctx();
    }

    /// R17 Track 4 — apply Altium `1` / `2` / `3` PCB view mode.
    pub(crate) fn apply_pcb_view_mode(&mut self, mode: crate::panels::pcb_view_select::PcbViewMode) {
        let is_3d = matches!(mode, crate::panels::pcb_view_select::PcbViewMode::Layout3D);
        self.interaction_state.pcb_canvas.start_in_3d.set(is_3d);
        self.interaction_state
            .pcb_canvas
            .view_mode_3d_mirror
            .set(is_3d);
        self.interaction_state.pcb_canvas.clear_content_cache();
        self.interaction_state.pcb_canvas.clear_bg_cache();
        crate::diagnostics::log_info(&format!("PCB view mode: {}", mode.label()));
    }

    /// R17 Track 4 — Altium `Ctrl+H`: select all copper connected to the
    /// currently selected PCB item's net via `pcb_view_select::select_connected_copper`.
    pub(crate) fn handle_pcb_select_connected_copper(&mut self) {
        let items: Vec<oxide_engine::SelectedPcbItem> = {
            let Some(engine) = self.active_pcb_engine() else {
                return;
            };
            let board = engine.board();
            let net_id = engine.selected_items().iter().find_map(|sel| match sel.kind {
                oxide_engine::SelectedPcbKind::Segment => {
                    board.segments.iter().find(|s| s.uuid == sel.uuid).map(|s| s.net)
                }
                oxide_engine::SelectedPcbKind::Via => {
                    board.vias.iter().find(|v| v.uuid == sel.uuid).map(|v| v.net)
                }
                oxide_engine::SelectedPcbKind::Footprint => board
                    .footprints
                    .iter()
                    .find(|f| f.uuid == sel.uuid)
                    .and_then(|f| f.pads.iter().find_map(|p| p.net.as_ref().map(|n| n.number))),
                _ => None,
            });
            let Some(net_id) = net_id else {
                return;
            };
            let set = crate::panels::pcb_view_select::select_connected_copper(board, net_id);
            Self::selection_set_to_items(board, &set)
        };
        if let Some(engine) = self.active_pcb_engine_mut() {
            engine.set_selection(items);
        }
        self.interaction_state.pcb_canvas.clear_content_cache();
        self.refresh_panel_ctx();
    }

    /// R17 Track 4 — Altium `Ctrl+B`: select all PCB objects inside the board
    /// outline via `pcb_view_select::select_inside_board_shape`.
    pub(crate) fn handle_pcb_select_inside_board_shape(&mut self) {
        let items: Vec<oxide_engine::SelectedPcbItem> = {
            let Some(engine) = self.active_pcb_engine() else {
                return;
            };
            let board = engine.board();
            let set = crate::panels::pcb_view_select::select_inside_board_shape(board);
            Self::selection_set_to_items(board, &set)
        };
        if let Some(engine) = self.active_pcb_engine_mut() {
            engine.set_selection(items);
        }
        self.interaction_state.pcb_canvas.clear_content_cache();
        self.refresh_panel_ctx();
    }

    fn selection_set_to_items(
        board: &oxide_types::pcb::PcbBoard,
        set: &crate::panels::pcb_view_select::PcbSelectionSet,
    ) -> Vec<oxide_engine::SelectedPcbItem> {
        let mut out = Vec::new();
        for r in &set.footprints {
            if let Some(fp) = board.footprints.iter().find(|f| f.reference == *r) {
                out.push(oxide_engine::SelectedPcbItem {
                    uuid: fp.uuid,
                    kind: oxide_engine::SelectedPcbKind::Footprint,
                    name: Some(fp.reference.clone()),
                });
            }
        }
        for id in &set.tracks {
            if let Ok(uuid) = uuid::Uuid::parse_str(id) {
                out.push(oxide_engine::SelectedPcbItem {
                    uuid,
                    kind: oxide_engine::SelectedPcbKind::Segment,
                    name: None,
                });
            }
        }
        for id in &set.vias {
            if let Ok(uuid) = uuid::Uuid::parse_str(id) {
                out.push(oxide_engine::SelectedPcbItem {
                    uuid,
                    kind: oxide_engine::SelectedPcbKind::Via,
                    name: None,
                });
            }
        }
        out
    }

    /// R17 Track 4 — update PCB panel filter query and refresh snapshot.
    pub(crate) fn handle_pcb_filter_query(&mut self, query: &str) {
        self.interaction_state.pcb_filter_query = query.to_string();
        self.refresh_panel_ctx();
    }

    /// R17 Track 4 — bulk-resize a drilled hole group via `pcb_filter_list::resize_hole_group`.
    pub(crate) fn handle_pcb_resize_hole_group(
        &mut self,
        old_diameter_mm: f64,
        plated: bool,
        new_diameter_mm: f64,
    ) {
        let changed = if let Some(engine) = self.active_pcb_engine_mut() {
            crate::panels::pcb_filter_list::resize_hole_group(
                engine.board_mut(),
                old_diameter_mm,
                plated,
                new_diameter_mm,
            )
        } else {
            0
        };
        if changed > 0 {
            self.interaction_state.pcb_canvas.clear_content_cache();
            self.interaction_state.pcb_canvas.clear_bg_cache();
            crate::diagnostics::log_info(&format!(
                "Resized {changed} hole(s): Ø {old_diameter_mm:.2} → Ø {new_diameter_mm:.2} mm"
            ));
            self.refresh_panel_ctx();
        }
    }
}

/// Parse a SPICE-style value string ("10k", "4.7meg", "100n", "2M")
/// into a base-unit `f64`. Suffix conventions match the deck builder's
/// documented behaviour: a trailing uppercase `M` means Mega (the EDA
/// convention `sanitize_spice_value` documents), lowercase `m` means
/// milli (SPICE convention). Returns `None` when no leading number is
/// present — callers fall back to an honest status message.
pub(crate) fn parse_spice_number(value: &str) -> Option<f64> {
    let trimmed = value.trim();
    let bytes = trimmed.as_bytes();
    let mut end = 0usize;
    let mut seen_digit = false;
    let mut seen_dot = false;
    for (i, b) in bytes.iter().enumerate() {
        if b.is_ascii_digit() {
            seen_digit = true;
            end = i + 1;
        } else if *b == b'.' && !seen_dot {
            seen_dot = true;
            end = i + 1;
        } else {
            break;
        }
    }
    if !seen_digit {
        return None;
    }
    let mantissa: f64 = trimmed[..end].parse().ok()?;
    let suffix = trimmed[end..].trim();
    let multiplier = if suffix.is_empty() {
        1.0
    } else {
        let upper = suffix.to_ascii_uppercase();
        if upper.starts_with("MEG") || upper.starts_with("MOHM") {
            1e6
        } else {
            match suffix.chars().next().unwrap_or(' ') {
                'F' => 1e-15,
                'P' => 1e-12,
                'N' => 1e-9,
                'U' => 1e-6,
                'm' => 1e-3, // SPICE milli
                'M' => 1e6,  // EDA convention: 1M = Mega
                'K' => 1e3,
                'G' => 1e9,
                'T' => 1e12,
                _ => 1.0,
            }
        }
    };
    Some(mantissa * multiplier)
}

/// Parse a Properties drawing numeric field. Angle fields parse as plain
/// degrees (`f64`); length fields accept unit-aware infix expressions
/// (`"2.54mm + 10mil"`, `"1.6mm + 2*35um"`, `"1in"`) evaluated to mm via
/// `pcb_geom::expr_eval::eval_length_mm` (backed by `oxide_expr`).
pub(crate) fn parse_drawing_field_value(
    field_id: crate::panels::DrawingFieldId,
    text: &str,
) -> Option<f64> {
    use crate::panels::DrawingFieldId as F;
    match field_id {
        F::ArcStartAngle | F::ArcEndAngle => text.trim().parse::<f64>().ok(),
        _ => pcb_geom::expr_eval::eval_length_mm(text).ok(),
    }
}

#[cfg(test)]
mod t3_tests {
    use super::parse_drawing_field_value;
    use crate::panels::DrawingFieldId as F;

    #[test]
    fn length_fields_evaluate_unit_expressions() {
        let v = parse_drawing_field_value(F::RectWidth, "2.54mm + 10mil").unwrap();
        assert!((v - 2.794).abs() < 1e-9);
        let v2 = parse_drawing_field_value(F::LineWidth, "1.6mm + 2*35um").unwrap();
        assert!((v2 - 1.67).abs() < 1e-9);
        let v3 = parse_drawing_field_value(F::CircleRadius, "5").unwrap();
        assert!((v3 - 5.0).abs() < 1e-9);
        assert!(parse_drawing_field_value(F::RectHeight, "45deg").is_none());
    }

    #[test]
    fn angle_fields_parse_plain_degrees() {
        assert_eq!(parse_drawing_field_value(F::ArcStartAngle, "90"), Some(90.0));
        assert_eq!(parse_drawing_field_value(F::ArcEndAngle, " 270.5 "), Some(270.5));
    }
}
