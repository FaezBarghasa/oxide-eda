//! Alt-key contextual dropdown entries extracted from `menu_bar/view.rs` (ADR-0001).

use super::{MenuContext, MenuMessage};
use oxide_widgets::dropdown::{DropdownEntry, DropdownItem};

fn shortcut_for(ctx: &MenuContext, command: &str, fallback: &str) -> Option<String> {
    if !command.is_empty() {
        if let Some(s) = ctx.shortcuts.get(command) {
            if !s.is_empty() {
                return Some(s.clone());
            }
        }
    }
    if fallback.is_empty() {
        None
    } else {
        Some(fallback.to_string())
    }
}

/// Keyboard-accessible command rows for the root menu opened by
/// Alt+letter (`alt_menu_root_for`). A curated subset of the mouse
/// dropdown: iced_aw's `MenuBar` keeps its open state private (no
/// open-by-label API), so the keyboard path renders its own overlay
/// from these rows. Each row dispatches the SAME `MenuMessage` the
/// dropdown's row would, and shortcut hints come from the active
/// keymap via `shortcut_for` — identical strings to the mouse menu.
///
/// Submenu launchers (Export, Annotation, Align, …) stay
/// mouse/hover-only for now; the ratchet is the overlay's own test.
pub fn alt_menu_entries(root: &str, ctx: &MenuContext) -> Vec<DropdownEntry<MenuMessage>> {
    use oxide_widgets::active_bar_dropdown::{DropdownEntry, DropdownItem};
    let row = |label: &str, command: &str, fallback: &str, msg: MenuMessage| {
        let mut item = DropdownItem::new(label, msg);
        if let Some(hint) = shortcut_for(ctx, command, fallback) {
            item = item.shortcut(hint);
        }
        DropdownEntry::Item(item)
    };
    match root {
        "File" => vec![
            row(
                "New Project",
                "new_document",
                "Ctrl+N",
                MenuMessage::NewProject,
            ),
            row(
                "Open...",
                "open_document",
                "Ctrl+O",
                MenuMessage::OpenProject,
            ),
            row("Save", "save_document", "Ctrl+S", MenuMessage::Save),
            row(
                "Save As...",
                "save_document_as",
                "Ctrl+Shift+S",
                MenuMessage::SaveAs,
            ),
            row("Exit", "", "Alt+F4", MenuMessage::Exit),
        ],
        "Edit" => vec![
            row("Undo", "undo", "Ctrl+Z", MenuMessage::Undo),
            row("Redo", "redo", "Ctrl+Y", MenuMessage::Redo),
            row("Cut", "cut", "Ctrl+X", MenuMessage::Cut),
            row("Copy", "copy", "Ctrl+C", MenuMessage::Copy),
            row("Paste", "paste", "Ctrl+V", MenuMessage::Paste),
            row("Delete", "delete_selection", "Del", MenuMessage::Delete),
            row("Select All", "select_all", "Ctrl+A", MenuMessage::SelectAll),
            row(
                "Find Similar Objects...",
                "find_similar_objects",
                "Shift+F",
                MenuMessage::FindSimilarObjects,
            ),
            row(
                "Align...",
                "align_components",
                "",
                MenuMessage::OpenAlignDialog,
            ),
        ],
        "View" => vec![
            row(
                "Zoom In",
                "zoom_in_at_cursor",
                "Ctrl+=",
                MenuMessage::ZoomIn,
            ),
            row(
                "Zoom Out",
                "zoom_out_at_cursor",
                "Ctrl+-",
                MenuMessage::ZoomOut,
            ),
            row("Fit All", "zoom_to_fit", "Home", MenuMessage::ZoomFit),
            row(
                "Toggle Grid",
                "toggle_visible_grid",
                "Shift+Ctrl+G",
                MenuMessage::ToggleGrid,
            ),
            row("Projects panel", "", "", MenuMessage::OpenProjectsPanel),
            row("Properties panel", "", "", MenuMessage::OpenPropertiesPanel),
            row("Messages panel", "", "", MenuMessage::OpenMessagesPanel),
        ],
        "Place" => vec![
            row("Wire", "place_wire", "", MenuMessage::PlaceWire),
            row("Bus", "place_bus", "", MenuMessage::PlaceBus),
            row("Net Label", "place_net_label", "", MenuMessage::PlaceLabel),
            row(
                "Component...",
                "place_component",
                "",
                MenuMessage::PlaceComponent,
            ),
            row("Text", "", "", MenuMessage::PlaceText),
            row("No Connect", "", "", MenuMessage::PlaceNoConnect),
            row("Sheet Entry", "", "", MenuMessage::PlaceSheetEntry),
        ],
        "Route" => vec![
            row(
                "Interactive Routing",
                "place_wire",
                "Ctrl+W",
                MenuMessage::RouteInteractive,
            ),
            row(
                "Interactive Differential Pair Routing",
                "",
                "Shift+W",
                MenuMessage::RouteDiffPair,
            ),
            row("Interactive Multi-Routing", "", "", MenuMessage::RouteMulti),
            row(
                "Interactive Length Tuning",
                "",
                "Shift+T",
                MenuMessage::RouteLengthTuning,
            ),
            row("Auto Route Board", "", "", MenuMessage::RouteAutoRoute),
            row("Place Via", "", "", MenuMessage::PlacePcbVia),
            row("Place Footprint / Pad", "", "", MenuMessage::PlacePcbPad),
            row("Polygon Pour", "", "", MenuMessage::PlacePcbPolygon),
        ],
        "Design" => {
            let mut items = Vec::new();
            if ctx.has_pcb {
                items.push(row(
                    "Layer Stack Manager",
                    "",
                    "",
                    MenuMessage::OpenLayerStackPanel,
                ));
                items.push(row(
                    "Rules...",
                    "open_rules_wizard",
                    "D R",
                    MenuMessage::OpenRulesPanel,
                ));
            }
            if ctx.has_schematic {
                items.push(row(
                    "Electrical Rules Check",
                    "run_erc",
                    "F8",
                    MenuMessage::Erc,
                ));
                items.push(row(
                    "Update PCB Document from Schematic (ECO)",
                    "",
                    "",
                    MenuMessage::UpdatePcbFromSchematic,
                ));
            }
            items.push(row("Generate BOM", "", "", MenuMessage::ExportBom));
            items
        }
        "Tools" => vec![
            row(
                "Design Rule Check (DRC)",
                "run_drc",
                "",
                MenuMessage::RunDrc,
            ),
            row(
                "Document Options...",
                "",
                "",
                MenuMessage::ToolsDocumentOptions,
            ),
        ],
        "Window" => vec![row(
            "Close All Documents",
            "",
            "",
            MenuMessage::CloseAllDocuments,
        )],
        "Help" => vec![
            row(
                "Keyboard Shortcuts",
                "",
                "F1",
                MenuMessage::OpenKeyboardShortcuts,
            ),
            row("About Oxide", "", "", MenuMessage::About),
        ],
        _ => Vec::new(),
    }
}
