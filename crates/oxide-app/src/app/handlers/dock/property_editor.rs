use super::super::super::*;

impl Oxide {
    pub(super) fn handle_dock_property_editor_message(
        &mut self,
        panel_msg: &crate::panels::PanelMsg,
    ) -> bool {
        match panel_msg {
            crate::panels::PanelMsg::EditSymbolDesignator(uuid, new_value) => {
                self.apply_engine_command(
                    oxide_engine::Command::UpdateText {
                        target: oxide_engine::TextTarget::SymbolReference(*uuid),
                        value: new_value.clone(),
                    },
                    true,
                    true,
                );
            }
            crate::panels::PanelMsg::EditSymbolValue(uuid, new_value) => {
                self.apply_engine_command(
                    oxide_engine::Command::UpdateText {
                        target: oxide_engine::TextTarget::SymbolValue(*uuid),
                        value: new_value.clone(),
                    },
                    true,
                    true,
                );
            }
            crate::panels::PanelMsg::EditSymbolFootprint(uuid, new_value) => {
                self.apply_engine_command(
                    oxide_engine::Command::UpdateSymbolFootprint {
                        symbol_id: *uuid,
                        footprint: new_value.clone(),
                    },
                    true,
                    true,
                );
            }
            // ── Phase 5.3 — selected PCB footprint inline editing ──
            crate::panels::PanelMsg::EditFootprintReference(uuid, new_value) => {
                if let Some(engine) = self.active_pcb_engine_mut()
                    && let Some(fp) = engine
                        .board_mut()
                        .footprints
                        .iter_mut()
                        .find(|f| f.uuid == *uuid)
                {
                    fp.reference = new_value.clone();
                }
            }
            crate::panels::PanelMsg::EditFootprintValue(uuid, new_value) => {
                if let Some(engine) = self.active_pcb_engine_mut()
                    && let Some(fp) = engine
                        .board_mut()
                        .footprints
                        .iter_mut()
                        .find(|f| f.uuid == *uuid)
                {
                    fp.value = new_value.clone();
                }
            }
            crate::panels::PanelMsg::EditFootprintPositionX(uuid, x) => {
                if let Some(engine) = self.active_pcb_engine_mut()
                    && let Some(fp) = engine
                        .board_mut()
                        .footprints
                        .iter_mut()
                        .find(|f| f.uuid == *uuid)
                {
                    fp.position.x = *x as f64;
                }
            }
            crate::panels::PanelMsg::EditFootprintPositionY(uuid, y) => {
                if let Some(engine) = self.active_pcb_engine_mut()
                    && let Some(fp) = engine
                        .board_mut()
                        .footprints
                        .iter_mut()
                        .find(|f| f.uuid == *uuid)
                {
                    fp.position.y = *y as f64;
                }
            }
            crate::panels::PanelMsg::EditFootprintRotation(uuid, deg) => {
                if let Some(engine) = self.active_pcb_engine_mut()
                    && let Some(fp) = engine
                        .board_mut()
                        .footprints
                        .iter_mut()
                        .find(|f| f.uuid == *uuid)
                {
                    fp.rotation = *deg as f64;
                }
            }
            crate::panels::PanelMsg::RotateFootprintCmd(uuid) => {
                self.apply_pcb_command(oxide_engine::PcbCommand::RotateFootprint {
                    uuid: *uuid,
                    delta_deg: 90.0,
                });
            }
            crate::panels::PanelMsg::DeleteFootprintCmd(uuid) => {
                self.apply_pcb_command(oxide_engine::PcbCommand::DeleteFootprint { uuid: *uuid });
            }
            crate::panels::PanelMsg::FocusSelectedFootprint(uuid) => {
                // Phase 6.4 — cross-probe the camera onto the
                // footprint (Altium's Properties-header focus).
                if let Some(engine) = self.active_pcb_engine()
                    && let Some(fp) = engine.board().footprints.iter().find(|f| f.uuid == *uuid)
                {
                    self.interaction_state
                        .pcb_canvas
                        .center_on_world(fp.position.x as f32, fp.position.y as f32);
                    self.interaction_state.pcb_canvas.clear_bg_cache();
                    self.interaction_state.pcb_canvas.clear_content_cache();
                }
            }
            crate::panels::PanelMsg::CycleFootprintTestpoint(uuid) => {
                // P1 #9 — cycle the testpoint attribute of every pad
                // in the footprint (None → Connect → Thru → None).
                if let Some(engine) = self.active_pcb_engine_mut()
                    && let Some(fp) = engine
                        .board_mut()
                        .footprints
                        .iter_mut()
                        .find(|f| f.uuid == *uuid)
                {
                    let next = fp
                        .pads
                        .first()
                        .map(|p| p.testpoint.next())
                        .unwrap_or(oxide_types::pcb::TestpointKind::Connect);
                    for pad in fp.pads.iter_mut() {
                        pad.testpoint = next;
                    }
                    crate::diagnostics::log_info(format!(
                        "Testpoint: {} pads of {} marked {:?}.",
                        fp.pads.len(),
                        fp.reference,
                        next
                    ));
                }
            }
            crate::panels::PanelMsg::ToggleFootprintCavity(uuid) => {
                // P1 #5 — toggle the embedded-component cavity: on →
                // pocket sized from the pad bbox (+1 mm margin),
                // 0.8 mm deep; off → surface-mount again.
                if let Some(engine) = self.active_pcb_engine_mut()
                    && let Some(fp) = engine
                        .board_mut()
                        .footprints
                        .iter_mut()
                        .find(|f| f.uuid == *uuid)
                {
                    if fp.cavity.is_some() {
                        fp.cavity = None;
                        crate::diagnostics::log_info(format!(
                            "Embedded: cavity removed from {} (surface-mount).",
                            fp.reference
                        ));
                    } else {
                        let (mut w, mut h) = (2.0_f64, 2.0_f64);
                        if !fp.pads.is_empty() {
                            let xs: Vec<f64> = fp.pads.iter().map(|p| p.position.x).collect();
                            let ys: Vec<f64> = fp.pads.iter().map(|p| p.position.y).collect();
                            w = (xs.iter().cloned().fold(f64::MIN, f64::max)
                                - xs.iter().cloned().fold(f64::MAX, f64::min))
                            .max(0.5);
                            h = (ys.iter().cloned().fold(f64::MIN, f64::max)
                                - ys.iter().cloned().fold(f64::MAX, f64::min))
                            .max(0.5);
                        }
                        fp.cavity = Some(oxide_types::pcb::EmbeddedCavity {
                            center: oxide_types::pcb::Point::new(0.0, 0.0),
                            size: oxide_types::pcb::Point::new(w + 1.0, h + 1.0),
                            depth_mm: 0.8,
                            orientation_deg: fp.rotation,
                        });
                        crate::diagnostics::log_info(format!(
                            "Embedded: cavity {:.1}×{:.1} mm × 0.8 mm on {}.",
                            w + 1.0,
                            h + 1.0,
                            fp.reference
                        ));
                    }
                }
            }
            crate::panels::PanelMsg::ToggleSymbolMirrorX(uuid) => {
                self.apply_engine_command(
                    oxide_engine::Command::MirrorSelection {
                        items: vec![oxide_types::schematic::SelectedItem::new(
                            *uuid,
                            oxide_types::schematic::SelectedKind::Symbol,
                        )],
                        axis: oxide_engine::MirrorAxis::Vertical,
                    },
                    true,
                    true,
                );
            }
            crate::panels::PanelMsg::ToggleSymbolMirrorY(uuid) => {
                self.apply_engine_command(
                    oxide_engine::Command::MirrorSelection {
                        items: vec![oxide_types::schematic::SelectedItem::new(
                            *uuid,
                            oxide_types::schematic::SelectedKind::Symbol,
                        )],
                        axis: oxide_engine::MirrorAxis::Horizontal,
                    },
                    true,
                    true,
                );
            }
            // KNOWN GAP — both toggles are inert. `oxide_engine::Command`
            // has no variant that writes `Symbol::locked` / `Symbol::dnp`
            // (only `selection.rs` reads them, for the info table), so the
            // symbol id these messages carry has nothing to apply to.
            // The Properties panel still renders both check rows next to
            // the working Mirror X / Mirror Y ones, so a user can click
            // them and see nothing happen. Wiring them up needs a new
            // engine command plus its undo + serde round-trip; until then
            // the arm stays deliberately empty rather than half-applying.
            crate::panels::PanelMsg::ToggleSymbolLocked(_)
            | crate::panels::PanelMsg::ToggleSymbolDnp(_) => {}
            crate::panels::PanelMsg::EditSymbolRotation(uuid, deg) => {
                self.apply_engine_command(
                    oxide_engine::Command::SetSymbolRotation {
                        symbol_id: *uuid,
                        rotation_degrees: *deg,
                    },
                    true,
                    true,
                );
            }
            crate::panels::PanelMsg::EditPowerPortStyle {
                symbol_id,
                new_lib_id,
                rotation_degrees,
            } => {
                self.apply_engine_command(
                    oxide_engine::Command::UpdateSymbolLibId {
                        symbol_id: *symbol_id,
                        lib_id: new_lib_id.clone(),
                    },
                    true,
                    false,
                );
                self.apply_engine_command(
                    oxide_engine::Command::SetSymbolRotation {
                        symbol_id: *symbol_id,
                        rotation_degrees: *rotation_degrees,
                    },
                    true,
                    true,
                );
            }
            crate::panels::PanelMsg::EditSymbolLibId(uuid, new_lib) => {
                self.apply_engine_command(
                    oxide_engine::Command::UpdateSymbolLibId {
                        symbol_id: *uuid,
                        lib_id: new_lib.clone(),
                    },
                    true,
                    true,
                );
            }
            crate::panels::PanelMsg::EditSymbolValueFontSizePt(uuid, pt) => {
                self.apply_engine_command(
                    oxide_engine::Command::UpdateSymbolTextSize {
                        symbol_id: *uuid,
                        field: oxide_engine::SymbolTextField::Value,
                        font_size_mm: (*pt as f64) * oxide_types::schematic::SCHEMATIC_PT_TO_MM,
                    },
                    true,
                    true,
                );
            }
            crate::panels::PanelMsg::EditLabelText(uuid, new_text) => {
                // Users type `/` in the Properties panel; persist the Standard
                // escape token so the stored schematic round-trips cleanly.
                let stored = crate::schematic_runtime::text::escape_for_standard(new_text);
                self.apply_engine_command(
                    oxide_engine::Command::UpdateText {
                        target: oxide_engine::TextTarget::Label(*uuid),
                        value: stored,
                    },
                    true,
                    true,
                );
            }
            crate::panels::PanelMsg::EditTextNoteText(uuid, new_text) => {
                let stored = crate::schematic_runtime::text::escape_for_standard(new_text);
                self.apply_engine_command(
                    oxide_engine::Command::UpdateText {
                        target: oxide_engine::TextTarget::TextNote(*uuid),
                        value: stored,
                    },
                    true,
                    true,
                );
            }
            crate::panels::PanelMsg::EditLabelJustifyH(uuid, h) => {
                self.apply_engine_command(
                    oxide_engine::Command::UpdateLabelProps {
                        label_id: *uuid,
                        font_size_mm: None,
                        justify: Some(*h),
                        rotation_degrees: None,
                    },
                    true,
                    true,
                );
            }
            crate::panels::PanelMsg::EditLabelDirection(uuid, deg, h) => {
                self.apply_engine_command(
                    oxide_engine::Command::UpdateLabelProps {
                        label_id: *uuid,
                        font_size_mm: None,
                        justify: Some(*h),
                        rotation_degrees: Some(*deg),
                    },
                    true,
                    true,
                );
            }
            crate::panels::PanelMsg::EditLabelRotation(uuid, deg) => {
                self.apply_engine_command(
                    oxide_engine::Command::UpdateLabelProps {
                        label_id: *uuid,
                        font_size_mm: None,
                        justify: None,
                        rotation_degrees: Some(*deg),
                    },
                    true,
                    true,
                );
            }
            crate::panels::PanelMsg::EditLabelFontSizePt(uuid, pt) => {
                let mm = (*pt as f64) * oxide_types::schematic::SCHEMATIC_PT_TO_MM;
                self.apply_engine_command(
                    oxide_engine::Command::UpdateLabelProps {
                        label_id: *uuid,
                        font_size_mm: Some(mm),
                        justify: None,
                        rotation_degrees: None,
                    },
                    true,
                    true,
                );
            }
            crate::panels::PanelMsg::ToggleChildSheetBorderPicker(_) => {
                let was_open = self.document_state.panel_ctx.child_sheet_border_picker_open;
                self.document_state.panel_ctx.child_sheet_border_picker_open = !was_open;
                self.document_state.panel_ctx.child_sheet_fill_picker_open = false;
                self.document_state
                    .panel_ctx
                    .child_sheet_border_advanced_open = false;
                self.document_state.panel_ctx.child_sheet_fill_advanced_open = false;
            }
            crate::panels::PanelMsg::ToggleChildSheetFillPicker(_) => {
                let was_open = self.document_state.panel_ctx.child_sheet_fill_picker_open;
                self.document_state.panel_ctx.child_sheet_fill_picker_open = !was_open;
                self.document_state.panel_ctx.child_sheet_border_picker_open = false;
                self.document_state
                    .panel_ctx
                    .child_sheet_border_advanced_open = false;
                self.document_state.panel_ctx.child_sheet_fill_advanced_open = false;
            }
            crate::panels::PanelMsg::OpenChildSheetAdvancedPicker(_uuid, is_border) => {
                if *is_border {
                    self.document_state
                        .panel_ctx
                        .child_sheet_border_advanced_open = true;
                    self.document_state.panel_ctx.child_sheet_fill_advanced_open = false;
                } else {
                    self.document_state.panel_ctx.child_sheet_fill_advanced_open = true;
                    self.document_state
                        .panel_ctx
                        .child_sheet_border_advanced_open = false;
                }
            }
            crate::panels::PanelMsg::CancelChildSheetColorPicker => {
                self.document_state.panel_ctx.child_sheet_border_picker_open = false;
                self.document_state.panel_ctx.child_sheet_fill_picker_open = false;
                self.document_state
                    .panel_ctx
                    .child_sheet_border_advanced_open = false;
                self.document_state.panel_ctx.child_sheet_fill_advanced_open = false;
            }
            crate::panels::PanelMsg::EditChildSheetBorderColor(uuid, color) => {
                let stroke = iced_color_to_stroke(*color);
                self.document_state.panel_ctx.child_sheet_border_picker_open = false;
                self.document_state
                    .panel_ctx
                    .child_sheet_border_advanced_open = false;
                self.apply_engine_command(
                    oxide_engine::Command::UpdateChildSheetStyle {
                        sheet_id: *uuid,
                        stroke_width: None,
                        stroke_color: Some(Some(stroke)),
                        fill_color: None,
                    },
                    true,
                    true,
                );
            }
            crate::panels::PanelMsg::EditChildSheetFillColor(uuid, color) => {
                let stroke = iced_color_to_stroke(*color);
                self.document_state.panel_ctx.child_sheet_fill_picker_open = false;
                self.document_state.panel_ctx.child_sheet_fill_advanced_open = false;
                self.apply_engine_command(
                    oxide_engine::Command::UpdateChildSheetStyle {
                        sheet_id: *uuid,
                        stroke_width: None,
                        stroke_color: None,
                        fill_color: Some(Some(stroke)),
                    },
                    true,
                    true,
                );
            }
            crate::panels::PanelMsg::ChildSheetStrokeWidthTyping(_uuid, value) => {
                self.document_state.panel_ctx.child_sheet_stroke_width_buf = Some(value.clone());
            }
            crate::panels::PanelMsg::CommitChildSheetStrokeWidth(uuid) => {
                let parsed = self
                    .document_state
                    .panel_ctx
                    .child_sheet_stroke_width_buf
                    .as_ref()
                    .and_then(|s| s.trim().parse::<f64>().ok());
                self.document_state.panel_ctx.child_sheet_stroke_width_buf = None;
                if let Some(width) = parsed
                    && width >= 0.0
                {
                    self.apply_engine_command(
                        oxide_engine::Command::UpdateChildSheetStyle {
                            sheet_id: *uuid,
                            stroke_width: Some(width),
                            stroke_color: None,
                            fill_color: None,
                        },
                        true,
                        true,
                    );
                }
            }
            crate::panels::PanelMsg::ResetChildSheetStyle(uuid) => {
                self.document_state.panel_ctx.child_sheet_border_picker_open = false;
                self.document_state.panel_ctx.child_sheet_fill_picker_open = false;
                self.document_state
                    .panel_ctx
                    .child_sheet_border_advanced_open = false;
                self.document_state.panel_ctx.child_sheet_fill_advanced_open = false;
                self.document_state.panel_ctx.child_sheet_stroke_width_buf = None;
                self.apply_engine_command(
                    oxide_engine::Command::UpdateChildSheetStyle {
                        sheet_id: *uuid,
                        stroke_width: Some(0.0),
                        stroke_color: Some(None),
                        fill_color: Some(None),
                    },
                    true,
                    true,
                );
            }
            _ => return false,
        }

        true
    }
}

fn iced_color_to_stroke(c: iced::Color) -> oxide_types::schematic::StrokeColor {
    oxide_types::schematic::StrokeColor {
        r: (c.r.clamp(0.0, 1.0) * 255.0).round() as u8,
        g: (c.g.clamp(0.0, 1.0) * 255.0).round() as u8,
        b: (c.b.clamp(0.0, 1.0) * 255.0).round() as u8,
        a: (c.a.clamp(0.0, 1.0) * 255.0).round() as u8,
    }
}
