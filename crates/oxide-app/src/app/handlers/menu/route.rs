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
                        drop(engine.execute(oxide_engine::PcbCommand::ReplaceBoard {
                            board: Box::new(board),
                        }));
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
                                            back_drill_depth_um: None,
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
                        drop(engine.execute(oxide_engine::PcbCommand::ReplaceBoard {
                            board: Box::new(board),
                        }));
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
                        drop(engine.execute(oxide_engine::PcbCommand::ReplaceBoard {
                            board: Box::new(board),
                        }));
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
                        drop(engine.execute(oxide_engine::PcbCommand::ReplaceBoard {
                            board: Box::new(board),
                        }));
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
                        drop(engine.execute(oxide_engine::PcbCommand::ReplaceBoard {
                            board: Box::new(board),
                        }));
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
            MenuMessage::DesignPanelizePreview => {
                self.handle_panelize_preview();
                Some(Task::none())
            }
            MenuMessage::DesignCreateRoom => {
                self.handle_create_room(false);
                Some(Task::none())
            }
            MenuMessage::DesignCreateChannelRoom => {
                self.handle_create_room(true);
                Some(Task::none())
            }
            MenuMessage::DesignCreateXSignal => {
                self.handle_create_xsignal();
                Some(Task::none())
            }
            MenuMessage::DesignCreateUnion => {
                self.handle_create_union();
                Some(Task::none())
            }
            MenuMessage::DesignCreateSplitPlane => {
                self.handle_create_split_plane();
                Some(Task::none())
            }
            MenuMessage::DesignToggleBoardInsight => {
                self.handle_toggle_board_insight();
                Some(Task::none())
            }
            MenuMessage::DesignRigidFlexFoldPreview => {
                self.handle_rigid_flex_fold_preview();
                Some(Task::none())
            }
            MenuMessage::DesignInsertBarcode => {
                self.handle_insert_barcode();
                Some(Task::none())
            }
            MenuMessage::DesignAddPrintedLayer => {
                self.handle_add_printed_layer();
                Some(Task::none())
            }
            MenuMessage::RouteSaveViaTemplate => {
                self.handle_save_via_template();
                Some(Task::none())
            }
            MenuMessage::DesignSiAnalyzer => {
                self.handle_si_analyzer();
                Some(Task::none())
            }
            MenuMessage::DesignIbisModels => {
                self.handle_ibis_models();
                Some(Task::none())
            }
            MenuMessage::DesignRefactorNet => {
                self.handle_refactor_net();
                Some(Task::none())
            }
            MenuMessage::DesignReplicateRoom => {
                self.handle_replicate_room();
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
                    via.back_drill_depth_um = Some(target.drill_depth_um as f64);
                    committed += 1;
                    break;
                }
            }
        }
        if committed > 0 {
            drop(engine.execute(oxide_engine::PcbCommand::ReplaceBoard {
                board: Box::new(committed_board),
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
                        via_span: None,
                        back_drill_depth_um: None,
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

    /// P1 #3 — panelization canvas preview: draw the layout's
    /// V-score lines onto the board as `vscore` graphics so the
    /// 2×2 step-and-repeat reads on the canvas (graphical editor
    /// surface; the layout parameters come from
    /// `oxide-output::PanelLayout`, same as Panelize Board…).
    fn handle_panelize_preview(&mut self) {
        let Some(engine) = self.active_pcb_engine_mut() else {
            return;
        };
        let (w, h) = {
            let board = engine.board();
            if board.outline.len() >= 2 {
                let xs: Vec<f64> = board.outline.iter().map(|p| p.x).collect();
                let ys: Vec<f64> = board.outline.iter().map(|p| p.y).collect();
                (
                    (xs.iter().cloned().fold(f64::MIN, f64::max)
                        - xs.iter().cloned().fold(f64::MAX, f64::min))
                    .max(1.0),
                    (ys.iter().cloned().fold(f64::MIN, f64::max)
                        - ys.iter().cloned().fold(f64::MAX, f64::min))
                    .max(1.0),
                )
            } else {
                (100.0, 80.0)
            }
        };
        // V-score preview: zero spacing is what makes the engine emit
        // V-score lines (panelization.rs) — the preview's whole point.
        let layout = oxide_output::PanelLayout::create_step_and_repeat(w, h, 2, 2, 0.0, 0.0, 5.0);
        let mut board = engine.board().clone();
        let before = board.graphics.len();
        for line in &layout.v_score_lines {
            board.graphics.push(oxide_types::pcb::BoardGraphic {
                graphic_type: "vscore".to_string(),
                layer: "Mechanical".to_string(),
                width: 0.1,
                start: Some(oxide_types::pcb::Point::new(line.start.x, line.start.y)),
                end: Some(oxide_types::pcb::Point::new(line.end.x, line.end.y)),
                center: None,
                radius: 0.0,
                points: Vec::new(),
            });
        }
        let added = board.graphics.len() - before;
        drop(engine.execute(oxide_engine::PcbCommand::ReplaceBoard {
            board: Box::new(board),
        }));
        self.interaction_state.pcb_canvas.clear_content_cache();
        crate::diagnostics::log_info(format!(
            "Panelize preview: drew {added} V-score line(s) on the board (2×2 step-and-repeat)."
        ));
        self.refresh_panel_ctx();
    }

    /// P2 — create a room outlining the selected footprints (or the
    /// whole board when nothing is selected). Channel rooms carry a
    /// `CHnn` id (multi-channel designs).
    fn handle_create_room(&mut self, channel: bool) {
        let Some(engine) = self.active_pcb_engine_mut() else {
            return;
        };
        let selected: Vec<uuid::Uuid> = engine
            .selected_items()
            .iter()
            .filter(|s| s.kind == oxide_engine::SelectedPcbKind::Footprint)
            .map(|s| s.uuid)
            .collect();
        let board = engine.board().clone();
        let pts: Vec<oxide_types::pcb::Point> = if selected.is_empty() {
            board.outline.clone()
        } else {
            board
                .footprints
                .iter()
                .filter(|f| selected.contains(&f.uuid))
                .map(|f| f.position)
                .collect()
        };
        if pts.is_empty() {
            crate::diagnostics::log_info(
                "Create Room: no footprints selected and no board outline.",
            );
            return;
        }
        let (xmin, xmax, ymin, ymax) = pts.iter().fold(
            (f64::MAX, f64::MIN, f64::MAX, f64::MIN),
            |(x0, x1, y0, y1), p| (x0.min(p.x), x1.max(p.x), y0.min(p.y), y1.max(p.y)),
        );
        let pad = 2.0;
        let mut board = engine.board().clone();
        let n = board.rooms.len() + 1;
        let name = if channel {
            format!("CH{:02}", n)
        } else {
            format!("Room{n}")
        };
        board.rooms.push(oxide_types::pcb::BoardRoom {
            uuid: uuid::Uuid::new_v4(),
            name: name.clone(),
            channel_id: channel.then(|| format!("CH{:02}", n)),
            outline: vec![
                oxide_types::pcb::Point::new(xmin - pad, ymin - pad),
                oxide_types::pcb::Point::new(xmax + pad, ymin - pad),
                oxide_types::pcb::Point::new(xmax + pad, ymax + pad),
                oxide_types::pcb::Point::new(xmin - pad, ymax + pad),
            ],
            locked: false,
        });
        drop(engine.execute(oxide_engine::PcbCommand::ReplaceBoard {
            board: Box::new(board),
        }));
        self.interaction_state.pcb_canvas.clear_content_cache();
        crate::diagnostics::log_info(format!(
            "Created room {name} ({} footprints).",
            selected.len()
        ));
        self.refresh_panel_ctx();
    }

    /// P1 #7 — bundle the selected segments'/pads' nets (or all nets
    /// when nothing is selected) into a named xSignal.
    fn handle_create_xsignal(&mut self) {
        let Some(engine) = self.active_pcb_engine_mut() else {
            return;
        };
        let board = engine.board();
        let selected: std::collections::BTreeSet<u32> = engine
            .selected_items()
            .iter()
            .filter_map(|item| match item.kind {
                oxide_engine::SelectedPcbKind::Segment => board
                    .segments
                    .iter()
                    .find(|s| s.uuid == item.uuid)
                    .map(|s| s.net),
                oxide_engine::SelectedPcbKind::Via => board
                    .vias
                    .iter()
                    .find(|v| v.uuid == item.uuid)
                    .map(|v| v.net),
                oxide_engine::SelectedPcbKind::Footprint => board
                    .footprints
                    .iter()
                    .find(|f| f.uuid == item.uuid)
                    .and_then(|f| f.pads.first())
                    .and_then(|p| p.net.as_ref())
                    .map(|n| n.number),
                _ => None,
            })
            .collect();
        let nets: Vec<u32> = if selected.is_empty() {
            board.nets.iter().map(|n| n.number).collect()
        } else {
            selected.into_iter().collect()
        };
        if nets.is_empty() {
            crate::diagnostics::log_info("Create xSignal: no nets to bundle.");
            return;
        }
        let mut board = engine.board().clone();
        let name = format!("xSignal{}", board.xsignals.len() + 1);
        board.xsignals.push(oxide_types::pcb::XSignalDef {
            uuid: uuid::Uuid::new_v4(),
            name: name.clone(),
            nets: nets.clone(),
            description: format!("{} net(s)", nets.len()),
        });
        drop(engine.execute(oxide_engine::PcbCommand::ReplaceBoard {
            board: Box::new(board),
        }));
        crate::diagnostics::log_info(format!(
            "Created xSignal {name} with {} net(s).",
            nets.len()
        ));
        self.refresh_panel_ctx();
    }

    /// P2 — group the selected objects into a named union.
    fn handle_create_union(&mut self) {
        let Some(engine) = self.active_pcb_engine_mut() else {
            return;
        };
        let members: Vec<uuid::Uuid> = engine.selected_items().iter().map(|s| s.uuid).collect();
        if members.is_empty() {
            crate::diagnostics::log_info("Create Union: select at least one object first.");
            return;
        }
        let mut board = engine.board().clone();
        let name = format!("Union{}", board.unions.len() + 1);
        board.unions.push(oxide_types::pcb::BoardUnion {
            uuid: uuid::Uuid::new_v4(),
            name: name.clone(),
            members: members.clone(),
        });
        drop(engine.execute(oxide_engine::PcbCommand::ReplaceBoard {
            board: Box::new(board),
        }));
        crate::diagnostics::log_info(format!(
            "Created union {name} with {} member(s).",
            members.len()
        ));
        self.refresh_panel_ctx();
    }

    /// P1 #2 — create a split plane: a `split`-filled zone from the
    /// board outline inset 5 mm on the first plane layer (the PCB
    /// panel's SplitPlane mode lists it).
    fn handle_create_split_plane(&mut self) {
        let Some(engine) = self.active_pcb_engine_mut() else {
            return;
        };
        let board = engine.board().clone();
        if board.outline.is_empty() {
            crate::diagnostics::log_info("Create Split Plane: board has no outline.");
            return;
        }
        let layer = board
            .layers
            .iter()
            .find(|l| l.layer_type.contains("plane") || l.name.to_lowercase().contains("plane"))
            .map(|l| l.name.clone())
            .unwrap_or_else(|| {
                board
                    .layers
                    .first()
                    .map(|l| l.name.clone())
                    .unwrap_or_else(|| "TopCopper".to_string())
            });
        let inset = 5.0;
        let outline: Vec<oxide_types::pcb::Point> = board
            .outline
            .iter()
            .map(|p| oxide_types::pcb::Point::new(p.x + inset, p.y + inset))
            .collect();
        let mut board = engine.board().clone();
        board.zones.push(oxide_types::pcb::Zone {
            uuid: uuid::Uuid::new_v4(),
            net: 0,
            net_name: String::new(),
            layer,
            outline,
            priority: 0,
            fill_type: "split".to_string(),
            thermal_relief: false,
            thermal_gap: 0.25,
            thermal_width: 0.0,
            clearance: 0.25,
            min_thickness: 0.15,
        });
        drop(engine.execute(oxide_engine::PcbCommand::ReplaceBoard {
            board: Box::new(board),
        }));
        self.interaction_state.pcb_canvas.clear_content_cache();
        crate::diagnostics::log_info(
            "Created split plane (outline inset 5 mm) — see PCB panel ▸ SplitPlane.",
        );
        self.refresh_panel_ctx();
    }

    /// P1 #10 — toggle Board Insight overlay settings on the board.
    fn handle_toggle_board_insight(&mut self) {
        let Some(engine) = self.active_pcb_engine_mut() else {
            return;
        };
        let mut board = engine.board().clone();
        board.board_insight.enabled = !board.board_insight.enabled;
        let enabled = board.board_insight.enabled;
        drop(engine.execute(oxide_engine::PcbCommand::ReplaceBoard {
            board: Box::new(board),
        }));
        self.interaction_state.pcb_panel_mode = 14;
        drop(self.show_panel(crate::panels::PanelKind::Pcb));
        crate::diagnostics::log_info(format!(
            "Board Insight {} (clearance {:.2} mm, density threshold {:.0}%).",
            if enabled { "enabled" } else { "disabled" },
            0.15,
            60.0
        ));
        self.refresh_panel_ctx();
    }

    /// P1 #4 — rigid-flex fold preview: 90° deformed-mesh stats +
    /// IPC-2223 compliance per flex substack (the fold the 3D
    /// viewport renders as the flythrough).
    fn handle_rigid_flex_fold_preview(&mut self) {
        let Some(board) = self.active_pcb().cloned() else {
            return;
        };
        if board.flex_substacks.is_empty() {
            crate::diagnostics::log_info(
                "Rigid-Flex Fold Preview: no flex substacks — define one in the Layer Stack Manager.",
            );
            return;
        }
        for sub in &board.flex_substacks {
            let mut engine = oxide_renderer::rigid_flex::RigidFlexViewerEngine::new(50.0, 30.0);
            let zone = oxide_renderer::rigid_flex::FlexBendZone {
                name: sub.name.clone(),
                x_start_mm: 20.0,
                x_end_mm: 30.0,
                width_mm: 30.0,
                thickness_um: 50.0,
                min_bend_radius_mm: sub.min_bend_radius_mm as f32,
                is_dynamic: sub.is_dynamic,
            };
            let ipc = zone
                .check_ipc2223_compliance(sub.min_bend_radius_mm as f32)
                .is_ok();
            engine.add_bend_zone(zone);
            let mesh = engine.generate_deformed_mesh(90.0);
            crate::diagnostics::log_info(format!(
                "Rigid-Flex '{}': 90° fold → {} vertices, IPC-2223 {}.",
                sub.name,
                mesh.len(),
                if ipc { "compliant" } else { "NON-COMPLIANT" }
            ));
        }
        drop(self.show_panel(crate::panels::PanelKind::LayerStack));
    }

    /// P2 — insert a barcode graphic + machine-readable text at the
    /// selected footprint (or board origin).
    fn handle_insert_barcode(&mut self) {
        let Some(engine) = self.active_pcb_engine_mut() else {
            return;
        };
        let selected: Vec<uuid::Uuid> = engine
            .selected_items()
            .iter()
            .filter(|s| s.kind == oxide_engine::SelectedPcbKind::Footprint)
            .map(|s| s.uuid)
            .collect();
        let (cx, cy, label) = {
            let board = engine.board();
            match board.footprints.iter().find(|f| selected.contains(&f.uuid)) {
                Some(fp) => (fp.position.x, fp.position.y, fp.reference.clone()),
                None => (10.0, 10.0, "BARCODE".to_string()),
            }
        };
        let mut board = engine.board().clone();
        // Barcode bars: 20 vertical strokes, Code-39-ish widths.
        for i in 0..20 {
            let w = if i % 3 == 0 { 0.45 } else { 0.2 };
            let x = cx + i as f64 * 0.7;
            board.graphics.push(oxide_types::pcb::BoardGraphic {
                graphic_type: "barcode".to_string(),
                layer: "Silkscreen".to_string(),
                width: w,
                start: Some(oxide_types::pcb::Point::new(x, cy)),
                end: Some(oxide_types::pcb::Point::new(x, cy + 5.0)),
                center: None,
                radius: 0.0,
                points: Vec::new(),
            });
        }
        board.texts.push(oxide_types::pcb::BoardText {
            uuid: uuid::Uuid::new_v4(),
            text: label.clone(),
            position: oxide_types::pcb::Point::new(cx, cy + 6.0),
            layer: "Silkscreen".to_string(),
            font_size: 1.5,
            rotation: 0.0,
        });
        drop(engine.execute(oxide_engine::PcbCommand::ReplaceBoard {
            board: Box::new(board),
        }));
        self.interaction_state.pcb_canvas.clear_content_cache();
        crate::diagnostics::log_info(format!("Inserted barcode for {label}."));
        self.refresh_panel_ctx();
    }

    /// P2 — add a printed-electronics layer definition.
    fn handle_add_printed_layer(&mut self) {
        let Some(engine) = self.active_pcb_engine_mut() else {
            return;
        };
        let mut board = engine.board().clone();
        let id = board.layers.iter().map(|l| l.id).max().unwrap_or(0) + 1;
        let name = format!("PrintedPE{}", board.layers.len() + 1);
        board.layers.push(oxide_types::pcb::LayerDef {
            id,
            name: name.clone(),
            layer_type: "printed_electronics".to_string(),
        });
        drop(engine.execute(oxide_engine::PcbCommand::ReplaceBoard {
            board: Box::new(board),
        }));
        crate::diagnostics::log_info(format!("Added printed-electronics layer {name}."));
        self.refresh_panel_ctx();
    }

    /// P2 — capture the selected (or first) via as a named template.
    fn handle_save_via_template(&mut self) {
        let Some(engine) = self.active_pcb_engine_mut() else {
            return;
        };
        let selected_via = engine
            .selected_items()
            .iter()
            .find(|s| s.kind == oxide_engine::SelectedPcbKind::Via)
            .map(|s| s.uuid);
        let board = engine.board();
        let via = board
            .vias
            .iter()
            .find(|v| Some(v.uuid) == selected_via)
            .or_else(|| board.vias.first());
        let Some(via) = via.cloned() else {
            crate::diagnostics::log_info("Save Via Template: no vias on the board.");
            return;
        };
        let mut board = engine.board().clone();
        let name = format!("ViaTemplate{}", board.pad_via_templates.len() + 1);
        board
            .pad_via_templates
            .push(oxide_types::pcb::PadViaTemplate {
                uuid: uuid::Uuid::new_v4(),
                name: name.clone(),
                kind: "via".to_string(),
                diameter_mm: via.diameter,
                drill_mm: via.drill,
                shape: format!("{:?}", via.via_type),
                layers: via.layers.clone(),
            });
        drop(engine.execute(oxide_engine::PcbCommand::ReplaceBoard {
            board: Box::new(board),
        }));
        crate::diagnostics::log_info(format!(
            "Saved via template {name} (Ø{:.2} / drill {:.2}).",
            via.diameter, via.drill
        ));
        self.refresh_panel_ctx();
    }

    /// P1 #6 — SI summary for the longest net (microstrip Z0 over the
    /// net's first segment width; eye/termination guidance in
    /// Messages). Analyzer panel depth lands with the Telecom panel.
    fn handle_si_analyzer(&mut self) {
        let Some(board) = self.active_pcb().cloned() else {
            return;
        };
        let mut best: Option<(u32, f64)> = None;
        for seg in &board.segments {
            let len =
                ((seg.end.x - seg.start.x).powi(2) + (seg.end.y - seg.start.y).powi(2)).sqrt();
            if best.is_none_or(|(_, l)| len > l) {
                best = Some((seg.net, len));
            }
        }
        let Some((net, len)) = best else {
            crate::diagnostics::log_info("SI Analyzer: no routed segments on the board.");
            return;
        };
        let width_mm = board
            .segments
            .iter()
            .find(|s| s.net == net)
            .map(|s| s.width)
            .unwrap_or(0.15);
        let si = oxide_physics::analytical::microstrip_z0_and_diff(width_mm, 0.15, 0.1, 0.035, 4.0);
        let z0 = si.z0_ohm;
        let name = board
            .nets
            .iter()
            .find(|n| n.number == net)
            .map(|n| n.name.clone())
            .unwrap_or_default();
        crate::diagnostics::log_info(format!(
            "SI Analyzer: longest net {name} ({len:.1} mm, w {:.0} µm) → Z0 ≈ {z0:.0} Ω, \
             Zdiff ≈ {:.0} Ω (1 oz Cu, FR-4 εr 4.0, h 100 µm). Terminate at the receiver; \
             see Telecom panel for sweeps.",
            width_mm * 1000.0,
            si.z_diff_ohm
        ));
        drop(self.show_panel(crate::panels::PanelKind::Telecom));
    }

    /// P1 #6 — IBIS models surface: mounted libraries carry harvested
    /// IBIS payloads (`raw_ibis_model` on harvester rows); surface the
    /// count and open the Library panel where simulators bind them.
    fn handle_ibis_models(&mut self) {
        crate::diagnostics::log_info(
            "IBIS Models: harvested IBIS payloads bind per-component in the Library panel \
             (sim/model column); mount a library with IBIS models to populate them.",
        );
        drop(self.show_panel(crate::panels::PanelKind::Library));
    }

    /// P2 — design refactoring: rename the selected segment's/via's
    /// net across the whole board (net def, pads, segments, vias,
    /// zones) by suffixing `_R` — the refactor primitive AD's
    /// design-refactoring flow starts from.
    fn handle_refactor_net(&mut self) {
        let Some(engine) = self.active_pcb_engine_mut() else {
            return;
        };
        let board = engine.board();
        let net_no = engine
            .selected_items()
            .iter()
            .find_map(|item| match item.kind {
                oxide_engine::SelectedPcbKind::Segment => board
                    .segments
                    .iter()
                    .find(|s| s.uuid == item.uuid)
                    .map(|s| s.net),
                oxide_engine::SelectedPcbKind::Via => board
                    .vias
                    .iter()
                    .find(|v| v.uuid == item.uuid)
                    .map(|v| v.net),
                oxide_engine::SelectedPcbKind::Footprint => board
                    .footprints
                    .iter()
                    .find(|f| f.uuid == item.uuid)
                    .and_then(|f| f.pads.first())
                    .and_then(|p| p.net.as_ref())
                    .map(|n| n.number),
                _ => None,
            });
        let Some(net_no) = net_no else {
            crate::diagnostics::log_info("Refactor Net: select a segment, via or footprint first.");
            return;
        };
        let mut board = engine.board().clone();
        let Some(def) = board.nets.iter_mut().find(|n| n.number == net_no) else {
            crate::diagnostics::log_info("Refactor Net: selected object has no named net.");
            return;
        };
        let old_name = def.name.clone();
        if old_name.ends_with("_R") {
            crate::diagnostics::log_info(format!("Refactor Net: {old_name} already refactored."));
            return;
        }
        let new_name = format!("{old_name}_R");
        def.name = new_name.clone();
        let mut touched = 0usize;
        for fp in board.footprints.iter_mut() {
            for pad in fp.pads.iter_mut() {
                if pad.net.as_ref().is_some_and(|pn| pn.number == net_no) {
                    if let Some(pn) = pad.net.as_mut() {
                        pn.name = new_name.clone();
                    }
                    touched += 1;
                }
            }
        }
        for seg in board.segments.iter_mut() {
            if seg.net == net_no {
                touched += 1;
            }
        }
        for via in board.vias.iter_mut() {
            if via.net == net_no {
                touched += 1;
            }
        }
        for zone in board.zones.iter_mut() {
            if zone.net == net_no {
                zone.net_name = new_name.clone();
                touched += 1;
            }
        }
        drop(engine.execute(oxide_engine::PcbCommand::ReplaceBoard {
            board: Box::new(board),
        }));
        crate::diagnostics::log_info(format!(
            "Refactor Net: {old_name} → {new_name} across {touched} object(s)."
        ));
        self.refresh_panel_ctx();
    }

    /// P2 — layout replication: copy the first room + the footprints
    /// inside its bbox, translated +10/+10 mm, as a new room.
    fn handle_replicate_room(&mut self) {
        let Some(engine) = self.active_pcb_engine_mut() else {
            return;
        };
        let board = engine.board().clone();
        let Some(room) = board.rooms.first().cloned() else {
            crate::diagnostics::log_info(
                "Replicate Room: no rooms — create one with Design ▸ Create Room first.",
            );
            return;
        };
        if room.outline.is_empty() {
            crate::diagnostics::log_info("Replicate Room: source room has no outline.");
            return;
        }
        let (xmin, xmax, ymin, ymax) = room.outline.iter().fold(
            (f64::MAX, f64::MIN, f64::MAX, f64::MIN),
            |(x0, x1, y0, y1), p| (x0.min(p.x), x1.max(p.x), y0.min(p.y), y1.max(p.y)),
        );
        let (dx, dy) = (10.0, 10.0);
        let mut board = engine.board().clone();
        let mut copied = 0usize;
        let sources: Vec<oxide_types::pcb::Footprint> = board
            .footprints
            .iter()
            .filter(|f| {
                f.position.x >= xmin
                    && f.position.x <= xmax
                    && f.position.y >= ymin
                    && f.position.y <= ymax
            })
            .cloned()
            .collect();
        for src in &sources {
            let mut fp = src.clone();
            fp.uuid = uuid::Uuid::new_v4();
            fp.reference = format!("{}_R", src.reference);
            fp.position = oxide_types::pcb::Point::new(src.position.x + dx, src.position.y + dy);
            for pad in fp.pads.iter_mut() {
                pad.uuid = uuid::Uuid::new_v4();
            }
            board.footprints.push(fp);
            copied += 1;
        }
        let n = board.rooms.len() + 1;
        board.rooms.push(oxide_types::pcb::BoardRoom {
            uuid: uuid::Uuid::new_v4(),
            name: format!("{}_R", room.name),
            channel_id: room.channel_id.clone(),
            outline: room
                .outline
                .iter()
                .map(|p| oxide_types::pcb::Point::new(p.x + dx, p.y + dy))
                .collect(),
            locked: room.locked,
        });
        drop(engine.execute(oxide_engine::PcbCommand::ReplaceBoard {
            board: Box::new(board),
        }));
        self.interaction_state.pcb_canvas.clear_content_cache();
        crate::diagnostics::log_info(format!(
            "Replicate Room: room '{}' copied ({} footprint(s) at +{dx:.0}/+{dy:.0} mm) as room {n}.",
            room.name, copied
        ));
        self.refresh_panel_ctx();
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
        self.apply_pcb_command(oxide_engine::PcbCommand::ReplaceBoard {
            board: Box::new(board),
        });
        crate::diagnostics::log_info(format!(
            "Repoured {valid_zones} copper polygon zone(s); pruned {removed_islands} dead island(s)."
        ));
    }
}
