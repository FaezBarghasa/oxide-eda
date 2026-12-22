use iced::Task;

use super::super::super::menu_bar::MenuMessage;
use super::super::super::*;

impl Oxide {
    pub(super) fn handle_menu_route_command(&mut self, msg: &MenuMessage) -> Option<Task<Message>> {
        match msg {
            MenuMessage::RouteInteractive => {
                self.interaction_state.current_tool = Tool::Wire;
                self.interaction_state
                    .pcb_canvas
                    .set_routing_mode(oxide_router::interactive::RoutingMode::PushAndShove);
                crate::diagnostics::log_info("Interactive Routing: Push-and-Shove enabled");
                Some(Task::none())
            }
            MenuMessage::RouteDiffPair => {
                self.interaction_state.current_tool = Tool::Wire;
                self.interaction_state
                    .pcb_canvas
                    .set_routing_mode(oxide_router::interactive::RoutingMode::DifferentialPair);
                crate::diagnostics::log_info("Interactive Routing: Differential Pair mode enabled");
                Some(Task::none())
            }
            MenuMessage::RouteMulti => {
                self.interaction_state.current_tool = Tool::Wire;
                self.interaction_state
                    .pcb_canvas
                    .set_routing_mode(oxide_router::interactive::RoutingMode::WalkAround);
                crate::diagnostics::log_info(
                    "Interactive Routing: Walkaround / Multi-route enabled",
                );
                Some(Task::none())
            }
            MenuMessage::RouteLengthTuning => {
                self.interaction_state.current_tool = Tool::Wire;
                let active_net = self.interaction_state.pcb_canvas.routing_net.get();
                let target_um = self
                    .active_pcb()
                    .map(|board| {
                        let mut by_net: std::collections::HashMap<u32, f64> =
                            std::collections::HashMap::new();
                        for seg in &board.segments {
                            let len_mm = (seg.end.x - seg.start.x).hypot(seg.end.y - seg.start.y);
                            *by_net.entry(seg.net).or_insert(0.0) += len_mm;
                        }
                        let longest_mm = by_net.values().copied().fold(0.0_f64, f64::max);
                        let net_mm = by_net.get(&active_net).copied().unwrap_or(0.0);
                        let chosen_mm = longest_mm.max(net_mm);
                        if chosen_mm > 1.0 {
                            (chosen_mm * 1000.0).round() as i64
                        } else {
                            15_000
                        }
                    })
                    .unwrap_or(15_000);
                self.interaction_state
                    .pcb_canvas
                    .enable_length_tuning(target_um, 500);
                crate::diagnostics::log_info(format!(
                    "Interactive Length Tuning enabled (Target: {:.2}mm, Tol: ±0.50mm)",
                    target_um as f64 / 1000.0
                ));
                Some(Task::none())
            }
            MenuMessage::RouteAutoRoute => {
                if let Some(mut board) = self.active_pcb().cloned() {
                    let rules =
                        std::sync::Arc::new(oxide_rules::ConstraintManager::standard_default());
                    let spatial = std::sync::Arc::new(oxide_router::SpatialIndex::build(&board));
                    let mut autorouter =
                        oxide_router::topology::TopologicalAutorouter::new(rules, spatial);
                    let _map = autorouter.build_topological_map(&board);
                    let net_ids: Vec<u32> = board.nets.iter().map(|n| n.number).collect();
                    let results = autorouter.route_board(&mut board, &net_ids);
                    let count = results.len();
                    crate::diagnostics::log_info(format!(
                        "Topological autorouting complete: {count} routes established."
                    ));
                    if let Some(engine) = self.active_pcb_engine_mut() {
                        drop(engine.execute(oxide_engine::PcbCommand::ReplaceBoard { board }));
                    }
                    self.sync_pcb_canvas_from_visible_board();
                    self.interaction_state.pcb_canvas.clear_content_cache();
                }
                Some(Task::none())
            }
            MenuMessage::RouteFanoutBga => {
                if let Some(mut board) = self.active_pcb().cloned() {
                    let mut spatial = oxide_router::SpatialIndex::build(&board);
                    let mut fanouts_added = 0;
                    let candidate_offsets = [
                        (0.35, 0.35),
                        (-0.35, 0.35),
                        (0.35, -0.35),
                        (-0.35, -0.35),
                        (0.45, 0.0),
                        (-0.45, 0.0),
                    ];
                    let mut new_segments = Vec::new();
                    let mut new_vias = Vec::new();
                    for fp in &board.footprints {
                        if fp.pads.len() >= 8 {
                            let rad = fp.rotation.to_radians();
                            let (cos_r, sin_r) = (rad.cos(), rad.sin());
                            for pad in &fp.pads {
                                if let Some(pad_net) = &pad.net
                                    && pad_net.number > 0
                                {
                                    let lx = pad.position.x;
                                    let ly = pad.position.y;
                                    let px = fp.position.x + lx * cos_r - ly * sin_r;
                                    let py = fp.position.y + lx * sin_r + ly * cos_r;
                                    let chosen = candidate_offsets.iter().find_map(|&(ox, oy)| {
                                        let vx = px + ox;
                                        let vy = py + oy;
                                        let via_bbox =
                                            oxide_router::geometry::BoundingBox::from_center_radius(
                                                oxide_router::geometry::Point2D::from_mm(vx, vy),
                                                300,
                                            );
                                        // Component-boundary objects
                                        // (net_id=None, 5 mm radius around
                                        // the footprint) are not copper —
                                        // ignoring them is what makes
                                        // via-in-pad escape possible at
                                        // all; every copper object still
                                        // blocks the candidate.
                                        let copper_free = |layer: u8| {
                                            spatial
                                                .check_collision_on_layer(
                                                    &via_bbox,
                                                    layer,
                                                    &[pad_net.number],
                                                )
                                                .iter()
                                                .all(|o| {
                                                    o.object_type
                                                        == oxide_router::geometry::rtree::SpatialObjectType::Component
                                                })
                                        };
                                        if copper_free(0) && copper_free(31) {
                                            Some((vx, vy))
                                        } else {
                                            None
                                        }
                                    });
                                    if let Some((via_x, via_y)) = chosen {
                                        let seg = oxide_types::pcb::Segment {
                                            uuid: uuid::Uuid::new_v4(),
                                            start: oxide_types::pcb::Point::new(px, py),
                                            end: oxide_types::pcb::Point::new(via_x, via_y),
                                            width: 0.15,
                                            layer: "F.Cu".to_string(),
                                            net: pad_net.number,
                                        };
                                        let via = oxide_types::pcb::Via {
                                            uuid: uuid::Uuid::new_v4(),
                                            position: oxide_types::pcb::Point::new(via_x, via_y),
                                            diameter: 0.45,
                                            drill: 0.2,
                                            layers: vec!["F.Cu".to_string(), "B.Cu".to_string()],
                                            net: pad_net.number,
                                            via_type: oxide_types::pcb::ViaType::Through,
                                            via_span: None,
                                        };
                                        new_segments.push(seg);
                                        new_vias.push(via);
                                        fanouts_added += 1;
                                    }
                                }
                            }
                        }
                    }
                    let _ = &mut spatial;
                    board.segments.extend(new_segments);
                    board.vias.extend(new_vias);
                    crate::diagnostics::log_info(format!(
                        "BGA escape fanout complete: {fanouts_added} DRC-checked escape vias generated."
                    ));
                    if let Some(engine) = self.active_pcb_engine_mut() {
                        drop(engine.execute(oxide_engine::PcbCommand::ReplaceBoard { board }));
                    }
                    self.sync_pcb_canvas_from_visible_board();
                    self.interaction_state.pcb_canvas.clear_content_cache();
                }
                Some(Task::none())
            }
            MenuMessage::RouteTeardrops => {
                if let Some(mut board) = self.active_pcb().cloned() {
                    let added =
                        oxide_router::copper_pour::TeardropGenerator::apply_teardrops_to_board(
                            &mut board,
                        );
                    crate::diagnostics::log_info(format!(
                        "Applied {added} teardrop fillets across board."
                    ));
                    if let Some(engine) = self.active_pcb_engine_mut() {
                        drop(engine.execute(oxide_engine::PcbCommand::ReplaceBoard { board }));
                    }
                    self.sync_pcb_canvas_from_visible_board();
                    self.interaction_state.pcb_canvas.clear_content_cache();
                }
                Some(Task::none())
            }
            MenuMessage::RouteUnrouteAll => {
                if let Some(mut board) = self.active_pcb().cloned() {
                    board.segments.clear();
                    board.vias.clear();
                    if let Some(engine) = self.active_pcb_engine_mut() {
                        drop(engine.execute(oxide_engine::PcbCommand::ReplaceBoard { board }));
                        crate::diagnostics::log_info("Unrouted all board tracks and vias.");
                    }
                }
                self.sync_pcb_canvas_from_visible_board();
                self.interaction_state.pcb_canvas.clear_content_cache();
                Some(Task::none())
            }
            MenuMessage::RouteUnrouteNet => {
                let net_to_unroute = self.interaction_state.pcb_canvas.routing_net.get();
                if net_to_unroute > 0
                    && let Some(mut board) = self.active_pcb().cloned()
                {
                    board.segments.retain(|s| s.net != net_to_unroute);
                    board.vias.retain(|v| v.net != net_to_unroute);
                    if let Some(engine) = self.active_pcb_engine_mut() {
                        drop(engine.execute(oxide_engine::PcbCommand::ReplaceBoard { board }));
                        crate::diagnostics::log_info(format!("Unrouted net {net_to_unroute}."));
                    }
                }
                self.sync_pcb_canvas_from_visible_board();
                self.interaction_state.pcb_canvas.clear_content_cache();
                Some(Task::none())
            }
            MenuMessage::RouteCorner45 => {
                self.interaction_state
                    .pcb_canvas
                    .set_corner_mode(oxide_router::CornerMode::FortyFiveDeg);
                crate::diagnostics::log_info("Corner mode set to 45° Mitred");
                Some(Task::none())
            }
            MenuMessage::RouteCornerRounded => {
                self.interaction_state
                    .pcb_canvas
                    .set_corner_mode(oxide_router::CornerMode::FortyFiveArc);
                crate::diagnostics::log_info("Corner mode set to Rounded (Arc)");
                Some(Task::none())
            }
            MenuMessage::PlacePcbVia => {
                self.interaction_state.current_tool = Tool::Circle;
                crate::diagnostics::log_info("Place Via armed: click on PCB canvas to place via");
                Some(Task::none())
            }
            MenuMessage::CycleViaType => {
                use oxide_types::pcb::ViaType;
                self.interaction_state.via_type = match self.interaction_state.via_type {
                    ViaType::Through => ViaType::Blind,
                    ViaType::Blind => ViaType::Buried,
                    ViaType::Buried => ViaType::Micro,
                    ViaType::Micro => ViaType::Through,
                };
                crate::diagnostics::log_info(format!(
                    "Via type cycled to {:?}",
                    self.interaction_state.via_type
                ));
                Some(Task::none())
            }
            MenuMessage::PlacePcbPad => {
                self.interaction_state.current_tool = Tool::Component;
                crate::diagnostics::log_info(
                    "Place Footprint/Pad armed: click on PCB canvas to place",
                );
                Some(Task::none())
            }
            MenuMessage::PlacePcbPolygon => {
                self.interaction_state.current_tool = Tool::Polyline;
                self.ui_state.lasso_polygon = Some(Vec::new());
                crate::diagnostics::log_info(
                    "Place Copper Polygon Zone armed: click 3+ corners on PCB canvas",
                );
                Some(Task::none())
            }
            MenuMessage::RepourPolygons => {
                self.handle_repour_polygons();
                Some(Task::none())
            }
            _ => None,
        }
    }

