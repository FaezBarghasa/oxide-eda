//! Bottom status bar — cursor position, grid, snap, layer, zoom, units.

use iced::widget::{button, container, row, space, text};
use iced::{Element, Length};
use oxide_types::coord::Unit;
use oxide_types::schematic::{SelectedItem, SelectedKind};
use oxide_types::theme::ThemeTokens;

use crate::app::{StatusBarRequest, Tool};
use crate::styles;

pub const STATUS_BAR_HORIZONTAL_PADDING: u16 = 8;

/// Format a one-line breakdown of the active canvas selection.
/// Returns `None` when the selection is empty (status bar omits the segment).
fn selection_summary(selected: &[SelectedItem]) -> Option<String> {
    if selected.is_empty() {
        return None;
    }
    let mut components = 0usize;
    let mut wires = 0usize;
    let mut labels = 0usize;
    let mut shapes = 0usize;
    let mut other = 0usize;
    for it in selected {
        match it.kind {
            SelectedKind::Symbol => components += 1,
            SelectedKind::Wire | SelectedKind::Bus | SelectedKind::BusEntry => wires += 1,
            SelectedKind::Label | SelectedKind::SheetPin => labels += 1,
            SelectedKind::Drawing => shapes += 1,
            _ => other += 1,
        }
    }
    let mut parts: Vec<String> = Vec::new();
    let push = |parts: &mut Vec<String>, n: usize, singular: &str, plural: &str| {
        if n > 0 {
            parts.push(format!("{n} {}", if n == 1 { singular } else { plural }));
        }
    };
    push(&mut parts, components, "component", "components");
    push(&mut parts, wires, "wire", "wires");
    push(&mut parts, labels, "label", "labels");
    push(&mut parts, shapes, "shape", "shapes");
    push(&mut parts, other, "other", "other");
    let total = selected.len();
    if parts.len() == 1 {
        Some(format!("Sel: {}", parts.remove(0)))
    } else {
        Some(format!("Sel: {total} ({})", parts.join(", ")))
    }
}

#[expect(
    clippy::too_many_arguments,
    reason = "11 arguments: the status bar reads eleven independent slices of app state and owns none of them"
)]
pub fn view<'a>(
    x: f64,
    y: f64,
    grid_visible: bool,
    snap_enabled: bool,
    zoom: f64,
    unit: Unit,
    tool: &Tool,
    grid_size_mm: f32,
    selected: &[SelectedItem],
    tokens: &ThemeTokens,
    pending_git_commits: usize,
) -> Element<'a, StatusBarRequest> {
    let coord_text = match unit {
        Unit::Mm => format!("X:{x:.2} Y:{y:.2}"),
        Unit::Mil => format!("X:{:.1} Y:{:.1}", x / 0.0254, y / 0.0254),
        Unit::Inch => format!("X:{:.4} Y:{:.4}", x / 25.4, y / 25.4),
        Unit::Micrometer => format!("X:{:.0} Y:{:.0}", x * 1000.0, y * 1000.0),
    };

    let grid_text = if grid_visible {
        match unit {
            Unit::Mm => format!("{grid_size_mm:.3}mm"),
            Unit::Mil => format!("{:.1}mil", grid_size_mm / 0.0254),
            Unit::Inch => format!("{:.4}in", grid_size_mm / 25.4),
            Unit::Micrometer => format!("{:.0}µm", grid_size_mm * 1000.0),
        }
    } else {
        "OFF".to_string()
    };

    let snap_label = if snap_enabled { "Snap" } else { "Free" };
    let border_c = styles::ti(tokens.border);
    let text_c = styles::ti(tokens.text);
    let muted_c = styles::ti(tokens.text_secondary);

    let sep = move || {
        container(iced::widget::Space::new())
            .width(1)
            .height(12)
            .style(move |_: &iced::Theme| container::Style {
                background: Some(iced::Background::Color(border_c)),
                ..container::Style::default()
            })
    };
    let lbl = move |s: String| text(s).size(12).color(text_c);
    let dim = move |s: &'static str| text(s).size(12).color(muted_c);

    let mut bar = row![
        lbl(coord_text),
        sep(),
        dim("Grid:"),
        button(text(grid_text).size(12).color(text_c))
            .padding([1, 4])
            .style(button::text)
            .on_press(StatusBarRequest::ToggleGrid),
        sep(),
        button(text(snap_label).size(12).color(text_c))
            .padding([1, 4])
            .style(button::text)
            .on_press(StatusBarRequest::ToggleSnap),
        sep(),
        lbl(format!("{tool}")),
    ];
    if let Some(summary) = selection_summary(selected) {
        bar = bar.push(sep());
        bar = bar.push(
            button(text(summary).size(11).color(text_c))
                .padding([1, 4])
                .style(button::text)
                .on_press(StatusBarRequest::OpenPropertiesForSelection),
        );
    }
    // v0.23 — async git commit "Saving…" pill. Renders only when at
    // least one commit is in flight so it doesn't shout for users
    // with enable_git off.
    if pending_git_commits > 0 {
        let label = if pending_git_commits == 1 {
            "Saving…".to_string()
        } else {
            format!("Saving {pending_git_commits}…")
        };
        bar = bar.push(sep());
        bar = bar.push(text(label).size(11).color(muted_c));
    }
    let bar = bar
        .push(space::horizontal())
        .push(lbl(format!("{zoom:.0}%")))
        .push(sep())
        .push(
            button(text(format!("{unit}")).size(11).color(text_c))
                .padding([1, 4])
                .style(button::text)
                .on_press(StatusBarRequest::CycleUnit),
        )
        .push(sep())
        .push(
            button(text("Panels").size(11).color(text_c))
                .padding([1, 6])
                .style(button::text)
                .on_press(StatusBarRequest::TogglePanelList),
        )
        .spacing(4)
        .align_y(iced::Alignment::Center);

    container(bar)
        .width(Length::Fill)
        .padding([2, STATUS_BAR_HORIZONTAL_PADDING])
        .style(styles::status_bar(tokens))
        .into()
}

