//! Rules & Constraints Wizard + 3D DirectionSphere camera preset strip.

use iced::widget::{Column, button, row, text};
use iced::{Background, Border, Element, Length};
use oxide_types::rules_constraints::{DesignRule, DirectionSpherePreset, RuleCategory};

use super::context::PanelContext;
use super::messages::PanelMsg;
use super::widgets::{section_title, separator};
use crate::styles::dna;

pub fn view_rules_wizard<'a>(
    ctx: &'a PanelContext,
    rules: &[DesignRule],
    active_preset: DirectionSpherePreset,
) -> Element<'a, PanelMsg> {
    let mut col = Column::new().spacing(4).padding(6).width(Length::Fill);
    col = col.push(section_title("Rules & Constraints Wizard", &ctx.tokens));
    col = col.push(separator(&ctx.tokens));

    // Altium AD26 design-rule categories (D9): all ten — plane,
    // placement, testpoint, electrical, manufacturing, mask,
    // high-speed, SMT, routing, signal-integrity.
    let categories = [
        RuleCategory::Electrical,
        RuleCategory::Routing,
        RuleCategory::HighSpeed,
        RuleCategory::Manufacturing,
        RuleCategory::Plane,
        RuleCategory::Placement,
        RuleCategory::Testpoint,
        RuleCategory::Mask,
        RuleCategory::Smt,
        RuleCategory::SignalIntegrity,
    ];
    let mut cat_row = row![].spacing(4);
    for cat in categories {
        cat_row = cat_row.push(
            button(
                text(format!("{cat:?}"))
                    .size(dna::TEXT_XS)
                    .color(dna::TEXT_PRIMARY),
            )
            .padding([4, 8])
            .height(Length::Fixed(24.0))
            .on_press(PanelMsg::ToggleSection(format!("rule_cat:{cat:?}")))
            .style(|_: &iced::Theme, status| button::Style {
                background: Some(Background::Color(
                    if matches!(status, button::Status::Hovered) {
                        dna::ACCENT_SELECTION
                    } else {
                        dna::SURFACE_ELEVATED
                    },
                )),
                border: Border {
                    color: dna::BORDER_CONTROL,
                    width: 1.0,
                    radius: 2.0.into(),
                },
                ..Default::default()
            }),
        );
    }
    col = col.push(cat_row);

    for rule in rules {
        col = col.push(
            row![
                text(format!("P{}", rule.priority))
                    .size(9)
                    .color(dna::ACCENT_OXIDE),
                text(rule.name.clone()).size(10).color(dna::TEXT_PRIMARY),
                text(format!(" ({:.2}mm)", rule.min_value_mm))
                    .size(9)
                    .color(dna::TEXT_MUTED_AA),
            ]
            .spacing(4)
            .align_y(iced::Alignment::Center),
        );
    }

    col = col.push(
        text(format!("3D DirectionSphere: {active_preset:?}"))
            .size(9)
            .color(dna::TEXT_MUTED_AA),
    );
    col.into()
}
