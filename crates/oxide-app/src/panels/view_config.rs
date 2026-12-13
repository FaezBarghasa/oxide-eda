//! View Configuration panel — Altium AD24–26 Design-DNA parity (`Layers & Colors`).

use iced::widget::{Column, Space, button, container, row, scrollable, text};
use iced::{Background, Border, Color, Element, Length};
use oxide_widgets::theme_ext;

use super::context::PanelContext;
use super::messages::PanelMsg;
use super::widgets::{section_title, separator};
use crate::styles::dna;

fn swatch_row<'a>(
    name: &'static str,
    kind: &'static str,
    color: Color,
    tokens: &oxide_types::theme::ThemeTokens,
) -> Element<'a, PanelMsg> {
    let text_c = theme_ext::text_primary(tokens);
    let muted_c = theme_ext::text_secondary(tokens);
    let swatch = container(Space::new())
        .width(Length::Fixed(10.0))
        .height(Length::Fixed(10.0))
        .style(move |_: &iced::Theme| container::Style {
            background: Some(Background::Color(color)),
            border: Border {
                color: dna::BORDER_HAIRLINE,
                width: 1.0,
                radius: 2.0.into(),
            },
            ..Default::default()
        });

    button(
        row![
            text("•").size(10).color(dna::STATUS_PASS),
            swatch,
            text(name).size(10).color(text_c),
            Space::new().width(Length::Fill),
            text(kind).size(9).color(muted_c),
        ]
        .spacing(6)
        .align_y(iced::Alignment::Center),
    )
    .padding([3, 6])
    .width(Length::Fill)
    .style(crate::styles::menu_item(tokens))
    .on_press(PanelMsg::ToggleSection(format!("layer:{name}")))
    .into()
}

pub fn view_view_config<'a>(ctx: &'a PanelContext) -> Element<'a, PanelMsg> {
    let muted = theme_ext::text_secondary(&ctx.tokens);
    let primary = theme_ext::text_primary(&ctx.tokens);

    let mut col = Column::new().spacing(4).padding(6).width(Length::Fill);
    col = col.push(section_title("View Configuration", &ctx.tokens));
    col = col.push(separator(&ctx.tokens));

    let mut body = Column::new().spacing(3).width(Length::Fill);
    body = body.push(
        text("Signal And Plane Layers (S)")
            .size(10)
            .color(dna::ACCENT_SELECTION),
    );
    body = body.push(swatch_row("[1] Top Layer (T)", "Signal", dna::PCB_TOP_CU, &ctx.tokens));
    body = body.push(swatch_row(
        "[2] Bottom Layer (B)",
        "Signal",
        dna::PCB_BOT_CU,
        &ctx.tokens,
    ));

    body = body.push(Space::new().height(6.0));
    body = body.push(
        text("Component Layer Pairs (C)")
            .size(10)
            .color(dna::ACCENT_SELECTION),
    );
    for (pair_name, top_c, bot_c) in [
        ("3D Body", Color::from_rgb8(0xFF, 0x00, 0xFF), Color::from_rgb8(0x00, 0x80, 0x00)),
        ("Assembly", Color::from_rgb8(0xFF, 0x00, 0xFF), Color::from_rgb8(0x80, 0x80, 0x00)),
        ("Courtyard", Color::from_rgb8(0x00, 0x80, 0x00), Color::from_rgb8(0xFF, 0x00, 0xFF)),
        ("Overlay", dna::PCB_TOP_OVERLAY, Color::from_rgb8(0x80, 0x80, 0x00)),
        ("Paste", dna::PCB_MULTI_PAD, Color::from_rgb8(0x80, 0x00, 0x00)),
        ("Solder", Color::from_rgb8(0x80, 0x00, 0x80), Color::from_rgb8(0xFF, 0x00, 0xFF)),
    ] {
        let top_box = container(Space::new())
            .width(Length::Fixed(9.0))
            .height(Length::Fixed(9.0))
            .style(move |_: &iced::Theme| container::Style {
                background: Some(Background::Color(top_c)),
                ..Default::default()
            });
        let bot_box = container(Space::new())
            .width(Length::Fixed(9.0))
            .height(Length::Fixed(9.0))
            .style(move |_: &iced::Theme| container::Style {
                background: Some(Background::Color(bot_c)),
                ..Default::default()
            });
        body = body.push(
            row![
                top_box,
                text("Top").size(9).color(muted),
                Space::new().width(Length::Fill),
                text(pair_name).size(10).color(primary),
                Space::new().width(Length::Fill),
                bot_box,
                text("Bot").size(9).color(muted),
            ]
            .spacing(4)
            .padding([2, 6])
            .align_y(iced::Alignment::Center),
        );
    }

    body = body.push(Space::new().height(6.0));
    body = body.push(text("Other Layers (O)").size(10).color(dna::ACCENT_SELECTION));
    body = body.push(swatch_row(
        "Keep-Out Layer",
        "Keepout",
        Color::from_rgb8(0xFF, 0x00, 0xFF),
        &ctx.tokens,
    ));
    body = body.push(swatch_row(
        "Multi-Layer",
        "Pads/Vias",
        dna::PCB_MULTI_PAD,
        &ctx.tokens,
    ));

    col = col.push(scrollable(body).height(Length::Fill));
    col.into()
}
