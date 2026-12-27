//! Real, interactive Altium-parity dock panels replacing former stub views:
//! Selection Filter, SCH Filter, SCH List, Net Classes, Output Jobs,
//! BOM Studio, Signal AI Hub, Favorites, Snippets, To-Do, and Wiki.

use std::collections::BTreeMap;

use iced::widget::{Column, Space, button, checkbox, container, row, text, text_input};
use iced::{Background, Border, Element, Length};
use oxide_widgets::theme_ext;

use crate::active_bar::SelectionFilter;

use super::context::PanelContext;
use super::messages::PanelMsg;
use super::widgets::{prop_kv_row as raw_prop_kv_row, section_title, separator};

fn prop_kv_row<'a>(
    key: &str,
    val: &str,
    tokens: &oxide_types::theme::ThemeTokens,
) -> Element<'a, PanelMsg> {
    raw_prop_kv_row(
        key,
        val,
        theme_ext::text_secondary(tokens),
        theme_ext::text_primary(tokens),
    )
}

/// Selection Filter & SCH Filter panel — live toggles synced with the Active Bar.
pub fn view_selection_filter<'a>(
    ctx: &'a PanelContext,
    is_sch_filter: bool,
) -> Element<'a, PanelMsg> {
    let title = if is_sch_filter {
        "SCH Filter"
    } else {
        "Selection Filter"
    };
    let primary = theme_ext::text_primary(&ctx.tokens);
    let muted = theme_ext::text_secondary(&ctx.tokens);
    let all_on = ctx.selection_filters.len() == SelectionFilter::ALL.len();

    let mut col = Column::new().spacing(6).padding(8).width(Length::Fill);
    col = col.push(
        row![
            section_title(title, &ctx.tokens),
            Space::new().width(Length::Fill),
            button(
                text(if all_on { "Clear All" } else { "Select All" })
                    .size(10)
                    .color(primary),
            )
            .padding([3, 8])
            .on_press(PanelMsg::ToggleAllSelectionFilters)
            .style(crate::styles::menu_item(&ctx.tokens)),
        ]
        .align_y(iced::Alignment::Center),
    );
    col = col.push(separator(&ctx.tokens));
    col = col.push(
        text(format!(
            "{} / {} object types enabled on canvas",
            ctx.selection_filters.len(),
            SelectionFilter::ALL.len()
        ))
        .size(10)
        .color(muted),
    );

    for &filter in SelectionFilter::ALL {
        let checked = ctx.selection_filters.contains(&filter);
        col = col.push(
            checkbox(checked)
                .label(filter.label())
                .text_size(11)
                .size(14)
                .on_toggle(move |_| PanelMsg::ToggleSelectionFilter(filter)),
        );
    }

    if !ctx.custom_filter_presets.is_empty() {
        col = col.push(separator(&ctx.tokens));
        col = col.push(section_title("Custom Filter Presets", &ctx.tokens));
        for preset in &ctx.custom_filter_presets {
            col = col.push(prop_kv_row(
                &preset.name,
                &format!("{} types", preset.filters.len()),
                &ctx.tokens,
            ));
        }
    }

    col.into()
}

