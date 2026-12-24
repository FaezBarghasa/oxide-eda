//! Panel implementations — uses oxide-widgets for proper Altium-style content.

use iced::mouse;
use iced::widget::canvas;
use iced::widget::{Column, Row, Space, button, container, row, scrollable, svg, text};
use iced::{Background, Border, Color, Element, Length, Point, Rectangle, Renderer, Theme};
use iced_aw::{NumberInput, Wrap};
use oxide_types::coord::Unit;
use oxide_types::theme::ThemeTokens;
use oxide_widgets::theme_ext;
use oxide_widgets::tree_view::{TreeIcon, TreeMsg, TreeNode, TreeView};
use std::sync::OnceLock;

pub mod active_bom_panel;
pub mod components_panel;
mod element_properties;
mod footprint_editor_properties;
pub mod history;
pub mod project_options_panel;
mod properties_parameters;
pub mod releaser_panel;
pub mod routing_hud_overlay;
pub mod rules_wizard;
pub mod switcher_constraints;
pub mod switcher_fidelity;
pub mod switcher_constraints;
pub mod switcher_fidelity;
pub mod switcher_panels;
mod symbol_editor_properties;

// v0.14.x -- domain modules split out of the former single-file panels module.
mod ai_diff;
mod altium_panels;
mod color_field;
mod components;
mod context;
pub mod copilot;
mod drc;
mod footprint_context;
pub mod footprint_wizard;
pub mod harness;
mod layer_stack;
mod library;
pub mod mcu_console;
mod messages;
pub mod multi_board;
mod palette;
mod paper;
pub mod pcb;
pub mod pin_swap;
mod projects;
mod properties;
pub mod quicknav;
pub mod repl;
pub mod simulation_dashboard;
pub mod status;
mod symbol_context;
pub mod telecom;
pub mod testpoint_manager;
pub mod undo_list;
pub mod variants;
pub mod view_config;
pub mod waveform;
mod widgets;

use element_properties::{
    view_child_sheet_properties, view_drawing_properties, view_selected_element_properties,
};
use footprint_editor_properties::view_footprint_editor_properties;
// HI-22: re-export the form / layout helpers extracted into
// `properties_parameters.rs` so sibling modules (element_properties,
// symbol_editor_properties, footprint_editor_properties) and other
// view fns still in this file can reach them via `super::name(...)`.
pub(super) use properties_parameters::{
    canvas_font_popup, empty_section_row, font_style_row, form_check_row, form_check_row_shortcut,
    form_edit_row, form_font_link_row, form_grid_row, form_input_row, form_int_edit_row,
    form_label, form_mm_edit_row, form_pick_row, justification_grid, net_numeric_row,
    net_params_add_bar, net_params_header, net_params_tabs, preplacement_justification_grid,
    props_tab_btn, section_hdr, seg_btn, thin_sep, view_custom_selection_filters_section,
};
use properties_parameters::{view_properties_general, view_properties_parameters};
use symbol_editor_properties::view_symbol_editor_properties;

