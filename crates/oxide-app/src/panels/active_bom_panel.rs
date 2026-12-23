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
    let mut healthy_n = 0usize;
    let mut review_n = 0usize;
    let mut no_stock_n = 0usize;
    let mut no_choice_n = 0usize;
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
        let health = item.health();
        match health {
            BomHealth::Healthy => healthy_n += 1,
            BomHealth::ReviewLifecycle => review_n += 1,
            BomHealth::NoStock => no_stock_n += 1,
            BomHealth::NoChoices => no_choice_n += 1,
        }
        let alt_count = item.choices.len().saturating_sub(1);
        let alt_badge = if alt_count > 0 {
            format!(" (+{alt_count} alt)")
        } else {
            String::new()
        };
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
                text(format!(
                    "{mpn} [{rank_label}]{alt_badge} {stock}pcs ${price:.3}"
                ))
                .size(9)
                .color(dna::TEXT_MUTED_AA),
                Space::new().width(6).height(Length::Shrink),
                text(health.label()).size(9).color(health_color),
            ]
            .spacing(4)
            .align_y(iced::Alignment::Center),
        );
        // P1 #12 — ActiveBOM depth: every PartChoice (rank, supplier,
        // lifecycle, stock, price) so alternate-part solutions are
        // reviewable in-panel like AD's Solutions tab.
        if !compact.enabled && item.choices.len() > 1 {
            let mut sorted: Vec<&oxide_types::active_bom::PartChoice> =
                item.choices.iter().collect();
            sorted.sort_by_key(|c| c.rank);
            for (i, choice) in sorted.iter().enumerate() {
                let marker = if i == 0 { "▸" } else { " " };
                col = col.push(
                    row![
                        text(format!(
                            "  {marker} #{:?} {} · {} · {:?} · {}pcs · ${:.3}",
                            choice.rank,
                            choice.mpn,
                            choice.supplier,
                            choice.lifecycle,
                            choice.stock,
                            choice.unit_price_usd
                        ))
                        .size(9)
                        .color(dna::TEXT_MUTED_AA),
                        Space::new().width(Length::Fill),
                        text(choice.manufacturer.clone())
                            .size(9)
                            .color(dna::TEXT_MUTED_AA),
                    ]
                    .spacing(4),
                );
            }
        }
    }

    col = col.push(separator(&ctx.tokens));
    col = col.push(
        row![
            text(format!("Board Unit Cost: ${total_cost:.2}"))
                .size(10)
                .color(dna::ACCENT_OXIDE),
            Space::new().width(Length::Fill),
            text(format!(
                "Lines: {}  OK:{healthy_n}  Rev:{review_n}  OOS:{no_stock_n}  None:{no_choice_n}",
                items.len()
            ))
            .size(9)
            .color(dna::TEXT_MUTED_AA),
        ]
        .align_y(iced::Alignment::Center),
    );
    col.into()
}
