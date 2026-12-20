//! Cursor-anchored RoutingHUD overlay for interactive LookAhead PCB
//! routing. OrCAD X 26.1 customizable color schemes (H2H-PLAN C4): the
//! overlay renders with `hud.scheme.colors()` — `DarkOxide` reproduces
//! the pre-C4 hardcoded dna colors byte-identically.

use iced::widget::{Column, container, row, text};
use iced::{Background, Border, Color, Element, Length};
use oxide_types::routing_hud::RoutingHudState;

use super::messages::PanelMsg;
use crate::styles::dna;

/// Map a headless RGB triple (0.0–1.0) to an iced `Color`.
fn rgb(t: [f64; 3]) -> Color {
    Color::from_rgb(t[0] as f32, t[1] as f32, t[2] as f32)
}

pub fn view_routing_hud<'a>(hud: &RoutingHudState) -> Element<'a, PanelMsg> {
    let palette = hud.scheme.colors();
    let content = Column::new()
        .spacing(2)
        .push(
            row![
                text(format!("Net: {}", hud.active_net))
                    .size(10)
                    .color(rgb(palette.accent)),
                text(format!("  [{}]", hud.layer))
                    .size(10)
                    .color(rgb(palette.text)),
            ]
            .align_y(iced::Alignment::Center),
        )
        .push(
            text(format!(
                "W: {:.2}mm  Via: {:.2}/{:.2}mm  Clr: {:.2}mm",
                hud.track_width_mm, hud.via_diameter_mm, hud.via_hole_mm, hud.clearance_mm
            ))
            .size(9)
            .color(rgb(palette.muted)),
        )
        .push(
            text(format!(
                "Len: {:.2}mm  Mode: {:?}",
                hud.routed_length_mm, hud.mode
            ))
            .size(9)
            .color(rgb(palette.text)),
        );

    let surface_color = rgb(palette.surface);
    container(content)
        .padding([4, 8])
        .width(Length::Shrink)
        .style(move |_: &iced::Theme| container::Style {
            background: Some(Background::Color(surface_color)),
            border: Border {
                color: dna::BORDER_CONTROL,
                width: 1.0,
                radius: 3.0.into(),
            },
            ..Default::default()
        })
        .into()
}
