//! S3 (seamless-UX plan) — the **Undo List** panel: Altium's named
//! undo-step list (the toolbar undo dropdown's full surface). AD users
//! open it constantly to jump between named steps; Oxide had git
//! History (right dock) but no Undo List.
//!
//! Rows come from `PcbEngine::history_names()` / `redo_names()` — the
//! forward command's human-readable name ("Move Footprint", "Add Via"…)
//! mirrored through undo→redo round-trips, so both stacks show the same
//! labels. Clicking a row undoes to that step (AD's "undo to here");
//! the footer rows undo/redo one step at a time.

use iced::widget::{Column, Space, button, container, row, scrollable, text};
use iced::{Element, Length};
use oxide_widgets::theme_ext;

use super::context::PanelContext;
use super::messages::PanelMsg;
use super::widgets::{section_title, separator};

/// Undo/redo step-name snapshot for the panel (mirrored from the
/// active `PcbEngine` by `refresh_panel_ctx`).
#[derive(Debug, Clone, Default)]
pub struct UndoListState {
    /// Undo-stack names, oldest first (engine order).
    pub undo_names: Vec<String>,
    /// Redo-stack names, oldest first.
    pub redo_names: Vec<String>,
}

impl UndoListState {
    pub fn is_empty(&self) -> bool {
        self.undo_names.is_empty() && self.redo_names.is_empty()
    }
}

/// Render the Undo List panel.
pub fn view_undo_list<'a>(ctx: &'a PanelContext) -> Element<'a, PanelMsg> {
    let tokens = &ctx.tokens;
    let primary = theme_ext::text_primary(tokens);
    let muted = theme_ext::text_secondary(tokens);
    let accent = theme_ext::accent(tokens);

    let mut col = Column::new().spacing(6).padding(8).width(Length::Fill);
    col = col.push(
        row![
            section_title("Undo List", tokens),
            Space::new().width(Length::Fill),
        ]
        .align_y(iced::Alignment::Center),
    );
    col = col.push(separator(tokens));

    let state = &ctx.undo_list;
    if state.is_empty() {
        col = col.push(
            text(
                "No undo steps yet — every PCB edit names itself here, \
                 exactly like Altium's undo dropdown.",
            )
            .size(10)
            .color(muted),
        );
        return container(col).width(Length::Fill).into();
    }

    // Undo steps, newest first (AD displays the most recent at top).
    let mut undo_col = Column::new().spacing(2).width(Length::Fill);
    for (display_idx, name) in state.undo_names.iter().enumerate().rev() {
        // `display_idx` counts from the OLDEST end; the click handler
        // undoes down to that entry (keep = display_idx + 1 … the
        // clicked step becomes the last applied one).
        undo_col = undo_col.push(
            row![
                text(format!("↩ {name}")).size(10).color(primary),
                Space::new().width(Length::Fill),
                button(text("undo to here").size(9).color(accent))
                    .padding([0, 4])
                    .on_press(PanelMsg::UndoListJump(display_idx))
                    .style(crate::styles::menu_item(tokens)),
            ]
            .align_y(iced::Alignment::Center),
        );
    }
    col = col.push(
        scrollable(undo_col)
            .width(Length::Fill)
            .height(Length::Fill),
    );

    // Redo steps + single-step controls.
    if !state.redo_names.is_empty() {
        let mut redo_col = Column::new().spacing(2).width(Length::Fill);
        for name in state.redo_names.iter() {
            redo_col = redo_col.push(text(format!("↪ {name}")).size(10).color(muted));
        }
        col = col.push(redo_col);
    }
    col = col.push(
        row![
            button(text("Undo").size(10).color(primary))
                .padding([2, 8])
                .on_press(PanelMsg::UndoListStep { redo: false })
                .style(crate::styles::menu_item(tokens)),
            Space::new().width(6),
            button(text("Redo").size(10).color(primary))
                .padding([2, 8])
                .on_press(PanelMsg::UndoListStep { redo: true })
                .style(crate::styles::menu_item(tokens)),
        ]
        .align_y(iced::Alignment::Center),
    );

    container(col).width(Length::Fill).into()
}