/// SCH List panel — tabular object inspector across placed schematic symbols and sheet primitives.
pub fn view_sch_list<'a>(ctx: &'a PanelContext) -> Element<'a, PanelMsg> {
    let primary = theme_ext::text_primary(&ctx.tokens);
    let muted = theme_ext::text_secondary(&ctx.tokens);
    let border_c = theme_ext::border_color(&ctx.tokens);

    let mut col = Column::new().spacing(5).padding(8).width(Length::Fill);
    col = col.push(section_title("SCH List (Object Inspector)", &ctx.tokens));
    col = col.push(separator(&ctx.tokens));

    if !ctx.has_schematic {
        col = col.push(
            text("Open a schematic sheet to inspect placed symbols, wires, labels, and junctions.")
                .size(11)
                .color(muted),
        );
        return col.into();
    }

    col = col.push(
        row![
            text(format!("Symbols: {}", ctx.sym_count))
                .size(10)
                .color(muted),
            text(format!("Wires: {}", ctx.wire_count))
                .size(10)
                .color(muted),
            text(format!("Labels: {}", ctx.label_count))
                .size(10)
                .color(muted),
            text(format!("Junctions: {}", ctx.junction_count))
                .size(10)
                .color(muted),
        ]
        .spacing(10),
    );
    col = col.push(separator(&ctx.tokens));

    col = col.push(
        text_input(
            "Filter by designator, value, or footprint...",
            &ctx.sch_list_filter,
        )
        .on_input(PanelMsg::SetSchListFilter)
        .size(11),
    );
    col = col.push(separator(&ctx.tokens));

    col = col.push(
        row![
            text("Desig")
                .size(10)
                .color(muted)
                .width(Length::FillPortion(2)),
            text("Value")
                .size(10)
                .color(muted)
                .width(Length::FillPortion(3)),
            text("Footprint")
                .size(10)
                .color(muted)
                .width(Length::FillPortion(3)),
        ]
        .spacing(4),
    );

    let q = ctx.sch_list_filter.trim().to_ascii_lowercase();
    let filtered: Vec<_> = ctx
        .placed_symbols
        .iter()
        .filter(|(r, v, fp, _)| {
            q.is_empty()
                || r.to_ascii_lowercase().contains(&q)
                || v.to_ascii_lowercase().contains(&q)
                || fp.to_ascii_lowercase().contains(&q)
        })
        .collect();

    if filtered.is_empty() {
        col = col.push(
            text(if ctx.placed_symbols.is_empty() {
                "No placed symbols on active sheet."
            } else {
                "No symbols match filter query."
            })
            .size(11)
            .color(muted),
        );
    } else {
        for (idx, (refdes, val, fp, _lib)) in filtered.into_iter().take(120).enumerate() {
            let row_el = container(
                row![
                    text(if refdes.is_empty() { "?" } else { refdes })
                        .size(11)
                        .color(primary)
                        .width(Length::FillPortion(2)),
                    text(if val.is_empty() { "—" } else { val })
                        .size(11)
                        .color(primary)
                        .width(Length::FillPortion(3)),
                    text(if fp.is_empty() { "—" } else { fp })
                        .size(10)
                        .color(muted)
                        .width(Length::FillPortion(3)),
                ]
                .spacing(4),
            )
            .padding([3, 4])
            .width(Length::Fill)
            .style(move |_: &iced::Theme| container::Style {
                background: if idx % 2 == 1 {
                    Some(Background::Color(iced::Color::from_rgba(
                        1.0, 1.0, 1.0, 0.03,
                    )))
                } else {
                    None
                },
                border: Border {
                    color: border_c,
                    width: 0.0,
                    radius: 2.0.into(),
                },
                ..Default::default()
            });
            col = col.push(row_el);
        }
    }

    col.into()
}