    /// Repour all copper zones on the active PCB: validates island area via
    /// `CopperPourEngine::is_valid_island` and normalizes thermal-relief settings
    /// atomically via `PcbCommand::ReplaceBoard`.
    pub(crate) fn handle_repour_polygons(&mut self) {
        let Some(mut board) = self.active_pcb().cloned() else {
            return;
        };
        let mut poured_zones = Vec::with_capacity(board.zones.len());
        let mut removed_islands = 0usize;
        for z in &board.zones {
            let poured_outlines = oxide_router::copper_pour::CopperPourEngine::pour_zone(&board, z);
            if poured_outlines.is_empty() {
                removed_islands += 1;
                continue;
            }
            for (idx, outline) in poured_outlines.into_iter().enumerate() {
                let pts: Vec<oxide_router::geometry::Point2D> = outline
                    .iter()
                    .map(|p| oxide_router::geometry::Point2D::from_mm(p.x, p.y))
                    .collect();
                if oxide_router::copper_pour::CopperPourEngine::is_valid_island(&pts, 1_000_000) {
                    let mut cloned = z.clone();
                    if idx > 0 {
                        cloned.uuid = uuid::Uuid::new_v4();
                    }
                    cloned.outline = outline;
                    if cloned.fill_type.is_empty() {
                        cloned.fill_type = "solid".to_string();
                    }
                    if cloned.thermal_gap <= 0.0 {
                        cloned.thermal_gap = 0.25;
                    }
                    if cloned.thermal_width <= 0.0 {
                        cloned.thermal_width = 0.25;
                    }
                    poured_zones.push(cloned);
                } else {
                    removed_islands += 1;
                }
            }
        }
        let valid_zones = poured_zones.len();
        board.zones = poured_zones;
        self.apply_pcb_command(oxide_engine::PcbCommand::ReplaceBoard { board });
        crate::diagnostics::log_info(format!(
            "Repoured {valid_zones} copper polygon zone(s); pruned {removed_islands} dead island(s)."
        ));
    }
}
