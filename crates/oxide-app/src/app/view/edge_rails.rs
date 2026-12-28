//! Altium-style 22 px vertical Pop-Out edge rails flanking the left and
//! right dock regions, plus automatic side-dock collapse below 1360 px.

use iced::widget::{button, column, container, row, text, tooltip};
use iced::{Alignment, Background, Border, Color, Element, Length, Padding};

use super::*;
use crate::dock::{DockMessage, PanelPosition};
use crate::panels::PanelKind;

/// Width of each vertical Pop-Out edge rail in logical pixels.
pub(super) const EDGE_RAIL_WIDTH: f32 = 22.0;

/// Window width below which side docks auto-collapse to their 22 px rails
/// so the schematic/PCB canvas retains usable breathing room.
pub(super) const AUTO_COLLAPSE_WIDTH: f32 = 1360.0;

/// Returns `true` when the main window is narrower than Altium's comfort
/// threshold and side docks should collapse into edge rails automatically.
pub(super) fn should_auto_collapse_side_docks(window_width: f32) -> bool {
    window_width > 0.0 && window_width < AUTO_COLLAPSE_WIDTH
}

/// Concise vertical monogram/tag for a docked panel inside a 22 px rail.
fn rail_monogram(kind: PanelKind) -> &'static str {
    match kind {
        PanelKind::Projects => "PRJ",
        PanelKind::Components => "CMP",
        PanelKind::Navigator => "NAV",
        PanelKind::QuickNav => "QNV",
        PanelKind::Properties => "PRP",
        PanelKind::Filter => "FLT",
        PanelKind::Erc => "ERC",
        PanelKind::Messages => "MSG",
        PanelKind::Signal => "SIG",
        PanelKind::Drc => "DRC",
        PanelKind::LayerStack => "LYR",
        PanelKind::ViewConfig => "VW",
        PanelKind::NetClasses => "NCL",
        PanelKind::Variants => "VAR",
        PanelKind::OutputJobs => "OUT",
        PanelKind::SchFilter => "SFL",
        PanelKind::SchList => "SLT",
        PanelKind::BomStudio => "BOM",
        PanelKind::Library => "LIB",
        PanelKind::SchLibrary => "SLB",
        PanelKind::FootprintLibrary => "FPL",
        PanelKind::History => "GIT",
        PanelKind::Waveform => "WFM",
        _ => "PNL",
    }
}

/// Stack characters vertically so a narrow 22 px rail reads top-to-bottom
/// cleanly without horizontal clipping in `iced 0.14`.
fn stack_vertical(label: &str) -> String {
    let mut out = String::with_capacity(label.len() * 2);
    for (i, ch) in label.chars().enumerate() {
        if i > 0 {
            out.push('\n');
        }
        out.push(ch);
    }
    out
}

impl Oxide {
    /// Builds `[left_rail, left_dock, left_handle, center, right_handle, right_dock, right_rail]`.
    pub(super) fn view_center_row_with_rails(
        &self,
        window_id: iced::window::Id,
    ) -> Element<'_, Message> {
        let document = &self.document_state;
        let ui = &self.ui_state;
        let tokens = &document.panel_ctx.tokens;

        let auto_collapse = should_auto_collapse_side_docks(ui.window_size.0);

        let left_has_panels = document.dock.has_panels(PanelPosition::Left);
        let right_has_panels = document.dock.has_panels(PanelPosition::Right);
        let left_collapsed = document.dock.is_collapsed(PanelPosition::Left) || auto_collapse;
        let right_collapsed = document.dock.is_collapsed(PanelPosition::Right) || auto_collapse;

        let left_rail = self.view_edge_rail(
            PanelPosition::Left,
            document.dock.panel_kinds(PanelPosition::Left),
            document.dock.active_tab_index(PanelPosition::Left),
            left_collapsed,
            tokens,
        );
        let left = self.view_dock_panel(
            PanelPosition::Left,
            left_has_panels,
            left_collapsed,
            ui.left_width,
        );
        let left_handle = self.view_resize_handle(
            DragTarget::LeftPanel,
            left_has_panels && !left_collapsed,
            true,
        );
        let center = container(self.view_center(window_id))
            .width(Length::Fill)
            .height(Length::Fill)
            .clip(true);
        let right_handle = self.view_resize_handle(
            DragTarget::RightPanel,
            right_has_panels && !right_collapsed,
            true,
        );
        let right = self.view_dock_panel(
            PanelPosition::Right,
            right_has_panels,
            right_collapsed,
            ui.right_width,
        );
        let right_rail = self.view_edge_rail(
            PanelPosition::Right,
            document.dock.panel_kinds(PanelPosition::Right),
            document.dock.active_tab_index(PanelPosition::Right),
            right_collapsed,
            tokens,
        );