/// Net Classes & Design Rules panel backed by `oxide_rules::ConstraintManager`.
pub fn view_net_classes<'a>(ctx: &'a PanelContext) -> Element<'a, PanelMsg> {
    let primary = theme_ext::text_primary(&ctx.tokens);
    let muted = theme_ext::text_secondary(&ctx.tokens);

    let cm = if ctx.net_class_profile == "HDI Advanced" {
        oxide_rules::ConstraintManager::hdi_advanced_default()
    } else {
        oxide_rules::ConstraintManager::standard_default()
    };

    let clr_um = cm
        .resolve_clearance_rule("Default", None, None)
        .map(|r| r.min_distance)
        .unwrap_or(150);
    let (w_min, w_pref, w_max) = cm
        .resolve_width_rule("Default", None, None)
        .map(|r| (r.min_width, r.preferred_width, r.max_width))
        .unwrap_or((150, 250, 2000));

    let mut col = Column::new().spacing(6).padding(8).width(Length::Fill);
    col = col.push(
        row![
            section_title("Net Classes & Rules", &ctx.tokens),
            Space::new().width(Length::Fill),
            button(text("Run DRC").size(10).color(primary))
                .padding([3, 8])
                .on_press(PanelMsg::RunDrc)
                .style(crate::styles::menu_item(&ctx.tokens)),
        ]
        .align_y(iced::Alignment::Center),
    );
    col = col.push(separator(&ctx.tokens));

    col = col.push(
        row![
            button(text("Standard Profile").size(10).color(primary))
                .padding([3, 8])
                .on_press(PanelMsg::ApplyRuleProfile("Standard".to_string()))
                .style(crate::styles::menu_item(&ctx.tokens)),
            button(text("HDI Advanced").size(10).color(primary))
                .padding([3, 8])
                .on_press(PanelMsg::ApplyRuleProfile("HDI Advanced".to_string()))
                .style(crate::styles::menu_item(&ctx.tokens)),
        ]
        .spacing(6),
    );

    col = col.push(prop_kv_row(
        "Active Rule Profile",
        &ctx.net_class_profile,
        &ctx.tokens,
    ));
    col = col.push(prop_kv_row(
        "Active DRC Violations",
        &ctx.drc_violations.len().to_string(),
        &ctx.tokens,
    ));
    col = col.push(separator(&ctx.tokens));
    col = col.push(section_title("oxide-rules Constraint Rules", &ctx.tokens));
    col = col.push(prop_kv_row(
        "Global Clearance",
        &format!("{:.2} mm ({} µm)", clr_um as f64 / 1000.0, clr_um),
        &ctx.tokens,
    ));
    col = col.push(prop_kv_row(
        "Trace Width (Min / Pref / Max)",
        &format!(
            "{:.2} / {:.2} / {:.2} mm",
            w_min as f64 / 1000.0,
            w_pref as f64 / 1000.0,
            w_max as f64 / 1000.0
        ),
        &ctx.tokens,
    ));
    col = col.push(prop_kv_row(
        "Total Rules Loaded",
        &cm.rules.len().to_string(),
        &ctx.tokens,
    ));
    col = col.push(prop_kv_row(
        "DiffPair_90R / 100R",
        "90 Ω (0.15mm/0.15mm) | 100 Ω (0.13mm/0.18mm)",
        &ctx.tokens,
    ));

    col = col.push(separator(&ctx.tokens));
    col = col.push(
        text("Rules evaluate hierarchically: Net > NetClass > Room > Global via oxide-rules.")
            .size(10)
            .color(muted),
    );

    // Burn AI net-class proposals — the local-inference surface. The
    // rows come from `oxide_ml::burn_nets::propose_net_classes`, synced
    // into `PanelContext` on every update; a deterministically-trained
    // Burn MLP (LCG init + full-batch Adam) classifies each net offline.
    col = col.push(separator(&ctx.tokens));
    col = col.push(section_title("Burn AI Net-Class Proposals", &ctx.tokens));
    if ctx.burn_net_proposals.is_empty() {
        col = col.push(
            text("Open a PCB tab and the Burn classifier proposes a criticality class for every net — locally, no cloud, no GPU.")
                .size(10)
                .color(muted),
        );
    } else {
        for proposal in ctx.burn_net_proposals.iter().take(24) {
            col = col.push(prop_kv_row(
                &proposal.net,
                &format!(
                    "{} · {:.0}%",
                    proposal.class.label(),
                    proposal.confidence * 100.0
                ),
                &ctx.tokens,
            ));
        }
        if ctx.burn_net_proposals.len() > 24 {
            col = col.push(
                text(format!(
                    "…and {} more nets",
                    ctx.burn_net_proposals.len() - 24
                ))
                .size(10)
                .color(muted),
            );
        }
    }

    col.into()
}

