//! Wide centered Altium-style Design Rules & Constraints modal (`1040×680`),
//! opened via `D, R` or `Design ▸ Rules...`.

use iced::widget::{Column, Row, button, container, row, scrollable, text};
use iced::{Alignment, Background, Border, Color, Element, Length, Padding};
use oxide_types::rules_constraints::{DesignRule, RuleCategory};
use oxide_types::theme::ThemeTokens;

use crate::app::{Message, OverlayMsg};
use crate::panels::PanelMsg;

/// Modal dimensions matching Altium Designer's PCB Rules and Constraints Editor.
pub const RULES_MODAL_WIDTH: f32 = 1040.0;
pub const RULES_MODAL_HEIGHT: f32 = 680.0;

const CATEGORIES: &[(Option<RuleCategory>, &str)] = &[
    (None, "All Rules"),
    (Some(RuleCategory::Electrical), "Electrical"),
    (Some(RuleCategory::Routing), "Routing"),
    (Some(RuleCategory::HighSpeed), "High Speed"),
    (Some(RuleCategory::Manufacturing), "Manufacturing"),
    (Some(RuleCategory::Plane), "Plane"),
    (Some(RuleCategory::Placement), "Placement"),
    (Some(RuleCategory::Testpoint), "Testpoint"),
    (Some(RuleCategory::Mask), "Mask"),
    (Some(RuleCategory::Smt), "SMT"),
    (Some(RuleCategory::SignalIntegrity), "Signal Integrity"),
];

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

/// Builds the default `DesignRule` set backed by `oxide_types::rules_constraints`.
pub fn default_design_rules() -> Vec<DesignRule> {
    vec![
        DesignRule {
            name: "Clearance".into(),
            category: RuleCategory::Electrical,
            priority: 1,
            scope_query: "All".into(),
            min_value_mm: 0.150,
            enabled: true,
        },
        DesignRule {
            name: "Short-Circuit".into(),
            category: RuleCategory::Electrical,
            priority: 2,
            scope_query: "All".into(),
            min_value_mm: 0.000,
            enabled: true,
        },
        DesignRule {
            name: "Width".into(),
            category: RuleCategory::Routing,
            priority: 1,
            scope_query: "All Signal Layers".into(),
            min_value_mm: 0.150,
            enabled: true,
        },
        DesignRule {
            name: "Routing Via Style".into(),
            category: RuleCategory::Routing,
            priority: 2,
            scope_query: "All".into(),
            min_value_mm: 0.200,
            enabled: true,
        },
        DesignRule {
            name: "Differential Pairs".into(),
            category: RuleCategory::HighSpeed,
            priority: 1,
            scope_query: "All Diff Pairs".into(),
            min_value_mm: 0.200,
            enabled: true,
        },
        DesignRule {
            name: "Minimum Annular Ring".into(),
            category: RuleCategory::Manufacturing,
            priority: 1,
            scope_query: "All Vias / Pads".into(),
            min_value_mm: 0.125,
            enabled: true,
        },
        DesignRule {
            name: "Silk to Solder Mask".into(),
            category: RuleCategory::Manufacturing,
            priority: 2,
            scope_query: "All".into(),
            min_value_mm: 0.150,
            enabled: true,
        },
        DesignRule {
            name: "Component Clearance".into(),
            category: RuleCategory::Placement,
            priority: 1,
            scope_query: "All Footprints".into(),
            min_value_mm: 0.000,
            enabled: true,
        },
    ]
}

