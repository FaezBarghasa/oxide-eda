//! AI Copilot panel implementation for Oxide EDA.
//! Natural language circuit generation, part validation, and interactive design suggestions.

use iced::widget::{Column, Space, button, container, row, scrollable, text, text_input};
use iced::{Element, Length};
use oxide_widgets::theme_ext;

use super::context::PanelContext;
use super::messages::PanelMsg;
use super::widgets::{section_title, separator};

#[allow(dead_code)]
#[derive(Debug, Clone)]
pub struct CopilotMessageEntry {
    pub is_user: bool,
    pub content: String,
    pub verified_parts: Vec<String>,
}

pub fn view_copilot<'a>(ctx: &'a PanelContext) -> Element<'a, PanelMsg> {
    let mut col: Column<'a, PanelMsg> = Column::new().spacing(4).padding(6).width(Length::Fill);

    col = col.push(
        row![
            section_title("AI Copilot (ProtoFlow Engine)", &ctx.tokens),
            Space::new().width(Length::Fill).height(Length::Shrink),
            button(
                text("Clear Chat")
                    .size(11)
                    .color(theme_ext::text_secondary(&ctx.tokens)),
            )
            .padding([3, 10])
            .on_press(PanelMsg::ClearCopilotChat)
            .style(crate::styles::menu_item(&ctx.tokens)),
        ]
        .align_y(iced::Alignment::Center),
    );

    col = col.push(separator(&ctx.tokens));

    // Zero-trust notice banner
    col = col.push(
        container(
            row![
                text("AI Proposes, Deterministic Rules Validate.")
                    .size(9)
                    .color(theme_ext::accent(&ctx.tokens)),
                Space::new().width(Length::Fill).height(Length::Shrink),
                text("Zero Hallucination Guarantee")
                    .size(9)
                    .color(theme_ext::text_secondary(&ctx.tokens)),
            ]
            .align_y(iced::Alignment::Center)
            .padding([3, 6]),
        )
        .style(crate::styles::panel_card(&ctx.tokens)),
    );

    col = col.push(separator(&ctx.tokens));

    // I4 generative placement (H2H-PLAN §I) — the local connectivity
    // force layout proposes a pull for every footprint of the active
    // board. Accept-flow only: the AI proposes, `ApplyPlacementProposals`
    // mutates through the gateway (hard invariant: never direct).
    col = col.push(
        container(
            Column::new()
                .spacing(3)
                .push(
                    text("Generative Placement (local)")
                        .size(10)
                        .color(theme_ext::accent(&ctx.tokens)),
                )
                .push(if ctx.placement_proposals.is_empty() {
                    text("Open a PCB tab and the force layout proposes connectivity-driven placement — offline, no cloud.")
                        .size(9)
                        .color(theme_ext::text_secondary(&ctx.tokens))
                } else {
                    text(format!(
                        "{} placement suggestion(s) ready — pull each component toward its connected neighbours.",
                        ctx.placement_proposals.len()
                    ))
                    .size(9)
                    .color(theme_ext::text_secondary(&ctx.tokens))
                })
                .push(
                    button(text("Apply Placement Proposals").size(10))
                        .padding([3, 10])
                        .on_press(PanelMsg::ApplyPlacementProposals)
                        .style(crate::styles::menu_item(&ctx.tokens)),
                ),
        )
        .padding(6)
        .style(crate::styles::panel_card(&ctx.tokens)),
    );

    col = col.push(separator(&ctx.tokens));

    // I5 critical-net via planning (H2H-PLAN §I) — the ViaPlanner
    // advises every net whose pads span more than one copper layer.
    // Accept-flow only: the AI proposes, the gateway mutates.
    col = col.push(
        container(
            Column::new()
                .spacing(3)
                .push(
                    text("Critical-Net Via Planning (local)")
                        .size(10)
                        .color(theme_ext::accent(&ctx.tokens)),
                )
                .push(if ctx.via_advice.is_empty() {
                    text("Open a PCB tab and the via planner flags every multi-layer net — offline, no cloud.")
                        .size(9)
                        .color(theme_ext::text_secondary(&ctx.tokens))
                } else {
                    text(format!(
                        "{} multi-layer net(s) flagged for layer transitions.",
                        ctx.via_advice.len()
                    ))
                    .size(9)
                    .color(theme_ext::text_secondary(&ctx.tokens))
                })
                .push(
                    button(text("Apply Via Planning").size(10))
                        .padding([3, 10])
                        .on_press(PanelMsg::ApplyViaAdvice)
                        .style(crate::styles::menu_item(&ctx.tokens)),
                ),
        )
        .padding(6)
        .style(crate::styles::panel_card(&ctx.tokens)),
    );

    col = col.push(separator(&ctx.tokens));

    // Chat history area
    let mut chat_col = Column::new().spacing(6);

    chat_col = chat_col.push(
        container(
            Column::new()
                .spacing(2)
                .push(text("Oxide Copilot:").size(10).color(theme_ext::accent(&ctx.tokens)))
                .push(
                    text("Hello! I can help you draft circuits, select verified distributor parts, place decoupling networks, or generate impedance-matched buses. How can I assist your design?")
                        .size(10)
                        .color(theme_ext::text_primary(&ctx.tokens)),
                ),
        )
        .padding(6)
        .style(crate::styles::panel_card(&ctx.tokens)),
    );

    for msg in &ctx.copilot_messages {
        let sender = if msg.is_user {
            "You:"
        } else {
            "Oxide Copilot:"
        };
        let sender_color = if msg.is_user {
            theme_ext::text_secondary(&ctx.tokens)
        } else {
            theme_ext::accent(&ctx.tokens)
        };
        let mut msg_box = Column::new()
            .spacing(2)
            .push(text(sender).size(10).color(sender_color))
            .push(
                text(&msg.content)
                    .size(10)
                    .color(theme_ext::text_primary(&ctx.tokens)),
            );
        if !msg.verified_parts.is_empty() {
            msg_box = msg_box.push(
                text(format!("Verified parts: {}", msg.verified_parts.join(", ")))
                    .size(9)
                    .color(theme_ext::accent(&ctx.tokens)),
            );
        }
        chat_col = chat_col.push(
            container(msg_box)
                .padding(6)
                .style(crate::styles::panel_card(&ctx.tokens)),
        );
    }

    col = col.push(scrollable(chat_col).height(Length::Fill));

    // Prompt input bar
    col = col.push(
        row![
            text_input(
                "Ask Copilot (e.g. 'Add 3.3V LDO regulator with 10uF decoupling')...",
                &ctx.copilot_prompt_input,
            )
            .size(10)
            .on_input(PanelMsg::SetCopilotPromptInput)
            .padding([4, 8])
            .width(Length::Fill),
            button(
                text("Generate")
                    .size(10)
                    .color(theme_ext::text_primary(&ctx.tokens)),
            )
            .padding([4, 12])
            .on_press(PanelMsg::SubmitCopilotPrompt)
            .style(crate::styles::menu_item(&ctx.tokens)),
        ]
        .spacing(6)
        .align_y(iced::Alignment::Center),
    );

    col.into()
}
