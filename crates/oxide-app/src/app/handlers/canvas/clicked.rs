use iced::Task;

use super::super::super::helpers::constrain_segments;
use super::super::super::*;
use super::pre_placement_shape;

fn board_layer_name(layer_id: u8) -> String {
    match layer_id {
        0 => "F.Cu".to_string(),
        1 | 31 => "B.Cu".to_string(),
        n => format!("In{n}.Cu"),
    }
}

/// Phase 6.2 — whether a stored layer-name string belongs to the PCB
/// canvas's current routing layer. The codebase carries three naming
/// families for the same layer (engine `"F.Cu"`, fixture
/// `"TopCopper"`, UI `"F.Cu (Top)"`), so the match is by semantic
/// family, not exact string.
fn layer_name_matches(name: &str, current: &str) -> bool {
    /// Classify a layer name into (family, inner-layer index).
    fn family(s: &str) -> (u8, u64) {
        if s.contains("Top") || s.contains("F.Cu") || s.contains("Front") {
            (0, 0)
        } else if s.contains("Bottom") || s.contains("B.Cu") || s.contains("Back") {
            (1, 0)
        } else {
            let digits: String = s
                .trim_start_matches("In")
                .chars()
                .take_while(|c| c.is_ascii_digit())
                .collect();
            (2, digits.parse().unwrap_or(0))
        }
    }
    family(name) == family(current)
}

fn rules_from_board(
    board: &oxide_types::pcb::PcbBoard,
) -> std::sync::Arc<oxide_rules::ConstraintManager> {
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
    std::sync::Arc::new(cm)
}

impl Oxide {
    /// Altium snap candidates from the active sheet/board geometry
    /// (H2H-PLAN C13): wire/track endpoints + midpoints, component
    /// centres (schematic symbols / PCB footprints), via points.
    pub(crate) fn snap_candidates(&self) -> Vec<oxide_types::snap::SnapCandidate> {
        use oxide_types::snap::{SnapCandidate, SnapKind};
        let mut out = Vec::new();
        if let Some(sheet) = self.active_render_snapshot() {
            for wire in &sheet.wires {
                out.push(SnapCandidate {
                    point: wire.start,
                    kind: SnapKind::Endpoint,
                });
                out.push(SnapCandidate {
                    point: wire.end,
                    kind: SnapKind::Endpoint,
                });
                out.push(SnapCandidate {
                    point: oxide_types::schematic::Point::new(
                        (wire.start.x + wire.end.x) * 0.5,
                        (wire.start.y + wire.end.y) * 0.5,
                    ),
                    kind: SnapKind::Midpoint,
                });
            }
            for sym in &sheet.symbols {
                out.push(SnapCandidate {
                    point: sym.position,
                    kind: SnapKind::Center,
                });
            }
        }
        if let Some(board) = self.active_pcb() {
            for seg in &board.segments {
                out.push(SnapCandidate {
                    point: seg.start,
                    kind: SnapKind::Endpoint,
                });
                out.push(SnapCandidate {
                    point: seg.end,
                    kind: SnapKind::Endpoint,
                });
                out.push(SnapCandidate {
                    point: oxide_types::schematic::Point::new(
                        (seg.start.x + seg.end.x) * 0.5,
                        (seg.start.y + seg.end.y) * 0.5,
                    ),
                    kind: SnapKind::Midpoint,
                });
            }
            for via in &board.vias {
                out.push(SnapCandidate {
                    point: via.position,
                    kind: SnapKind::Endpoint,
                });
            }
            for fp in &board.footprints {
                out.push(SnapCandidate {
                    point: fp.position,
                    kind: SnapKind::Center,
                });
                // Phase 6.2 — Altium hotspots exist "at the center of
                // a pad or via and the endpoints of track segments"
                // (`cursor-snap-system.md`). Pad positions are
                // footprint-relative and rotated with the footprint
                // (same formula as the 3D mesh, `board_mesh.rs`), so
                // the world centre is the rotation matrix applied to
                // `pad.position`.
                let a = fp.rotation.to_radians();
                for pad in &fp.pads {
                    let wx = fp.position.x + pad.position.x * a.cos() - pad.position.y * a.sin();
                    let wy = fp.position.y + pad.position.x * a.sin() + pad.position.y * a.cos();
                    out.push(SnapCandidate {
                        point: oxide_types::schematic::Point::new(wx, wy),
                        kind: SnapKind::Center,
                    });
                }
            }
        }
        out
    }

    /// Resolve a raw click to its snapped point under the active
    /// snap targets (H2H-PLAN C13). Falls back to the pre-C13
    /// grid-only behaviour when no geometry targets are enabled.
    ///
    /// Phase 6.2 — the object-hotspot scope gates the candidate list:
    /// [`HotspotSnapMode::Off`] snaps to the grid only, `CurrentLayer`
    /// keeps only hotspots whose layer matches the PCB canvas's
    /// current routing layer, `AllLayers` keeps every candidate.
    pub fn snap_click_point(&self, world_x: f64, world_y: f64) -> (f64, f64) {
        // The legacy snap toggle is the master switch (pre-C13
        // behaviour): off means raw points, whatever the targets say.
        if !self.ui_state.snap_enabled {
            return (world_x, world_y);
        }
        let targets = self.ui_state.snap_targets;
        let grid_mm = if self.ui_state.snap_enabled {
            self.ui_state.grid_size_mm as f64
        } else {
            0.0
        };
        let tolerance = if grid_mm > 0.0 {
            (grid_mm * 0.5).max(0.2)
        } else {
            0.5
        };
        let candidates = match self.ui_state.hotspot_snap {
            oxide_types::snap::HotspotSnapMode::Off => Vec::new(),
            oxide_types::snap::HotspotSnapMode::AllLayers => self.snap_candidates(),
            oxide_types::snap::HotspotSnapMode::CurrentLayer => {
                let current = self
                    .interaction_state
                    .pcb_canvas
                    .routing_layer_name
                    .borrow()
                    .clone();
                self.snap_candidates_scoped(&|name: &str| layer_name_matches(name, &current))
            }
        };
        let (pt, _kind) = oxide_types::snap::snap_point(
            oxide_types::schematic::Point::new(world_x, world_y),
            targets,
            grid_mm,
            &candidates,
            tolerance,
        );
        (pt.x, pt.y)
    }

