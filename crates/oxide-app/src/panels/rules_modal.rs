//! Wide centered Altium-style Design Rules & Constraints modal (`1040×680`),
//! opened via `D, R` or `Design ▸ Rules...`.

use iced::widget::{Column, Row, button, container, row, scrollable, text};
use iced::{Alignment, Background, Border, Color, Element, Length, Padding};
use oxide_types::theme::ThemeTokens;

use crate::app::{Message, OverlayMsg};
use crate::panels::PanelMsg;

/// Modal dimensions matching Altium Designer's PCB Rules and Constraints Editor.
pub const RULES_MODAL_WIDTH: f32 = 1040.0;
pub const RULES_MODAL_HEIGHT: f32 = 680.0;

const CATEGORIES: &[&str] = &[
    "Electrical",
    "Routing",
    "High Speed",
    "Manufacturing",
    "Plane",
    "Placement",
    "Testpoint",
    "Mask",
    "SMT",
    "Signal Integrity",
];

struct RuleMatrixRow {
    category: &'static str,
    name: &'static str,
    scope: &'static str,
    constraint: &'static str,
    value: &'static str,
    enabled: bool,
}

const DEFAULT_RULES: &[RuleMatrixRow] = &[
    RuleMatrixRow {
        category: "Electrical",
        name: "Clearance",
        scope: "All ↔ All",
        constraint: "Minimum Clearance",
        value: "0.150 mm",
        enabled: true,
    },
    RuleMatrixRow {
        category: "Electrical",
        name: "Short-Circuit",
        scope: "All",
        constraint: "Allowed",
        value: "No",
        enabled: true,
    },
    RuleMatrixRow {
        category: "Electrical",
        name: "Un-Routed Net",
        scope: "All",
        constraint: "Check Completeness",
        value: "Enabled",
        enabled: true,
    },
    RuleMatrixRow {
        category: "Routing",
        name: "Width",
        scope: "All Signal Layers",
        constraint: "Min / Preferred / Max",
        value: "0.150 / 0.250 / 2.500 mm",
        enabled: true,
    },
    RuleMatrixRow {
        category: "Routing",
        name: "Routing Via Style",
        scope: "All",
        constraint: "Drill / Diameter (Min)",
        value: "0.200 / 0.450 mm",
        enabled: true,
    },
    RuleMatrixRow {
        category: "Routing",
        name: "Routing Layers",
        scope: "All",
        constraint: "Top / Bottom",
        value: "Enabled",
        enabled: true,
    },
    RuleMatrixRow {
        category: "High Speed",
        name: "Differential Pairs",
        scope: "All Diff Pairs",
        constraint: "Target Gap / Width",
        value: "0.200 / 0.200 mm",
        enabled: true,
    },
    RuleMatrixRow {
        category: "Manufacturing",
        name: "Minimum Annular Ring",
        scope: "All Vias / Pads",
        constraint: "Minimum Ring",
        value: "0.125 mm",
        enabled: true,
    },
    RuleMatrixRow {
        category: "Manufacturing",
        name: "Silk to Solder Mask",
        scope: "All",
        constraint: "Minimum Clearance",
        value: "0.150 mm",
        enabled: true,
    },
    RuleMatrixRow {
        category: "Placement",
        name: "Component Clearance",
        scope: "All Footprints",
        constraint: "Body Overlap Check",
        value: "0.000 mm (body)",
        enabled: true,
    },
];