/// Output Jobs panel — one-click manufacturing & verification deliverables via `oxide-output`.
pub fn view_output_jobs<'a>(ctx: &'a PanelContext) -> Element<'a, PanelMsg> {
    let primary = theme_ext::text_primary(&ctx.tokens);
    let muted = theme_ext::text_secondary(&ctx.tokens);

    let mut col = Column::new().spacing(6).padding(8).width(Length::Fill);
    col = col.push(section_title("Output Jobs (.snxoutjob)", &ctx.tokens));
    col = col.push(separator(&ctx.tokens));
    col = col.push(
        row![
            text("Outputs")
                .size(10)
                .color(crate::styles::dna::ACCENT_SELECTION),
            Space::new().width(Length::Fill),
            text("Container")
                .size(10)
                .color(crate::styles::dna::ACCENT_SELECTION),
        ]
        .align_y(iced::Alignment::Center),
    );

    let actions: [(&str, &str, &str, PanelMsg); 9] = [
        (
            "Fabrication: Gerber RS-274X",
            "Folder Structure",
            "1",
            PanelMsg::OutputJobsRunBatch("gerber".to_string()),
        ),
        (
            "Fabrication: NC Drill (Excellon)",
            "Folder Structure",
            "2",
            PanelMsg::OutputJobsRunBatch("drill".to_string()),
        ),
        (
            "Fabrication: IPC-2581C",
            "Folder Structure",
            "3",
            PanelMsg::OutputJobsRunBatch("ipc2581".to_string()),
        ),
        (
            "Fabrication: ODB++ v8.1",
            "Folder Structure",
            "4",
            PanelMsg::OutputJobsRunBatch("odbpp".to_string()),
        ),
        (
            "Documentation: Draftsman PDF",
            "PDF Container",
            "5",
            PanelMsg::OutputJobsRunBatch("draftsman".to_string()),
        ),
        (
            "Assembly: Variant BOM",
            "Folder Structure",
            "6",
            PanelMsg::VariantExportBom,
        ),
        ("Validation: ERC", "Report", "7", PanelMsg::RunErc),
        ("Validation: DRC", "Report", "8", PanelMsg::RunDrc),
        (
            "Simulator: SPICE / RF Sweep",
            "Report",
            "9",
            PanelMsg::RunSimulation,
        ),
    ];

    for (label, container_name, idx, msg) in actions {
        col = col.push(
            button(
                row![
                    text(idx).size(9).color(crate::styles::dna::STATUS_PASS),
                    iced::widget::svg(crate::styles::dna::svg_check())
                        .width(10)
                        .height(10),
                    text(label).size(10).color(primary),
                    Space::new().width(Length::Fill),
                    text(container_name).size(9).color(muted),
                ]
                .spacing(4)
                .align_y(iced::Alignment::Center),
            )
            .padding([5, 8])
            .width(Length::Fill)
            .on_press(msg)
            .style(crate::styles::menu_item(&ctx.tokens)),
        );
    }

    if let Some(status) = &ctx.outjob_last_status {
        col = col.push(separator(&ctx.tokens));
        col = col.push(text(status).size(10).color(crate::styles::dna::STATUS_PASS));
    }

    col.into()
}

/// BOM Studio panel — live grouped Bill of Materials rollup from placed symbols.
pub fn view_bom_studio<'a>(ctx: &'a PanelContext) -> Element<'a, PanelMsg> {
    let primary = theme_ext::text_primary(&ctx.tokens);
    let muted = theme_ext::text_secondary(&ctx.tokens);

    let mut col = Column::new().spacing(6).padding(8).width(Length::Fill);
    col = col.push(
        row![
            section_title("BOM Studio (ActiveBOM)", &ctx.tokens),
            Space::new().width(Length::Fill),
            button(text("Export Variant BOM").size(10).color(primary))
                .padding([3, 8])
                .on_press(PanelMsg::VariantExportBom)
                .style(crate::styles::menu_item(&ctx.tokens)),
        ]
        .align_y(iced::Alignment::Center),
    );
    col = col.push(separator(&ctx.tokens));

    let active_variant = ctx.variant_state.active_variant();
    col = col.push(prop_kv_row(
        "Active Variant",
        &active_variant.name,
        &ctx.tokens,
    ));

    let mut grouped: BTreeMap<(String, String), Vec<String>> = BTreeMap::new();
    for (refdes, val, fp, _lib) in &ctx.placed_symbols {
        grouped
            .entry((val.clone(), fp.clone()))
            .or_default()
            .push(refdes.clone());
    }

    col = col.push(prop_kv_row(
        "Line Items / Total Parts",
        &format!("{} / {}", grouped.len(), ctx.placed_symbols.len()),
        &ctx.tokens,
    ));
    col = col.push(separator(&ctx.tokens));

    if grouped.is_empty() {
        col = col.push(
            text("No schematic components loaded. Open a project to populate live BOM rollups.")
                .size(11)
                .color(muted),
        );
    } else {
        col = col.push(
            row![
                text("#").size(10).color(muted).width(Length::Fixed(20.0)),
                text("Qty").size(10).color(muted).width(Length::Fixed(26.0)),
                text("Value")
                    .size(10)
                    .color(muted)
                    .width(Length::FillPortion(2)),
                text("Designators")
                    .size(10)
                    .color(muted)
                    .width(Length::FillPortion(3)),
                text("St").size(10).color(muted).width(Length::Fixed(18.0)),
            ]
            .spacing(4),
        );
        for (line_idx, ((val, fp), refs)) in grouped.into_iter().take(60).enumerate() {
            let mut sorted_refs = refs;
            sorted_refs.sort();
            let refs_str = sorted_refs.join(", ");
            let has_fp = !fp.trim().is_empty();
            let label = if val.is_empty() { fp } else { val };
            let (st_glyph, st_color) = if has_fp {
                ("OK", crate::styles::dna::STATUS_PASS)
            } else {
                ("!", crate::styles::dna::STATUS_WARN)
            };
            col = col.push(
                row![
                    text((line_idx + 1).to_string())
                        .size(10)
                        .color(muted)
                        .width(Length::Fixed(20.0)),
                    text(sorted_refs.len().to_string())
                        .size(11)
                        .color(primary)
                        .width(Length::Fixed(26.0)),
                    text(if label.is_empty() {
                        "—".to_string()
                    } else {
                        label
                    })
                    .size(11)
                    .color(primary)
                    .width(Length::FillPortion(2)),
                    text(refs_str)
                        .size(10)
                        .color(muted)
                        .width(Length::FillPortion(3)),
                    text(st_glyph)
                        .size(11)
                        .color(st_color)
                        .width(Length::Fixed(18.0)),
                ]
                .spacing(4),
            );
        }
    }

    col.into()
}