    /// [`snap_candidates`] filtered by layer ownership: segments and
    /// pads only contribute when their layer matches `on_layer`;
    /// layer-less geometry (vias span layers, footprint centres,
    /// schematic wires/symbols) always contributes.
    fn snap_candidates_scoped(
        &self,
        on_layer: &dyn Fn(&str) -> bool,
    ) -> Vec<oxide_types::snap::SnapCandidate> {
        use oxide_types::snap::{SnapCandidate, SnapKind};
        let mut out = Vec::new();
        if let Some(sheet) = self.active_render_snapshot() {
            for wire in &sheet.wires {
                out.push(SnapCandidate {
                    point: wire.start,
                    kind: SnapKind::Endpoint,
                });
                out.push(SnapCandidate {
                    point: wire.end,
                    kind: SnapKind::Endpoint,
                });
                out.push(SnapCandidate {
                    point: oxide_types::schematic::Point::new(
                        (wire.start.x + wire.end.x) * 0.5,
                        (wire.start.y + wire.end.y) * 0.5,
                    ),
                    kind: SnapKind::Midpoint,
                });
            }
            for sym in &sheet.symbols {
                out.push(SnapCandidate {
                    point: sym.position,
                    kind: SnapKind::Center,
                });
            }
        }
        if let Some(board) = self.active_pcb() {
            for seg in &board.segments {
                if !on_layer(&seg.layer) {
                    continue;
                }
                out.push(SnapCandidate {
                    point: seg.start,
                    kind: SnapKind::Endpoint,
                });
                out.push(SnapCandidate {
                    point: seg.end,
                    kind: SnapKind::Endpoint,
                });
                out.push(SnapCandidate {
                    point: oxide_types::schematic::Point::new(
                        (seg.start.x + seg.end.x) * 0.5,
                        (seg.start.y + seg.end.y) * 0.5,
                    ),
                    kind: SnapKind::Midpoint,
                });
            }
            for via in &board.vias {
                out.push(SnapCandidate {
                    point: via.position,
                    kind: SnapKind::Endpoint,
                });
            }
            for fp in &board.footprints {
                out.push(SnapCandidate {
                    point: fp.position,
                    kind: SnapKind::Center,
                });
                let a = fp.rotation.to_radians();
                for pad in &fp.pads {
                    if !pad.layers.iter().any(|l| on_layer(l)) {
                        continue;
                    }
                    let wx = fp.position.x + pad.position.x * a.cos() - pad.position.y * a.sin();
                    let wy = fp.position.y + pad.position.x * a.sin() + pad.position.y * a.cos();
                    out.push(SnapCandidate {
                        point: oxide_types::schematic::Point::new(wx, wy),
                        kind: SnapKind::Center,
                    });
                }
            }
        }
        out
    }

