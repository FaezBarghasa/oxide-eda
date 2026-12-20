//! Harness Designer panel for Oxide EDA (H2H-PLAN Phase F1).
//!
//! The Altium harness-editor counterpart: a first-class surface for
//! wiring-diagram designs. Entries connect harness connectors over
//! signals with wire gauge, twist and shield attributes; the panel
//! validates the design (empty designators, non-positive gauges,
//! duplicate connector+signal pairs) and renders the manufacturing
//! cut list. The three ActiveBar harness commands
//! (`PlaceSignalHarness` / `PlaceHarnessConnector` /
//! `PlaceHarnessEntry`) open this panel — the entry-level placement
//! ghost on the schematic canvas rides the draft inputs until it
//! ships.
//!
//! Elm contract: view is pure; every mutation is a `PanelMsg`
//! handled at the single update site.

use iced::widget::{Column, Space, button, row, text, text_input};
use iced::{Element, Length};
use oxide_types::harness::HarnessDesign;
use oxide_widgets::theme_ext;

use super::context::PanelContext;
use super::messages::PanelMsg;
use super::widgets::{section_title, separator};

/// State for the Harness Designer panel.
#[derive(Debug, Clone, Default)]
pub struct HarnessPanelState {
    /// The harness design being edited.
    pub design: HarnessDesign,
    /// Draft-row inputs (connector designator, signal, gauge string).
    pub draft_connector: String,
    pub draft_signal: String,
    pub draft_gauge: String,
    /// Last status line rendered under the header.
    pub status_message: String,
}

fn input_row<'a, F>(
    placeholder: &'a str,
    value: &'a str,
    on_input: F,
) -> iced::widget::TextInput<'a, PanelMsg>
where
    F: 'a + Fn(String) -> PanelMsg,
{
    text_input(placeholder, value)
        .size(10)
        .padding([2, 6])
        .on_input(on_input)
}

pub fn view_harness<'a>(ctx: &'a PanelContext) -> Element<'a, PanelMsg> {
    let state = &ctx.harness_state;

    let mut col: Column<'a, PanelMsg> = Column::new()
        .spacing(4)
        .padding(6)
        .width(Length::Fill)
        .height(Length::Fill);

    col = col.push(
        row![
            section_title("Harness Designer", &ctx.tokens),
            Space::new().width(Length::Fill).height(Length::Shrink),
            text(&state.status_message)
                .size(10)
                .color(theme_ext::text_secondary(&ctx.tokens)),
        ]
        .align_y(iced::Alignment::Center),
    );
    col = col.push(separator(&ctx.tokens));

    // Summary line: entry counts are facts, never invented.
    let entry_count = state.design.entries.len();
    let twist_count = state.design.entries.iter().filter(|e| e.twist_pair).count();
    let shield_count = state.design.entries.iter().filter(|e| e.shielded).count();
    col = col.push(
        text(format!(
            "{entry_count} entries · {twist_count} twisted · {shield_count} shielded"
        ))
        .size(10)
        .color(theme_ext::text_secondary(&ctx.tokens)),
    );

    // Draft row: connector + signal + gauge, committed by Add.
    col = col.push(
        Column::new()
            .spacing(3)
            .push(
                row![
                    input_row(
                        "Connector (J1)",
                        &state.draft_connector,
                        PanelMsg::SetHarnessDraftConnector
                    ),
                    input_row(
                        "Signal (CAN_H)",
                        &state.draft_signal,
                        PanelMsg::SetHarnessDraftSignal
                    ),
                    input_row(
                        "Gauge (0.35)",
                        &state.draft_gauge,
                        PanelMsg::SetHarnessDraftGauge
                    ),
                ]
                .spacing(4),
            )
            .push(
                button(
                    text("Add Entry")
                        .size(11)
                        .color(theme_ext::text_primary(&ctx.tokens)),
                )
                .padding([3, 10])
                .on_press(PanelMsg::AddHarnessEntry)
                .style(crate::styles::menu_item(&ctx.tokens)),
            ),
    );
    col = col.push(separator(&ctx.tokens));

    // Entry list.
    if state.design.entries.is_empty() {
        col = col.push(
            text("No harness entries — draft one above (Altium harness parity).")
                .size(10)
                .color(theme_ext::text_secondary(&ctx.tokens)),
        );
    } else {
        for (index, entry) in state.design.entries.iter().enumerate() {
            let tags = {
                let mut t = Vec::new();
                if entry.twist_pair {
                    t.push("twist");
                }
                if entry.shielded {
                    t.push("shield");
                }
                if t.is_empty() {
                    String::new()
                } else {
                    format!(" [{}]", t.join(", "))
                }
            };
            col = col.push(
                row![
                    text(format!(
                        "{} / {} / {:.2} mm²{tags}",
                        entry.connector, entry.signal, entry.wire_gauge_mm2
                    ))
                    .size(10)
                    .color(theme_ext::text_primary(&ctx.tokens)),
                    Space::new().width(Length::Fill).height(Length::Shrink),
                    button(
                        text("Twist")
                            .size(9)
                            .color(theme_ext::text_secondary(&ctx.tokens))
                    )
                    .padding([1, 5])
                    .on_press(PanelMsg::ToggleHarnessTwist(index))
                    .style(crate::styles::menu_item(&ctx.tokens)),
                    button(
                        text("Shield")
                            .size(9)
                            .color(theme_ext::text_secondary(&ctx.tokens))
                    )
                    .padding([1, 5])
                    .on_press(PanelMsg::ToggleHarnessShield(index))
                    .style(crate::styles::menu_item(&ctx.tokens)),
                    button(
                        text("Remove")
                            .size(9)
                            .color(theme_ext::error_color(&ctx.tokens))
                    )
                    .padding([1, 5])
                    .on_press(PanelMsg::RemoveHarnessEntry(index))
                    .style(crate::styles::menu_item(&ctx.tokens)),
                ]
                .spacing(4)
                .align_y(iced::Alignment::Center),
            );
        }
    }

    // Validation + cut list (manufacturing summary).
    let violations = state.design.validate();
    col = col.push(separator(&ctx.tokens));
    if violations.is_empty() {
        if !state.design.entries.is_empty() {
            col = col.push(
                text("Design valid — no harness violations.")
                    .size(10)
                    .color(theme_ext::success_color(&ctx.tokens)),
            );
        }
    } else {
        col = col.push(
            text(format!("{} violation(s)", violations.len()))
                .size(10)
                .color(theme_ext::error_color(&ctx.tokens)),
        );
        for violation in &violations {
            col = col.push(
                text(violation.describe())
                    .size(9)
                    .color(theme_ext::error_color(&ctx.tokens)),
            );
        }
    }
    let cut = state.design.cut_list();
    if !cut.is_empty() {
        let cut_text: Vec<String> = cut.iter().map(|(k, v)| format!("{k} ×{v}")).collect();
        col = col.push(
            text(format!("Cut list: {}", cut_text.join(", ")))
                .size(10)
                .color(theme_ext::accent(&ctx.tokens)),
        );
    }

    col.into()
}