/// Signal AI & RF Signal Integrity hub panel — connects to `oxide-rf` / `oxide-physics` telemetry + Copilot.
struct SiWaveformCanvas {
    s21_db: Vec<f32>,
    s11_db: Vec<f32>,
    bg: iced::Color,
    border: iced::Color,
}

impl iced::widget::canvas::Program<PanelMsg> for SiWaveformCanvas {
    type State = ();

    fn draw(
        &self,
        _state: &Self::State,
        renderer: &iced::Renderer,
        _theme: &iced::Theme,
        bounds: iced::Rectangle,
        _cursor: iced::mouse::Cursor,
    ) -> Vec<iced::widget::canvas::Geometry> {
        use iced::widget::canvas::{Frame, Path, Stroke, Text};
        let mut frame = Frame::new(renderer, bounds.size());
        frame.fill_rectangle(iced::Point::ORIGIN, bounds.size(), self.bg);
        frame.stroke(
            &Path::rectangle(
                iced::Point::new(0.5, 0.5),
                iced::Size::new(
                    (bounds.width - 1.0).max(1.0),
                    (bounds.height - 1.0).max(1.0),
                ),
            ),
            Stroke::default().with_color(self.border).with_width(1.0),
        );
        let plot = |vals: &[f32], color: iced::Color, frame: &mut Frame| {
            if vals.len() < 2 {
                return;
            }
            let n = (vals.len() - 1) as f32;
            let path = Path::new(|b| {
                for (i, &v) in vals.iter().enumerate() {
                    let x = 6.0 + (i as f32 / n) * (bounds.width - 12.0).max(1.0);
                    let y = 14.0 + (v.clamp(0.0, 40.0) / 40.0) * (bounds.height - 20.0).max(1.0);
                    let pt = iced::Point::new(x, y);
                    if i == 0 {
                        b.move_to(pt);
                    } else {
                        b.line_to(pt);
                    }
                }
            });
            frame.stroke(&path, Stroke::default().with_color(color).with_width(1.5));
        };
        plot(
            &self.s21_db,
            iced::Color::from_rgb(0.25, 0.90, 0.45),
            &mut frame,
        );
        plot(
            &self.s11_db,
            iced::Color::from_rgb(0.25, 0.78, 0.98),
            &mut frame,
        );
        frame.fill_text(Text {
            content: "S21 (green) / S11 (cyan) dB".to_string(),
            position: iced::Point::new(6.0, 3.0),
            color: iced::Color::from_rgb(0.75, 0.78, 0.84),
            size: 9.0.into(),
            ..Default::default()
        });
        vec![frame.into_geometry()]
    }
}

