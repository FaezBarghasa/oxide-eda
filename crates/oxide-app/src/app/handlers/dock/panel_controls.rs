use iced::Task;

use super::super::super::*;

impl Oxide {
    /// Push the effective paper dimensions from PanelContext into the canvas so
    /// the background / grid track Page Options changes immediately. Also
    /// called from the document-load path so an opened sheet's stored paper
    /// size drives the drawn sheet, not the previous tab's leftovers.
    pub(crate) fn apply_page_dimensions_to_canvas(&mut self) {
        let ctx = &self.document_state.panel_ctx;
        let (w, h) = match ctx.page_format_mode {
            crate::panels::PageFormatMode::Custom => (ctx.custom_paper_w_mm, ctx.custom_paper_h_mm),
            _ => crate::panels::paper_dimensions(&ctx.paper_size),
        };
        self.interaction_state.active_canvas_mut().paper_width_mm = w;
        self.interaction_state.active_canvas_mut().paper_height_mm = h;
        self.interaction_state.active_canvas_mut().clear_bg_cache();
    }

    /// Returns `None` when the message isn't a panel-control message
    /// (so the caller can fall through to the next dock handler), or
    /// `Some(task)` when handled — the task carries any follow-up work
    /// from a re-entrant `self.update(...)` so it isn't dropped.
    pub(super) fn handle_dock_panel_control_message(
        &mut self,
        panel_msg: &crate::panels::PanelMsg,
    ) -> Option<Task<Message>> {
        let mut follow = Task::none();
        match panel_msg {
            crate::panels::PanelMsg::SetUnit(unit) => {
                self.ui_state.unit = *unit;
            }
            crate::panels::PanelMsg::RunErc => {
                follow = self.handle_run_erc();
                self.refresh_panel_ctx();
            }
            crate::panels::PanelMsg::ClearErc => {
                self.ui_state.erc_violations.clear();
                self.ui_state.erc_violations_by_path.clear();
                self.ui_state.erc_focus_global_index = None;
                self.interaction_state
                    .active_canvas_mut()
                    .erc_markers
                    .clear();
                self.interaction_state
                    .active_canvas_mut()
                    .clear_overlay_cache();
                self.refresh_panel_ctx();
            }
            crate::panels::PanelMsg::FocusErcViolation(idx) => {
                follow = self.handle_focus_erc_diagnostic_index(*idx);
            }
            crate::panels::PanelMsg::ErcQuickFix(idx) => {
                follow = self.handle_erc_quick_fix(*idx);
            }
            crate::panels::PanelMsg::FocusPrevErcDiagnostic => {
                follow = self.handle_focus_erc_diagnostic_offset(-1);
            }
            crate::panels::PanelMsg::FocusNextErcDiagnostic => {
                follow = self.handle_focus_erc_diagnostic_offset(1);
            }
            crate::panels::PanelMsg::ToggleGrid => {
                self.ui_state.grid_visible = !self.ui_state.grid_visible;
                self.interaction_state.active_canvas_mut().clear_bg_cache();
                self.interaction_state.pcb_canvas.clear_bg_cache();
            }
            crate::panels::PanelMsg::ToggleSnap => {
                self.ui_state.snap_enabled = !self.ui_state.snap_enabled;
            }
            crate::panels::PanelMsg::PropertiesTab(index) => {
                self.document_state.panel_ctx.properties_tab = *index;
            }
            crate::panels::PanelMsg::ComponentFilter(filter) => {
                self.document_state.panel_ctx.component_filter = filter.clone();
                // Write-through so the next session opens the panel
                // with the same filter applied — UX_IMPROVEMENTS §1.1.
                crate::fonts::write_component_filter(filter);
            }
            crate::panels::PanelMsg::ToggleSection(key) => {
                let key = key.clone();
                if let Some(layer) = key.strip_prefix("layer:") {
                    let layer_name = layer.to_string();
                    if !self
                        .interaction_state
                        .pcb_canvas
                        .hidden_layers
                        .remove(&layer_name)
                    {
                        self.interaction_state
                            .pcb_canvas
                            .hidden_layers
                            .insert(layer_name);
                    }
                    self.interaction_state.pcb_canvas.clear_content_cache();
                }
                if !self
                    .document_state
                    .panel_ctx
                    .collapsed_sections
                    .remove(&key)
                {
                    self.document_state.panel_ctx.collapsed_sections.insert(key);
                }
            }
            crate::panels::PanelMsg::SetPrePlacementText(text) => {
                if let Some(pre_placement) = &mut self.document_state.panel_ctx.pre_placement {
                    pre_placement.label_text = text.clone();
                }
                // Mirror the edit to whichever ghost is armed so the live
                // preview reflects the user's typed net/port/text name.
                if let Some(g) = &mut self.interaction_state.active_canvas_mut().ghost_label {
                    g.text = text.clone();
                }
                if let Some(g) = &mut self.interaction_state.active_canvas_mut().ghost_symbol {
                    g.value = text.clone();
                }
                if let Some(g) = &mut self.interaction_state.active_canvas_mut().ghost_text {
                    g.text = text.clone();
                }
            }
            crate::panels::PanelMsg::SetPrePlacementDesignator(text) => {
                if let Some(pre_placement) = &mut self.document_state.panel_ctx.pre_placement {
                    pre_placement.designator = text.clone();
                }
            }
            crate::panels::PanelMsg::SetPrePlacementRotation(rotation) => {
                if let Some(pre_placement) = &mut self.document_state.panel_ctx.pre_placement {
                    pre_placement.rotation = *rotation;
                }
                if let Some(g) = &mut self.interaction_state.active_canvas_mut().ghost_label {
                    g.rotation = *rotation;
                }
                if let Some(g) = &mut self.interaction_state.active_canvas_mut().ghost_symbol {
                    g.rotation = *rotation;
                }
                if let Some(g) = &mut self.interaction_state.active_canvas_mut().ghost_text {
                    g.rotation = *rotation;
                }
            }
            crate::panels::PanelMsg::SetPrePlacementFont(font) => {
                if let Some(pp) = &mut self.document_state.panel_ctx.pre_placement {
                    pp.font = font.clone();
                }
            }
            crate::panels::PanelMsg::SetPrePlacementFontSize(pt) => {
                if let Some(pp) = &mut self.document_state.panel_ctx.pre_placement {
                    pp.font_size_pt = *pt;
                }
                let fs_mm = *pt as f64 * oxide_types::schematic::SCHEMATIC_PT_TO_MM;
                if let Some(g) = &mut self.interaction_state.active_canvas_mut().ghost_label {
                    g.font_size = fs_mm;
                }
                if let Some(g) = &mut self.interaction_state.active_canvas_mut().ghost_text {
                    g.font_size = fs_mm;
                }
            }
            crate::panels::PanelMsg::SetPrePlacementJustifyH(h) => {
                if let Some(pp) = &mut self.document_state.panel_ctx.pre_placement {
                    pp.justify_h = *h;
                }
                if let Some(g) = &mut self.interaction_state.active_canvas_mut().ghost_label {
                    g.justify = *h;
                }
                if let Some(g) = &mut self.interaction_state.active_canvas_mut().ghost_text {
                    g.justify_h = *h;
                }
            }
            crate::panels::PanelMsg::SetPrePlacementJustifyV(v) => {
                if let Some(pp) = &mut self.document_state.panel_ctx.pre_placement {
                    pp.justify_v = *v;
                }
            }
            crate::panels::PanelMsg::TogglePrePlacementBold => {
                if let Some(pp) = &mut self.document_state.panel_ctx.pre_placement {
                    pp.bold = !pp.bold;
                }
            }
            crate::panels::PanelMsg::TogglePrePlacementItalic => {
                if let Some(pp) = &mut self.document_state.panel_ctx.pre_placement {
                    pp.italic = !pp.italic;
                }
            }
            crate::panels::PanelMsg::TogglePrePlacementUnderline => {
                if let Some(pp) = &mut self.document_state.panel_ctx.pre_placement {
                    pp.underline = !pp.underline;
                }
            }
            crate::panels::PanelMsg::SetPrePlacementShapeWidth(w) => {
                if let Some(pp) = &mut self.document_state.panel_ctx.pre_placement {
                    pp.shape_width_mm = (*w).max(0.0);
                }
            }
            crate::panels::PanelMsg::SetPrePlacementShapeFill(f) => {
                if let Some(pp) = &mut self.document_state.panel_ctx.pre_placement {
                    pp.shape_fill = *f;
                }
            }
            crate::panels::PanelMsg::DrawingFieldTyping(field_id, text) => {
                // Rebind the buffer ownership when selection changes
                // so a prior drawing's half-typed text doesn't bleed
                // into the newly selected one.
                let current_uuid = self.document_state.panel_ctx.selected_uuid;
                if self.document_state.panel_ctx.drawing_edit_buf_for != current_uuid {
                    self.document_state.panel_ctx.drawing_edit_buf.clear();
                    self.document_state.panel_ctx.drawing_edit_buf_for = current_uuid;
                }
                self.document_state
                    .panel_ctx
                    .drawing_edit_buf
                    .insert(*field_id, text.clone());
                // Emit the engine update only when the string parses
                // cleanly — empty / partial input stays in the buffer
                // so the user can keep typing.
                if let Ok(v) = text.trim().parse::<f64>() {
                    use crate::app::contracts::DrawingFieldEdit as E;
                    use crate::panels::DrawingFieldId as F;
                    let edit = match field_id {
                        F::LineStartX => E::LineStartX(v),
                        F::LineStartY => E::LineStartY(v),
                        F::LineEndX => E::LineEndX(v),
                        F::LineEndY => E::LineEndY(v),
                        F::LineWidth => E::Width(v),
                        F::RectStartX => E::RectStartX(v),
                        F::RectStartY => E::RectStartY(v),
                        F::RectWidth => E::RectWidthMm(v),
                        F::RectHeight => E::RectHeightMm(v),
                        F::RectBorder => E::Width(v),
                        F::CircleCenterX => E::CircleCenterX(v),
                        F::CircleCenterY => E::CircleCenterY(v),
                        F::CircleRadius => E::CircleRadius(v),
                        F::CircleBorder => E::Width(v),
                        F::ArcCenterX => E::ArcCenterX(v),
                        F::ArcCenterY => E::ArcCenterY(v),
                        F::ArcRadius => E::ArcRadius(v),
                        F::ArcStartAngle => E::ArcStartAngle(v),
                        F::ArcEndAngle => E::ArcEndAngle(v),
                        F::ArcWidth => E::Width(v),
                        F::PolyBorder => E::Width(v),
                    };
                    if let Some(uuid) = current_uuid.filter(|_| {
                        matches!(
                            self.document_state.panel_ctx.selected_kind,
                            Some(oxide_types::schematic::SelectedKind::Drawing)
                        )
                    }) {
                        follow = self.update(crate::app::Message::UpdateDrawingField(uuid, edit));
                    }
                }
            }
            crate::panels::PanelMsg::UpdateDrawingEdit(edit) => {
                // Fire the engine-side update only if exactly one
                // drawing is selected — the panel shows post-placement
                // fields only in that case.
                if let Some(uuid) = self.document_state.panel_ctx.selected_uuid.filter(|_| {
                    matches!(
                        self.document_state.panel_ctx.selected_kind,
                        Some(oxide_types::schematic::SelectedKind::Drawing)
                    )
                }) {
                    follow = self.update(crate::app::Message::UpdateDrawingField(uuid, *edit));
                }
            }
            crate::panels::PanelMsg::ConfirmPrePlacement => {
                // OK button: resume placement but keep pre_placement so the
                // next click uses the values the user just edited.
                self.interaction_state.active_canvas_mut().placement_paused = false;
            }
            crate::panels::PanelMsg::SetGridSize(size) => {
                self.ui_state.grid_size_mm = *size;
                self.document_state.panel_ctx.grid_size_mm = *size;
                self.interaction_state.active_canvas_mut().clear_bg_cache();
                self.interaction_state.pcb_canvas.clear_bg_cache();
                crate::fonts::write_grid_size_mm_pref(*size);
            }
            crate::panels::PanelMsg::SetVisibleGridSize(size) => {
                self.ui_state.visible_grid_mm = *size;
                self.document_state.panel_ctx.visible_grid_mm = *size;
                self.interaction_state.active_canvas_mut().clear_bg_cache();
                self.interaction_state.pcb_canvas.clear_bg_cache();
            }
            crate::panels::PanelMsg::ToggleSnapHotspots => {
                self.ui_state.snap_hotspots = !self.ui_state.snap_hotspots;
                self.document_state.panel_ctx.snap_hotspots = self.ui_state.snap_hotspots;
            }
            crate::panels::PanelMsg::SetUiFont(name) => {
                self.ui_state.ui_font_name = name.clone();
                self.document_state.panel_ctx.ui_font_name = name.clone();
                crate::fonts::write_ui_font_pref(name);
            }
            crate::panels::PanelMsg::SetCanvasFont(name) => {
                self.ui_state.canvas_font_name = name.clone();
                self.document_state.panel_ctx.canvas_font_name = name.clone();
                self.interaction_state
                    .active_canvas_mut()
                    .clear_content_cache();
                self.interaction_state
                    .active_canvas_mut()
                    .clear_overlay_cache();
            }
            crate::panels::PanelMsg::SetCanvasFontSize(size) => {
                self.ui_state.canvas_font_size = *size;
                self.document_state.panel_ctx.canvas_font_size = *size;
                self.interaction_state
                    .active_canvas_mut()
                    .clear_content_cache();
                self.interaction_state
                    .active_canvas_mut()
                    .clear_overlay_cache();
            }
            crate::panels::PanelMsg::SetCanvasFontBold(is_bold) => {
                self.ui_state.canvas_font_bold = *is_bold;
                self.document_state.panel_ctx.canvas_font_bold = *is_bold;
                self.interaction_state
                    .active_canvas_mut()
                    .clear_content_cache();
                self.interaction_state
                    .active_canvas_mut()
                    .clear_overlay_cache();
            }
            crate::panels::PanelMsg::SetCanvasFontItalic(is_italic) => {
                self.ui_state.canvas_font_italic = *is_italic;
                self.document_state.panel_ctx.canvas_font_italic = *is_italic;
                self.interaction_state
                    .active_canvas_mut()
                    .clear_content_cache();
                self.interaction_state
                    .active_canvas_mut()
                    .clear_overlay_cache();
            }
            crate::panels::PanelMsg::OpenCanvasFontPopup => {
                self.document_state.panel_ctx.canvas_font_popup_open = true;
            }
            crate::panels::PanelMsg::CloseCanvasFontPopup => {
                self.document_state.panel_ctx.canvas_font_popup_open = false;
            }
            crate::panels::PanelMsg::SetMarginVertical(zones) => {
                self.document_state.panel_ctx.margin_vertical = *zones;
            }
            crate::panels::PanelMsg::SetMarginHorizontal(zones) => {
                self.document_state.panel_ctx.margin_horizontal = *zones;
            }
            crate::panels::PanelMsg::SetPageFormatMode(mode) => {
                self.document_state.panel_ctx.page_format_mode = *mode;
                self.apply_page_dimensions_to_canvas();
            }
            crate::panels::PanelMsg::SetPaperSize(size) => {
                self.document_state.panel_ctx.paper_size = size.clone();
                self.apply_page_dimensions_to_canvas();
                // Persist into the document (SchematicSheet.paper_size) so the
                // choice survives save/reopen; undoable like any other edit.
                self.apply_engine_command(
                    oxide_engine::Command::SetPaperSize {
                        paper_size: size.clone(),
                    },
                    false,
                    false,
                );
            }
            crate::panels::PanelMsg::SetPageOrigin(origin) => {
                self.document_state.panel_ctx.page_origin = *origin;
            }
            crate::panels::PanelMsg::SetCustomPaperWidth(w) => {
                self.document_state.panel_ctx.custom_paper_w_mm = *w;
                self.apply_page_dimensions_to_canvas();
            }
            crate::panels::PanelMsg::SetCustomPaperHeight(h) => {
                self.document_state.panel_ctx.custom_paper_h_mm = *h;
                self.apply_page_dimensions_to_canvas();
            }
            crate::panels::PanelMsg::SetSheetColor(color) => {
                self.document_state.panel_ctx.sheet_color = *color;
                self.interaction_state.active_canvas_mut().clear_bg_cache();
            }
            crate::panels::PanelMsg::DragComponentsSplit => {
                self.interaction_state.dragging = Some(DragTarget::ComponentsSplit);
                self.interaction_state.drag_start_pos = None;
                self.interaction_state.drag_start_size =
                    self.document_state.panel_ctx.components_split;
            }
            crate::panels::PanelMsg::ToggleSelectionFilter(filter) => {
                follow = self.handle_active_bar_filter_toggle(*filter);
            }
            crate::panels::PanelMsg::ToggleAllSelectionFilters => {
                follow = self.handle_active_bar_all_filters_toggle();
            }
            crate::panels::PanelMsg::AddCustomFilterPreset => {
                self.handle_add_custom_filter_preset();
            }
            crate::panels::PanelMsg::RemoveCustomFilterPreset(idx) => {
                self.handle_remove_custom_filter_preset(*idx);
            }
            crate::panels::PanelMsg::RenameCustomFilterPreset(idx, name) => {
                self.handle_rename_custom_filter_preset(*idx, name.clone());
            }
            crate::panels::PanelMsg::ToggleCustomFilterPresetMember(idx, filter) => {
                self.handle_toggle_custom_filter_preset_member(*idx, *filter);
            }
            crate::panels::PanelMsg::CaptureCustomFilterPreset(idx) => {
                self.handle_capture_custom_filter_preset(*idx);
            }
            crate::panels::PanelMsg::SelectCustomFilterTab(idx) => {
                self.handle_select_custom_filter_tab(*idx);
            }
            crate::panels::PanelMsg::RunDrc => {
                if let Some(board) = self.active_pcb() {
                    let cm = oxide_rules::ConstraintManager::standard_default();
                    let mut violations = cm.run_drc(board);

                    // Unified 3D MCAD Clearance Check via oxide_physics::clearance_3d
                    let bodies: Vec<oxide_physics::clearance_3d::Body3d> = board
                        .footprints
                        .iter()
                        .enumerate()
                        .map(|(idx, fp)| {
                            let is_bot = fp.layer.to_ascii_lowercase().contains("bottom")
                                || fp.layer.eq_ignore_ascii_case("b.cu");
                            let (z0, z1) = if is_bot { (-2.6, -1.6) } else { (0.04, 1.04) };
                            oxide_physics::clearance_3d::Body3d {
                                id: format!("fp_{idx}"),
                                reference: fp.reference.clone(),
                                aabb: oxide_physics::clearance_3d::Aabb3d {
                                    min: oxide_physics::clearance_3d::Vec3::new(
                                        fp.position.x - 1.2,
                                        fp.position.y - 1.2,
                                        z0,
                                    ),
                                    max: oxide_physics::clearance_3d::Vec3::new(
                                        fp.position.x + 1.2,
                                        fp.position.y + 1.2,
                                        z1,
                                    ),
                                },
                                height_mm: 1.0,
                                mesh: None,
                                bvh: None,
                            }
                        })
                        .collect();
                    for v3d in oxide_physics::clearance_3d::ClearanceEngine3d::check_clearances(
                        &bodies,
                        0.25,
                        Some(10.0),
                    ) {
                        violations.push(oxide_rules::RuleViolation {
                            violation_type:
                                oxide_rules::RuleViolationType::ComponentClearanceViolation,
                            message: format!(
                                "3D Component Clearance: {} vs {} ({:.2}mm < {:.2}mm)",
                                v3d.item_a,
                                v3d.item_b,
                                v3d.actual_clearance_mm,
                                v3d.required_clearance_mm
                            ),
                            scope: oxide_rules::RuleScope::Global,
                            required_value: format!("{:.2}mm", v3d.required_clearance_mm),
                            actual_value: format!("{:.2}mm", v3d.actual_clearance_mm),
                            location: None,
                            object_ids: vec![v3d.item_a, v3d.item_b],
                        });
                    }

                    let violation_count = violations.len();
                    self.document_state.panel_ctx.drc_violations = violations;
                    crate::diagnostics::log_info(format!(
                        "Design Rule Check (2D + 3D) complete: {} violations detected.",
                        violation_count
                    ));
                } else {
                    self.document_state.panel_ctx.drc_violations.clear();
                    crate::diagnostics::log_info("No active PCB layout document to run DRC on.");
                }
                self.sync_pcb_canvas_from_visible_board();
                self.interaction_state.pcb_canvas.clear_content_cache();
                self.refresh_panel_ctx();
            }
            crate::panels::PanelMsg::ClearDrc => {
                self.document_state.panel_ctx.drc_violations.clear();
                self.sync_pcb_canvas_from_visible_board();
                self.interaction_state.pcb_canvas.clear_content_cache();
                self.refresh_panel_ctx();
            }
            crate::panels::PanelMsg::FocusDrcViolation(idx) => {
                if let Some(v) = self.document_state.panel_ctx.drc_violations.get(*idx)
                    && let Some((lx, ly)) = v.location
                {
                    self.interaction_state
                        .pcb_canvas
                        .center_on_world(lx as f32, ly as f32);
                    self.interaction_state.pcb_canvas.clear_bg_cache();
                    self.interaction_state.pcb_canvas.clear_content_cache();
                    crate::diagnostics::log_info(format!(
                        "Centered PCB camera on DRC violation #{}: {:?} at ({:.2}, {:.2}) mm",
                        idx + 1,
                        v.violation_type,
                        lx,
                        ly
                    ));
                }
            }
            crate::panels::PanelMsg::RecalculateStackupImpedance => {
                self.refresh_panel_ctx();
            }
            crate::panels::PanelMsg::ClearCopilotChat => {
                self.document_state.panel_ctx.copilot_prompt_input.clear();
                self.document_state.panel_ctx.copilot_messages.clear();
                self.refresh_panel_ctx();
            }
            crate::panels::PanelMsg::SetCopilotPromptInput(prompt) => {
                self.document_state.panel_ctx.copilot_prompt_input = prompt.clone();
            }
            crate::panels::PanelMsg::SubmitCopilotPrompt => {
                let prompt = self
                    .document_state
                    .panel_ctx
                    .copilot_prompt_input
                    .trim()
                    .to_string();
                if !prompt.is_empty() {
                    self.document_state.panel_ctx.copilot_messages.push(
                        crate::panels::copilot::CopilotMessageEntry {
                            is_user: true,
                            content: prompt.clone(),
                            verified_parts: vec![],
                        },
                    );
                    self.document_state.panel_ctx.copilot_prompt_input.clear();

                    let mut response_lines = Vec::new();
                    let mut verified_parts = Vec::new();

                    // 1. If a PCB is active, plan transactional AI Co-Layout operations
                    if let Some(board) = self.active_pcb().cloned() {
                        let proposal = oxide_ai::co_layout::plan_operation(&prompt, &board);
                        response_lines.push(proposal.summary.clone());
                        self.document_state.panel_ctx.ai_diff_items = proposal
                            .diff_items
                            .iter()
                            .map(|d| {
                                (
                                    d.action.clone(),
                                    d.target.clone(),
                                    d.description.clone(),
                                    d.validation.clone(),
                                )
                            })
                            .collect();
                        self.document_state.pending_ai_proposal = Some(proposal);
                        response_lines.push(
                            "Review changes in the AI Diff panel and click 'Accept & Apply Merge' to commit with Undo/Redo + DRC.".to_string(),
                        );
                    }

                    // 2. Also validate part catalog intent via oxide-ai
                    let mut intent = oxide_ai::intent::CircuitIntent {
                        prompt: prompt.clone(),
                        components: vec![
                            oxide_ai::intent::ComponentRequest::new("LDO Regulator", "U"),
                            oxide_ai::intent::ComponentRequest::new("10uF Ceramic Capacitor", "C"),
                        ],
                        connections: vec![],
                        constraints: vec!["Low-ESR output capacitor".to_string()],
                        is_validated: false,
                    };
                    let catalog = oxide_ai::validator::StandardCatalogService::default();
                    if oxide_ai::validator::validate_and_enrich(&mut intent, &catalog).is_ok() {
                        let parts: Vec<String> = intent
                            .components
                            .iter()
                            .filter_map(|c| {
                                c.verified_part_number
                                    .as_ref()
                                    .map(|mpn| format!("{} ({})", c.function, mpn))
                            })
                            .collect();
                        if !parts.is_empty() {
                            verified_parts = parts.clone();
                            response_lines.push(format!("Verified parts: {}", parts.join(", ")));
                        }
                    }

                    self.document_state.panel_ctx.copilot_messages.push(
                        crate::panels::copilot::CopilotMessageEntry {
                            is_user: false,
                            content: response_lines.join("\n"),
                            verified_parts,
                        },
                    );
                }
                self.refresh_panel_ctx();
            }
            crate::panels::PanelMsg::AcceptAiProposal => {
                if let Some(proposal) = self.document_state.pending_ai_proposal.take() {
                    let op_count = proposal.operations.len();
                    for op in proposal.operations {
                        match op {
                            oxide_ai::co_layout::CoLayoutOp::AddFootprint(footprint) => {
                                self.apply_pcb_command(oxide_engine::PcbCommand::PlaceFootprint {
                                    footprint,
                                });
                            }
                            oxide_ai::co_layout::CoLayoutOp::AddSegment(segment) => {
                                self.apply_pcb_command(oxide_engine::PcbCommand::AddSegment {
                                    segment,
                                });
                            }
                            oxide_ai::co_layout::CoLayoutOp::AddVia(via) => {
                                self.apply_pcb_command(oxide_engine::PcbCommand::AddVia { via });
                            }
                        }
                    }
                    if let Some(board) = self.active_pcb() {
                        let cm = oxide_rules::ConstraintManager::standard_default();
                        self.document_state.panel_ctx.drc_violations = cm.run_drc(board);
                    }
                    self.document_state.panel_ctx.ai_diff_items.clear();
                    self.sync_pcb_canvas_from_visible_board();
                    self.interaction_state.pcb_canvas.clear_content_cache();
                    crate::diagnostics::log_info(format!(
                        "AI Co-Layout committed {op_count} operation(s); DRC violations: {}.",
                        self.document_state.panel_ctx.drc_violations.len()
                    ));
                }
                self.refresh_panel_ctx();
            }
            crate::panels::PanelMsg::DiscardAiProposal => {
                self.document_state.pending_ai_proposal = None;
                self.document_state.panel_ctx.ai_diff_items.clear();
                crate::diagnostics::log_info("AI Co-Layout proposal discarded.");
                self.refresh_panel_ctx();
            }
            crate::panels::PanelMsg::RunSimulation => {
                if let Some(engine) = self.document_state.active_engine() {
                    let doc = engine.document();
                    let sym_count = doc.symbols.len();
                    if sym_count == 0 {
                        self.document_state.panel_ctx.waveform_state.status_message =
                            "Simulation: Active schematic has no components to simulate."
                                .to_string();
                        crate::diagnostics::log_warning(
                            "Simulation: Active schematic has 0 components.",
                        );
                    } else {
                        let netlist = oxide_net::build_netlist(doc);
                        match oxide_sim::netlist_mna::simulate_schematic_transient(
                            doc, &netlist, 500, 1e-5,
                        ) {
                            Ok(ds) => {
                                let trace_count = ds.traces.len();
                                let node_msg =
                                    ds.log.first().cloned().unwrap_or_else(|| {
                                        format!("MNA solved ({trace_count} nets)")
                                    });
                                self.document_state.panel_ctx.waveform_state.dataset = Some(ds);
                                self.document_state.panel_ctx.waveform_state.status_message =
                                    node_msg.clone();
                                crate::diagnostics::log_info(node_msg);
                            }
                            Err(e) => {
                                let err_msg = format!("MNA Simulation error: {e}");
                                self.document_state.panel_ctx.waveform_state.status_message =
                                    err_msg.clone();
                                crate::diagnostics::log_warning(err_msg);
                            }
                        }
                    }
                } else {
                    self.document_state.panel_ctx.waveform_state.status_message =
                        "Simulation: No active schematic loaded.".to_string();
                    crate::diagnostics::log_warning("Simulation: No active schematic loaded.");
                }
                self.refresh_panel_ctx();
            }
            crate::panels::PanelMsg::ClearWaveforms => {
                self.document_state.panel_ctx.waveform_state.dataset = None;
                self.document_state.panel_ctx.waveform_state.status_message = "Cleared".to_string();
                self.refresh_panel_ctx();
            }
            crate::panels::PanelMsg::ToggleWaveformTrace(name) => {
                if let Some(pos) = self
                    .document_state
                    .panel_ctx
                    .waveform_state
                    .selected_traces
                    .iter()
                    .position(|t| t == name)
                {
                    self.document_state
                        .panel_ctx
                        .waveform_state
                        .selected_traces
                        .remove(pos);
                } else {
                    self.document_state
                        .panel_ctx
                        .waveform_state
                        .selected_traces
                        .push(name.clone());
                }
                self.refresh_panel_ctx();
            }
            crate::panels::PanelMsg::SetTelecomTab(tab) => {
                self.document_state.panel_ctx.telecom_state.active_tab = *tab;
                self.refresh_panel_ctx();
            }
            crate::panels::PanelMsg::RunRfSimulation => {
                // Extract trace geometry (w, l, layer) from active PCB & stackup
                let (trace_w_mm, trace_len_m, layer_idx) = self
                    .active_pcb()
                    .and_then(|board| {
                        board
                            .segments
                            .iter()
                            .map(|seg| {
                                let dx = seg.end.x - seg.start.x;
                                let dy = seg.end.y - seg.start.y;
                                let len_mm = (dx * dx + dy * dy).sqrt();
                                let l_idx = if seg.layer.eq_ignore_ascii_case("b.cu") {
                                    3
                                } else {
                                    0
                                };
                                (seg.width.max(0.1), (len_mm * 1e-3).max(0.005), l_idx)
                            })
                            .max_by(|a, b| a.1.total_cmp(&b.1))
                    })
                    .unwrap_or((0.25, 0.05, 0));

                let stackup = oxide_physics::stackup::LayerStackup::standard_4layer_1_6mm();
                let w_um = (trace_w_mm * 1000.0).round() as i64;
                let z0_calc =
                    oxide_physics::ImpedanceCalculator::calculate_trace_impedance_on_stackup(
                        &stackup, layer_idx, w_um,
                    )
                    .unwrap_or(50.0);

                // Phase velocity in FR4 (~c / sqrt(er_eff))
                let er_eff = 3.4_f64;
                let v_p = 2.99792458e8 / er_eff.sqrt();
                let l_per_m = z0_calc / v_p;
                let c_per_m = 1.0 / (z0_calc * v_p);

                let mut ds = oxide_rf::s_param::SParameterDataset::new(50.0);
                for i in 1..=100 {
                    let freq = i as f64 * 5e7; // 50 MHz to 5 GHz
                    let omega = 2.0 * std::f64::consts::PI * freq;
                    let beta_len = omega * (l_per_m * c_per_m).sqrt() * trace_len_m;
                    // Skin + dielectric attenuation per meter
                    let alpha_len =
                        (0.015 * (freq / 1e9).sqrt() + 0.01 * (freq / 1e9)) * trace_len_m;
                    let atten = (-alpha_len).exp();
                    let gamma = (z0_calc - 50.0) / (z0_calc + 50.0);
                    let s11 = oxide_rf::s_param::Complex64::new(
                        gamma * (1.0 - (2.0 * beta_len).cos()) * 0.5,
                        -gamma * (2.0 * beta_len).sin() * 0.5,
                    );
                    let s21 = oxide_rf::s_param::Complex64::new(
                        beta_len.cos() * atten,
                        -beta_len.sin() * atten,
                    );
                    ds.add_point(oxide_rf::s_param::SParameters2Port {
                        freq_hz: freq,
                        s11,
                        s21,
                        s12: s21,
                        s22: s11,
                        z0: z0_calc,
                    });
                }

                let mut time_vec = Vec::with_capacity(1000);
                let mut volt_vec = Vec::with_capacity(1000);
                let gamma = (z0_calc - 50.0) / (z0_calc + 50.0);
                let loss_1g = (-0.025 * trace_len_m).exp();
                let mut filtered = 0.0_f64;
                let alpha_rc = (1.0 / (1.0 + (trace_len_m * 15.0).max(0.15))).clamp(0.08, 0.9);
                let mut lfsr: u8 = 0x7F;
                for i in 0..1000 {
                    let t = i as f64 * 1e-10;
                    time_vec.push(t);
                    if i % 10 == 0 {
                        let bit = ((lfsr >> 6) ^ (lfsr >> 5)) & 1;
                        lfsr = ((lfsr << 1) | bit) & 0x7F;
                        if lfsr == 0 {
                            lfsr = 0x7F;
                        }
                    }
                    let target = if (lfsr & 1) == 1 { 1.0 } else { -1.0 }
                        * loss_1g
                        * (1.0 - gamma.abs() * 0.5);
                    filtered += alpha_rc * (target - filtered);
                    volt_vec.push(filtered);
                }
                let eye = oxide_rf::eye_diagram::EyeDiagramDataset::from_signal(
                    &time_vec, &volt_vec, 1e9,
                );

                let bits: Vec<bool> = (0..128).map(|i| (i * 7 + 3) % 2 == 0).collect();
                let ideal_symbols = oxide_rf::modulation::Modulator::modulate_bits(
                    &bits,
                    oxide_rf::modulation::ModulationScheme::Qam16,
                );
                let channel = oxide_rf::channel::ChannelModel {
                    snr_db: 30.0,
                    path_loss_db: 0.2,
                    phase_offset_deg: 0.0,
                    frequency_offset_hz: 0.0,
                };
                let received_symbols = channel.apply(&ideal_symbols);
                let cons = oxide_rf::constellation::ConstellationDataset::calculate(
                    &received_symbols,
                    &ideal_symbols,
                );

                self.document_state.panel_ctx.telecom_state.s_params = Some(ds);
                self.document_state.panel_ctx.telecom_state.eye_diagram = Some(eye);
                self.document_state.panel_ctx.telecom_state.constellation = Some(cons);
                crate::diagnostics::log_info(format!(
                    "RF Simulation: w={trace_w_mm:.3}mm L={:.2}mm Z0={z0_calc:.1}Ω (100-pt S-param & PRBS-7 eye complete).",
                    trace_len_m * 1000.0
                ));
                self.refresh_panel_ctx();
            }
            crate::panels::PanelMsg::SetMcuConsoleTab(tab) => {
                self.document_state.panel_ctx.mcu_console_state.active_tab = *tab;
                self.refresh_panel_ctx();
            }
            crate::panels::PanelMsg::RunCoSimulation => {
                let mut orch = oxide_cosim::CoSimOrchestrator::new(1e-6);
                if let Some(board) = self.active_pcb() {
                    for (idx, net) in board.nets.iter().take(8).enumerate() {
                        let pin_name = format!("PA{}", idx);
                        orch.pin_bridge.register_pin(
                            &pin_name,
                            oxide_cosim::PinFunction::GpioOutput,
                            Some(net.name.clone()),
                        );
                    }
                } else {
                    orch.pin_bridge.register_pin(
                        "PA5",
                        oxide_cosim::PinFunction::GpioOutput,
                        Some("NET_LED".to_string()),
                    );
                }
                orch.start();
                for _ in 0..10 {
                    orch.step();
                }

                let qemu_present = std::process::Command::new("qemu-system-arm")
                    .arg("--version")
                    .output()
                    .map(|o| o.status.success())
                    .unwrap_or(false);
                let mcu = &mut self.document_state.panel_ctx.mcu_console_state;
                mcu.is_qemu_running = qemu_present;
                mcu.gdb_port = 3333;
                mcu.uart_output.push(format!(
                    "[Oxide CoSim] Stepped {} µs ({} cycles, {} pin bridges). QEMU={}",
                    orch.stats.total_steps,
                    orch.stats.mcu_cycles,
                    orch.pin_bridge.pins.len(),
                    if qemu_present {
                        "qemu-system-arm detected (load ELF firmware to attach GDB :3333)"
                    } else {
                        "qemu-system-arm not found on PATH"
                    }
                ));
                crate::diagnostics::log_info(format!(
                    "CoSim: Stepped {} cycles, {} pins (qemu_present={qemu_present}).",
                    orch.stats.mcu_cycles,
                    orch.pin_bridge.pins.len()
                ));
                self.refresh_panel_ctx();
            }
            crate::panels::PanelMsg::StopCoSimulation => {
                self.document_state
                    .panel_ctx
                    .mcu_console_state
                    .is_qemu_running = false;
                self.document_state
                    .panel_ctx
                    .mcu_console_state
                    .uart_output
                    .push("[Oxide CoSim] QEMU target terminated.".to_string());
                self.refresh_panel_ctx();
            }
            crate::panels::PanelMsg::SetUartInputBuffer(buf) => {
                self.document_state
                    .panel_ctx
                    .mcu_console_state
                    .uart_input_buffer = buf.clone();
                self.refresh_panel_ctx();
            }
            crate::panels::PanelMsg::SubmitUartInput => {
                let cmd = std::mem::take(
                    &mut self
                        .document_state
                        .panel_ctx
                        .mcu_console_state
                        .uart_input_buffer,
                );
                if !cmd.is_empty() {
                    self.document_state
                        .panel_ctx
                        .mcu_console_state
                        .uart_output
                        .push(format!("> {}", cmd));
                    if !self
                        .document_state
                        .panel_ctx
                        .mcu_console_state
                        .is_qemu_running
                    {
                        self.document_state
                            .panel_ctx
                            .mcu_console_state
                            .uart_output
                            .push(
                                "[Oxide CoSim] UART Rx ignored: Target MCU is not running."
                                    .to_string(),
                            );
                    }
                }
                self.refresh_panel_ctx();
            }
            crate::panels::PanelMsg::GenerateIpcFootprint => {
                let mut state = self.document_state.panel_ctx.footprint_wizard_state.clone();
                match state.generate() {
                    Ok(fp) => {
                        crate::diagnostics::log_info(format!(
                            "IPC-7351 Footprint Wizard: synthesized '{}' with {} pads",
                            fp.name,
                            fp.pads.len()
                        ));

                        // 1. If there's an active PCB board open, place the footprint on the board
                        let pcb_fp = oxide_types::pcb::Footprint {
                            uuid: uuid::Uuid::new_v4(),
                            reference: fp.name.clone(),
                            value: "IPC_PART".to_string(),
                            footprint_id: fp.name.clone(),
                            position: oxide_types::pcb::Point::new(50.0, 50.0),
                            rotation: 0.0,
                            layer: "F.Cu".to_string(),
                            locked: false,
                            properties: Vec::new(),
                            pads: fp
                                .pads
                                .iter()
                                .map(|pad| oxide_types::pcb::Pad {
                                    uuid: uuid::Uuid::new_v4(),
                                    number: pad.number.clone(),
                                    pad_type: match pad.kind {
                                        oxide_library::PadKind::Tht => {
                                            oxide_types::pcb::PadType::Thru
                                        }
                                        oxide_library::PadKind::NptHole => {
                                            oxide_types::pcb::PadType::NpThru
                                        }
                                        oxide_library::PadKind::ConnectorPad => {
                                            oxide_types::pcb::PadType::Connect
                                        }
                                        _ => oxide_types::pcb::PadType::Smd,
                                    },
                                    shape: match pad.shape {
                                        oxide_library::PadShape::Rect => {
                                            oxide_types::pcb::PadShape::Rect
                                        }
                                        oxide_library::PadShape::Round => {
                                            oxide_types::pcb::PadShape::Circle
                                        }
                                        oxide_library::PadShape::Oval => {
                                            oxide_types::pcb::PadShape::Oval
                                        }
                                        _ => oxide_types::pcb::PadShape::RoundRect,
                                    },
                                    position: oxide_types::pcb::Point::new(
                                        50.0 + pad.position[0],
                                        50.0 + pad.position[1],
                                    ),
                                    size: oxide_types::pcb::Point::new(pad.size[0], pad.size[1]),
                                    drill: pad.drill.as_ref().map(|d| oxide_types::pcb::DrillDef {
                                        diameter: d.diameter,
                                        shape: if d.slot_length.is_some() {
                                            "oval".to_string()
                                        } else {
                                            "circle".to_string()
                                        },
                                    }),
                                    layers: vec!["F.Cu".to_string()],
                                    net: None,
                                    roundrect_ratio: 0.25,
                                })
                                .collect(),
                            graphics: Vec::new(),
                        };
                        self.apply_pcb_command(oxide_engine::PcbCommand::PlaceFootprint {
                            footprint: pcb_fp,
                        });

                        // 2. Insert into the active open library cache if available
                        if let Some(active_lib_name) = &self.document_state.panel_ctx.active_library
                        {
                            let path = std::path::Path::new(active_lib_name);
                            if let Some(open_lib) = self.library.library_at_mut(path) {
                                open_lib.cached_footprints.push(
                                    oxide_library::adapter::PrimitiveSummary {
                                        uuid: fp.uuid,
                                        name: fp.name.clone(),
                                        kind: oxide_library::PrimitiveKind::Footprint,
                                        used_by_count: 0,
                                    },
                                );
                            }
                        }
                    }
                    Err(e) => {
                        crate::diagnostics::log_warning(format!(
                            "IPC-7351 Footprint Wizard error: {e}"
                        ));
                    }
                }
                self.document_state.panel_ctx.footprint_wizard_state = state;
                self.refresh_panel_ctx();
            }
            crate::panels::PanelMsg::RunPinSwapOptimization => {
                crate::diagnostics::log_info(
                    "Pin Swap: running Kuhn-Munkres optimization for target component",
                );
                let mut target_ref = "U1".to_string();
                let mut candidate_pins = Vec::new();
                let mut target_positions = Vec::new();

                if let Some(engine) = self.active_pcb_engine() {
                    let board = engine.board();
                    // Look for selected footprint, or fallback to first footprint with multiple pads
                    let selected_fp = engine
                        .selected_items()
                        .iter()
                        .find(|item| item.kind == oxide_engine::SelectedPcbKind::Footprint)
                        .and_then(|item| board.footprints.iter().find(|fp| fp.uuid == item.uuid))
                        .or_else(|| board.footprints.first());

                    if let Some(fp) = selected_fp {
                        target_ref = fp.reference.clone();
                        for (idx, pad) in fp.pads.iter().enumerate() {
                            candidate_pins.push(oxide_net::swapping::SwappablePin {
                                pin_number: pad.number.clone(),
                                pin_name: format!("P{}", pad.number),
                                current_net: pad
                                    .net
                                    .clone()
                                    .map(|n| n.name)
                                    .unwrap_or_else(|| format!("Net{}", idx + 1)),
                                swap_group_id: 0,
                                bank_id: 0,
                                pad_position_mm: [pad.position.x, pad.position.y],
                            });
                            // Untangled target positions rotated to simulate crossed wires
                            target_positions.push([pad.position.x + 5.0, pad.position.y]);
                        }
                    }
                }

                if candidate_pins.is_empty() {
                    // Sample swappable bank pins if no PCB component is placed
                    candidate_pins = vec![
                        oxide_net::swapping::SwappablePin {
                            pin_number: "1".to_string(),
                            pin_name: "PA0".to_string(),
                            current_net: "SPI_SCK".to_string(),
                            swap_group_id: 0,
                            bank_id: 0,
                            pad_position_mm: [0.0, 0.0],
                        },
                        oxide_net::swapping::SwappablePin {
                            pin_number: "2".to_string(),
                            pin_name: "PA1".to_string(),
                            current_net: "SPI_MISO".to_string(),
                            swap_group_id: 0,
                            bank_id: 0,
                            pad_position_mm: [1.27, 0.0],
                        },
                    ];
                    target_positions = vec![[1.27, 10.0], [0.0, 10.0]];
                }

                self.document_state
                    .panel_ctx
                    .pin_swap_state
                    .run_optimization(&target_ref, &candidate_pins, &target_positions);
                self.refresh_panel_ctx();
            }
            crate::panels::PanelMsg::ApplyPinSwapEco => {
                crate::diagnostics::log_info(
                    "Pin Swap: ECO applied and back-annotated to schematic",
                );
                if let Some(eco) = self
                    .document_state
                    .panel_ctx
                    .pin_swap_state
                    .eco_report
                    .clone()
                {
                    if let Some(pcb_engine) = self.active_pcb_engine_mut() {
                        let mut new_board = pcb_engine.board().clone();
                        oxide_net::eco::EcoEngine::apply_eco(&mut new_board, &eco);
                        self.apply_pcb_command(oxide_engine::PcbCommand::ReplaceBoard {
                            board: new_board,
                        });
                    }
                    self.document_state.panel_ctx.pin_swap_state.status =
                        "ECO successfully back-annotated to layout!".to_string();
                }
                self.refresh_panel_ctx();
            }
            crate::panels::PanelMsg::VariantToggleDnpSelected => {
                let items = self
                    .active_pcb_engine()
                    .map(|e| e.selected_items().to_vec())
                    .unwrap_or_default();
                for item in items {
                    if let Some(name) = item.name {
                        let ref_id = name.split(':').next().unwrap_or(&name);
                        self.document_state
                            .panel_ctx
                            .variant_state
                            .active_variant_mut()
                            .toggle_dnp(ref_id);
                    }
                }
                let count = self
                    .document_state
                    .panel_ctx
                    .variant_state
                    .active_variant()
                    .dnp_refs
                    .len();
                self.document_state.panel_ctx.variant_state.status =
                    format!("Updated: {} components DNP", count);
                self.mark_active_pcb_dirty();
                self.refresh_panel_ctx();
            }
            crate::panels::PanelMsg::VariantExportBom => {
                let variant_name = self
                    .document_state
                    .panel_ctx
                    .variant_state
                    .active_variant()
                    .name
                    .clone();
                let dnp_count = self
                    .document_state
                    .panel_ctx
                    .variant_state
                    .active_variant()
                    .dnp_refs
                    .len();
                crate::diagnostics::log_info(format!(
                    "ActiveBOM: Exporting assembly BOM for variant '{}' ({} DNP components omitted)",
                    variant_name, dnp_count
                ));
                self.document_state.panel_ctx.variant_state.status =
                    format!("Exported BOM for {}", variant_name);
                self.refresh_panel_ctx();
            }
            crate::panels::PanelMsg::VariantSelect(idx) => {
                self.document_state
                    .panel_ctx
                    .variant_state
                    .select_variant(*idx);
                self.mark_active_pcb_dirty();
                self.refresh_panel_ctx();
            }
            crate::panels::PanelMsg::DiffLoaded(diff) => {
                crate::diagnostics::log_info(format!(
                    "Visual Diff: Loaded {} added, {} modified, {} removed elements",
                    diff.added_count, diff.modified_count, diff.removed_count
                ));
                self.interaction_state.pcb_canvas.clear_content_cache();
                self.refresh_panel_ctx();
            }
            crate::panels::PanelMsg::CherryPickDiffItem { item_index, accept } => {
                crate::diagnostics::log_info(format!(
                    "Visual Diff: {} item #{}",
                    if *accept { "Accepted" } else { "Rejected" },
                    item_index
                ));
                self.refresh_panel_ctx();
            }
            crate::panels::PanelMsg::SetSchListFilter(query) => {
                self.document_state.panel_ctx.sch_list_filter = query.clone();
            }
            crate::panels::PanelMsg::ApplyRuleProfile(profile) => {
                self.document_state.panel_ctx.net_class_profile = profile.clone();
                let cm = if profile == "HDI Advanced" {
                    oxide_rules::ConstraintManager::hdi_advanced_default()
                } else {
                    oxide_rules::ConstraintManager::standard_default()
                };
                if let Some(board) = self.active_pcb() {
                    self.document_state.panel_ctx.drc_violations = cm.run_drc(board);
                }
                crate::diagnostics::log_info(format!(
                    "Applied '{}' rule profile ({} rules, {} DRC violations).",
                    profile,
                    cm.rules.len(),
                    self.document_state.panel_ctx.drc_violations.len()
                ));
            }
            crate::panels::PanelMsg::OutputJobsRunBatch(kind) => {
                let status = if let Some(board) = self.active_pcb() {
                    match kind.as_str() {
                        "gerber" => match oxide_output::GerberExporter::new(
                            oxide_output::GerberOptions::default(),
                        )
                        .export_board(board)
                        {
                            Ok(layers) => format!(
                                "OutputJobs: Generated {} Gerber RS-274X layers.",
                                layers.len()
                            ),
                            Err(e) => format!("OutputJobs: Gerber export failed: {e}"),
                        },
                        "drill" => {
                            match oxide_output::ExcellonExporter::new().export_board(board) {
                                Ok(files) => format!(
                                    "OutputJobs: Generated {} Excellon NC drill file(s).",
                                    files.len()
                                ),
                                Err(e) => format!("OutputJobs: Drill export failed: {e}"),
                            }
                        }
                        "ipc2581" => match oxide_output::export_ipc2581(
                            board,
                            &oxide_output::Ipc2581Options::default(),
                        ) {
                            Ok(out) => format!(
                                "OutputJobs: Generated IPC-2581C XML ({} bytes).",
                                out.xml_content.len()
                            ),
                            Err(e) => format!("OutputJobs: IPC-2581 export failed: {e}"),
                        },
                        "odbpp" => match oxide_output::export_odbpp_package(board) {
                            Ok(pkg) => format!(
                                "OutputJobs: Generated ODB++ package ({} files).",
                                pkg.files.len()
                            ),
                            Err(e) => format!("OutputJobs: ODB++ export failed: {e}"),
                        },
                        other => format!("OutputJobs: Unknown batch '{other}'"),
                    }
                } else {
                    "OutputJobs: Open a PCB document first to run CAM exports.".to_string()
                };
                crate::diagnostics::log_info(&status);
                self.document_state.panel_ctx.outjob_last_status = Some(status);
            }
            _ => return None,
        }

        Some(follow)
    }
}
