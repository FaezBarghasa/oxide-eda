//! Live REPL panel for Oxide EDA (H2H-PLAN Phase H2) — the
//! KiCad `kicad_pyshell` counterpart, agent-native.
//!
//! The REPL scripts the *running* editor through the **same Elm
//! update path** every other surface uses (hard invariant: no
//! mutation bypass): a line evaluates to a [`ReplVerdict`], the
//! handler dispatches it through `core_to_message` /
//! `apply_pcb_command`, and the result logs to the panel's output.
//! Humans and agents share one surface — the **catalog is the doc
//! source** (niche injection): every command id in the registry is
//! REPL vocabulary on day one.
//!
//! Three line forms:
//! - `help` — the vocabulary hint (catalog count + `place` form).
//! - `place <refdes> <x> <y>` — a real board edit (places a
//!   footprint through the mutation gateway).
//! - `<command_id>` — any catalog id, dispatched through the bridge
//!   the keybindings use (untrusted input: never panics).

use iced::widget::{Column, Space, button, container, row, scrollable, text, text_input};
use iced::{Element, Length};
use oxide_widgets::theme_ext;

use super::context::PanelContext;
use super::messages::PanelMsg;
use super::widgets::section_title;

/// State for the REPL panel.
#[derive(Debug, Clone, Default)]
pub struct ReplPanelState {
    /// Live text-input buffer.
    pub input: String,
    /// The output log (newest last; the view renders the tail).
    pub output: Vec<String>,
    /// Command history (for future recall-up bindings).
    pub history: Vec<String>,
}

/// What a REPL line resolves to — the pure half of the evaluate.
#[derive(Debug, Clone, PartialEq)]
pub enum ReplVerdict {
    /// `help` — render the vocabulary hint.
    Help,
    /// `place <refdes> <x> <y>` — a real board edit.
    Place { reference: String, x: f64, y: f64 },
    /// A catalog command id — dispatched through the bridge.
    Command(crate::keymap::AppCommandId),
    /// Anything else — logged as unknown, never a panic.
    Unknown,
}

/// Pure evaluation: line → verdict. No state, no IO.
pub fn evaluate(line: &str) -> ReplVerdict {
    let trimmed = line.trim();
    if trimmed.is_empty() {
        return ReplVerdict::Unknown;
    }
    if trimmed == "help" {
        return ReplVerdict::Help;
    }
    if let Some(rest) = trimmed.strip_prefix("place ") {
        let mut parts = rest.split_whitespace();
        if let (Some(reference), Some(x), Some(y)) = (parts.next(), parts.next(), parts.next())
            && let (Ok(x), Ok(y)) = (x.parse::<f64>(), y.parse::<f64>())
        {
            return ReplVerdict::Place {
                reference: reference.to_string(),
                x,
                y,
            };
        }
        return ReplVerdict::Unknown;
    }
    // Command ids are untrusted input: lowercase/digit/underscore
    // charset only — `AppCommandId::new` rejects the rest, and an id
    // with no dispatch arm logs honestly instead of panicking.
    match crate::keymap::AppCommandId::new(trimmed) {
        Ok(id) => ReplVerdict::Command(id),
        Err(_) => ReplVerdict::Unknown,
    }
}

pub fn view_repl<'a>(ctx: &'a PanelContext) -> Element<'a, PanelMsg> {
    let state = &ctx.repl_state;

    let mut col: Column<'a, PanelMsg> = Column::new()
        .spacing(4)
        .padding(6)
        .width(Length::Fill)
        .height(Length::Fill);

    col = col.push(section_title("REPL Console", &ctx.tokens));

    // Output log — the tail is what matters; render the last 64 lines.
    let tail_start = state.output.len().saturating_sub(64);
    let mut log_col: Column<'a, PanelMsg> = Column::new().spacing(2);
    for line in &state.output[tail_start..] {
        log_col = log_col.push(
            text(line.clone())
                .size(10)
                .color(theme_ext::text_primary(&ctx.tokens)),
        );
    }
    if state.output.is_empty() {
        log_col = log_col.push(
            text("REPL idle — type `help` for the vocabulary.")
                .size(10)
                .color(theme_ext::text_secondary(&ctx.tokens)),
        );
    }
    let tokens = ctx.tokens;
    col = col.push(
        container(scrollable(log_col).height(Length::Fill).width(Length::Fill))
            .width(Length::Fill)
            .style(move |_theme| iced::widget::container::Style {
                background: Some(iced::Background::Color(theme_ext::to_color(
                    &tokens.panel_bg,
                ))),
                border: iced::Border {
                    color: theme_ext::border_color(&tokens),
                    width: 0.5,
                    radius: 0.0.into(),
                },
                ..Default::default()
            }),
    );

    // Input row: submit on Enter, echo every keystroke.
    col = col.push(
        row![
            text("> ").size(12).color(theme_ext::accent(&ctx.tokens)),
            text_input("command id, `place R1 10 20`, or `help`…", &state.input)
                .size(11)
                .padding([2, 6])
                .width(Length::Fill)
                .on_input(PanelMsg::SetReplInput)
                .on_submit(PanelMsg::ReplSubmit),
            button(
                text("Run")
                    .size(11)
                    .color(theme_ext::text_primary(&ctx.tokens))
            )
            .padding([2, 10])
            .on_press(PanelMsg::ReplSubmit)
            .style(crate::styles::menu_item(&ctx.tokens)),
        ]
        .spacing(4)
        .align_y(iced::Alignment::Center),
    );

    // History counter — honest, never invented.
    col = col.push(row![
        Space::new().width(Length::Fill).height(Length::Shrink),
        text(format!("{} command(s) in history", state.history.len()))
            .size(9)
            .color(theme_ext::text_secondary(&ctx.tokens)),
    ]);

    col.into()
}