/// Renders the centered `1040×680` Altium-style Rules Matrix modal backed by live [`DesignRule`]s.
pub fn view_rules_modal<'a>(
    tokens: &ThemeTokens,
    rules: &[DesignRule],
    selected_category: Option<RuleCategory>,
) -> Element<'a, Message> {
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

    // Left interactive category filter tree (`All` + 10 Altium categories).
    let mut tree = Column::new().spacing(2).padding(8);
    tree = tree.push(text("Design Rules").size(11).color(muted_c));
    for &(cat, label) in CATEGORIES {
        let is_selected = selected_category == cat;
        tree = tree.push(
            button(
                text(label)
                    .size(11)
                    .color(if is_selected { accent_c } else { text_c }),
            )
            .width(Length::Fill)
            .padding([5, 8])
            .on_press(Message::Overlay(OverlayMsg::RulesModalSelectCategory(cat)))
            .style(move |_: &iced::Theme, status: button::Status| {
                let hovered = matches!(status, button::Status::Hovered);
                button::Style {
                    background: if is_selected {
                        Some(Background::Color(Color {
                            a: 0.22,
                            ..accent_c
                        }))
                    } else if hovered {
                        Some(Background::Color(hover_bg))
                    } else {
                        None
                    },
                    text_color: if is_selected { accent_c } else { text_c },
                    border: Border {
                        color: if is_selected {
                            accent_c
                        } else {
                            Color::TRANSPARENT
                        },
                        width: if is_selected { 1.0 } else { 0.0 },
                        radius: 2.0.into(),
                    },
                    ..Default::default()
                }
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

    let mut visible_idx = 0usize;
    for (orig_idx, r) in rules.iter().enumerate() {
        if let Some(filter) = selected_category
            && r.category != filter
        {
            continue;
        }
        let cell = |val: String, w: f32, c: Color| {
            container(text(val).size(11).color(c))
                .width(Length::Fixed(w))
                .padding([7, 8])
        };
        let value_editor = container(
            row![
                button(text("−").size(11).color(text_c))
                    .padding([1, 5])
                    .on_press(Message::Overlay(OverlayMsg::RulesModalStepValue {
                        index: orig_idx,
                        delta_mm: -0.025,
                    }))
                    .style(
                        move |_: &iced::Theme, status: button::Status| button::Style {
                            background: Some(Background::Color(
                                if matches!(status, button::Status::Hovered) {
                                    hover_bg
                                } else {
                                    panel_bg
                                }
                            )),
                            text_color: text_c,
                            border: Border {
                                color: border,
                                width: 1.0,
                                radius: 2.0.into(),
                            },
                            ..Default::default()
                        }
                    ),
                text(format!("{:.3} mm", r.min_value_mm))
                    .size(11)
                    .color(accent_c),
                button(text("+").size(11).color(text_c))
                    .padding([1, 5])
                    .on_press(Message::Overlay(OverlayMsg::RulesModalStepValue {
                        index: orig_idx,
                        delta_mm: 0.025,
                    }))
                    .style(
                        move |_: &iced::Theme, status: button::Status| button::Style {
                            background: Some(Background::Color(
                                if matches!(status, button::Status::Hovered) {
                                    hover_bg
                                } else {
                                    panel_bg
                                }
                            )),
                            text_color: text_c,
                            border: Border {
                                color: border,
                                width: 1.0,
                                radius: 2.0.into(),
                            },
                            ..Default::default()
                        }
                    ),
            ]
            .spacing(6)
            .align_y(Alignment::Center),
        )
        .width(Length::Fixed(160.0))
        .padding([4, 8]);
        let toggle = container(
            button(
                text(if r.enabled { "✓" } else { "—" })
                    .size(11)
                    .color(if r.enabled { accent_c } else { muted_c }),
            )
            .padding([2, 6])
            .on_press(Message::Overlay(OverlayMsg::RulesModalToggleEnabled(
                orig_idx,
            )))
            .style(
                move |_: &iced::Theme, status: button::Status| button::Style {
                    background: if matches!(status, button::Status::Hovered) {
                        Some(Background::Color(hover_bg))
                    } else {
                        None
                    },
                    text_color: text_c,
                    border: Border {
                        color: border,
                        width: 1.0,
                        radius: 2.0.into(),
                    },
                    ..Default::default()
                },
            ),
        )
        .width(Length::Fixed(42.0))
        .padding([4, 4]);
        let zebra = if visible_idx % 2 == 0 { bg } else { panel_bg };
        visible_idx += 1;
        table = table.push(
            container(
                row![
                    cell(category_label(r.category).to_string(), 120.0, muted_c),
                    cell(r.name.clone(), 160.0, text_c),
                    cell(r.scope_query.clone(), 140.0, muted_c),
                    cell(format!("Priority {}", r.priority), 160.0, text_c),
                    value_editor,
                    toggle,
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