pub fn view_signal_panel<'a>(ctx: &'a PanelContext) -> Element<'a, PanelMsg> {
    let primary = theme_ext::text_primary(&ctx.tokens);
    let muted = theme_ext::text_secondary(&ctx.tokens);

    let mut col = Column::new().spacing(6).padding(8).width(Length::Fill);
    col = col.push(section_title("Signal Integrity & AI Hub", &ctx.tokens));
    col = col.push(separator(&ctx.tokens));

    let z0_str = ctx
        .telecom_state
        .s_params
        .as_ref()
        .map(|s| format!("{:.1} Ω ({} pts)", s.z0, s.points.len()))
        .unwrap_or_else(|| "Not swept (click Run RF Sweep)".to_string());
    let s21_str = ctx
        .telecom_state
        .s_params
        .as_ref()
        .and_then(|s| s.points.last())
        .map(|p| {
            format!(
                "S11: -{:.1} dB | S21: -{:.2} dB",
                p.return_loss_port1_db(),
                p.insertion_loss_db()
            )
        })
        .unwrap_or_else(|| "—".to_string());
    let eye_str = ctx
        .telecom_state
        .eye_diagram
        .as_ref()
        .map(|e| {
            format!(
                "H: {:.2} V | Jitter: {:.1} ps",
                e.metrics.eye_height,
                e.metrics.jitter_rms_s * 1e12
            )
        })
        .unwrap_or_else(|| "—".to_string());

    col = col.push(prop_kv_row("RF / Transmission Z0", &z0_str, &ctx.tokens));
    col = col.push(prop_kv_row("S-Parameters", &s21_str, &ctx.tokens));
    col = col.push(prop_kv_row("Eye Diagram SI", &eye_str, &ctx.tokens));
    if let Some(sp) = &ctx.telecom_state.s_params
        && sp.points.len() >= 2
    {
        let pts_s21: Vec<f32> = sp
            .points
            .iter()
            .map(|p| p.insertion_loss_db() as f32)
            .collect();
        let pts_s11: Vec<f32> = sp
            .points
            .iter()
            .map(|p| p.return_loss_port1_db() as f32)
            .collect();
        col = col.push(
            iced::widget::canvas(SiWaveformCanvas {
                s21_db: pts_s21,
                s11_db: pts_s11,
                bg: crate::render_config::to_iced(&ctx.tokens.panel_bg),
                border: theme_ext::border_color(&ctx.tokens),
            })
            .width(Length::Fill)
            .height(Length::Fixed(72.0)),
        );
    }
    col = col.push(prop_kv_row(
        "ERC / DRC Health",
        &format!(
            "{} ERC | {} DRC",
            ctx.erc_diagnostics.len(),
            ctx.drc_violations.len()
        ),
        &ctx.tokens,
    ));
    col = col.push(separator(&ctx.tokens));

    col = col.push(
        text_input(
            "Ask Signal AI or enter circuit intent...",
            &ctx.copilot_prompt_input,
        )
        .on_input(PanelMsg::SetCopilotPromptInput)
        .on_submit(PanelMsg::SubmitCopilotPrompt)
        .size(11),
    );

    col = col.push(
        row![
            button(text("Run Copilot").size(10).color(primary))
                .padding([4, 10])
                .on_press(PanelMsg::SubmitCopilotPrompt)
                .style(crate::styles::menu_item(&ctx.tokens)),
            button(text("Run RF Sweep").size(10).color(primary))
                .padding([4, 10])
                .on_press(PanelMsg::RunRfSimulation)
                .style(crate::styles::menu_item(&ctx.tokens)),
            button(text("Run DRC").size(10).color(primary))
                .padding([4, 10])
                .on_press(PanelMsg::RunDrc)
                .style(crate::styles::menu_item(&ctx.tokens)),
        ]
        .spacing(6),
    );

    if ctx.copilot_messages.is_empty() {
        col = col.push(
            text("Tip: Use `oxide-cli mcp` or `oxide-cli utcp call ...` for headless AI agent workflows.")
                .size(10)
                .color(muted),
        );
    } else {
        for msg in ctx.copilot_messages.iter().rev().take(6) {
            col = col.push(
                text(format!(
                    "[{}] {}",
                    if msg.is_user { "User" } else { "Signal AI" },
                    msg.content
                ))
                .size(10)
                .color(primary),
            );
        }
    }

    col.into()
}

