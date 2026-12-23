//! S2 (seamless-UX plan) — the **PCB panel**: Altium's multi-mode
//! primitives hub (`pcb/pcb-panel.md`). One panel, thirteen modes,
//! selected from the dropdown at the top:
//!
//! Nets · Components · xSignals · From-To · SplitPlane · DiffPair ·
//! Polygons · HoleSize · 3DModels · StructureClasses ·
//! LayerStackRegions · Unions · PadViaTemplates
//!
//! Every mode browses the ACTIVE board: click a row → select the
//! object in the canvas and focus the camera (AD's panel semantics).
//! Modes whose objects land in later slices (Unions S5.3,
//! PadViaTemplates S5.1, xSignals S4.9) render an honest empty state
//! pointing at their slice instead of a fake list.
//!
//! Data arrives as a [`PcbPanelData`] snapshot built by
//! `refresh_panel_ctx` — panels stay pure views of `PanelContext`.

use iced::widget::{Column, Space, button, container, pick_list, row, scrollable, text};
use iced::{Element, Length};
use oxide_widgets::theme_ext;

use super::context::PanelContext;
use super::messages::PanelMsg;
use super::widgets::{section_title, separator};

/// The PCB-panel modes, in AD's dropdown order (+ Rooms /
/// BoardInsight from the P1/P2 parity batches).
pub const PCB_PANEL_MODES: [&str; 15] = [
    "Nets",
    "Components",
    "xSignals",
    "From-To",
    "SplitPlane",
    "DiffPair",
    "Polygons",
    "HoleSize",
    "3DModels",
    "StructureClasses",
    "LayerStackRegions",
    "Unions",
    "PadViaTemplates",
    "Rooms",
    "BoardInsight",
];

/// One browsable row in a mode list.
#[derive(Debug, Clone)]
pub struct PcbPanelRow {
    /// Human label (net name, reference, "Ø drill"…).
    pub label: String,
    /// Secondary muted text (counts, value, footprint…).
    pub detail: String,
    /// `Some(uuid)` for object rows (select+focus); `None` for
    /// informational rows.
    pub uuid: Option<uuid::Uuid>,
    /// Focus kind for the click handler ("net" | "component" |
    /// "zone" | "via" | "segment").
    pub focus_kind: &'static str,
}

/// Per-frame snapshot of the active board for the PCB panel.
#[derive(Debug, Clone, Default)]
pub struct PcbPanelData {
    pub nets: Vec<PcbPanelRow>,
    pub components: Vec<PcbPanelRow>,
    pub xsignals: Vec<PcbPanelRow>,
    pub fromto: Vec<PcbPanelRow>,
    pub splitplanes: Vec<PcbPanelRow>,
    pub diffpairs: Vec<PcbPanelRow>,
    pub polygons: Vec<PcbPanelRow>,
    pub holesizes: Vec<PcbPanelRow>,
    pub models: Vec<PcbPanelRow>,
    pub structure_classes: Vec<PcbPanelRow>,
    pub layerstack_regions: Vec<PcbPanelRow>,
    pub unions: Vec<PcbPanelRow>,
    pub pad_via_templates: Vec<PcbPanelRow>,
    /// P2 — PCB rooms (rule scoping + multi-channel sheets).
    pub rooms: Vec<PcbPanelRow>,
    /// P1 #10 — Board Insight overlay stats (clearance / density).
    pub board_insight: Vec<PcbPanelRow>,
}

impl PcbPanelData {
    /// Rows for the given mode index (0–12, see [`PCB_PANEL_MODES`]).
    pub fn rows_for(&self, mode: usize) -> &[PcbPanelRow] {
        match mode {
            0 => &self.nets,
            1 => &self.components,
            2 => &self.xsignals,
            3 => &self.fromto,
            4 => &self.splitplanes,
            5 => &self.diffpairs,
            6 => &self.polygons,
            7 => &self.holesizes,
            8 => &self.models,
            9 => &self.structure_classes,
            10 => &self.layerstack_regions,
            11 => &self.unions,
            12 => &self.pad_via_templates,
            13 => &self.rooms,
            14 => &self.board_insight,
            _ => &[],
        }
    }
}

/// Empty-state copy per mode — points at the slice that fills it.
fn empty_state(mode: usize) -> &'static str {
    match mode {
        0 => "No nets — place a footprint to create net connections.",
        1 => "No components — place a footprint first.",
        2 => "No xSignals — Design ▸ Create xSignal from Selection bundles the selected nets.",
        3 => "No from-to connections derivable from the current board.",
        4 => "No split planes — Design ▸ Create Split Plane makes one from the outline.",
        5 => "No differential pairs — route one with Route ▸ Differential Pair.",
        6 => "No polygon pours — place one with Place ▸ Polygon Pour.",
        7 => "No vias on the board.",
        8 => "No 3D bodies — footprints without `bodies` fall back to pads.",
        9 => "No component classes defined.",
        10 => "No flex regions — the Layer Stack Manager lists flex substacks.",
        11 => "No unions — Design ▸ Create Union from Selection groups the selected objects.",
        12 => "No pad/via templates — Route ▸ Save Via as Template captures the selected via.",
        13 => "No rooms — Design ▸ Create Room from Selection outlines the selected footprints.",
        14 => "Board Insight is off — Design ▸ Toggle Board Insight enables the overlay.",
        _ => "",
    }
}

/// Render the PCB panel for the given mode.
pub fn view_pcb_panel<'a>(ctx: &'a PanelContext, mode: usize) -> Element<'a, PanelMsg> {
    let tokens = &ctx.tokens;
    let primary = theme_ext::text_primary(tokens);
    let muted = theme_ext::text_secondary(tokens);
    let accent = theme_ext::accent(tokens);

    let mut col = Column::new().spacing(6).padding(8).width(Length::Fill);

    // Title bar row: panel title + mode dropdown (AD: the dropdown
    // lives at the top of the panel).
    let mode_options: Vec<String> = PCB_PANEL_MODES.iter().map(|m| m.to_string()).collect();
    let active_mode = PCB_PANEL_MODES.get(mode).copied().unwrap_or("Nets");
    col = col.push(
        row![
            section_title("PCB", tokens),
            Space::new().width(Length::Fill),
            pick_list(
                mode_options,
                Some(active_mode.to_string()),
                PanelMsg::PcbSetModeByName
            )
            .text_size(10)
            .width(180),
        ]
        .align_y(iced::Alignment::Center),
    );
    col = col.push(separator(tokens));

    // Row list for the active mode.
    let rows = ctx.pcb_panel_data.rows_for(mode);
    if rows.is_empty() {
        col = col.push(text(empty_state(mode)).size(10).color(muted));
    } else {
        let mut list = Column::new().spacing(2).width(Length::Fill);
        for row_data in rows.iter().take(500) {
            let mut row_widget = row![
                text(row_data.label.clone()).size(10).color(primary),
                Space::new().width(Length::Fill),
                text(row_data.detail.clone()).size(9).color(muted),
            ]
            .align_y(iced::Alignment::Center)
            .padding([2, 4]);
            if let Some(uuid) = row_data.uuid {
                row_widget = row_widget.push(
                    button(text("›").size(11).color(accent))
                        .padding([0, 4])
                        .on_press(PanelMsg::PcbFocusItem {
                            kind: row_data.focus_kind.to_string(),
                            uuid,
                        })
                        .style(crate::styles::menu_item(tokens)),
                );
            }
            list = list.push(row_widget);
        }
        col = col.push(scrollable(list).width(Length::Fill));
    }

    container(col).width(Length::Fill).into()
}
