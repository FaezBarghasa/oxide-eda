//! Cursor-anchored RoutingHUD overlay for interactive LookAhead PCB routing.

use iced::widget::{Column, container, row, text};
use iced::{Background, Border, Element, Length};
use oxide_types::routing_hud::RoutingHudState;

use super::messages::PanelMsg;
use crate::styles::dna;

pub fn view_routing_hud<'a>(hud: &RoutingHudState) -> Element<'a, PanelMsg> {
    let content = Column::new()
        .spacing(2)
        .push(
            row![
                text(format!("Net: {}", hud.active_net))
                    .size(10)
                    .color(dna::ACCENT_OXIDE_ELEVATED),
                text(format!("  [{}]", hud.layer))
                    .size(10)
                    .color(dna::TEXT_PRIMARY),
            ]
            .align_y(iced::Alignment::Center),
        )
        .push(
            text(format!(
                "W: {:.2}mm  Via: {:.2}/{:.2}mm  Clr: {:.2}mm",
                hud.track_width_mm, hud.via_diameter_mm, hud.via_hole_mm, hud.clearance_mm
            ))
            .size(9)
            .color(dna::TEXT_MUTED_AA),
        )
        .push(
            text(format!(
                "Len: {:.2}mm  Mode: {:?}",
                hud.routed_length_mm, hud.mode
            ))
            .size(9)
            .color(dna::TEXT_PRIMARY),
        );

    container(content)
        .padding([4, 8])
        .width(Length::Shrink)
        .style(|_: &iced::Theme| container::Style {
            background: Some(Background::Color(dna::SURFACE_ELEVATED)),
            border: Border {
                color: dna::BORDER_CONTROL,
                width: 1.0,
                radius: 3.0.into(),
            },
            ..Default::default()
        })
        .into()
}
