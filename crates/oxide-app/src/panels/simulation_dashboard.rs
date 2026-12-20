//! Simulation Dashboard panel for Oxide EDA (H2H-PLAN Phase E4/E5).
//!
//! One panel to launch and monitor every analysis — the Altium
//! `Pnl_SimulationDashboard` counterpart. Rows: Transient (F9),
//! Monte Carlo yield sweep, Smoke/SOA derating, Co-Sim + MCU, PSpice
//! deck export, plus the two E2 canvas overlays (PDN heatmap, trace
//! impedance). The persona selector (E5) picks the active
//! [`oxide_sim::SimPersona`] option set; selection persists to prefs.
//!
//! Elm contract: the view is pure — the persona catalogue is resolved
//! through a `OnceLock`-cached load (config-file `sim_personas.toml`
//! under the config root, falling back to the built-in OrCAD-style
//! set) so every frame renders from identical data.

use std::sync::OnceLock;

use iced::widget::{Column, Space, button, pick_list, row, text};
use iced::{Element, Length};
use oxide_widgets::theme_ext;

use super::context::PanelContext;
use super::messages::PanelMsg;
use super::widgets::{section_title, separator};

/// State for the Simulation Dashboard panel.
#[derive(Debug, Clone, Default)]
pub struct SimDashboardPanelState {
    /// Active persona name (E5). Empty → first catalogue entry.
    pub selected_persona: String,
    /// Last status line rendered under the header.
    pub status_message: String,
    /// Monte Carlo summary after a run (spread per parameter).
    pub monte_carlo_summary: Option<String>,
    /// Smoke / SOA summary after a run.
    pub smoke_summary: Option<String>,
    /// PDN heatmap overlay toggle (E2), mirrored onto the PCB canvas.
    pub pdn_overlay: bool,
    /// Trace-impedance overlay toggle (E2), mirrored onto the PCB canvas.
    pub impedance_overlay: bool,
}

/// One persona entry for the pick_list: `(name, description)`.
pub type PersonaEntry = (String, String);

/// Resolve the persona catalogue: config-file personas when
/// `sim_personas.toml` exists under the config root, otherwise (or on
/// a malformed file) the built-in OrCAD-style set. Cached per process
/// so the pure view never re-reads the file.
pub fn persona_catalogue() -> &'static [PersonaEntry] {
    static CACHE: OnceLock<Vec<PersonaEntry>> = OnceLock::new();
    CACHE.get_or_init(|| {
        let set = match crate::config_root::config_root() {
            Some(root) => oxide_sim::PersonaSet::load(&root.join("sim_personas.toml")),
            None => oxide_sim::PersonaSet::built_ins(),
        };
        set.personas
            .iter()
            .map(|p| (p.name.clone(), p.description.clone()))
            .collect()
    })
}

/// The currently active persona name (empty selection → first entry).
pub fn active_persona_name(state: &SimDashboardPanelState) -> String {
    let catalogue = persona_catalogue();
    if state.selected_persona.is_empty() {
        catalogue
            .first()
            .map(|(name, _)| name.clone())
            .unwrap_or_default()
    } else {
        state.selected_persona.clone()
    }
}

/// Resolve a persona name to its `SimulationConfig` (E5): config-file
/// personas first, built-ins as fallback, default config for unknown
/// names. Cached per process so the run handlers never re-read the
/// persona file.
pub fn resolve_persona_config(name: &str) -> oxide_types::sim::SimulationConfig {
    static CACHE: OnceLock<oxide_sim::PersonaSet> = OnceLock::new();
    let set = CACHE.get_or_init(|| match crate::config_root::config_root() {
        Some(root) => oxide_sim::PersonaSet::load(&root.join("sim_personas.toml")),
        None => oxide_sim::PersonaSet::built_ins(),
    });
    set.resolve_with_overrides(name, &oxide_sim::PersonaOverrides::default())
}

fn run_button<'a>(
    ctx: &'a PanelContext,
    label: &'a str,
    msg: PanelMsg,
) -> iced::widget::Button<'a, PanelMsg> {
    button(
        text(label)
            .size(11)
            .color(theme_ext::text_primary(&ctx.tokens)),
    )
    .padding([3, 10])
    .on_press(msg)
    .style(crate::styles::menu_item(&ctx.tokens))
}