    pub(super) fn handle_canvas_clicked(&mut self, world_x: f64, world_y: f64) -> Task<Message> {
        // OrCAD X 26.1 measurement (H2H-PLAN C11): while armed, clicks
        // record snapped measurement points instead of editing.
        if self.ui_state.measure_mode.is_some() {
            let (mx, my) = self.snap_click_point(world_x, world_y);
            self.measure_click(mx, my);
            return Task::none();
        }
        // Phase 6.2 — Altium routes from snapped points, not the raw
        // cursor: object hotspots (pad centres, track/via endpoints)
        // pull the click within the snap distance, and the placement
        // grid takes everything else (`cursor-snap-system.md`).
        let (world_x, world_y) =
            if self.has_active_pcb() && self.interaction_state.current_tool == Tool::Wire {
                self.snap_click_point(world_x, world_y)
            } else {
                (world_x, world_y)
            };
        if self.has_active_pcb() {
            if self.interaction_state.current_tool == Tool::Wire {
                let pt = oxide_types::pcb::Point::new(world_x, world_y);
                if let Some(anchor) = self.interaction_state.shape_anchor.take() {
                    let pt_microns = oxide_router::geometry::Point2D::from_mm(world_x, world_y);
                    let mut segments_to_commit: Vec<oxide_types::pcb::Segment> = Vec::new();
                    let mut vias_to_commit: Vec<oxide_types::pcb::Via> = Vec::new();

                    let (live_segs, live_vias) =
                        self.interaction_state.pcb_canvas.take_live_preview();

                    let maybe_board = self.active_pcb().cloned();

                    if let Some(board) = maybe_board {
                        // Detect net and layer from starting anchor or clicked point
                        let (net_id, net_name, layer_name, layer_id) = self
                            .active_pcb_engine()
                            .and_then(|e| {
                                e.find_copper_at(anchor.x, anchor.y)
                                    .or_else(|| e.find_copper_at(world_x, world_y))
                            })
                            .unwrap_or_else(|| (1, "Net_1".to_string(), "F.Cu".to_string(), 0));

                        if !live_segs.is_empty() {
                            for r_seg in live_segs {
                                let (p0_x, p0_y) = r_seg.start_point.to_mm();
                                let (p1_x, p1_y) = r_seg.end_point.to_mm();
                                segments_to_commit.push(oxide_types::pcb::Segment {
                                    uuid: uuid::Uuid::new_v4(),
                                    start: oxide_types::pcb::Point::new(p0_x, p0_y),
                                    end: oxide_types::pcb::Point::new(p1_x, p1_y),
                                    width: (r_seg.width as f64) / 1000.0,
                                    layer: board_layer_name(r_seg.layer),
                                    net: r_seg.net_id,
                                });
                            }
                        } else {
                            let rules = rules_from_board(&board);
                            let mut router =
                                oxide_router::interactive::InteractiveRouter::from_board(
                                    &board, rules,
                                );
                            router.mode =
                                self.interaction_state.pcb_canvas.desired_routing_mode.get();
                            let start_pt =
                                oxide_router::geometry::Point2D::from_mm(anchor.x, anchor.y);
                            let _res = router.start_routing(start_pt, net_id, layer_id);
                            let route_segments = router.on_mouse_move(pt_microns);

                            if !route_segments.is_empty() {
                                for r_seg in route_segments {
                                    let (p0_x, p0_y) = r_seg.start_point.to_mm();
                                    let (p1_x, p1_y) = r_seg.end_point.to_mm();
                                    segments_to_commit.push(oxide_types::pcb::Segment {
                                        uuid: uuid::Uuid::new_v4(),
                                        start: oxide_types::pcb::Point::new(p0_x, p0_y),
                                        end: oxide_types::pcb::Point::new(p1_x, p1_y),
                                        width: (r_seg.width as f64) / 1000.0,
                                        layer: board_layer_name(r_seg.layer),
                                        net: r_seg.net_id,
                                    });
                                }
                            }
                        }

                        for via in live_vias {
                            let (vx, vy) = via.position.to_mm();
                            vias_to_commit.push(oxide_types::pcb::Via {
                                uuid: uuid::Uuid::new_v4(),
                                position: oxide_types::pcb::Point::new(vx, vy),
                                diameter: via.pad_diameter as f64 / 1000.0,
                                drill: via.drill_size as f64 / 1000.0,
                                layers: vec!["F.Cu".to_string(), "B.Cu".to_string()],
                                net: net_id,
                                // P20 — the via-type picker decides the
                                // placed via's type (default Through).
                                via_type: self.interaction_state.via_type,
                                back_drill_depth_um: None,
                                via_type: self.interaction_state.via_type,
                                via_span: None,
                            });
                        }

                        if segments_to_commit.is_empty() {
                            segments_to_commit.push(oxide_types::pcb::Segment {
                                uuid: uuid::Uuid::new_v4(),
                                start: anchor,
                                end: pt,
                                width: 0.25,
                                layer: layer_name.clone(),
                                net: net_id,
                            });
                        }

                        // Check if clicked point hit an existing destination pad/copper BEFORE committing new segments
                        let dest_copper = self
                            .active_pcb_engine()
                            .and_then(|e| e.find_copper_at(world_x, world_y));
                        let hit_target = dest_copper
                            .map(|(dn, _, _, _)| dn == net_id)
                            .unwrap_or(false)
                            && (world_x != anchor.x || world_y != anchor.y);

                        self.apply_pcb_command(oxide_engine::PcbCommand::CommitRoute {
                            segments: segments_to_commit,
                            vias: vias_to_commit,
                        });

                        if hit_target {
                            self.interaction_state.shape_anchor = None;
                            self.interaction_state
                                .pcb_canvas
                                .cancel_interactive_router();
                        } else {
                            // Anchor next segment and keep interactive router active
                            self.interaction_state.shape_anchor = Some(pt);
                            if let Some(fresh_board) = self.active_pcb().cloned() {
                                let rules = rules_from_board(&fresh_board);
                                let mut router =
                                    oxide_router::interactive::InteractiveRouter::from_board(
                                        &fresh_board,
                                        rules,
                                    );
                                router.mode =
                                    self.interaction_state.pcb_canvas.desired_routing_mode.get();
                                let start_pt =
                                    oxide_router::geometry::Point2D::from_mm(world_x, world_y);
                                let _res = router.start_routing(start_pt, net_id, layer_id);
                                self.interaction_state.pcb_canvas.start_interactive_router(
                                    router,
                                    layer_id,
                                    net_id,
                                    net_name.clone(),
                                );
                            }
                        }

                        // Trigger continuous incremental DRC
                        if let Some(b) = self.active_pcb() {
                            let cm = rules_from_board(b);
                            self.document_state.panel_ctx.drc_violations = cm.run_drc(b);
                        }
                    } else if segments_to_commit.is_empty() {
                        segments_to_commit.push(oxide_types::pcb::Segment {
                            uuid: uuid::Uuid::new_v4(),
                            start: anchor,
                            end: pt,
                            width: 0.25,
                            layer: "F.Cu".to_string(),
                            net: 1,
                        });
                        for seg in segments_to_commit {
                            self.apply_pcb_command(oxide_engine::PcbCommand::AddSegment {
                                segment: seg,
                            });
                        }
                        self.interaction_state.shape_anchor = Some(pt);
                    }

                    self.sync_pcb_canvas_from_visible_board();
                    self.interaction_state.pcb_canvas.clear_content_cache();
                } else {
                    // Click 1: Initialize Interactive Router session
                    self.interaction_state.shape_anchor = Some(pt);
                    if let Some(board) = self.active_pcb().cloned() {
                        let (net_id, net_name, _l_name, layer_id) = self
                            .active_pcb_engine()
                            .and_then(|e| e.find_copper_at(world_x, world_y))
                            .unwrap_or_else(|| (1, "Net_1".to_string(), "F.Cu".to_string(), 0));

                        let rules = rules_from_board(&board);
                        let mut router =
                            oxide_router::interactive::InteractiveRouter::from_board(&board, rules);
                        router.mode = self.interaction_state.pcb_canvas.desired_routing_mode.get();
                        let start_pt = oxide_router::geometry::Point2D::from_mm(world_x, world_y);
                        let _res = router.start_routing(start_pt, net_id, layer_id);
                        self.interaction_state
                            .pcb_canvas
                            .start_interactive_router(router, layer_id, net_id, net_name);
                    }
                }
                return Task::none();
            }

            if self.interaction_state.current_tool == Tool::Polyline {
                let pt = oxide_types::pcb::Point::new(world_x, world_y);
                let mut pts = self.ui_state.lasso_polygon.take().unwrap_or_default();
                let close_to_start =
                    pts.len() >= 3 && ((pts[0].x - pt.x).hypot(pts[0].y - pt.y) < 0.5);
                if close_to_start {
                    if let Some(mut board) = self.active_pcb().cloned() {
                        let outline: Vec<oxide_types::pcb::Point> = pts
                            .iter()
                            .map(|p| oxide_types::pcb::Point::new(p.x, p.y))
                            .collect();
                        board.zones.push(oxide_types::pcb::Zone {
                            uuid: uuid::Uuid::new_v4(),
                            net: 1,
                            net_name: "GND".to_string(),
                            layer: "F.Cu".to_string(),
                            outline,
                            priority: 0,
                            fill_type: "solid".to_string(),
                            thermal_relief: true,
                            thermal_gap: 0.25,
                            thermal_width: 0.25,
                            clearance: 0.2,
                            min_thickness: 0.2,
                        });
                        self.apply_pcb_command(oxide_engine::PcbCommand::ReplaceBoard { board });
                        crate::diagnostics::log_info("Placed copper polygon zone on F.Cu");
                    }
                    self.interaction_state.current_tool = Tool::Select;
                } else {
                    pts.push(oxide_types::schematic::Point::new(world_x, world_y));
                    self.ui_state.lasso_polygon = Some(pts);
                }
                return Task::none();
            }

            if self.interaction_state.current_tool == Tool::Circle {
                let via = oxide_types::pcb::Via {
                    uuid: uuid::Uuid::new_v4(),
                    position: oxide_types::pcb::Point::new(world_x, world_y),
                    diameter: 0.6,
                    drill: 0.3,
                    layers: vec!["F.Cu".to_string(), "B.Cu".to_string()],
                    net: 1,
                    via_type: oxide_types::pcb::ViaType::Through,
                    back_drill_depth_um: None,
                    via_type: oxide_types::pcb::ViaType::Through,
                    via_span: None,
                };
                self.apply_pcb_command(oxide_engine::PcbCommand::AddVia { via });
                return Task::none();
            }

            if self.interaction_state.current_tool == Tool::Component {
                let fp_idx = self
                    .active_pcb()
                    .map(|b| b.footprints.len() + 1)
                    .unwrap_or(1);
                let fp = oxide_types::pcb::Footprint {
                    uuid: uuid::Uuid::new_v4(),
                    reference: format!("U{}", fp_idx),
                    value: "SOIC-8".to_string(),
                    footprint_id: "Package_SO:SOIC-8_3.9x4.9mm_P1.27mm".to_string(),
                    position: oxide_types::pcb::Point::new(world_x, world_y),
                    rotation: 0.0,
                    layer: "TopCopper".to_string(),
                    locked: false,
                    properties: Vec::new(),
                    pads: vec![
                        // Pin 1 (top-left) to Pin 8 with footprint-relative offsets
                        oxide_types::pcb::Pad {
                            uuid: uuid::Uuid::new_v4(),
                            number: "1".to_string(),
                            pad_type: oxide_types::pcb::PadType::Smd,
                            shape: oxide_types::pcb::PadShape::Rect,
                            position: oxide_types::pcb::Point::new(-2.6, -1.905),
                            size: oxide_types::pcb::Point::new(1.5, 0.6),
                            drill: None,
                            layers: vec!["TopCopper".to_string()],
                            net: None,
                            roundrect_ratio: 0.0,
                        },
                        oxide_types::pcb::Pad {
                            uuid: uuid::Uuid::new_v4(),
                            number: "2".to_string(),
                            pad_type: oxide_types::pcb::PadType::Smd,
                            shape: oxide_types::pcb::PadShape::Rect,
                            position: oxide_types::pcb::Point::new(-2.6, -0.635),
                            size: oxide_types::pcb::Point::new(1.5, 0.6),
                            drill: None,
                            uuid: uuid::Uuid::new_v4(),
                            number: "1".to_string(),
                            pad_type: oxide_types::pcb::PadType::Smd,
                            shape: oxide_types::pcb::PadShape::Rect,
                            position: oxide_types::pcb::Point::new(-2.6, -1.905),
                            size: oxide_types::pcb::Point::new(1.5, 0.6),
                            drill: None,
                            layers: vec!["TopCopper".to_string()],
                            net: None,
                            roundrect_ratio: 0.0,
                        },
                        oxide_types::pcb::Pad {
                            uuid: uuid::Uuid::new_v4(),
                            number: "2".to_string(),
                            pad_type: oxide_types::pcb::PadType::Smd,
                            shape: oxide_types::pcb::PadShape::Rect,
                            position: oxide_types::pcb::Point::new(-2.6, -0.635),
                            size: oxide_types::pcb::Point::new(1.5, 0.6),
                            drill: None,
                            layers: vec!["TopCopper".to_string()],
                            net: None,
                            roundrect_ratio: 0.0,
                        },
                        oxide_types::pcb::Pad {
                            uuid: uuid::Uuid::new_v4(),
                            number: "3".to_string(),
                            pad_type: oxide_types::pcb::PadType::Smd,
                            shape: oxide_types::pcb::PadShape::Rect,
                            position: oxide_types::pcb::Point::new(-2.6, 0.635),
                            size: oxide_types::pcb::Point::new(1.5, 0.6),
                            drill: None,
                            uuid: uuid::Uuid::new_v4(),
                            number: "2".to_string(),
                            pad_type: oxide_types::pcb::PadType::Smd,
                            shape: oxide_types::pcb::PadShape::Rect,
                            position: oxide_types::pcb::Point::new(-2.6, -0.635),
                            size: oxide_types::pcb::Point::new(1.5, 0.6),
                            drill: None,
                            layers: vec!["TopCopper".to_string()],
                            net: None,
                            roundrect_ratio: 0.0,
                        },
                        oxide_types::pcb::Pad {
                            uuid: uuid::Uuid::new_v4(),
                            number: "3".to_string(),
                            pad_type: oxide_types::pcb::PadType::Smd,
                            shape: oxide_types::pcb::PadShape::Rect,
                            position: oxide_types::pcb::Point::new(-2.6, 0.635),
                            size: oxide_types::pcb::Point::new(1.5, 0.6),
                            drill: None,
                            layers: vec!["TopCopper".to_string()],
                            net: None,
                            roundrect_ratio: 0.0,
                        },
                        oxide_types::pcb::Pad {
                            uuid: uuid::Uuid::new_v4(),
                            number: "4".to_string(),
                            pad_type: oxide_types::pcb::PadType::Smd,
                            shape: oxide_types::pcb::PadShape::Rect,
                            position: oxide_types::pcb::Point::new(-2.6, 1.905),
                            size: oxide_types::pcb::Point::new(1.5, 0.6),
                            drill: None,
                            uuid: uuid::Uuid::new_v4(),
                            number: "3".to_string(),
                            pad_type: oxide_types::pcb::PadType::Smd,
                            shape: oxide_types::pcb::PadShape::Rect,
                            position: oxide_types::pcb::Point::new(-2.6, 0.635),
                            size: oxide_types::pcb::Point::new(1.5, 0.6),
                            drill: None,
                            layers: vec!["TopCopper".to_string()],
                            net: None,
                            roundrect_ratio: 0.0,
                        },
                        oxide_types::pcb::Pad {
                            uuid: uuid::Uuid::new_v4(),
                            number: "4".to_string(),
                            pad_type: oxide_types::pcb::PadType::Smd,
                            shape: oxide_types::pcb::PadShape::Rect,
                            position: oxide_types::pcb::Point::new(-2.6, 1.905),
                            size: oxide_types::pcb::Point::new(1.5, 0.6),
                            drill: None,
                            layers: vec!["TopCopper".to_string()],
                            net: None,
                            roundrect_ratio: 0.0,
                        },
                        oxide_types::pcb::Pad {
                            uuid: uuid::Uuid::new_v4(),
                            number: "5".to_string(),
                            pad_type: oxide_types::pcb::PadType::Smd,
                            shape: oxide_types::pcb::PadShape::Rect,
                            position: oxide_types::pcb::Point::new(2.6, 1.905),
                            size: oxide_types::pcb::Point::new(1.5, 0.6),
                            drill: None,
                            uuid: uuid::Uuid::new_v4(),
                            number: "4".to_string(),
                            pad_type: oxide_types::pcb::PadType::Smd,
                            shape: oxide_types::pcb::PadShape::Rect,
                            position: oxide_types::pcb::Point::new(-2.6, 1.905),
                            size: oxide_types::pcb::Point::new(1.5, 0.6),
                            drill: None,
                            layers: vec!["TopCopper".to_string()],
                            net: None,
                            roundrect_ratio: 0.0,
                        },
                        oxide_types::pcb::Pad {
                            uuid: uuid::Uuid::new_v4(),
                            number: "5".to_string(),
                            pad_type: oxide_types::pcb::PadType::Smd,
                            shape: oxide_types::pcb::PadShape::Rect,
                            position: oxide_types::pcb::Point::new(2.6, 1.905),
                            size: oxide_types::pcb::Point::new(1.5, 0.6),
                            drill: None,
                            layers: vec!["TopCopper".to_string()],
                            net: None,
                            roundrect_ratio: 0.0,
                        },
                        oxide_types::pcb::Pad {
                            uuid: uuid::Uuid::new_v4(),
                            number: "6".to_string(),
                            pad_type: oxide_types::pcb::PadType::Smd,
                            shape: oxide_types::pcb::PadShape::Rect,
                            position: oxide_types::pcb::Point::new(2.6, 0.635),
                            size: oxide_types::pcb::Point::new(1.5, 0.6),
                            drill: None,
                            uuid: uuid::Uuid::new_v4(),
                            number: "5".to_string(),
                            pad_type: oxide_types::pcb::PadType::Smd,
                            shape: oxide_types::pcb::PadShape::Rect,
                            position: oxide_types::pcb::Point::new(2.6, 1.905),
                            size: oxide_types::pcb::Point::new(1.5, 0.6),
                            drill: None,
                            layers: vec!["TopCopper".to_string()],
                            net: None,
                            roundrect_ratio: 0.0,
                        },
                        oxide_types::pcb::Pad {
                            uuid: uuid::Uuid::new_v4(),
                            number: "6".to_string(),
                            pad_type: oxide_types::pcb::PadType::Smd,
                            shape: oxide_types::pcb::PadShape::Rect,
                            position: oxide_types::pcb::Point::new(2.6, 0.635),
                            size: oxide_types::pcb::Point::new(1.5, 0.6),
                            drill: None,
                            layers: vec!["TopCopper".to_string()],
                            net: None,
                            roundrect_ratio: 0.0,
                        },
                        oxide_types::pcb::Pad {
                            uuid: uuid::Uuid::new_v4(),
                            number: "7".to_string(),
                            pad_type: oxide_types::pcb::PadType::Smd,
                            shape: oxide_types::pcb::PadShape::Rect,
                            position: oxide_types::pcb::Point::new(2.6, -0.635),
                            size: oxide_types::pcb::Point::new(1.5, 0.6),
                            drill: None,
                            uuid: uuid::Uuid::new_v4(),
                            number: "6".to_string(),
                            pad_type: oxide_types::pcb::PadType::Smd,
                            shape: oxide_types::pcb::PadShape::Rect,
                            position: oxide_types::pcb::Point::new(2.6, 0.635),
                            size: oxide_types::pcb::Point::new(1.5, 0.6),
                            drill: None,
                            layers: vec!["TopCopper".to_string()],
                            net: None,
                            roundrect_ratio: 0.0,
                        },
                        oxide_types::pcb::Pad {
                            uuid: uuid::Uuid::new_v4(),
                            number: "7".to_string(),
                            pad_type: oxide_types::pcb::PadType::Smd,
                            shape: oxide_types::pcb::PadShape::Rect,
                            position: oxide_types::pcb::Point::new(2.6, -0.635),
                            size: oxide_types::pcb::Point::new(1.5, 0.6),
                            drill: None,
                            layers: vec!["TopCopper".to_string()],
                            net: None,
                            roundrect_ratio: 0.0,
                        },
                        oxide_types::pcb::Pad {
                            uuid: uuid::Uuid::new_v4(),
                            number: "8".to_string(),
                            pad_type: oxide_types::pcb::PadType::Smd,
                            shape: oxide_types::pcb::PadShape::Rect,
                            position: oxide_types::pcb::Point::new(2.6, -1.905),
                            size: oxide_types::pcb::Point::new(1.5, 0.6),
                            drill: None,
                            uuid: uuid::Uuid::new_v4(),
                            number: "7".to_string(),
                            pad_type: oxide_types::pcb::PadType::Smd,
                            shape: oxide_types::pcb::PadShape::Rect,
                            position: oxide_types::pcb::Point::new(2.6, -0.635),
                            size: oxide_types::pcb::Point::new(1.5, 0.6),
                            drill: None,
                            layers: vec!["TopCopper".to_string()],
                            net: None,
                            roundrect_ratio: 0.0,
                        },
                        oxide_types::pcb::Pad {
                            uuid: uuid::Uuid::new_v4(),
                            number: "8".to_string(),
                            pad_type: oxide_types::pcb::PadType::Smd,
                            shape: oxide_types::pcb::PadShape::Rect,
                            position: oxide_types::pcb::Point::new(2.6, -1.905),
                            size: oxide_types::pcb::Point::new(1.5, 0.6),
                            drill: None,
                            layers: vec!["TopCopper".to_string()],
                            net: None,
                            roundrect_ratio: 0.0,
                        },
                    ],
                    graphics: Vec::new(),
                    bodies: Vec::new(),
                            testpoint: Default::default(),
                };
                self.apply_pcb_command(oxide_engine::PcbCommand::PlaceFootprint { footprint: fp });
                self.interaction_state.current_tool = Tool::Select;
                return Task::none();
            }

            if let Some(pcb_engine) = self.active_pcb_engine_mut() {
                if let Some(hit) = pcb_engine.hit_test(world_x, world_y) {
                    pcb_engine.set_selection(vec![hit]);
                } else {
                    pcb_engine.clear_selection();
                }
                self.interaction_state.pcb_canvas.clear_content_cache();
            }
            self.mirror_cross_selection_from_pcb();
            return Task::none();
        }
        // the cursor path auto-samples vertices, a second
        // click closes the polygon and commits. Escape /
        // right-click cancels.
        if self.ui_state.lasso_polygon.is_some() {
            let (vx, vy) = self.snap_click_point(world_x, world_y);
            let has_start = self
                .ui_state
                .lasso_polygon
                .as_ref()
                .is_some_and(|v| !v.is_empty());
            if !has_start {
                // First click — anchor vertex 0.
                if let Some(poly) = self.ui_state.lasso_polygon.as_mut() {
                    poly.push(oxide_types::schematic::Point::new(vx, vy));
                }
                self.sync_lasso_polygon_to_canvas();
                return Task::none();
            }
            // Second click — close and commit. Append the
            // click position as the final vertex so the
            // polygon lands exactly where the user clicked.
            let mut pts = self.ui_state.lasso_polygon.take().unwrap_or_default();
            pts.push(oxide_types::schematic::Point::new(vx, vy));
            if pts.len() >= 3 {
                let poly: Vec<(f64, f64)> = pts.iter().map(|p| (p.x, p.y)).collect();
                if let Some(snapshot) = self.active_render_snapshot() {
                    let filters = self.interaction_state.selection_filters.clone();
                    self.interaction_state.active_canvas_mut().selected =
                        crate::schematic_runtime::hit_test::hit_test_polygon(snapshot, &poly)
                            .into_iter()
                            .filter(|h| {
                                crate::app::handlers::selection_workflow::passes_filter(
                                    h, snapshot, &filters,
                                )
                            })
                            .collect();
                    self.update_selection_info();
                }
            }
            // `lasso_polygon` already drained via `.take()` above;
            // mirror the None into the canvas copy + invalidate
            // the overlay cache.
            self.sync_lasso_polygon_to_canvas();
            return Task::none();
        }
        // Net-colour flood: the user picked a swatch from the
        // Active Bar and is now clicking a wire. Union-find the
        // whole connected net and apply the colour (or clear it
        // if alpha == 0). Colours stay in app state so the
        // .standard_sch round-trips unchanged — Standard has no
        // notion of per-wire override colours.
        if let Some(pending) = self.ui_state.pending_net_color {
            // Snap the click point to the grid before hit
            // testing so the click lands where the pen ghost
            // previewed. Without this the cursor's raw world
            // coords can land a full grid cell off the nearest
            // wire — the visible pen snaps, but the hit target
            // was being missed.
            let (hit_x, hit_y) =
                if self.ui_state.snap_enabled && (self.ui_state.grid_size_mm as f64) > 0.0 {
                    let g = self.ui_state.grid_size_mm as f64;
                    ((world_x / g).round() * g, (world_y / g).round() * g)
                } else {
                    (world_x, world_y)
                };
            // Compute the net's wire uuids while only holding an
            // immutable snapshot borrow, then release it before
            // mutating ui_state.
            let net_wire_uuids: Vec<uuid::Uuid> = match self.active_render_snapshot() {
                None => Vec::new(),
                Some(snapshot) => {
                    // Strict on-wire test: the snapped click
                    // point must lie on a wire segment (point-
                    // to-segment distance < 0.05 mm). The
                    // general `hit_test` uses a 1.5 mm
                    // tolerance so parallel wires on adjacent
                    // grid points could each register; for
                    // net-colour painting we only want the
                    // wire directly under the pen.
                    fn point_on_segment(
                        px: f64,
                        py: f64,
                        ax: f64,
                        ay: f64,
                        bx: f64,
                        by: f64,
                    ) -> bool {
                        let dx = bx - ax;
                        let dy = by - ay;
                        let len2 = dx * dx + dy * dy;
                        if len2 == 0.0 {
                            let ddx = px - ax;
                            let ddy = py - ay;
                            return (ddx * ddx + ddy * ddy).sqrt() < 0.05;
                        }
                        let t = ((px - ax) * dx + (py - ay) * dy) / len2;
                        let t = t.clamp(0.0, 1.0);
                        let cx = ax + t * dx;
                        let cy = ay + t * dy;
                        let ddx = px - cx;
                        let ddy = py - cy;
                        (ddx * ddx + ddy * ddy).sqrt() < 0.05
                    }
                    let hit = snapshot.wires.iter().find_map(|w| {
                        if point_on_segment(hit_x, hit_y, w.start.x, w.start.y, w.end.x, w.end.y) {
                            Some(w.uuid)
                        } else {
                            None
                        }
                    });
                    // Net membership comes from the authoritative
                    // connectivity core (oxide-net), the same one
                    // build_netlist / ERC read. It buckets at 1 µm and
                    // resolves T-junctions by an interior on-segment
                    // test, so the highlight follows the real net —
                    // unlike the old inline union-find here, which
                    // bucketed at 0.01 mm (bleeding across nearly
                    // coincident nets) and only tied junctions sitting
                    // exactly on a wire endpoint (missing true Ts).
                    match hit {
                        Some(wire_uuid) => {
                            match oxide_net::flood_net_elements(snapshot, wire_uuid) {
                                Some(f) => f.wires.into_iter().chain(f.junctions).collect(),
                                None => Vec::new(),
                            }
                        }
                        None => Vec::new(),
                    }
                }
            };
            if !net_wire_uuids.is_empty() {
                // Dry-run the flood to see if anything will
                // actually change; only snapshot + apply when
                // there's a real diff. Clicking the same net
                // twice with the same colour was double-pushing
                // identical snapshots, forcing the user to hit
                // Ctrl+Z twice for a single visible change.
                let mut diff = false;
                for uuid in &net_wire_uuids {
                    if pending.a == 0 {
                        if self.ui_state.wire_color_overrides.contains_key(uuid) {
                            diff = true;
                            break;
                        }
                    } else {
                        match self.ui_state.wire_color_overrides.get(uuid) {
                            Some(c) if *c == pending => {}
                            _ => {
                                diff = true;
                                break;
                            }
                        }
                    }
                }
                if diff {
                    self.ui_state
                        .net_color_undo
                        .push(self.ui_state.wire_color_overrides.clone());
                    for uuid in net_wire_uuids {
                        if pending.a == 0 {
                            self.ui_state.wire_color_overrides.remove(&uuid);
                        } else {
                            self.ui_state.wire_color_overrides.insert(uuid, pending);
                        }
                    }
                    self.interaction_state
                        .active_canvas_mut()
                        .clear_content_cache();
                }
            }
            // Altium-style continuous placement: stay armed
            // until the user right-clicks or presses Escape.
            // Empty-canvas clicks are no-ops; wire clicks keep
            // the pen ready for the next net. Return early so
            // the normal selection path doesn't run and pick
            // up the clicked wire as a selection.
            return Task::none();
        }
        // Z-order reference picker: the user previously chose
        // Bring-To-Front-Of / Send-To-Back-Of on the Active Bar
        // and is now clicking a reference item. Resolve the hit,
        // emit a Reorder command, and clear the picker — matches
        // Altium's "click the object to reference" convention.
        if let Some(picker) = self.ui_state.reorder_picker {
            if let Some(snapshot) = self.active_render_snapshot() {
                let hit = crate::schematic_runtime::hit_test::hit_test(snapshot, world_x, world_y);
                if let Some(reference) = hit {
                    let direction = match picker {
                        super::super::super::state::ReorderPicker::Above => {
                            oxide_engine::ReorderDirection::JustAbove(reference.uuid)
                        }
                        super::super::super::state::ReorderPicker::Below => {
                            oxide_engine::ReorderDirection::JustBelow(reference.uuid)
                        }
                    };
                    let items = self.interaction_state.active_canvas_mut().selected.clone();
                    self.apply_engine_command(
                        oxide_engine::Command::ReorderObjects { items, direction },
                        false,
                        true,
                    );
                }
            }
            self.ui_state.reorder_picker = None;
            self.interaction_state
                .active_canvas_mut()
                .reorder_picker_armed = false;
            self.interaction_state
                .active_canvas_mut()
                .clear_overlay_cache();
            return Task::none();
        }

        // Altium-style placement pause: while the ghost is frozen
        // (TAB pressed, pre-placement form open), canvas clicks are
        // suppressed so the user can edit properties without a
        // stray click dropping an object. `pre_placement` lives on
        // past Resume so the first click after Resume inherits the
        // edited defaults — so key the gate on `placement_paused`,
        // not on `pre_placement.is_some()`.
        if self.interaction_state.active_canvas_mut().placement_paused {
            return Task::none();
        }
        // A click outside the inline editor commits its current value
        // and returns to normal selection — same convention as most
        // IDEs (Escape cancels, click elsewhere confirms).
        if let Some(state) = self.interaction_state.editing_text.take() {
            if state.text != state.original_text {
                let stored = crate::schematic_runtime::text::escape_for_standard(&state.text);
                let cmd = match state.kind {
                    oxide_types::schematic::SelectedKind::Label => {
                        Some(oxide_engine::Command::UpdateText {
                            target: oxide_engine::TextTarget::Label(state.uuid),
                            value: stored,
                        })
                    }
                    oxide_types::schematic::SelectedKind::TextNote => {
                        Some(oxide_engine::Command::UpdateText {
                            target: oxide_engine::TextTarget::TextNote(state.uuid),
                            value: stored,
                        })
                    }
                    _ => None,
                };
                if let Some(cmd) = cmd {
                    self.apply_engine_command(cmd, false, true);
                }
            }
            return Task::none();
        }
        let (wx, wy) = if self.ui_state.snap_enabled {
            let gs = self.ui_state.grid_size_mm as f64;
            ((world_x / gs).round() * gs, (world_y / gs).round() * gs)
        } else {
            (world_x, world_y)
        };

        match self.interaction_state.current_tool {
            Tool::Wire => {
                let pt = oxide_types::schematic::Point::new(wx, wy);
                if !self.interaction_state.wire_drawing {
                    self.interaction_state.wire_drawing = true;
                    self.interaction_state.wire_points.clear();
                    self.interaction_state.wire_points.push(pt);
                    self.interaction_state.active_canvas_mut().wire_preview =
                        self.interaction_state.wire_points.clone();
                    self.interaction_state.active_canvas_mut().drawing_mode = true;
                    self.interaction_state.active_canvas_mut().tool_preview = None;
                } else if let Some(&start) = self.interaction_state.wire_points.last() {
                    let segments = constrain_segments(start, pt, self.interaction_state.draw_mode);
                    let mut wire_commands = Vec::new();
                    for seg in &segments {
                        let wire = oxide_types::schematic::Wire {
                            uuid: uuid::Uuid::new_v4(),
                            start: seg.0,
                            end: seg.1,
                            stroke_width: 0.0,
                        };
                        wire_commands.push(oxide_engine::Command::PlaceWireSegment { wire });
                    }
                    if !wire_commands.is_empty() {
                        self.apply_engine_commands(wire_commands, false, false);
                    }
                    let end_pt = segments.last().map(|s| s.1).unwrap_or(pt);
                    self.interaction_state.wire_points = vec![end_pt];
                    self.interaction_state.active_canvas_mut().wire_preview = vec![end_pt];
                }
            }
            Tool::Bus => {
                let pt = oxide_types::schematic::Point::new(wx, wy);
                if !self.interaction_state.wire_drawing {
                    self.interaction_state.wire_drawing = true;
                    self.interaction_state.wire_points.clear();
                    self.interaction_state.wire_points.push(pt);
                    self.interaction_state.active_canvas_mut().wire_preview =
                        self.interaction_state.wire_points.clone();
                    self.interaction_state.active_canvas_mut().drawing_mode = true;
                    self.interaction_state.active_canvas_mut().tool_preview = None;
                } else if let Some(&start) = self.interaction_state.wire_points.last() {
                    let segments = constrain_segments(start, pt, self.interaction_state.draw_mode);
                    let mut bus_commands = Vec::new();
                    for seg in &segments {
                        let bus = oxide_types::schematic::Bus {
                            uuid: uuid::Uuid::new_v4(),
                            start: seg.0,
                            end: seg.1,
                        };
                        bus_commands.push(oxide_engine::Command::PlaceBus { bus });
                    }
                    if !bus_commands.is_empty() {
                        self.apply_engine_commands(bus_commands, false, false);
                    }
                    let end_pt = segments.last().map(|s| s.1).unwrap_or(pt);
                    self.interaction_state.wire_points = vec![end_pt];
                    self.interaction_state.active_canvas_mut().wire_preview = vec![end_pt];
                }
            }
            Tool::Component if self.interaction_state.pending_power.is_some() => {
                if let Some((ref net_name, ref lib_id)) = self.interaction_state.pending_power {
                    let sym = oxide_types::schematic::Symbol {
                        uuid: uuid::Uuid::new_v4(),
                        lib_id: lib_id.clone(),
                        reference: "#PWR?".to_string(),
                        value: net_name.clone(),
                        footprint: String::new(),
                        datasheet: String::new(),
                        position: oxide_types::schematic::Point::new(wx, wy),
                        rotation: 0.0,
                        mirror_x: false,
                        mirror_y: false,
                        unit: 1,
                        is_power: true,
                        ref_text: None,
                        val_text: Some(oxide_types::schematic::TextProp {
                            position: oxide_types::schematic::Point::new(wx, wy - 1.27),
                            rotation: 0.0,
                            font_size: oxide_types::schematic::SCHEMATIC_TEXT_MM,
                            justify_h: oxide_types::schematic::HAlign::Center,
                            justify_v: oxide_types::schematic::VAlign::default(),
                            hidden: false,
                        }),
                        fields_autoplaced: true,
                        fields_user_placed: false,
                        dnp: false,
                        in_bom: false,
                        on_board: true,
                        exclude_from_sim: false,
                        locked: false,
                        fields: std::collections::HashMap::new(),
                        custom_properties: Vec::new(),
                        pin_uuids: std::collections::HashMap::new(),
                        instances: Vec::new(),
                        library_id: None,
                        row_id: None,
                        library_version: String::new(),
                    };
                    self.apply_engine_command(
                        oxide_engine::Command::PlaceSymbol { symbol: sym },
                        false,
                        false,
                    );
                }
            }
            Tool::Component => {
                let _ = self.place_selected_component(wx, wy);
            }
            Tool::NoConnect => {
                let nc = oxide_types::schematic::NoConnect {
                    uuid: uuid::Uuid::new_v4(),
                    position: oxide_types::schematic::Point::new(wx, wy),
                };
                self.apply_engine_command(
                    oxide_engine::Command::PlaceNoConnect { no_connect: nc },
                    false,
                    false,
                );
            }
            Tool::BusEntry => {
                let be = oxide_types::schematic::BusEntry {
                    uuid: uuid::Uuid::new_v4(),
                    position: oxide_types::schematic::Point::new(wx, wy),
                    size: (2.54, 2.54),
                };
                self.apply_engine_command(
                    oxide_engine::Command::PlaceBusEntry { bus_entry: be },
                    false,
                    false,
                );
            }
            Tool::Line => {
                // Two-click: anchor → commit. First click
                // seeds shape_anchor; second click emits
                // SchDrawing::Line and re-arms for the next
                // line (matches Altium's stay-in-tool flow).
                let (pp_w, _) = pre_placement_shape(&self.document_state);
                let p = oxide_types::schematic::Point::new(wx, wy);
                match self.interaction_state.shape_anchor.take() {
                    None => {
                        self.interaction_state.shape_anchor = Some(p);
                        self.interaction_state.active_canvas_mut().shape_anchor =
                            Some((p, crate::canvas::ShapePreviewKind::Line));
                        self.interaction_state
                            .active_canvas_mut()
                            .clear_overlay_cache();
                    }
                    Some(start) => {
                        let drawing = oxide_types::schematic::SchDrawing::Line {
                            uuid: uuid::Uuid::new_v4(),
                            start,
                            end: p,
                            width: pp_w,
                            stroke_color: None,
                        };
                        self.apply_engine_command(
                            oxide_engine::Command::PlaceSchDrawing { drawing },
                            false,
                            false,
                        );
                        // Re-arm with the just-placed endpoint
                        // as the new anchor so chained segments
                        // share vertices.
                        self.interaction_state.shape_anchor = Some(p);
                        self.interaction_state.active_canvas_mut().shape_anchor =
                            Some((p, crate::canvas::ShapePreviewKind::Line));
                        self.interaction_state
                            .active_canvas_mut()
                            .clear_overlay_cache();
                    }
                }
            }
            Tool::Rectangle => {
                // Two-click: corner → opposite-corner →
                // SchDrawing::Rect. Rearms blank for the
                // next rect.
                let (pp_w, pp_fill) = pre_placement_shape(&self.document_state);
                let p = oxide_types::schematic::Point::new(wx, wy);
                match self.interaction_state.shape_anchor.take() {
                    None => {
                        self.interaction_state.shape_anchor = Some(p);
                        self.interaction_state.active_canvas_mut().shape_anchor =
                            Some((p, crate::canvas::ShapePreviewKind::Rect));
                        self.interaction_state
                            .active_canvas_mut()
                            .clear_overlay_cache();
                    }
                    Some(start) => {
                        let drawing = oxide_types::schematic::SchDrawing::Rect {
                            uuid: uuid::Uuid::new_v4(),
                            start,
                            end: p,
                            width: pp_w,
                            fill: pp_fill,
                            stroke_color: None,
                        };
                        self.apply_engine_command(
                            oxide_engine::Command::PlaceSchDrawing { drawing },
                            false,
                            false,
                        );
                        self.interaction_state.shape_anchor = None;
                        self.interaction_state.active_canvas_mut().shape_anchor = None;
                        self.interaction_state
                            .active_canvas_mut()
                            .clear_overlay_cache();
                    }
                }
            }
            Tool::Circle => {
                // Two-click: center → edge-point → commit as
                // SchDrawing::Circle with radius = |edge-center|.
                let (pp_w, pp_fill) = pre_placement_shape(&self.document_state);
                let p = oxide_types::schematic::Point::new(wx, wy);
                match self.interaction_state.shape_anchor.take() {
                    None => {
                        self.interaction_state.shape_anchor = Some(p);
                        self.interaction_state.active_canvas_mut().shape_anchor =
                            Some((p, crate::canvas::ShapePreviewKind::Circle));
                        self.interaction_state
                            .active_canvas_mut()
                            .clear_overlay_cache();
                    }
                    Some(center) => {
                        let dx = p.x - center.x;
                        let dy = p.y - center.y;
                        let radius = (dx * dx + dy * dy).sqrt();
                        if radius > 0.01 {
                            let drawing = oxide_types::schematic::SchDrawing::Circle {
                                uuid: uuid::Uuid::new_v4(),
                                center,
                                radius,
                                width: pp_w,
                                fill: pp_fill,
                                stroke_color: None,
                            };
                            self.apply_engine_command(
                                oxide_engine::Command::PlaceSchDrawing { drawing },
                                false,
                                false,
                            );
                        }
                        self.interaction_state.shape_anchor = None;
                        self.interaction_state.active_canvas_mut().shape_anchor = None;
                        self.interaction_state
                            .active_canvas_mut()
                            .clear_overlay_cache();
                    }
                }
            }
            Tool::Arc => {
                // 3-click arc: start → mid → end.
                let (pp_w, pp_fill) = pre_placement_shape(&self.document_state);
                let p = oxide_types::schematic::Point::new(wx, wy);
                self.interaction_state.arc_points.push(p);
                if self.interaction_state.arc_points.len() >= 3 {
                    let pts = std::mem::take(&mut self.interaction_state.arc_points);
                    let drawing = oxide_types::schematic::SchDrawing::Arc {
                        uuid: uuid::Uuid::new_v4(),
                        start: pts[0],
                        mid: pts[1],
                        end: pts[2],
                        width: pp_w,
                        fill: pp_fill,
                        stroke_color: None,
                    };
                    self.apply_engine_command(
                        oxide_engine::Command::PlaceSchDrawing { drawing },
                        false,
                        false,
                    );
                }
                self.interaction_state.active_canvas_mut().arc_points =
                    self.interaction_state.arc_points.clone();
                self.interaction_state
                    .active_canvas_mut()
                    .clear_overlay_cache();
            }
            Tool::Polyline => {
                // Click-by-click polyline. Enter / double-click commits.
                let p = oxide_types::schematic::Point::new(wx, wy);
                self.interaction_state.polyline_points.push(p);
                self.interaction_state.active_canvas_mut().polyline_points =
                    self.interaction_state.polyline_points.clone();
                self.interaction_state
                    .active_canvas_mut()
                    .clear_overlay_cache();
            }
            Tool::Text => {
                let note_text = self
                    .document_state
                    .panel_ctx
                    .pre_placement
                    .as_ref()
                    .map(|pp| pp.label_text.clone())
                    .unwrap_or_else(|| "Text".to_string());
                let tn = oxide_types::schematic::TextNote {
                    uuid: uuid::Uuid::new_v4(),
                    text: note_text,
                    position: oxide_types::schematic::Point::new(wx, wy),
                    rotation: 0.0,
                    font_size: oxide_types::schematic::SCHEMATIC_TEXT_MM,
                    justify_h: oxide_types::schematic::HAlign::Left,
                    justify_v: oxide_types::schematic::VAlign::default(),
                };
                self.apply_engine_command(
                    oxide_engine::Command::PlaceTextNote { text_note: tn },
                    false,
                    false,
                );
                self.interaction_state.current_tool = Tool::Select;
            }
            Tool::Label => {
                // Place net / global / hierarchical label depending on
                // pending_port state. Default: net label named "NET".
                let (label_type, shape, default_text) =
                    if let Some((lt, shape)) = self.interaction_state.pending_port.clone() {
                        let default = match lt {
                            oxide_types::schematic::LabelType::Global => "PORT",
                            oxide_types::schematic::LabelType::Hierarchical => "SHEET",
                            _ => "NET",
                        };
                        (lt, shape, default.to_string())
                    } else {
                        (
                            oxide_types::schematic::LabelType::Net,
                            String::new(),
                            "NET".to_string(),
                        )
                    };
                let text = self
                    .document_state
                    .panel_ctx
                    .pre_placement
                    .as_ref()
                    .map(|pp| pp.label_text.trim().to_string())
                    .filter(|s| !s.is_empty())
                    .unwrap_or(default_text);
                // Pick up the rotation / font size / justification
                // the user edited in the TAB pre-placement form so
                // the first click matches what they configured.
                let (pp_rot, pp_fs_mm, pp_justify_h, pp_justify_v) = self
                    .document_state
                    .panel_ctx
                    .pre_placement
                    .as_ref()
                    .map(|pp| {
                        (
                            pp.rotation,
                            pp.font_size_pt as f64 * oxide_types::schematic::SCHEMATIC_PT_TO_MM,
                            pp.justify_h,
                            pp.justify_v,
                        )
                    })
                    .unwrap_or((
                        0.0,
                        oxide_types::schematic::SCHEMATIC_TEXT_MM,
                        oxide_types::schematic::HAlign::Left,
                        oxide_types::schematic::VAlign::Bottom,
                    ));
                let label = oxide_types::schematic::Label {
                    uuid: uuid::Uuid::new_v4(),
                    text,
                    position: oxide_types::schematic::Point::new(wx, wy),
                    rotation: pp_rot,
                    label_type,
                    shape,
                    font_size: pp_fs_mm,
                    justify: pp_justify_h,
                    justify_v: pp_justify_v,
                };
                self.apply_engine_command(
                    oxide_engine::Command::PlaceLabel { label },
                    false,
                    false,
                );
            }
            _ => {
                return self.handle_selection_request(selection_request::SelectionRequest::HitAt {
                    world_x,
                    world_y,
                });
            }
        }
        Task::none()
    }
}