/// Renders the centered `1040×680` Altium-style Rules Matrix modal.
pub fn view_rules_modal<'a>(tokens: &ThemeTokens) -> Element<'a, Message> {
    let bg = crate::styles::ti(tokens.bg);
    let panel_bg = crate::styles::ti(tokens.panel_bg);
    let border = crate::styles::ti(tokens.border);
    let text_c = crate::styles::ti(tokens.text);
    let muted_c = crate::styles::ti(tokens.text_secondary);
    let accent_c = crate::styles::ti(tokens.accent);
    let hover_bg = crate::styles::ti(tokens.hover);

    let header = container(
        row![
            text("PCB Rules and Constraints Editor")
                .size(14)
                .color(text_c),
            iced::widget::Space::new().width(Length::Fill),
            button(text("Run DRC").size(11).color(text_c))
                .padding([4, 10])
                .on_press(Message::Dock(crate::dock::DockMessage::Panel(
                    PanelMsg::RunDrc
                )))
                .style(move |_: &iced::Theme, status: button::Status| {
                    let hovered = matches!(status, button::Status::Hovered);
                    button::Style {
                        background: Some(Background::Color(if hovered {
                            accent_c
                        } else {
                            panel_bg
                        })),
                        text_color: text_c,
                        border: Border {
                            color: accent_c,
                            width: 1.0,
                            radius: 3.0.into(),
                        },
                        ..Default::default()
                    }
                }),
            button(text("Close (Esc)").size(11).color(text_c))
                .padding([4, 10])
                .on_press(Message::Overlay(OverlayMsg::CloseRulesModal))
                .style(move |_: &iced::Theme, status: button::Status| {
                    let hovered = matches!(status, button::Status::Hovered);
                    button::Style {
                        background: Some(Background::Color(if hovered {
                            hover_bg
                        } else {
                            panel_bg
                        })),
                        text_color: text_c,
                        border: Border {
                            color: border,
                            width: 1.0,
                            radius: 3.0.into(),
                        },
                        ..Default::default()
                    }
                }),
        ]
        .spacing(8)
        .align_y(Alignment::Center),
    )
    .width(Length::Fill)
    .padding([10, 14])
    .style(move |_: &iced::Theme| container::Style {
        background: Some(Background::Color(panel_bg)),
        border: Border {
            color: border,
            width: 1.0,
            radius: 0.0.into(),
        },
        ..Default::default()
    });

    // Left 10-category Altium tree.
    let mut tree = Column::new().spacing(2).padding(8);
    tree = tree.push(text("Design Rules").size(11).color(muted_c));
    for (idx, cat) in CATEGORIES.iter().enumerate() {
        let is_first = idx == 0;
        tree = tree.push(
            container(
                text(*cat)
                    .size(11)
                    .color(if is_first { accent_c } else { text_c }),
            )
            .width(Length::Fill)
            .padding([5, 8])
            .style(move |_: &iced::Theme| container::Style {
                background: if is_first {
                    Some(Background::Color(Color {
                        a: 0.22,
                        ..accent_c
                    }))
                } else {
                    None
                },
                border: Border {
                    color: if is_first {
                        accent_c
                    } else {
                        Color::TRANSPARENT
                    },
                    width: if is_first { 1.0 } else { 0.0 },
                    radius: 2.0.into(),
                },
                ..Default::default()
            }),
        );
    }

    let left_pane = container(scrollable(tree))
        .width(Length::Fixed(230.0))
        .height(Length::Fill)
        .style(move |_: &iced::Theme| container::Style {
            background: Some(Background::Color(panel_bg)),
            border: Border {
                color: border,
                width: 1.0,
                radius: iced::border::Radius {
                    top_left: 0.0,
                    top_right: 0.0,
                    bottom_right: 0.0,
                    bottom_left: 5.0,
                },
            },
            ..Default::default()
        });

    // Right spreadsheet-style Rules Matrix.
    let col_hdr = |label: &'static str, w: f32| {
        container(text(label).size(10).color(muted_c))
            .width(Length::Fixed(w))
            .padding([6, 8])
    };
    let mut table = Column::new().spacing(0);
    table = table.push(
        container(
            row![
                col_hdr("Category", 120.0),
                col_hdr("Rule", 160.0),
                col_hdr("Scope", 140.0),
                col_hdr("Constraint", 160.0),
                col_hdr("Value", 160.0),
                col_hdr("On", 42.0),
            ]
            .align_y(Alignment::Center),
        )
        .width(Length::Fill)
        .style(move |_: &iced::Theme| container::Style {
            background: Some(Background::Color(panel_bg)),
            border: Border {
                color: border,
                width: 1.0,
                radius: 0.0.into(),
            },
            ..Default::default()
        }),
    );

    for (i, r) in DEFAULT_RULES.iter().enumerate() {
        let cell = |val: &'static str, w: f32, c: Color| {
            container(text(val).size(11).color(c))
                .width(Length::Fixed(w))
                .padding([7, 8])
        };
        let zebra = if i % 2 == 0 { bg } else { panel_bg };
        table = table.push(
            container(
                row![
                    cell(r.category, 120.0, muted_c),
                    cell(r.name, 160.0, text_c),
                    cell(r.scope, 140.0, muted_c),
                    cell(r.constraint, 160.0, text_c),
                    cell(r.value, 160.0, accent_c),
                    cell(if r.enabled { "✓" } else { "—" }, 42.0, text_c),
                ]
                .align_y(Alignment::Center),
            )
            .width(Length::Fill)
            .style(move |_: &iced::Theme| container::Style {
                background: Some(Background::Color(zebra)),
                border: Border {
                    color: border,
                    width: 0.5,
                    radius: 0.0.into(),
                },
                ..Default::default()
            }),
        );
    }

    let right_pane = container(scrollable(table))
        .width(Length::Fill)
        .height(Length::Fill)
        .padding(Padding::from(10));

    let body = Row::new()
        .push(left_pane)
        .push(right_pane)
        .height(Length::Fill);

    let modal_card = container(Column::new().push(header).push(body))
        .width(Length::Fixed(RULES_MODAL_WIDTH))
        .height(Length::Fixed(RULES_MODAL_HEIGHT))
        .style(move |_: &iced::Theme| container::Style {
            background: Some(Background::Color(bg)),
            border: Border {
                color: accent_c,
                width: 1.5,
                radius: 6.0.into(),
            },
            ..Default::default()
        });

    container(modal_card)
        .width(Length::Fill)
        .height(Length::Fill)
        .align_x(Alignment::Center)
        .align_y(Alignment::Center)
        .style(|_: &iced::Theme| container::Style {
            background: Some(Background::Color(Color::from_rgba(0.0, 0.0, 0.0, 0.55))),
            ..Default::default()
        })
        .into()
}