fn toggle_button<'a>(
    ctx: &'a PanelContext,
    label: &'a str,
    on: bool,
    msg: PanelMsg,
) -> Element<'a, PanelMsg> {
    // A5 zero-unicode convention: the on/off state is a text suffix
    // (never colour alone — WCAG 1.4.1), tinted with the theme accent
    // when active.
    let state = if on { "on" } else { "off" };
    let state_color = if on {
        theme_ext::accent(&ctx.tokens)
    } else {
        theme_ext::text_secondary(&ctx.tokens)
    };
    button(
        row![
            text(label)
                .size(11)
                .color(theme_ext::text_primary(&ctx.tokens)),
            text(format!("({state})")).size(10).color(state_color),
        ]
        .spacing(4)
        .align_y(iced::Alignment::Center),
    )
    .padding([3, 10])
    .on_press(msg)
    .style(crate::styles::menu_item(&ctx.tokens))
    .into()
}

pub fn view_simulation_dashboard<'a>(ctx: &'a PanelContext) -> Element<'a, PanelMsg> {
    let state = &ctx.sim_dashboard_state;

    let mut col: Column<'a, PanelMsg> = Column::new()
        .spacing(4)
        .padding(6)
        .width(Length::Fill)
        .height(Length::Fill);

    col = col.push(
        row![
            section_title("Simulation Dashboard", &ctx.tokens),
            Space::new().width(Length::Fill).height(Length::Shrink),
            text(&state.status_message)
                .size(10)
                .color(theme_ext::text_secondary(&ctx.tokens)),
        ]
        .align_y(iced::Alignment::Center),
    );
    col = col.push(separator(&ctx.tokens));

    // Persona selector (E5): config-file-driven sim presets.
    let catalogue = persona_catalogue();
    let names: Vec<String> = catalogue.iter().map(|(n, _)| n.clone()).collect();
    let selected = if state.selected_persona.is_empty() {
        names.first().cloned()
    } else {
        Some(state.selected_persona.clone())
    };
    let persona_desc = catalogue
        .iter()
        .find(|(n, _)| Some(n) == selected.as_ref())
        .map(|(_, d)| d.clone())
        .unwrap_or_default();

    col = col.push(
        Column::new()
            .spacing(2)
            .push(
                text("Simulation Persona")
                    .size(10)
                    .color(theme_ext::text_secondary(&ctx.tokens)),
            )
            .push(pick_list(names, selected, PanelMsg::SelectSimPersona))
            .push(
                text(persona_desc)
                    .size(10)
                    .color(theme_ext::text_secondary(&ctx.tokens)),
            ),
    );
    col = col.push(separator(&ctx.tokens));

    // Analysis launch rows.
    col = col.push(
        Column::new()
            .spacing(4)
            .push(
                text("Analyses")
                    .size(10)
                    .color(theme_ext::text_secondary(&ctx.tokens)),
            )
            .push(
                row![
                    run_button(ctx, "Transient (F9)", PanelMsg::RunSimulation),
                    run_button(ctx, "Monte Carlo", PanelMsg::RunMonteCarlo),
                    run_button(ctx, "Smoke Test", PanelMsg::RunSmoke),
                ]
                .spacing(6),
            )
            .push(
                row![
                    run_button(ctx, "Co-Sim + MCU", PanelMsg::RunCoSimulation),
                    run_button(ctx, "Export PSpice Deck", PanelMsg::ExportSimDeck),
                ]
                .spacing(6),
            ),
    );

    // Canvas overlay toggles (E2).
    col = col.push(
        Column::new()
            .spacing(4)
            .push(
                text("Canvas Overlays")
                    .size(10)
                    .color(theme_ext::text_secondary(&ctx.tokens)),
            )
            .push(
                row![
                    toggle_button(
                        ctx,
                        "PDN Heatmap",
                        state.pdn_overlay,
                        PanelMsg::TogglePdnHeatmap
                    ),
                    toggle_button(
                        ctx,
                        "Impedance",
                        state.impedance_overlay,
                        PanelMsg::ToggleImpedanceOverlay
                    ),
                ]
                .spacing(6),
            ),
    );

    // Result summaries.
    if let Some(mc) = &state.monte_carlo_summary {
        col = col.push(text(mc).size(10).color(theme_ext::accent(&ctx.tokens)));
    }
    if let Some(smoke) = &state.smoke_summary {
        col = col.push(text(smoke).size(10).color(theme_ext::accent(&ctx.tokens)));
    }

    col.into()
}
