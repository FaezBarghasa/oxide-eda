//! Toolbar strip — tool buttons for schematic/PCB actions.

use iced::widget::{Row, button, container, row, text};
use iced::{Background, Border, Element, Length, Theme};
use oxide_types::theme::ThemeTokens;

use crate::app::Tool;
use crate::styles;

#[derive(Debug, Clone)]
pub enum ToolMessage {
    SelectTool(Tool),
    /// On TAB during placement: commit the ghost at the cursor as a
    /// real object (or pause a footprint-pad placement).
    PrePlacementTab,
    /// Resume placement after TAB paused it — clears `pre_placement`
    /// and `placement_paused`. Wired to the on-canvas "Resume" overlay.
    ResumePlacement,
    /// Cycle the freeform draw mode (line / arc / …).
    CycleDrawMode,
    /// Cancel an in-progress wire/bus draw and reset to the select tool.
    CancelDrawing,
}

fn tool_btn(
    label: &'static str,
    tool: Tool,
    active: Tool,
    tokens: &ThemeTokens,
) -> Element<'static, ToolMessage> {
    let is_active = tool == active;
    let text_c = if is_active {
        styles::ti(tokens.text)
    } else {
        styles::ti(tokens.text_secondary)
    };
    let hover_bg = styles::ti(tokens.hover);
    let btn = button(text(label).size(12).color(text_c))
        .padding([3, 8])
        .on_press(ToolMessage::SelectTool(tool))
        .style(move |_: &Theme, status: button::Status| {
            let bg = match (is_active, status) {
                (true, _) | (false, button::Status::Hovered) => Some(Background::Color(hover_bg)),
                _ => None,
            };
            button::Style {
                background: bg,
                text_color: text_c,
                border: Border::default(),
                ..button::Style::default()
            }
        });

    btn.into()
}

/// Active document editor mode governing which tool buttons the Active Bar shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EditorMode {
    Schematic,
    Pcb2D,
    Pcb3D,
}

/// Ordered `(label, tool)` items displayed for the given [`EditorMode`].
pub fn toolbar_items_for_mode(mode: EditorMode) -> &'static [(&'static str, Tool)] {
    match mode {
        EditorMode::Schematic => &[
            ("Select", Tool::Select),
            ("Wire (W)", Tool::Wire),
            ("Bus (B)", Tool::Bus),
            ("Label (L)", Tool::Label),
            ("Comp (P)", Tool::Component),
            ("Text (T)", Tool::Text),
            ("Line", Tool::Line),
            ("Rect", Tool::Rectangle),
            ("Circle", Tool::Circle),
        ],
        EditorMode::Pcb2D => &[
            ("Select", Tool::Select),
            ("Route (P-T)", Tool::Wire),
            ("Diff Pair", Tool::Bus),
            ("Via (P-V)", Tool::Circle),
            ("Polygon (P-G)", Tool::Rectangle),
            ("Pad (P-P)", Tool::Component),
            ("Text (P-S)", Tool::Text),
            ("Measure", Tool::Line),
        ],
        EditorMode::Pcb3D => &[
            ("Orbit", Tool::Select),
            ("Top", Tool::Line),
            ("Bottom", Tool::Rectangle),
            ("Flip", Tool::Circle),
            ("3D DRC", Tool::Label),
        ],
    }
}

pub fn view(active: Tool, mode: EditorMode, tokens: &ThemeTokens) -> Element<'static, ToolMessage> {
    let border_c = styles::ti(tokens.border);
    let sep = move || {
        container(iced::widget::Space::new())
            .width(1)
            .height(14)
            .style(move |_: &Theme| container::Style {
                background: Some(Background::Color(border_c)),
                ..container::Style::default()
            })
    };

    let mut bar: Row<'static, ToolMessage> = Row::new()
        .spacing(2)
        .align_y(iced::Alignment::Center);
    for (idx, &(label, tool)) in toolbar_items_for_mode(mode).iter().enumerate() {
        if idx == 1 {
            bar = bar.push(sep());
        }
        bar = bar.push(tool_btn(label, tool, active, tokens));
    }

    let bg = styles::ti(tokens.bg);
    container(bar)
        .width(Length::Fill)
        .padding([2, 6])
        .style(move |_: &Theme| container::Style {
            background: Some(Background::Color(bg)),
            ..container::Style::default()
        })
        .into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn toolbar_swaps_items_across_schematic_pcb2d_and_pcb3d() {
        let sch = toolbar_items_for_mode(EditorMode::Schematic);
        let p2d = toolbar_items_for_mode(EditorMode::Pcb2D);
        let p3d = toolbar_items_for_mode(EditorMode::Pcb3D);
        assert!(sch.iter().any(|(l, _)| l.contains("Wire")));
        assert!(p2d.iter().any(|(l, _)| l.contains("Route")));
        assert!(p2d.iter().any(|(l, _)| l.contains("Polygon")));
        assert!(p3d.iter().any(|(l, _)| l.contains("Orbit")));
        assert!(p3d.iter().any(|(l, _)| l.contains("3D DRC")));
    }
}
