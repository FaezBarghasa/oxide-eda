//! ActiveBOM Studio (PartChoices, SetRanks, stock/price) & CompactMode view.

use iced::widget::{Column, Space, row, text};
use iced::{Element, Length};
use oxide_types::active_bom::{BomHealth, BomLineItem, CompactMode};
use oxide_widgets::theme_ext;

use super::context::PanelContext;
use super::messages::PanelMsg;
use super::widgets::{section_title, separator};
use crate::styles::dna;

pub fn view_active_bom<'a>(
    ctx: &'a PanelContext,
    items: &[BomLineItem],
    compact: CompactMode,
) -> Element<'a, PanelMsg> {
    let mut col = Column::new()
        .spacing(if compact.enabled { 2 } else { 4 })
        .padding(6)
        .width(Length::Fill);

    col = col.push(section_title(
        if compact.enabled {
            "ActiveBOM (Compact)"
        } else {
            "ActiveBOM — PartChoices & SetRanks"
        },
        &ctx.tokens,
    ));
    col = col.push(separator(&ctx.tokens));

    let mut total_cost = 0.0_f64;
    for item in items {
        let preferred = item.preferred_choice();
        let (mpn, stock, price, rank_label) = match preferred {
            Some(c) => {
                total_cost += c.unit_price_usd * item.quantity as f64;
                (
                    c.mpn.as_str(),
                    c.stock,
                    c.unit_price_usd,
                    format!("{:?}", c.rank),
                )
            }
            None => ("Unassigned", 0, 0.0, "Unranked".to_string()),
        };
        // F4 health column: the verdict's label + semantic token
        // colour — never colour alone (WCAG 1.4.1), never a unicode
        // pictograph (A5 convention).
        let health = item.health();
        let health_color = match health {
            BomHealth::Healthy => theme_ext::success_color(&ctx.tokens),
            BomHealth::ReviewLifecycle => theme_ext::warning_color(&ctx.tokens),
            BomHealth::NoStock => theme_ext::error_color(&ctx.tokens),
            BomHealth::NoChoices => theme_ext::text_secondary(&ctx.tokens),
        };
        col = col.push(
            row![
                text(format!("{} (x{})", item.designator, item.quantity))
                    .size(10)
                    .color(dna::TEXT_PRIMARY),
                Space::new().width(Length::Fill),
                text(format!("{mpn} [{rank_label}] {stock}pcs ${price:.3}"))
                    .size(9)
                    .color(dna::TEXT_MUTED_AA),
                Space::new().width(6).height(Length::Shrink),
                text(health.label()).size(9).color(health_color),
            ]
            .spacing(4)
            .align_y(iced::Alignment::Center),
        );
    }

    col = col.push(separator(&ctx.tokens));
    col = col.push(
        text(format!("Board Unit Cost: ${total_cost:.2}"))
            .size(10)
            .color(dna::ACCENT_OXIDE),
    );
    col.into()
}
