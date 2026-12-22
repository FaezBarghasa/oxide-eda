//! Phase 6.1 — the Find Similar Objects dialog (Altium's Shift+F
//! property checklist). A centred modal card: the pivot object's
//! kind + summary, one checkbox per property facet the engine
//! matches on (Altium's defaults: all checked = "Same"), the
//! Select/Zoom Matching action checkboxes, and OK / Cancel.
//!
//! Extracted as its own sibling file so the dialog's view code sits
//! with the other modal dialogs (ADR-0001 pattern).

use super::widgets::{close_x_button, primary_button, secondary_button, wrap_modal};
use super::*;
use super::{MODAL_HEADER_HEIGHT, MODAL_HEADER_PADDING, MODAL_HEADER_TITLE_SIZE};
use crate::app::contracts::{FindSimilarFacet, FindSimilarMsg};
use iced::widget::{Space, checkbox, column, container, row, text};
use iced::{Element, Length, Padding};

impl Oxide {
    pub(in crate::app::view) fn view_find_similar_dialog(&self) -> Element<'_, Message> {
        let dialog = self.view_find_similar_body();
        wrap_modal(
            dialog,
            (0.0, 0.0),
            self.ui_state.window_size,
            (560.0, 480.0),
        )
    }

    fn view_find_similar_body(&self) -> Element<'_, Message> {
        let Some(ref st) = self.ui_state.find_similar else {
            return container(Space::new()).into();
        };

        let tokens = &self.document_state.panel_ctx.tokens;
        let text_c = crate::styles::ti(tokens.text);
        let text_muted = crate::styles::ti(tokens.text_secondary);
        let border_c = crate::styles::ti(tokens.border);

        // Header strip — title + close X (Altium's dialog chrome).
        let header: Element<'_, Message> = container(
            row![
                text("Find Similar Objects")
                    .size(MODAL_HEADER_TITLE_SIZE)
                    .color(text_c),
                Space::new().width(Length::Fill),
                close_x_button(
                    Message::FindSimilar(FindSimilarMsg::Close),
                    self.ui_state.theme_id,
                    text_muted,
                ),
            ]
            .align_y(iced::Alignment::Center),
        )
        .padding(MODAL_HEADER_PADDING)
        .height(MODAL_HEADER_HEIGHT)
        .style(crate::styles::modal_header_strip(tokens))
        .into();

        // Pivot template row — what the dialog matches against. The
        // reference designator is never a match facet (it is unique
        // per symbol), so the summary is informational only.
        let summary = if st.pivot_summary.is_empty() {
            "(no value)".to_string()
        } else {
            st.pivot_summary.clone()
        };
        let pivot_row: Element<'_, Message> = container(
            column![
                text(format!("Template object kind: {}", st.pivot_kind))
                    .size(12)
                    .color(text_c),
                text(summary).size(11).color(text_muted),
            ]
            .spacing(2),
        )
        .padding(Padding {
            top: 12.0,
            right: 14.0,
            bottom: 8.0,
            left: 14.0,
        })
        .into();

        // Property-facet checklist — Altium's Match column, one
        // checkbox per facet the engine supports.
        let facet_row =
            |label: &str, checked: bool, facet: FindSimilarFacet| -> Element<'_, Message> {
                checkbox(checked)
                    .label(label.to_string())
                    .text_size(11)
                    .size(14)
                    .on_toggle(move |_| Message::FindSimilar(FindSimilarMsg::ToggleFacet(facet)))
                    .into()
            };
        let checklist: Element<'_, Message> = container(
            column![
                text("Match on (Same)").size(10).color(text_muted),
                facet_row("Object Kind", st.match_kind, FindSimilarFacet::Kind),
                facet_row("Value", st.match_value, FindSimilarFacet::Value),
                facet_row("Footprint", st.match_footprint, FindSimilarFacet::Footprint),
                facet_row("Text", st.match_text, FindSimilarFacet::Text),
            ]
            .spacing(5)
            .padding(Padding {
                top: 0.0,
                right: 14.0,
                bottom: 10.0,
                left: 14.0,
            }),
        )
        .into();

        // Action checkboxes — Altium's lower dialog section.
        let actions: Element<'_, Message> = container(
            column![
                text("Action").size(10).color(text_muted),
                checkbox(st.select_matching)
                    .label("Select Matching")
                    .text_size(11)
                    .size(14)
                    .on_toggle(|_| { Message::FindSimilar(FindSimilarMsg::ToggleSelectMatching) }),
                checkbox(st.zoom_matching)
                    .label("Zoom Matching")
                    .text_size(11)
                    .size(14)
                    .on_toggle(|_| Message::FindSimilar(FindSimilarMsg::ToggleZoomMatching)),
            ]
            .spacing(5)
            .padding(Padding {
                top: 0.0,
                right: 14.0,
                bottom: 12.0,
                left: 14.0,
            }),
        )
        .into();

        // Footer — OK applies the criteria, Cancel/Esc/close dismiss.
        let footer = row![
            Space::new().width(Length::Fill),
            secondary_button(
                "Cancel",
                Message::FindSimilar(FindSimilarMsg::Close),
                text_c,
                border_c,
            ),
            Space::new().width(8),
            primary_button(
                "OK",
                Some(Message::FindSimilar(FindSimilarMsg::Apply)),
                border_c,
            ),
        ]
        .align_y(iced::Alignment::Center);

        container(
            column![
                header,
                pivot_row,
                checklist,
                actions,
                container(footer).padding(Padding {
                    top: 0.0,
                    right: 14.0,
                    bottom: 12.0,
                    left: 14.0
                }),
            ]
            .spacing(0),
        )
        .width(Length::Fixed(560.0))
        .into()
    }
}