// -- Re-exports: keep the `crate::panels::*` public surface stable and the
//    sibling `super::` / `crate::panels::` paths resolving after the split. --
pub use color_field::{ColorFieldProps, color_field};
pub(super) use components::view_components;
pub use context::PanelContext;
pub use footprint_context::{
    ArrayKindSummary, ArrayParamField, ArraySummary, BgaConfigSummary, CutoutSummary,
    FootprintEditorPanelContext, FootprintLibInternalRow, FootprintLibSibling, FootprintModeKind,
    FootprintPadSummary, FootprintSelectedSilkSummary, FootprintSketchEntitySummary,
    FootprintSolveSummary, KeepoutKindFlag, KeepoutSummary, NumberingSchemeKindUi,
    OverConstraintSummary, PadShapeParamSummary, PourSummary, SilkKindGeometry,
    SketchPadAttrSummary, SnapOptionFlag,
};
pub use library::{LibraryRowDetail, LibrarySymbolEntry};
pub(super) use library::{view_footprint_library, view_library_row_properties, view_sch_library};
pub use messages::PanelMsg;
pub use palette::PanelPalette;
pub use paper::{PAPER_SIZES, PageFormatMode, PageOrigin, SheetColor, paper_dimensions};
pub use projects::{LibraryNodeInfo, ProjectPanelInfo, SheetInfo, build_project_tree};
pub(super) use projects::{view_navigator, view_projects};
pub use properties::{DrawingFieldId, PrePlacementData, PrePlacementKind};
pub(super) use properties::{
    LABEL_W, PROPERTY_CONTROL_PORTION, PROPERTY_LABEL_PORTION, PROPERTY_ROW_PAD_X, view_properties,
};
pub use status::{ErcDiagnosticEntry, ErcSeverityLite};
pub(super) use status::{view_erc, view_messages};
pub use symbol_context::{
    GraphicFieldId, GraphicKindSummary, GraphicSummary, SymbolDisplayOptions,
    SymbolEditorPanelContext, SymbolEditorSelection, SymbolFileEntry, SymbolPinDetails,
    SymbolPinSummary,
};
pub(super) use widgets::{
    collapsible_section, collapsible_section_header, form_edit_row_f64, is_section_collapsed,
    part_tree_row, prop_kv_row, property_label, section_title, separator, shape_fill_row,
    shape_icon_handle,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PanelKind {
    Projects,
    Components,
    Navigator,
    /// J3 — Altium QuickNav parity: per-object-class navigation of the
    /// active document (schematic wins when both are open). Clicking an
    /// instance selects it in the canvas / PCB engine.
    QuickNav,
    Properties,
    Filter,
    Erc,
    Messages,
    Signal,
    Drc,
    LayerStack,
    ViewConfig,
    NetClasses,
    Variants,
    OutputJobs,
    // Additional Altium schematic panels
    SchFilter,
    SchList,
    BomStudio,
    Favorites,
    Snippets,
    Todo,
    Wiki,
    /// v0.9 Library panel — open `*.snxlib/` libraries, drill into
    /// their components, drag onto the canvas (Phase 2).
    Library,
    /// v0.9 phase 2.5 — Altium SCH Library panel. Lists symbols
    /// inside the active `.snxsym` container; clicking switches the
    /// editor's `active_idx`. Visible whenever a Symbol editor tab
    /// is focused.
    SchLibrary,
    /// v0.14.2 — Altium PCB Library panel parity. Lists every
    /// `.snxfpt` sibling inside the containing `.snxlib`'s
    /// `footprints/` directory; clicking opens that footprint as a
    /// new tab (same `Open ▸ Footprint` flow). Visible whenever a
    /// Footprint editor tab is focused.
    FootprintLibrary,
    /// VSCode-style per-file Git history. Right-dock surface that
    /// follows the active tab and shows the file's last 50 commits
    /// via `oxide_widgets::history_pane`.
    History,
    /// AI Copilot panel for ProtoFlow circuit generation and real-part validation.
    Copilot,
    /// Visual Diff Review panel for reviewing AI-suggested circuit changes.
    AiDiff,
    /// Mixed-signal SPICE/PSpice Waveform Viewer panel.
    Waveform,
    /// Telecommunications & RF analysis panel.
    Telecom,
    /// MCU & Protocol co-simulation console panel.
    McuConsole,
    /// Simulation Dashboard — one panel to launch/monitor all analyses
    /// (Altium `Pnl_SimulationDashboard` counterpart, H2H-PLAN E4).
    SimulationDashboard,
    /// Harness Designer — first-class wiring-diagram editor (Altium
    /// harness-editor counterpart, H2H-PLAN F1).
    Harness,
    /// Live REPL Console — scripts the running editor through the
    /// Elm update path; the catalog is the vocabulary (H2H-PLAN H2).
    Repl,
    /// S2 — the PCB panel: Altium's multi-mode primitives hub
    /// (`pcb-panel.md`). Thirteen modes browse the active board —
    /// Nets · Components · xSignals · From-To · SplitPlane · DiffPair ·
    /// Polygons · HoleSize · 3DModels · StructureClasses ·
    /// LayerStackRegions · Unions · PadViaTemplates.
    Pcb,
    /// S3 — the Undo List panel: Altium's named undo-step list. Click
    /// a row to undo-to-here; footer rows step undo/redo one at a time.
    UndoList,
    /// S4.7 — the MultiBoard panel: P18 logical-system surface (board
    /// targets, inter-board net links, propagation, cross-board probe).
    MultiBoard,
    /// S4.8 — the Testpoint Manager panel: every Connect/Thru pad on
    /// the active board as a testpoint candidate row.
    TestpointManager,
}

/// All available panel kinds for the panel list button.
pub const ALL_PANELS: &[PanelKind] = &[
    PanelKind::Projects,
    PanelKind::Components,
    PanelKind::Library,
    PanelKind::Navigator,
    PanelKind::QuickNav,
    PanelKind::Properties,
    PanelKind::Filter,
    PanelKind::SchFilter,
    PanelKind::SchList,
    PanelKind::Erc,
    PanelKind::Messages,
    PanelKind::Signal,
    PanelKind::Drc,
    PanelKind::LayerStack,
    PanelKind::ViewConfig,
    PanelKind::Copilot,
    PanelKind::AiDiff,
    PanelKind::Waveform,
    PanelKind::Telecom,
    PanelKind::McuConsole,
    PanelKind::SimulationDashboard,
    PanelKind::Harness,
    PanelKind::Repl,
    PanelKind::Pcb,
    PanelKind::UndoList,
    PanelKind::MultiBoard,
    PanelKind::TestpointManager,
    PanelKind::BomStudio,
    PanelKind::Favorites,
    PanelKind::Snippets,
    PanelKind::NetClasses,
    PanelKind::Variants,
    PanelKind::OutputJobs,
    PanelKind::Todo,
    PanelKind::Wiki,
    PanelKind::SchLibrary,
    PanelKind::FootprintLibrary,
    PanelKind::History,
];

impl PanelKind {
    /// Whether this panel requires a schematic document to be open.
    pub fn needs_schematic(self) -> bool {
        matches!(
            self,
            PanelKind::Navigator
                | PanelKind::Properties
                | PanelKind::Filter
                | PanelKind::Erc
                | PanelKind::SchFilter
                | PanelKind::SchList
                | PanelKind::Signal
                | PanelKind::Drc
                | PanelKind::BomStudio
                | PanelKind::Snippets
                | PanelKind::Variants
                | PanelKind::OutputJobs
                | PanelKind::Copilot
                | PanelKind::AiDiff
                | PanelKind::Waveform
                | PanelKind::Telecom
                | PanelKind::McuConsole
                | PanelKind::SimulationDashboard
                | PanelKind::Harness
        )
    }

    /// Whether this panel requires a PCB document to be open.
    pub fn needs_pcb(self) -> bool {
        matches!(
            self,
            PanelKind::Drc
                | PanelKind::LayerStack
                | PanelKind::NetClasses
                | PanelKind::Pcb
                | PanelKind::UndoList
                | PanelKind::MultiBoard
                | PanelKind::TestpointManager
        )
    }

    /// Whether this panel is relevant given the currently open document types.
    pub fn is_visible_for(self, has_schematic: bool, has_pcb: bool) -> bool {
        match self {
            PanelKind::Navigator
            | PanelKind::Erc
            | PanelKind::SchFilter
            | PanelKind::SchList
            | PanelKind::Snippets => has_schematic,
            PanelKind::Drc
            | PanelKind::LayerStack
            | PanelKind::ViewConfig
            | PanelKind::NetClasses
            | PanelKind::Pcb
            | PanelKind::UndoList
            | PanelKind::MultiBoard
            | PanelKind::TestpointManager => has_pcb,
            PanelKind::Properties
            | PanelKind::Filter
            | PanelKind::Signal
            | PanelKind::BomStudio
            | PanelKind::Variants
            | PanelKind::OutputJobs
            | PanelKind::Copilot
            | PanelKind::AiDiff
            | PanelKind::Waveform
            | PanelKind::Telecom
            | PanelKind::McuConsole
            | PanelKind::SimulationDashboard
            | PanelKind::QuickNav => has_schematic || has_pcb,
            PanelKind::Harness => has_schematic,
            PanelKind::Repl => has_schematic || has_pcb,
            PanelKind::Projects
            | PanelKind::Components
            | PanelKind::Library
            | PanelKind::Messages
            | PanelKind::Favorites
            | PanelKind::Todo
            | PanelKind::Wiki
            | PanelKind::SchLibrary
            | PanelKind::FootprintLibrary
            | PanelKind::History => true,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            PanelKind::Projects => "Projects",
            PanelKind::Components => "Components",
            PanelKind::Navigator => "Navigator",
            PanelKind::QuickNav => "QuickNav",
            PanelKind::Properties => "Properties",
            PanelKind::Filter => "Filter",
            PanelKind::Erc => "ERC",
            PanelKind::Messages => "Messages",
            PanelKind::Signal => "Signal",
            PanelKind::Drc => "DRC",
            PanelKind::LayerStack => "Layer Stack Manager",
            PanelKind::ViewConfig => "View Configuration",
            PanelKind::Copilot => "AI Copilot",
            PanelKind::AiDiff => "AI Diff Review",
            PanelKind::Waveform => "Waveforms",
            PanelKind::Telecom => "RF & Telecom",
            PanelKind::McuConsole => "MCU Console",
            PanelKind::SimulationDashboard => "Simulation Dashboard",
            PanelKind::Harness => "Harness",
            PanelKind::Repl => "REPL",
            PanelKind::Pcb => "PCB",
            PanelKind::UndoList => "Undo List",
            PanelKind::MultiBoard => "MultiBoard",
            PanelKind::TestpointManager => "Testpoints",
            PanelKind::NetClasses => "Net Classes",
            PanelKind::Variants => "Variants",
            PanelKind::SchFilter => "SCH Filter",
            PanelKind::SchList => "SCH List",
            PanelKind::BomStudio => "BOM Studio",
            PanelKind::Favorites => "Favorites",
            PanelKind::Snippets => "Snippets",
            PanelKind::Todo => "To-Do",
            PanelKind::Wiki => "Wiki",
            PanelKind::OutputJobs => "OutJob",
            PanelKind::Library => "Library",
            PanelKind::SchLibrary => "SCH Library",
            PanelKind::FootprintLibrary => "Footprint Library",
            PanelKind::History => "History",
        }
    }
}

/// Track which sections are collapsed (by section name).
pub type CollapsedSections = std::collections::HashSet<String>;

/// Render a panel's content.
pub fn view_panel<'a>(kind: PanelKind, ctx: &'a PanelContext) -> Element<'a, PanelMsg> {
    // Panels that manage their own root scrollable
    if kind == PanelKind::Components {
        return view_components(ctx);
    }
    if kind == PanelKind::Waveform {
        return waveform::view_waveform(ctx);
    }
    if kind == PanelKind::Telecom {
        return telecom::view_telecom(ctx);
    }
    if kind == PanelKind::McuConsole {
        return mcu_console::view_mcu_console(ctx);
    }
    if kind == PanelKind::SimulationDashboard {
        return simulation_dashboard::view_simulation_dashboard(ctx);
    }
    if kind == PanelKind::Harness {
        return harness::view_harness(ctx);
    }
    if kind == PanelKind::Repl {
        return repl::view_repl(ctx);
    }

    let content = match kind {
        PanelKind::Components => return view_components(ctx),
        PanelKind::Projects => view_projects(ctx),
        PanelKind::Navigator => view_navigator(ctx),
        PanelKind::QuickNav => quicknav::view_quicknav(ctx),
        PanelKind::Properties => view_properties(ctx),
        PanelKind::Filter => altium_panels::view_selection_filter(ctx, false),
        PanelKind::Erc => view_erc(ctx),
        PanelKind::Messages => view_messages(ctx),
        PanelKind::Signal => altium_panels::view_signal_panel(ctx),
        PanelKind::Drc => drc::view_drc(ctx),
        PanelKind::LayerStack => layer_stack::view_layer_stack(ctx),
        PanelKind::ViewConfig => view_config::view_view_config(ctx),
        PanelKind::Copilot => copilot::view_copilot(ctx),
        PanelKind::AiDiff => ai_diff::view_ai_diff(ctx),
        PanelKind::Waveform => return waveform::view_waveform(ctx),
        PanelKind::Telecom => return telecom::view_telecom(ctx),
        PanelKind::McuConsole => return mcu_console::view_mcu_console(ctx),
        PanelKind::SimulationDashboard => {
            return simulation_dashboard::view_simulation_dashboard(ctx);
        }
        PanelKind::Harness => return harness::view_harness(ctx),
        PanelKind::Repl => return repl::view_repl(ctx),
        // S2/S3 — both panels manage their own row scrollable.
        PanelKind::Pcb => return pcb::view_pcb_panel(ctx, ctx.pcb_panel_mode),
        PanelKind::UndoList => return undo_list::view_undo_list(ctx),
        // S4.7/S4.8 — MultiBoard + Testpoint Manager.
        PanelKind::MultiBoard => return multi_board::view_multi_board(ctx),
        PanelKind::TestpointManager => return testpoint_manager::view_testpoint_manager(ctx),
        PanelKind::NetClasses => Column::new()
            .spacing(6)
            .push(altium_panels::view_net_classes(ctx))
            .push(rules_wizard::view_rules_wizard(
                ctx,
                &[],
                oxide_types::rules_constraints::DirectionSpherePreset::Iso,
            ))
            .into(),
        PanelKind::Variants => variants::view(&ctx.variant_state, &ctx.tokens),
        PanelKind::OutputJobs => Column::new()
            .spacing(6)
            .push(altium_panels::view_output_jobs(ctx))
            .push(releaser_panel::view_project_releaser(
                ctx,
                &oxide_types::project_releaser::ProjectReleaser {
                    version_tag: "v1.5.0".into(),
                    erc_errors: 0,
                    drc_errors: 0,
                    outjob_artifacts: vec!["GerberX2".into(), "NCDrill".into()],
                },
            ))
            .into(),
        PanelKind::SchFilter => altium_panels::view_selection_filter(ctx, true),
        PanelKind::SchList => altium_panels::view_sch_list(ctx),
        PanelKind::BomStudio => Column::new()
            .spacing(6)
            .push(altium_panels::view_bom_studio(ctx))
            .push(active_bom_panel::view_active_bom(
                ctx,
                &[],
                oxide_types::active_bom::CompactMode { enabled: false },
            ))
            .into(),
        PanelKind::Favorites => altium_panels::view_snippets_favorites(ctx, true),
        PanelKind::Snippets => altium_panels::view_snippets_favorites(ctx, false),
        PanelKind::Todo => altium_panels::view_todo_panel(ctx),
        PanelKind::Wiki => altium_panels::view_wiki_panel(ctx),
        PanelKind::Library => view_sch_library(ctx),
        PanelKind::SchLibrary => view_sch_library(ctx),
        PanelKind::FootprintLibrary => view_footprint_library(ctx),
        PanelKind::History => return history::view_history(ctx),
    };

    scrollable(content).width(Length::Fill).into()
}

