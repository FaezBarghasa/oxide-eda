//! Rules & Constraints Wizard + 3D DirectionSphere camera preset strip.

use iced::widget::{Column, button, row, text};
use iced::{Background, Border, Element, Length};
use oxide_types::rules_constraints::{DesignRule, DirectionSpherePreset, RuleCategory};

use super::context::PanelContext;
use super::messages::PanelMsg;
use super::widgets::{section_title, separator};
use crate::styles::dna;

fn category_label(cat: RuleCategory) -> &'static str {
    match cat {
        RuleCategory::Electrical => "Electrical",
        RuleCategory::Routing => "Routing",
        RuleCategory::HighSpeed => "High Speed",
        RuleCategory::Manufacturing => "Manufacturing",
        RuleCategory::Plane => "Plane",
        RuleCategory::Placement => "Placement",
        RuleCategory::Testpoint => "Testpoint",
        RuleCategory::Mask => "Mask",
        RuleCategory::Smt => "SMT",
        RuleCategory::SignalIntegrity => "Signal Integrity",
    }
}

pub fn view_rules_wizard<'a>(
    ctx: &'a PanelContext,
    rules: &[DesignRule],
    _active_preset: DirectionSpherePreset,
) -> Element<'a, PanelMsg> {
    let mut col = Column::new().spacing(4).padding(6).width(Length::Fill);
    col = col.push(section_title("Rules & Constraints Wizard", &ctx.tokens));
    col = col.push(separator(&ctx.tokens));

    // Altium AD26 design-rule categories (D9): all ten.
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
    let mut cat_buttons: Vec<Element<'a, PanelMsg>> = Vec::with_capacity(categories.len());
    for cat in categories {
        let key = format!("rule_cat:{cat:?}");
        let active = ctx.collapsed_sections.contains(&key);
        cat_buttons.push(
            button(
                text(category_label(cat))
                    .size(dna::TEXT_XS)
                    .color(dna::TEXT_PRIMARY),
            )
            .padding([4, 8])
            .height(Length::Fixed(24.0))
            .on_press(PanelMsg::ToggleSection(key))
            .style(move |_: &iced::Theme, status| button::Style {
                background: Some(Background::Color(
                    if active || matches!(status, button::Status::Hovered) {
                        dna::ACCENT_SELECTION
                    } else {
                        dna::SURFACE_ELEVATED
                    },
                )),
                border: Border {
                    color: if active {
                        dna::ACCENT_OXIDE
                    } else {
                        dna::BORDER_CONTROL
                    },
                    width: 1.0,
                    radius: 2.0.into(),
                },
                ..Default::default()
            })
            .into(),
        );
    }
    col = col.push(
        iced_aw::Wrap::with_elements(cat_buttons)
            .spacing(4.0)
            .line_spacing(4.0),
    );

    let has_filter = categories
        .iter()
        .any(|c| ctx.collapsed_sections.contains(&format!("rule_cat:{c:?}")));
    for rule in rules {
        if has_filter
            && !ctx
                .collapsed_sections
                .contains(&format!("rule_cat:{:?}", rule.category))
        {
            continue;
        }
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

    col.into()
}
