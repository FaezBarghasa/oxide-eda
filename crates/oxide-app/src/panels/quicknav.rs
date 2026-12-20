//! QuickNav — per-object-class navigation panel (H2H-PLAN J3).
//!
//! Altium QuickNav parity: one section per object class of the active
//! document (schematic wins when both are open), each listing its
//! instances in document order; clicking an instance selects it in the
//! canvas (schematic) or the PCB engine. The class derivation lives in
//! [`oxide_types::quicknav::build_classes`] so the MCP `quicknav` tool
//! and the `oxide-cli quicknav` op read the same list (G5 rule: one
//! spec → N surfaces).
//!
//! Honest scope: only uuid-bearing, selectable classes are listed
//! (`BoardGraphic` carries no uuid; board texts have no
//! `SelectedPcbKind`). Selection sets the canvas/engine selection —
//! camera focus is not auto-driven (the canvas centres on demand).

use iced::widget::{button, column, container, text};
use iced::{Element, Length};
use oxide_widgets::theme_ext;

use crate::panels::context::PanelContext;
use crate::panels::messages::PanelMsg;
use crate::panels::widgets::{section_title, separator};
use crate::styles;

/// Schematic class key → [`SelectedKind`](oxide_types::schematic::SelectedKind).
/// `None` for keys that are not schematic classes.
pub fn schematic_selected_kind(key: &str) -> Option<oxide_types::schematic::SelectedKind> {
    use oxide_types::schematic::SelectedKind;
    match key {
        "symbol" => Some(SelectedKind::Symbol),
        "wire" => Some(SelectedKind::Wire),
        "bus" => Some(SelectedKind::Bus),
        "bus_entry" => Some(SelectedKind::BusEntry),
        "junction" => Some(SelectedKind::Junction),
        "no_connect" => Some(SelectedKind::NoConnect),
        "label" => Some(SelectedKind::Label),
        "text_note" => Some(SelectedKind::TextNote),
        "child_sheet" => Some(SelectedKind::ChildSheet),
        "drawing" => Some(SelectedKind::Drawing),
        _ => None,
    }
}

/// PCB class key → [`SelectedPcbKind`](oxide_engine::pcb::SelectedPcbKind).
/// `None` for keys that are not PCB classes.
pub fn pcb_selected_kind(key: &str) -> Option<oxide_engine::pcb::SelectedPcbKind> {
    use oxide_engine::pcb::SelectedPcbKind;
    match key {
        "footprint" => Some(SelectedPcbKind::Footprint),
        "pad" => Some(SelectedPcbKind::Pad),
        "segment" => Some(SelectedPcbKind::Segment),
        "via" => Some(SelectedPcbKind::Via),
        "zone" => Some(SelectedPcbKind::Zone),
        _ => None,
    }
}

/// Render the QuickNav panel: one section per object class of the
/// active document, each instance a clickable row.
pub fn view_quicknav<'a>(ctx: &'a PanelContext) -> Element<'a, PanelMsg> {
    let muted = theme_ext::text_secondary(&ctx.tokens);
    let mut col = column![].spacing(2).padding(6).width(Length::Fill);

    col = col.push(section_title("QuickNav", &ctx.tokens));
    col = col.push(separator(&ctx.tokens));

    if ctx.quicknav.is_empty() {
        col = col.push(text("No schematic or PCB open").size(10).color(muted));
    } else {
        for class in &ctx.quicknav {
            // Class header: LABEL (count).
            col = col.push(
                text(format!("{} ({})", class.label, class.instances.len()))
                    .size(11)
                    .color(theme_ext::text_primary(&ctx.tokens)),
            );
            if class.instances.is_empty() {
                col = col.push(text("(none)").size(10).color(muted));
            } else {
                for item in &class.instances {
                    let class_key = class.key.to_string();
                    let uuid = item.uuid;
                    let label = item.label.clone();
                    col = col.push(
                        button(
                            text(label)
                                .size(10)
                                .color(theme_ext::text_primary(&ctx.tokens)),
                        )
                        .padding([2, 6])
                        .width(Length::Fill)
                        .style(button::text)
                        .on_press(PanelMsg::QuickNavSelect { class_key, uuid }),
                    );
                }
            }
        }
    }

    container(col)
        .width(Length::Fill)
        .style(styles::panel_card_elevated(&ctx.tokens))
        .into()
}
