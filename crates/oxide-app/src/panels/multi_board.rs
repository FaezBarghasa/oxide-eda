//! S4.7 (seamless-UX plan) — the **MultiBoard panel**: the P18
//! logical-system surface. `oxide-types::multiboard_system` already
//! carries the manifest (board targets, inter-board net links,
//! union-find net propagation, cross-board probing) and the MCAD
//! mating side; this panel exposes it in the dock (right, AD's
//! system-design position).
//!
//! Empty state offers the one action that builds the manifest —
//! "Link open boards" — from every loaded project's PCB file. With a
//! system loaded the panel lists boards, links, propagated nets and
//! probe results.

use iced::widget::{Column, Space, button, container, row, scrollable, text};
use iced::{Element, Length};
use oxide_widgets::theme_ext;

use super::context::PanelContext;
use super::messages::PanelMsg;
use super::widgets::{section_title, separator};

/// Render the MultiBoard panel.
pub fn view_multi_board<'a>(ctx: &'a PanelContext) -> Element<'a, PanelMsg> {
    let tokens = &ctx.tokens;
    let primary = theme_ext::text_primary(tokens);
    let muted = theme_ext::text_secondary(tokens);
    let accent = theme_ext::accent(tokens);

    let mut col = Column::new().spacing(6).padding(8).width(Length::Fill);
    col = col.push(
        row![
            section_title("MultiBoard System", tokens),
            Space::new().width(Length::Fill),
        ]
        .align_y(iced::Alignment::Center),
    );
    col = col.push(separator(tokens));

    let Some(system) = ctx.multiboard_system.as_ref() else {
        col = col.push(
            text(
                "No logical system yet. Altium's multi-board design \
                 space links several boards into one system with \
                 propagated nets — load your board projects, then link \
                 them.",
            )
            .size(10)
            .color(muted),
        );
        col = col.push(
            button(text("Link open boards").size(10).color(accent))
                .padding([3, 8])
                .on_press(PanelMsg::MultiBoardLinkOpenBoards)
                .style(crate::styles::menu_item(tokens)),
        );
        return container(col).width(Length::Fill).into();
    };

    // System name + boards.
    col = col.push(
        text(format!("System: {}", system.name))
            .size(10)
            .color(primary),
    );
    col = col.push(
        text(format!("{} board(s)", system.boards.len()))
            .size(9)
            .color(muted),
    );
    let mut boards = Column::new().spacing(2).width(Length::Fill);
    for board in &system.boards {
        boards = boards.push(
            row![
                text(format!("▪ {} — {}", board.board_id, board.label))
                    .size(10)
                    .color(primary),
                Space::new().width(Length::Fill),
                text(board.source.clone()).size(9).color(muted),
            ]
            .align_y(iced::Alignment::Center),
        );
    }
    col = col.push(
        scrollable(boards)
            .width(Length::Fill)
            .height(Length::Shrink),
    );

    // Inter-board links + propagated nets.
    if !system.links.is_empty() {
        col = col.push(text("Net links").size(10).color(primary));
        let mut links = Column::new().spacing(2).width(Length::Fill);
        for link in &system.links {
            links = links.push(
                text(format!(
                    "{} → {}{}",
                    link.from.key(),
                    link.to.key(),
                    link.net_name
                        .as_ref()
                        .map(|n| format!("  [{n}]"))
                        .unwrap_or_default()
                ))
                .size(9)
                .color(muted),
            );
        }
        col = col.push(links);
    }

    // Propagated nets (union-find over the links).
    let propagated = system.propagate_nets();
    if !propagated.is_empty() {
        col = col.push(
            text(format!("Propagated nets ({})", propagated.len()))
                .size(10)
                .color(primary),
        );
    }

    // Probe action — cross-board probing is the panel's payoff.
    col = col.push(
        button(text("Probe cross-board connections").size(10).color(accent))
            .padding([3, 8])
            .on_press(PanelMsg::MultiBoardProbe)
            .style(crate::styles::menu_item(tokens)),
    );

    container(col).width(Length::Fill).into()
}