        row![
            left_rail,
            left,
            left_handle,
            center,
            right_handle,
            right,
            right_rail,
        ]
        .into()
    }

    fn view_edge_rail<'a>(
        &self,
        pos: PanelPosition,
        panels: &'a [PanelKind],
        active_idx: usize,
        collapsed: bool,
        tokens: &oxide_types::theme::ThemeTokens,
    ) -> Element<'a, Message> {
        let rail_bg = crate::styles::ti(tokens.bg);
        let rail_border = crate::styles::ti(tokens.border);
        let text_c = crate::styles::ti(tokens.text_secondary);
        let active_text_c = crate::styles::ti(tokens.text);
        let hover_bg = crate::styles::ti(tokens.hover);
        let accent_c = crate::styles::ti(tokens.accent);
        let panel_bg = crate::styles::ti(tokens.panel_bg);

        let mut col = column![].spacing(4).padding(Padding {
            top: 6.0,
            right: 2.0,
            bottom: 6.0,
            left: 2.0,
        });

        for (idx, kind) in panels.iter().enumerate() {
            let is_active = !collapsed && active_idx == idx;
            let full_label = kind.label();
            let short = stack_vertical(rail_monogram(*kind));

            let msg = if is_active {
                Message::Dock(DockMessage::ToggleCollapse(pos))
            } else {
                Message::Dock(DockMessage::SelectTab(pos, idx))
            };

            let chip = button(
                container(
                    text(short)
                        .size(8)
                        .line_height(1.05)
                        .align_x(iced::alignment::Horizontal::Center)
                        .color(if is_active { active_text_c } else { text_c }),
                )
                .width(Length::Fill)
                .align_x(iced::alignment::Horizontal::Center),
            )
            .width(Length::Fill)
            .padding(Padding {
                top: 6.0,
                right: 0.0,
                bottom: 6.0,
                left: 0.0,
            })
            .on_press(msg)
            .style(move |_: &iced::Theme, status: button::Status| {
                let hovered = matches!(status, button::Status::Hovered | button::Status::Pressed);
                let bg = if is_active {
                    Some(Background::Color(panel_bg))
                } else if hovered {
                    Some(Background::Color(hover_bg))
                } else {
                    None
                };
                button::Style {
                    background: bg,
                    text_color: if is_active || hovered {
                        active_text_c
                    } else {
                        text_c
                    },
                    border: Border {
                        color: if is_active {
                            accent_c
                        } else {
                            Color::TRANSPARENT
                        },
                        width: if is_active { 1.0 } else { 0.0 },
                        radius: 2.0.into(),
                    },
                    ..Default::default()
                }
            });

            let tip_pos = match pos {
                PanelPosition::Left => tooltip::Position::Right,
                PanelPosition::Right => tooltip::Position::Left,
                PanelPosition::Bottom => tooltip::Position::Top,
            };
            let tip = tooltip(
                chip,
                container(text(full_label).size(11).color(active_text_c))
                    .padding([4, 8])
                    .style(move |_: &iced::Theme| container::Style {
                        background: Some(Background::Color(panel_bg)),
                        border: Border {
                            color: rail_border,
                            width: 1.0,
                            radius: 3.0.into(),
                        },
                        ..container::Style::default()
                    }),
                tip_pos,
            )
            .gap(4.0);

            col = col.push(tip);
        }

        container(col)
            .width(EDGE_RAIL_WIDTH)
            .height(Length::Fill)
            .align_x(Alignment::Center)
            .style(move |_: &iced::Theme| container::Style {
                background: Some(Background::Color(rail_bg)),
                border: Border {
                    color: rail_border,
                    width: 1.0,
                    radius: 0.0.into(),
                },
                ..container::Style::default()
            })
            .into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn auto_collapse_below_1360() {
        assert!(should_auto_collapse_side_docks(1280.0));
        assert!(should_auto_collapse_side_docks(1359.9));
        assert!(!should_auto_collapse_side_docks(1360.0));
        assert!(!should_auto_collapse_side_docks(1600.0));
        assert!(!should_auto_collapse_side_docks(0.0));
    }

    #[test]
    fn stack_vertical_inserts_newlines() {
        assert_eq!(stack_vertical("PRJ"), "P\nR\nJ");
        assert_eq!(stack_vertical("VW"), "V\nW");
    }
}
