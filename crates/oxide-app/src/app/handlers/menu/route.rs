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
                                            back_drill_depth_um: None,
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
            // ── S4 (seamless-UX plan) — engine→GUI surfaces ──
            MenuMessage::RouteBackdrill => {
                self.handle_backdrill_report();
                Some(Task::none())
            }
            MenuMessage::RouteStitchVias => {
                self.handle_stitch_vias();
                Some(Task::none())
            }
            MenuMessage::DesignSplitPlanes => {
                // The PCB panel's SplitPlane mode IS the split-plane
                // editor's list surface (S2); the menu lands the user
                // directly in it.
                self.interaction_state.pcb_panel_mode = 4;
                Some(self.show_panel(crate::panels::PanelKind::Pcb))
            }
            MenuMessage::DesignPanelize => {
                self.handle_panelize_board();
                Some(Task::none())
            }
            _ => None,
        }
    }

    /// S4.1 — back-drill report + **geometry commit** (P1 #1): runs
    /// `oxide-physics`' back-drill calculation over the board's vias +
    /// stackup, surfaces the summary in the Messages panel, AND writes
    /// each targeted via's `back_drill_depth_um` onto the board so the
    /// committed stub removal survives save/reload and shows in the
    /// Properties panel's via branch (AD's back-drilling workflow).
    fn handle_backdrill_report(&mut self) {
        let Some(board) = self.active_pcb().cloned() else {
            return;
        };
        if board.vias.is_empty() {
            crate::diagnostics::log_info("Back-drill: no vias on the board — nothing to analyse.");
            return;
        }
        let vias: Vec<oxide_physics::BackdrillViaInput> = board
            .vias
            .iter()
            .map(|v| oxide_physics::BackdrillViaInput {
                position: oxide_physics::ViaCoord {
                    x: v.position.x,
                    y: v.position.y,
                },
                net_id: v.net,
                diameter_um: (v.diameter * 1000.0).round() as i64,
                drill_um: (v.drill * 1000.0).round() as i64,
            })
            .collect();
        // High-speed nets: the design's own naming convention decides
        // (DDR*/USB*/PCIe*/Ethernet/HDMI/LVDS/MIPI prefixes) — the
        // rule wizard's net classes can scope this later.
        let is_high_speed = |name: &str| {
            let n = name.to_ascii_uppercase();
            [
                "DDR", "USB", "PCIE", "ETHERNET", "HDMI", "LVDS", "MIPI", "SATA",
            ]
            .iter()
            .any(|p| n.starts_with(p))
        };
        let high_speed: Vec<u32> = board
            .nets
            .iter()
            .filter(|net| is_high_speed(&net.name))
            .map(|net| net.number)
            .collect();
        let stackup = oxide_physics::stackup::LayerStackup::default();
        let summary = oxide_physics::calculate_backdrilling(&vias, &stackup, &high_speed, 250, 200);
        crate::diagnostics::log_info(format!(
            "Back-drill: {}/{} high-speed via stubs exceed 250 µm — {} \
             back-drilled (oversize 200 µm), max residual stub {} µm.",
            summary.total_stubs_identified,
            high_speed.len(),
            summary.total_backdrilled,
            summary.max_residual_stub_um,
        ));
        // ── Geometry commit ── write each target's depth onto its via.
        let Some(engine) = self.active_pcb_engine_mut() else {
            return;
        };
        let mut committed_board = engine.board().clone();
        let mut committed = 0usize;
        for target in &summary.targets {
            for via in committed_board.vias.iter_mut() {
                if via.net == target.net_id
                    && (via.position.x - target.position.x).abs() < 1e-6
                    && (via.position.y - target.position.y).abs() < 1e-6
                {
                    via.back_drill_depth_um = Some(target.drill_depth_um);
                    committed += 1;
                    break;
                }
            }
        }
        if committed > 0 {
            drop(engine.execute(oxide_engine::PcbCommand::ReplaceBoard {
                board: committed_board,
            }));
            crate::diagnostics::log_info(format!(
                "Back-drill: committed {committed} via back-drill depth(s) onto the board."
            ));
        }
    }

    /// S4.3 — via stitching: place a through-via at every junction of
    /// the selected nets' track runs (or every net when nothing is
    /// selected), so plane layers stitch across routing channels.
    fn handle_stitch_vias(&mut self) {
        let Some(engine) = self.active_pcb_engine_mut() else {
            return;
        };
        // Nets to stitch: the selected items' nets, else all nets that
        // have at least two segments.
        let selected_nets: Vec<u32> = engine
            .selected_items()
            .iter()
            .filter_map(|item| match item.kind {
                oxide_engine::SelectedPcbKind::Segment | oxide_engine::SelectedPcbKind::Via => {
                    let board = engine.board();
                    if item.kind == oxide_engine::SelectedPcbKind::Segment {
                        board
                            .segments
                            .iter()
                            .find(|s| s.uuid == item.uuid)
                            .map(|s| s.net)
                    } else {
                        board
                            .vias
                            .iter()
                            .find(|v| v.uuid == item.uuid)
                            .map(|v| v.net)
                    }
                }
                _ => None,
            })
            .collect();
        let all_layers: Vec<String> = engine
            .board()
            .layers
            .iter()
            .map(|l| l.name.clone())
            .collect();
        let candidate_nets: Vec<u32> = if selected_nets.is_empty() {
            engine
                .board()
                .segments
                .iter()
                .map(|s| s.net)
                .collect::<std::collections::BTreeSet<_>>()
                .into_iter()
                .collect()
        } else {
            selected_nets
        };
        let mut added = 0usize;
        for &net in candidate_nets.iter() {
            // Clone the net's segments — `execute` needs `&mut engine`
            // inside the loop, so held references would conflict.
            let segs: Vec<oxide_types::pcb::Segment> = engine
                .board()
                .segments
                .iter()
                .filter(|s| s.net == net)
                .cloned()
                .collect();
            if segs.len() < 2 {
                continue;
            }
            // Junction = an endpoint shared by two segments of the net.
            for (i, a) in segs.iter().enumerate() {
                for b in segs.iter().skip(i + 1) {
                    let junction = [a.end, a.start].into_iter().find(|p| {
                        (p.x - b.end.x).abs() < 1e-6 && (p.y - b.end.y).abs() < 1e-6
                            || (p.x - b.start.x).abs() < 1e-6 && (p.y - b.start.y).abs() < 1e-6
                    });
                    let Some(junction) = junction else {
                        continue;
                    };
                    let near_via = engine.board().vias.iter().any(|v| {
                        (v.position.x - junction.x).abs() < 0.25
                            && (v.position.y - junction.y).abs() < 0.25
                    });
                    if near_via {
                        continue;
                    }
                    let via = oxide_types::pcb::Via {
                        uuid: uuid::Uuid::new_v4(),
                        position: junction,
                        diameter: 0.5,
                        drill: 0.25,
                        layers: all_layers.clone(),
                        net,
                        via_type: oxide_types::pcb::ViaType::Through,
                        back_drill_depth_um: None,
                        via_type: oxide_types::pcb::ViaType::Through,
                        via_span: None,
                    };
                    if engine
                        .execute(oxide_engine::PcbCommand::AddVia { via })
                        .is_ok()
                    {
                        added += 1;
                    }
                }
            }
        }
        self.interaction_state.pcb_canvas.clear_content_cache();
        crate::diagnostics::log_info(format!(
            "Via stitching: placed {added} stitching via(s) across {} net(s).",
            candidate_nets.len()
        ));
        self.refresh_panel_ctx();
    }

    /// S4.4 — board panelization: `oxide-output`'s step-&-repeat
    /// layout (rails, tooling holes, fiducials, V-scores) over the
    /// board's bounding box; the summary lands in the Messages panel.
    fn handle_panelize_board(&mut self) {
        let Some(board) = self.active_pcb().cloned() else {
            return;
        };
        // Board bounding box from the outline (default 100×80 mm when
        // the outline is empty).
        let (w, h) = if board.outline.len() >= 2 {
            let xs: Vec<f64> = board.outline.iter().map(|p| p.x).collect();
            let ys: Vec<f64> = board.outline.iter().map(|p| p.y).collect();
            let (xmin, xmax) = xs
                .iter()
                .fold((f64::MAX, f64::MIN), |(a, b), &x| (a.min(x), b.max(x)));
            let (ymin, ymax) = ys
                .iter()
                .fold((f64::MAX, f64::MIN), |(a, b), &y| (a.min(y), b.max(y)));
            ((xmax - xmin).max(1.0), (ymax - ymin).max(1.0))
        } else {
            (100.0, 80.0)
        };
        let layout = oxide_output::PanelLayout::create_step_and_repeat(w, h, 2, 2, 2.0, 2.0, 5.0);
        let violations = layout.validate();
        crate::diagnostics::log_info(format!(
            "Panelized: 2×2 step-and-repeat of {w:.1}×{h:.1} mm boards — {} \
             instances, {} V-score lines, {} tooling holes, {} fiducials, {} \
             violation(s).",
            layout.boards.len(),
            layout.v_score_lines.len(),
            layout.tooling_holes.len(),
            layout.fiducials.len(),
            violations.len(),
        ));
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