#[cfg(test)]
mod new_panel_tests {
    use super::*;
    use oxide_types::active_bom::{BomLineItem, CompactMode, PartChoice, PartLifecycle, PartRank};
    use oxide_types::project_releaser::ProjectReleaser;
    use oxide_types::routing_hud::{HudColorScheme, RoutingHudState, RoutingMode};
    use oxide_types::rules_constraints::{DesignRule, DirectionSpherePreset, RuleCategory};

    #[test]
    fn all_new_ad26_panels_render_without_panic() {
        let (app, _) = crate::app::Oxide::new();
        let ctx = &app.document_state.panel_ctx;
        let _ = project_options_panel::view_project_options(ctx);
        let _ = routing_hud_overlay::view_routing_hud(&RoutingHudState {
            active_net: "VCC_3V3".into(),
            layer: "F.Cu".into(),
            track_width_mm: 0.25,
            via_diameter_mm: 0.6,
            via_hole_mm: 0.3,
            clearance_mm: 0.2,
            routed_length_mm: 12.5,
            mode: RoutingMode::PushAndShove,
            scheme: HudColorScheme::DarkOxide,
        });
        let _ = rules_wizard::view_rules_wizard(
            ctx,
            &[DesignRule {
                name: "Clearance".into(),
                category: RuleCategory::Electrical,
                priority: 1,
                scope_query: "All".into(),
                min_value_mm: 0.2,
                enabled: true,
            }],
            DirectionSpherePreset::Iso,
        );
        let _ = active_bom_panel::view_active_bom(
            ctx,
            &[BomLineItem {
                designator: "R1".into(),
                quantity: 1,
                choices: vec![PartChoice {
                    mpn: "RC0805FR-0710KL".into(),
                    manufacturer: "Yageo".into(),
                    supplier: "LocalCache".into(),
                    stock: 100,
                    unit_price_usd: 0.02,
                    rank: PartRank::Primary,
                    lifecycle: PartLifecycle::Active,
                }],
            }],
            CompactMode { enabled: false },
        );
        let _ = releaser_panel::view_project_releaser(
            ctx,
            &ProjectReleaser {
                version_tag: "v1.0.0".into(),
                erc_errors: 0,
                drc_errors: 0,
                outjob_artifacts: vec!["gerbers.zip".into()],
            },
        );
    }
}
