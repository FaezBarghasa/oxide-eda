use iced::Task;

use super::super::*;

mod action_groups;
mod filter_controls;
mod placement_presets;

impl Oxide {
    pub(crate) fn handle_active_bar_message(
        &mut self,
        msg: crate::active_bar::ActiveBarMsg,
    ) -> Task<Message> {
        use crate::active_bar::ActiveBarMsg;

        match msg {
            ActiveBarMsg::ToggleMenu(menu) => {
                self.interaction_state.active_bar_menu = Some(menu);
                self.interaction_state.context_menu = None;
                Task::none()
            }
            ActiveBarMsg::CloseMenus => {
                self.interaction_state.active_bar_menu = None;
                Task::none()
            }
            ActiveBarMsg::ToggleFilter(filter) => self.handle_active_bar_filter_toggle(filter),
            ActiveBarMsg::ToggleAllFilters => self.handle_active_bar_all_filters_toggle(),
            ActiveBarMsg::ApplyCustomFilter(idx) => self.handle_apply_custom_filter_preset(idx),
            ActiveBarMsg::Action(action) => self.handle_active_bar_action(action),
            // Phase 4.2 — routing chip cycles. Each chip writes the
            // preferred value AND the pending cell the canvas consumes
            // for the live router, so a cycle mid-route takes effect
            // on the next committed segment.
            ActiveBarMsg::CycleRoutingWidth => {
                const WIDTHS_MM: [u32; 5] = [150, 200, 250, 300, 400];
                let cur = self
                    .interaction_state
                    .pcb_canvas
                    .routing_width_microns
                    .get();
                let idx = WIDTHS_MM.iter().position(|&w| w == cur).unwrap_or(2);
                self.interaction_state
                    .pcb_canvas
                    .routing_width_microns
                    .set(WIDTHS_MM[(idx + 1) % WIDTHS_MM.len()]);
                Task::none()
            }
            ActiveBarMsg::CycleRoutingLayer => {
                let names: Vec<String> = match self.active_pcb() {
                    Some(board) => board
                        .layers
                        .iter()
                        .filter(|l| l.layer_type == "signal")
                        .map(|l| l.name.clone())
                        .collect(),
                    None => Vec::new(),
                };
                if names.is_empty() {
                    return Task::none();
                }
                let canvas = &self.interaction_state.pcb_canvas;
                let cur = canvas.routing_layer_name.borrow();
                let idx = names
                    .iter()
                    .position(|n| n.as_str() == cur.as_str())
                    .unwrap_or(0);
                let next = names[(idx + 1) % names.len()].clone();
                drop(cur);
                *canvas.routing_layer_name.borrow_mut() = next.clone();
                *canvas.pending_active_layer.borrow_mut() = Some(next);
                Task::none()
            }
            ActiveBarMsg::CycleRoutingCorner => {
                use oxide_router::CornerMode;
                let idx = self.interaction_state.pcb_canvas.routing_corner_index.get();
                let next = (idx + 1) % crate::active_bar::ROUTING_CORNER_NAMES.len();
                self.interaction_state
                    .pcb_canvas
                    .routing_corner_index
                    .set(next);
                let mode = match next {
                    1 => CornerMode::FortyFiveArc,
                    2 => CornerMode::NinetyDeg,
                    3 => CornerMode::AnyAngle,
                    _ => CornerMode::FortyFiveDeg,
                };
                self.interaction_state
                    .pcb_canvas
                    .pending_corner_mode
                    .set(Some(mode));
                Task::none()
            }
        }
    }

    fn remember_active_bar_group(&mut self, action: &crate::active_bar::ActiveBarAction) {
        use crate::active_bar::ActiveBarAction;

        let group = match action {
            ActiveBarAction::DrawWire
            | ActiveBarAction::DrawBus
            | ActiveBarAction::PlaceBusEntry
            | ActiveBarAction::PlaceNetLabel => Some("wiring"),
            ActiveBarAction::PlacePowerGND
            | ActiveBarAction::PlacePowerVCC
            | ActiveBarAction::PlacePowerPlus12
            | ActiveBarAction::PlacePowerPlus5
            | ActiveBarAction::PlacePowerMinus5
            | ActiveBarAction::PlacePowerArrow
            | ActiveBarAction::PlacePowerWave
            | ActiveBarAction::PlacePowerBar
            | ActiveBarAction::PlacePowerCircle
            | ActiveBarAction::PlacePowerSignalGND
            | ActiveBarAction::PlacePowerEarth => Some("power"),
            ActiveBarAction::PlaceTextString
            | ActiveBarAction::PlaceTextFrame
            | ActiveBarAction::PlaceNote => Some("text"),
            ActiveBarAction::DrawArc
            | ActiveBarAction::DrawFullCircle
            | ActiveBarAction::DrawEllipticalArc
            | ActiveBarAction::DrawEllipse
            | ActiveBarAction::DrawLine
            | ActiveBarAction::DrawRectangle
            | ActiveBarAction::DrawRoundRectangle
            | ActiveBarAction::DrawPolygon
            | ActiveBarAction::DrawBezier
            | ActiveBarAction::PlaceGraphic => Some("shapes"),
            ActiveBarAction::PlaceSignalHarness
            | ActiveBarAction::PlaceHarnessConnector
            | ActiveBarAction::PlaceHarnessEntry => Some("harness"),
            ActiveBarAction::PlacePort | ActiveBarAction::PlaceOffSheetConnector => Some("port"),
            ActiveBarAction::PlaceSheetSymbol
            | ActiveBarAction::PlaceSheetEntry
            | ActiveBarAction::PlaceDeviceSheetSymbol
            | ActiveBarAction::PlaceReuseBlock => Some("sheet"),
            ActiveBarAction::PlaceParameterSet
            | ActiveBarAction::PlaceNoERC
            | ActiveBarAction::PlaceDiffPair
            | ActiveBarAction::PlaceBlanket
            | ActiveBarAction::PlaceCompileMask => Some("directives"),
            _ => None,
        };

        if let Some(group_name) = group {
            self.interaction_state
                .last_tool
                .insert(group_name.to_string(), action.clone());
        }
    }
}
