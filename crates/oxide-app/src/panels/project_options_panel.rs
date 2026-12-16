//! Project Options (ConnectionMatrix, NetIdentifierScope) & ECO Execution Panel.

use iced::widget::{Column, Space, button, row, text};
use iced::{Background, Border, Color, Element, Length};
use oxide_types::project_options::{ErrorLevel, PinElectricalType, ProjectOptions};

use super::context::PanelContext;
use super::messages::PanelMsg;
use super::widgets::{section_title, separator};
use crate::styles::dna;

fn level_color(level: ErrorLevel) -> Color {
    match level {
        ErrorLevel::NoReport => dna::STATUS_PASS,
        ErrorLevel::Warning => dna::ACCENT_OXIDE,
        ErrorLevel::Error | ErrorLevel::FatalError => dna::STATUS_WARN,
    }
}

pub fn view_project_options<'a>(ctx: &'a PanelContext) -> Element<'a, PanelMsg> {
    let opts = ProjectOptions::default();
    let mut col = Column::new().spacing(4).padding(6).width(Length::Fill);
    col = col.push(section_title(
        "Project Options & Connection Matrix",
        &ctx.tokens,
    ));
    col = col.push(separator(&ctx.tokens));
    col = col.push(
        text(format!(
            "Net Identifier Scope: {:?}",
            opts.net_identifier_scope
        ))
        .size(10)
        .color(dna::TEXT_MUTED_AA),
    );

    let pin_types = [
        ("In", PinElectricalType::Input),
        ("IO", PinElectricalType::Io),
        ("Out", PinElectricalType::Output),
        ("OC", PinElectricalType::OpenCollector),
        ("Pas", PinElectricalType::Passive),
        ("HiZ", PinElectricalType::HiZ),
        ("OE", PinElectricalType::OpenEmitter),
        ("Pwr", PinElectricalType::Power),
    ];

    for (label_a, a) in pin_types {
        let mut r = row![
            text(label_a)
                .size(9)
                .color(dna::TEXT_PRIMARY)
                .width(Length::Fixed(26.0))
        ]
        .spacing(2)
        .align_y(iced::Alignment::Center);
        for (col_idx, (_, b)) in pin_types.iter().enumerate() {
            let lvl = opts.connection_matrix.get(a, *b);
            let c = level_color(lvl);
            r = r.push(
                button(Space::new().width(Length::Fill).height(Length::Fill))
                    .width(Length::Fixed(24.0))
                    .height(Length::Fixed(24.0))
                    .on_press(PanelMsg::ToggleSection(format!(
                        "matrix:{label_a}:{col_idx}"
                    )))
                    .style(move |_: &iced::Theme, status| button::Style {
                        background: Some(Background::Color(c)),
                        border: Border {
                            color: if matches!(status, button::Status::Hovered) {
                                dna::TEXT_PRIMARY
                            } else {
                                dna::BORDER_HAIRLINE
                            },
                            width: 1.0,
                            radius: 2.0.into(),
                        },
                        ..Default::default()
                    }),
            );
        }
        col = col.push(r);
    }

    col.into()
}
