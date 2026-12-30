//! ActiveBOM Studio (PartChoices, SetRanks, stock/price) & CompactMode view,
//! built on the shared sortable `oxide_widgets::data_grid`.

use std::cmp::Ordering;

use iced::widget::{Column, Space, row, text};
use iced::{Element, Length};
use oxide_types::active_bom::{BomHealth, BomLineItem, CompactMode};
use oxide_widgets::data_grid::{ColumnDef, GridCell, SortDir, SortState, data_grid, sort_indices};
use oxide_widgets::theme_ext;

use super::context::PanelContext;
use super::messages::PanelMsg;
use super::widgets::{section_title, separator};
use crate::styles::dna;

const BOM_COLUMNS: &[ColumnDef] = &[
    ColumnDef::new("Desig", Length::FillPortion(2)),
    ColumnDef::new("Qty", Length::FillPortion(1)),
    ColumnDef::new("MPN", Length::FillPortion(4)),
    ColumnDef::new("Rank", Length::FillPortion(2)),
    ColumnDef::new("Stock", Length::FillPortion(2)),
    ColumnDef::new("Price", Length::FillPortion(2)),
    ColumnDef::new("Health", Length::FillPortion(2)),
];

fn compare_bom_items(a: &BomLineItem, b: &BomLineItem, column: usize) -> Ordering {
    match column {
        0 => a.designator.cmp(&b.designator),
        1 => a.quantity.cmp(&b.quantity),
        2 => {
            let ma = a.preferred_choice().map(|c| c.mpn.as_str()).unwrap_or("");
            let mb = b.preferred_choice().map(|c| c.mpn.as_str()).unwrap_or("");
            ma.cmp(mb)
        }
        3 => {
            let ra = a.preferred_choice().map(|c| c.rank);
            let rb = b.preferred_choice().map(|c| c.rank);
            ra.cmp(&rb)
        }
        4 => {
            let sa = a.preferred_choice().map(|c| c.stock).unwrap_or(0);
            let sb = b.preferred_choice().map(|c| c.stock).unwrap_or(0);
            sa.cmp(&sb)
        }
        5 => {
            let pa = a
                .preferred_choice()
                .map(|c| c.unit_price_usd)
                .unwrap_or(0.0);
            let pb = b
                .preferred_choice()
                .map(|c| c.unit_price_usd)
                .unwrap_or(0.0);
            pa.partial_cmp(&pb).unwrap_or(Ordering::Equal)
        }
        _ => a.health().label().cmp(b.health().label()),
    }
}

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
            "ActiveBOM — Part Choices & Ranks"
        },
        &ctx.tokens,
    ));
    col = col.push(separator(&ctx.tokens));

    let (sort_col, sort_asc) = ctx.active_bom_sort;
    let sort = SortState::new(
        sort_col,
        if sort_asc {
            SortDir::Asc
        } else {
            SortDir::Desc
        },
    );
    let ordered = sort_indices(items, sort, compare_bom_items);

    let mut total_cost = 0.0_f64;
    let mut healthy_n = 0usize;
    let mut review_n = 0usize;
    let mut no_stock_n = 0usize;
    let mut no_choice_n = 0usize;

    let mut rows: Vec<Vec<GridCell>> = Vec::with_capacity(ordered.len());
    for idx in ordered {
        let item = &items[idx];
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
        let mpn_cell = if alt_count > 0 {
            format!("{mpn} (+{alt_count})")
        } else {
            mpn.to_string()
        };
        let health_color = match health {
            BomHealth::Healthy => theme_ext::success_color(&ctx.tokens),
            BomHealth::ReviewLifecycle => theme_ext::warning_color(&ctx.tokens),
            BomHealth::NoStock => theme_ext::error_color(&ctx.tokens),
            BomHealth::NoChoices => theme_ext::text_secondary(&ctx.tokens),
        };
        rows.push(vec![
            GridCell::new(item.designator.clone()).with_color(dna::TEXT_PRIMARY),
            GridCell::new(format!("{}", item.quantity)).with_color(dna::TEXT_PRIMARY),
            GridCell::new(mpn_cell).with_color(dna::TEXT_MUTED_AA),
            GridCell::new(rank_label).with_color(dna::TEXT_MUTED_AA),
            GridCell::new(format!("{stock}")).with_color(dna::TEXT_MUTED_AA),
            GridCell::new(format!("${price:.3}")).with_color(dna::TEXT_MUTED_AA),
            GridCell::new(health.label()).with_color(health_color),
        ]);
    }

    col = col.push(data_grid(
        BOM_COLUMNS,
        rows,
        Some(sort),
        Some(PanelMsg::ActiveBomSort),
        &ctx.tokens,
        compact.enabled,
    ));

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