/// Altium-style PCB bottom layer-tabs strip (`[LS] | [■ Top Layer] [■ Bottom Layer] ...`).
pub fn view_pcb_layer_strip<'a>(
    board_layers: &[String],
    active_layer: Option<&str>,
    tokens: &ThemeTokens,
) -> Element<'a, crate::app::UiMsg> {
    use iced::{Background, Border, Color};

    let text_c = styles::ti(tokens.text);
    let border_c = styles::ti(tokens.border);
    let active_bg = styles::dna::SURFACE_ELEVATED;
    let active_accent = styles::dna::ACCENT_SELECTION;

    let swatch_for = |name: &str| -> Color {
        let lower = name.to_ascii_lowercase();
        if lower.contains("paste") {
            if lower.contains("bottom") || lower.starts_with("b.") {
                Color::from_rgb8(0x55, 0x8B, 0x8B)
            } else {
                Color::from_rgb8(0x9E, 0x9E, 0x9E)
            }
        } else if lower.contains("solder") || lower.contains("mask") {
            if lower.contains("bottom") || lower.starts_with("b.") {
                Color::from_rgb8(0x6A, 0x1B, 0x9A)
            } else {
                Color::from_rgb8(0x80, 0x00, 0x80)
            }
        } else if lower.contains("top") && lower.contains("overlay") || lower == "f.silks" {
            styles::dna::PCB_TOP_OVERLAY
        } else if lower.contains("bottom") && lower.contains("overlay") || lower == "b.silks" {
            Color::from_rgb8(0x80, 0x80, 0x00)
        } else if lower.contains("keep") || lower == "edge.cuts" {
            Color::from_rgb8(0xFF, 0x00, 0xFF)
        } else if lower.contains("multi") {
            styles::dna::PCB_MULTI_PAD
        } else if lower.contains("top") || lower == "f.cu" {
            styles::dna::PCB_TOP_CU
        } else if lower.contains("bottom") || lower == "b.cu" {
            styles::dna::PCB_BOT_CU
        } else {
            let [r, g, b, _] = oxide_types::layer::layer_color_rgba(name, None);
            Color::from_rgb(r, g, b)
        }
    };

    let mut strip = row![
        button(text("LS").size(10).color(text_c))
            .padding([2, 6])
            .style(move |_: &iced::Theme, status| {
                let hovered = matches!(status, button::Status::Hovered | button::Status::Pressed);
                button::Style {
                    background: Some(Background::Color(if hovered {
                        active_bg
                    } else {
                        styles::dna::SURFACE_SUNKEN
                    })),
                    text_color: text_c,
                    border: Border {
                        color: border_c,
                        width: 1.0,
                        radius: 2.0.into(),
                    },
                    ..Default::default()
                }
            })
            .on_press(crate::app::UiMsg::ToggleLayerStackPanel),
        text("|").size(10).color(border_c),
    ]
    .spacing(3)
    .align_y(iced::Alignment::Center);

    let mut layer_names: Vec<String> = if board_layers.is_empty() {
        vec!["Top Layer".to_string(), "Bottom Layer".to_string()]
    } else {
        board_layers.to_vec()
    };
    let is_kicad_stack = layer_names
        .iter()
        .any(|l| l.to_ascii_lowercase().ends_with(".cu"));
    if is_kicad_stack {
        // Drop redundant Altium-named duplicates when the KiCad board already
        // supplies F.SilkS / B.SilkS / Edge.Cuts / *.Cu layers.
        layer_names.retain(|l| {
            !matches!(
                l.to_ascii_lowercase().as_str(),
                "top overlay" | "bottom overlay" | "keep-out layer" | "multi-layer"
            )
        });
    } else {
        for extra in [
            "Top Overlay",
            "Bottom Overlay",
            "Keep-Out Layer",
            "Multi-Layer",
        ] {
            if !layer_names.iter().any(|l| l.eq_ignore_ascii_case(extra)) {
                layer_names.push(extra.to_string());
            }
        }
    }

    let current = active_layer
        .map(str::to_string)
        .unwrap_or_else(|| layer_names.first().cloned().unwrap_or_default());

    for name in layer_names {
        let is_active = name.eq_ignore_ascii_case(&current);
        let swatch = swatch_for(&name);
        let swatch_box = container(iced::widget::Space::new())
            .width(Length::Fixed(8.0))
            .height(Length::Fixed(8.0))
            .style(move |_: &iced::Theme| container::Style {
                background: Some(Background::Color(swatch)),
                ..Default::default()
            });
        let tab = button(
            row![swatch_box, text(name.clone()).size(10).color(text_c)]
                .spacing(4)
                .align_y(iced::Alignment::Center),
        )
        .padding([2, 6])
        .style(move |_: &iced::Theme, status| {
            let hovered = matches!(status, button::Status::Hovered | button::Status::Pressed);
            button::Style {
                background: Some(Background::Color(if is_active {
                    active_bg
                } else if hovered {
                    styles::dna::SURFACE_PANEL
                } else {
                    Color::TRANSPARENT
                })),
                text_color: text_c,
                border: Border {
                    color: if is_active { active_accent } else { border_c },
                    width: if is_active { 1.0 } else { 0.5 },
                    radius: 2.0.into(),
                },
                ..Default::default()
            }
        })
        .on_press(crate::app::UiMsg::SetActivePcbLayer(name));

        strip = strip.push(tab);
    }

    let panel_bg = styles::ti(tokens.panel_bg);
    container(
        iced::widget::scrollable(strip)
            .direction(iced::widget::scrollable::Direction::Horizontal(
                iced::widget::scrollable::Scrollbar::new()
                    .width(2)
                    .scroller_width(2),
            ))
            .width(Length::Fill),
    )
    .width(Length::Fill)
    .padding([2, STATUS_BAR_HORIZONTAL_PADDING])
    .style(move |_: &iced::Theme| container::Style {
        background: Some(Background::Color(panel_bg)),
        border: Border {
            color: border_c,
            width: 1.0,
            radius: 0.0.into(),
        },
        ..Default::default()
    })
    .into()
}