/// Snippets & Favorites quick-library panel.
pub fn view_snippets_favorites<'a>(
    ctx: &'a PanelContext,
    is_favorites: bool,
) -> Element<'a, PanelMsg> {
    let title = if is_favorites {
        "Favorites & Quick Parts"
    } else {
        "Design Snippets"
    };
    let primary = theme_ext::text_primary(&ctx.tokens);
    let muted = theme_ext::text_secondary(&ctx.tokens);

    let mut col = Column::new().spacing(6).padding(8).width(Length::Fill);
    col = col.push(section_title(title, &ctx.tokens));
    col = col.push(separator(&ctx.tokens));

    col = col.push(prop_kv_row(
        "Mounted Standard Libraries",
        &ctx.standard_libraries.len().to_string(),
        &ctx.tokens,
    ));
    col = col.push(prop_kv_row(
        "Available Symbols",
        &ctx.lib_symbol_names.len().to_string(),
        &ctx.tokens,
    ));
    col = col.push(separator(&ctx.tokens));

    if ctx.lib_symbol_names.is_empty() {
        col = col.push(
            text("Select a library in the Components panel to browse reusable symbols and circuit blocks.")
                .size(10)
                .color(muted),
        );
    } else {
        for name in ctx.lib_symbol_names.iter().take(25) {
            col = col.push(
                row![
                    iced::widget::svg(crate::styles::dna::svg_check())
                        .width(10)
                        .height(10),
                    text(name).size(11).color(primary),
                ]
                .spacing(4)
                .align_y(iced::Alignment::Center),
            );
        }
    }

    col.into()
}

/// To-Do Design Checklist panel driven by live project state.
pub fn view_todo_panel<'a>(ctx: &'a PanelContext) -> Element<'a, PanelMsg> {
    let primary = theme_ext::text_primary(&ctx.tokens);
    let muted = theme_ext::text_secondary(&ctx.tokens);

    let unannotated = ctx
        .placed_symbols
        .iter()
        .filter(|(r, _, _, _)| r.ends_with('?') || r.is_empty())
        .count();
    let missing_fp = ctx
        .placed_symbols
        .iter()
        .filter(|(_, _, fp, _)| fp.trim().is_empty())
        .count();

    let mut col = Column::new().spacing(6).padding(8).width(Length::Fill);
    col = col.push(section_title("Design Sign-Off To-Do", &ctx.tokens));
    col = col.push(separator(&ctx.tokens));

    let items = [
        (
            "Project / Schematic Loaded",
            ctx.has_schematic || ctx.has_pcb,
        ),
        ("All Designators Annotated", unannotated == 0),
        ("All Symbols Have Footprints", missing_fp == 0),
        ("Zero ERC Diagnostics", ctx.erc_diagnostics.is_empty()),
        ("Zero DRC Violations", ctx.drc_violations.is_empty()),
    ];

    for (label, done) in items {
        let marker = if done { "[x]" } else { "[ ]" };
        col = col.push(text(format!("{marker} {label}")).size(11).color(if done {
            primary
        } else {
            muted
        }));
    }

    col = col.push(separator(&ctx.tokens));
    col = col.push(
        row![
            button(text("Verify ERC").size(10).color(primary))
                .padding([3, 8])
                .on_press(PanelMsg::RunErc)
                .style(crate::styles::menu_item(&ctx.tokens)),
            button(text("Verify DRC").size(10).color(primary))
                .padding([3, 8])
                .on_press(PanelMsg::RunDrc)
                .style(crate::styles::menu_item(&ctx.tokens)),
        ]
        .spacing(6),
    );

    col.into()
}

/// Wiki / Altium Quick Reference panel.
pub fn view_wiki_panel<'a>(ctx: &'a PanelContext) -> Element<'a, PanelMsg> {
    let muted = theme_ext::text_secondary(&ctx.tokens);

    let mut col = Column::new().spacing(5).padding(8).width(Length::Fill);
    col = col.push(section_title("Oxide Altium Reference", &ctx.tokens));
    col = col.push(separator(&ctx.tokens));

    let shortcuts = [
        ("Right-Drag", "Pan canvas"),
        ("Scroll", "Zoom at cursor"),
        ("W / Ctrl+W", "Place Wire / Interactive Route"),
        ("P / L / B", "Place Component / Label / Bus"),
        ("Space / X / Y", "Rotate / Mirror X / Mirror Y"),
        ("Tab", "Pause & edit properties"),
        ("G / Ctrl+Q", "Cycle Snap Grid / Toggle mm-mil"),
        ("F8 / F9", "Run ERC / AutoFocus"),
        (
            "Ctrl+Shift+P",
            "Command Palette + 3,017 Altium catalog entries",
        ),
    ];

    for (k, v) in shortcuts {
        col = col.push(prop_kv_row(k, v, &ctx.tokens));
    }

    col = col.push(separator(&ctx.tokens));
    col = col.push(
        text("Tools ▸ Altium Command Explorer browses all 3,017 compatibility catalog entries across 34 modules.")
            .size(10)
            .color(muted),
    );

    col.into()
}
