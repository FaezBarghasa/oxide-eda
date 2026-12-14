//! Visual Diff Review panel implementation for Oxide EDA.
//! Side-by-side visual comparison and explicit engineer approval for Git/AI-proposed changes.

use iced::widget::{Column, button, container, row, scrollable, text};
use iced::{Element, Length};
use oxide_widgets::theme_ext;

use super::context::PanelContext;
use super::messages::PanelMsg;
use super::widgets::{section_title, separator};
use crate::diff::DiffClassification;

pub fn view_ai_diff<'a>(ctx: &'a PanelContext) -> Element<'a, PanelMsg> {
    let mut col: Column<'a, PanelMsg> = Column::new().spacing(4).padding(6).width(Length::Fill);

    col = col.push(
        Column::new()
            .spacing(4)
            .width(Length::Fill)
            .push(section_title("Visual Diff & Merge Review", &ctx.tokens))
            .push(
                row![
                    button(
                        text("Accept & Apply Merge")
                            .size(11)
                            .color(theme_ext::text_primary(&ctx.tokens)),
                    )
                    .padding([4, 8])
                    .on_press(PanelMsg::AcceptAiProposal)
                    .style(crate::styles::menu_item(&ctx.tokens)),
                    button(
                        text("Discard Proposal")
                            .size(11)
                            .color(theme_ext::text_secondary(&ctx.tokens)),
                    )
                    .padding([4, 8])
                    .on_press(PanelMsg::DiscardAiProposal)
                    .style(crate::styles::menu_item(&ctx.tokens)),
                ]
                .spacing(6)
                .align_y(iced::Alignment::Center),
            ),
    );

    col = col.push(separator(&ctx.tokens));

    // Proposed changes table header (stacked so 240px docks never clip)
    col = col.push(
        Column::new()
            .spacing(2)
            .width(Length::Fill)
            .push(
                text("Classified Geometric & Topological Changes")
                    .size(10)
                    .color(theme_ext::text_secondary(&ctx.tokens)),
            )
            .push(
                text("Release Gate: Active | Unified Overlay")
                    .size(10)
                    .color(theme_ext::accent(&ctx.tokens)),
            ),
    );

    let mut diff_col = Column::new().spacing(4);

    if ctx.ai_diff_items.is_empty() {
        diff_col = diff_col.push(
            text("No pending AI Co-Layout proposal. Submit a layout command in Signal AI / Copilot (e.g. 'Fanout BGA U1' or 'Place decoupling capacitor around U1').")
                .size(11)
                .color(theme_ext::text_secondary(&ctx.tokens)),
        );
    }

    for (idx, (action, target, desc, validation)) in ctx.ai_diff_items.iter().enumerate() {
        let classification = if action.starts_with('-') {
            DiffClassification::Removed
        } else if action.starts_with('~') {
            DiffClassification::Modified
        } else {
            DiffClassification::Added
        };
        let tag_color = match classification {
            DiffClassification::Added => iced::Color::from_rgb(0.15, 0.85, 0.30),
            DiffClassification::Removed => iced::Color::from_rgb(0.90, 0.20, 0.20),
            DiffClassification::Modified => iced::Color::from_rgb(1.00, 0.75, 0.10),
        };

        diff_col = diff_col.push(
            container(
                row![
                    text(action.as_str())
                        .size(10)
                        .color(tag_color)
                        .width(Length::FillPortion(2)),
                    text(target.as_str())
                        .size(10)
                        .color(theme_ext::text_primary(&ctx.tokens))
                        .width(Length::FillPortion(3)),
                    text(desc.as_str())
                        .size(10)
                        .color(theme_ext::text_secondary(&ctx.tokens))
                        .width(Length::FillPortion(3)),
                    text(validation.as_str())
                        .size(10)
                        .color(theme_ext::text_primary(&ctx.tokens))
                        .width(Length::FillPortion(3)),
                    button(
                        iced::widget::svg(crate::styles::dna::svg_check())
                            .width(12)
                            .height(12),
                    )
                    .padding([4, 6])
                    .on_press(PanelMsg::CherryPickDiffItem {
                        item_index: idx,
                        accept: true,
                    })
                    .style(crate::styles::menu_item(&ctx.tokens)),
                    button(
                        iced::widget::svg(crate::styles::dna::svg_warn())
                            .width(12)
                            .height(12),
                    )
                    .padding([4, 6])
                    .on_press(PanelMsg::CherryPickDiffItem {
                        item_index: idx,
                        accept: false,
                    })
                    .style(crate::styles::menu_item(&ctx.tokens)),
                ]
                .spacing(4)
                .align_y(iced::Alignment::Center)
                .padding([4, 6]),
            )
            .style(crate::styles::panel_card_elevated(&ctx.tokens)),
        );
    }

    col = col.push(scrollable(diff_col).height(Length::Fill));

    col.into()
}
