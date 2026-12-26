//! Align… dialog modal (Phase 2 — Altium `PCB:AlignComponents`).
//!
//! The app-level counterpart of the footprint editor's align modal:
//! two axis groups of mutually-exclusive option chips (Horizontal:
//! Left / Center / Right / Distribute; Vertical: Top / Center /
//! Bottom / Distribute), plus Cancel / OK. Confirm applies BOTH chosen
//! axes under a SINGLE undo snapshot — the footprint editor's contract,
//! honoured app-wide.
//!
//! In-app modal, not an OS window: Oxide runs borderless everywhere
//! (`bootstrap/new.rs` — `decorations: false`), same chrome as
//! `passive_calculator_modal`.

use iced::widget::{Space, button, column, container, row, text};
use iced::{Background, Border, Color, Element, Length};
use oxide_types::theme::{ThemeId, ThemeTokens};

use crate::app::view::dialogs::{
    MODAL_HEADER_HEIGHT, MODAL_HEADER_PADDING, MODAL_HEADER_TITLE_SIZE, close_x_button,
};
use crate::app::{AlignAxisOp, AlignDialogState, Message, UiMsg};
use crate::styles;

const MODAL_W: f32 = 460.0;

/// The horizontal-axis option chips, in display order.
const HORIZONTAL_OPTIONS: [(&str, Option<AlignAxisOp>); 5] = [
    ("None", None),
    ("Left", Some(AlignAxisOp::Left)),
    ("Center", Some(AlignAxisOp::CenterH)),
    ("Right", Some(AlignAxisOp::Right)),
    ("Distribute", Some(AlignAxisOp::DistributeH)),
];

/// The vertical-axis option chips, in display order.
const VERTICAL_OPTIONS: [(&str, Option<AlignAxisOp>); 5] = [
    ("None", None),
    ("Top", Some(AlignAxisOp::Top)),
    ("Center", Some(AlignAxisOp::CenterV)),
    ("Bottom", Some(AlignAxisOp::Bottom)),
    ("Distribute", Some(AlignAxisOp::DistributeV)),
];

pub fn view<'a>(
    tokens: &'a ThemeTokens,
    theme_id: ThemeId,
    dialog: &'a AlignDialogState,
) -> Element<'a, Message> {
    let text_primary = styles::ti(tokens.text);
    let text_secondary = styles::ti(tokens.text_secondary);
    let border_c = styles::ti(tokens.border);
    let accent_c = styles::ti(tokens.accent);

    let header = container(
        row![
            text("Align Selection")
                .size(MODAL_HEADER_TITLE_SIZE)
                .color(text_primary),
            Space::new().width(Length::Fill),
            close_x_button(Message::Ui(UiMsg::AlignCancel), theme_id, text_secondary,),
        ]
        .align_y(iced::Alignment::Center),
    )
    .width(Length::Fill)
    .height(MODAL_HEADER_HEIGHT)
    .padding(MODAL_HEADER_PADDING)
    .style(styles::modal_header_strip(tokens));

    // One labelled axis group: a caption over a wrapping row of
    // mutually-exclusive option chips. The selected chip fills with
    // the accent colour.
    let axis_group = |caption: &'static str,
                      options: &'static [(&str, Option<AlignAxisOp>)],
                      selected: Option<AlignAxisOp>,
                      is_h: bool|
     -> Element<'a, Message> {
        let mut chips = row![].spacing(6.0);
        for &(label, option) in options {
            let msg = if is_h {
                Message::Ui(UiMsg::AlignSetHorizontal(option))
            } else {
                Message::Ui(UiMsg::AlignSetVertical(option))
            };
            chips = chips.push(option_chip(
                label,
                option == selected,
                msg,
                accent_c,
                text_secondary,
                border_c,
            ));
        }
        column![text(caption).size(11.0).color(text_secondary), chips,]
            .spacing(6.0)
            .into()
    };

    let body = container(
        column![
            axis_group("Horizontal", &HORIZONTAL_OPTIONS, dialog.horizontal, true),
            axis_group("Vertical", &VERTICAL_OPTIONS, dialog.vertical, false),
        ]
        .spacing(12.0),
    )
    .padding(14.0);

    let footer = row![
        Space::new().width(Length::Fill),
        button(container(text("Cancel").size(12.0).color(text_primary)).padding([5.0, 12.0]),)
            .on_press(Message::Ui(UiMsg::AlignCancel))
            .style(move |_: &iced::Theme, _| button::Style {
                background: Some(Background::Color(Color::TRANSPARENT)),
                border: Border {
                    width: 1.0,
                    radius: 4.0.into(),
                    color: border_c,
                },
                text_color: text_primary,
                ..button::Style::default()
            }),
        Space::new().width(8.0),
        button(container(text("OK").size(12.0).color(Color::WHITE)).padding([5.0, 14.0]),)
            .on_press(Message::Ui(UiMsg::AlignConfirm))
            .style(move |_: &iced::Theme, _| button::Style {
                background: Some(Background::Color(accent_c)),
                border: Border {
                    width: 0.0,
                    radius: 4.0.into(),
                    color: accent_c,
                },
                text_color: Color::WHITE,
                ..button::Style::default()
            }),
    ]
    .align_y(iced::Alignment::Center);

    let card = container(
        column![
            header,
            body,
            container(footer).padding(iced::Padding {
                top: 0.0,
                right: 14.0,
                bottom: 14.0,
                left: 14.0,
            }),
        ]
        .spacing(0),
    )
    .width(Length::Fixed(MODAL_W))
    .clip(true)
    .style(styles::modal_card(tokens));

    container(card)
        .width(Length::Fill)
        .height(Length::Fill)
        .center_x(Length::Fill)
        .center_y(Length::Fill)
        .into()
}

/// One mutually-exclusive option chip. `selected` fills it with the
/// accent colour; otherwise it is a bordered, muted, transparent chip.
fn option_chip<'a>(
    label: &'static str,
    selected: bool,
    message: Message,
    accent: Color,
    text_muted: Color,
    border: Color,
) -> Element<'a, Message> {
    let (bg, fg) = if selected {
        (accent, Color::WHITE)
    } else {
        (Color::TRANSPARENT, text_muted)
    };
    button(container(text(label).size(11.0).color(fg)).padding([4.0, 9.0]))
        .on_press(message)
        .style(move |_: &iced::Theme, _| button::Style {
            background: Some(Background::Color(bg)),
            border: Border {
                width: 1.0,
                radius: 4.0.into(),
                color: border,
            },
            text_color: fg,
            ..button::Style::default()
        })
        .into()
}
