//! S4.8 (seamless-UX plan) — the **Testpoint Manager** panel. AD's
//! `adding-testpoints.md` flow: every testpoint candidate on the board
//! in one list, click → select + camera focus. P1 #9 landed the
//! dedicated pad testpoint *attribute* (`Pad::testpoint`, cycled from
//! the Properties panel): when any pad carries one, exactly those pads
//! are listed; otherwise the panel falls back to its `PadType::
//! Connect`/`Thru` heuristic so unattributed boards still surface
//! candidates.

use iced::widget::{Column, Space, button, container, row, scrollable, text};
use iced::{Element, Length};
use oxide_widgets::theme_ext;

use super::context::PanelContext;
use super::messages::PanelMsg;
use super::widgets::{section_title, separator};

/// One testpoint candidate row.
#[derive(Debug, Clone)]
pub struct TestpointEntry {
    /// Footprint reference owning the pad (e.g. `"U1"`).
    pub reference: String,
    /// Pad number.
    pub pad_number: String,
    /// Net name (empty = unconnected).
    pub net: String,
    /// Pad uuid for select + focus.
    pub uuid: uuid::Uuid,
    /// Testpoint kind label ("Connect" / "Thru" from the explicit
    /// attribute, or the `PadType` when falling back to the heuristic).
    pub kind: String,
}

/// Render the Testpoint Manager panel.
pub fn view_testpoint_manager<'a>(ctx: &'a PanelContext) -> Element<'a, PanelMsg> {
    let tokens = &ctx.tokens;
    let primary = theme_ext::text_primary(tokens);
    let muted = theme_ext::text_secondary(tokens);
    let accent = theme_ext::accent(tokens);

    let mut col = Column::new().spacing(6).padding(8).width(Length::Fill);
    col = col.push(
        row![
            section_title("Testpoint Manager", tokens),
            Space::new().width(Length::Fill),
            text(format!("{} candidate(s)", ctx.testpoints.len()))
                .size(9)
                .color(muted),
        ]
        .align_y(iced::Alignment::Center),
    );
    col = col.push(separator(tokens));

    if ctx.testpoints.is_empty() {
        col = col.push(
            text(
                "No testpoint candidates — open a PCB document, then \
                 mark pads via Properties ▸ Testpoint (or rely on the \
                 Connect/Thru pad-type heuristic).",
            )
            .size(10)
            .color(muted),
        );
        return container(col).width(Length::Fill).into();
    }

    let mut list = Column::new().spacing(2).width(Length::Fill);
    for entry in ctx.testpoints.iter().take(500) {
        list = list.push(
            row![
                text(format!("{}·{}", entry.reference, entry.pad_number))
                    .size(10)
                    .color(primary),
                text(format!("[{}]", entry.kind)).size(9).color(accent),
                Space::new().width(Length::Fill),
                text(if entry.net.is_empty() {
                    "—".to_string()
                } else {
                    entry.net.clone()
                })
                .size(9)
                .color(muted),
                button(text("›").size(11).color(accent))
                    .padding([0, 4])
                    .on_press(PanelMsg::TestpointFocus(entry.uuid))
                    .style(crate::styles::menu_item(tokens)),
            ]
            .align_y(iced::Alignment::Center),
        );
    }
    col = col.push(scrollable(list).width(Length::Fill));

    container(col).width(Length::Fill).into()
}
