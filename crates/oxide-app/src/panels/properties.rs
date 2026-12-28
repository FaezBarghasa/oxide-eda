//! Properties panel and pre-placement editor views.

use super::*;
use iced::widget::column;

/// Pre-placement configuration data — shown in Properties panel when Tab pressed.
#[derive(Debug, Clone)]
pub struct PrePlacementData {
    /// Which tool is being configured.
    pub tool_name: String,
    /// Semantic kind so the panel can render the right field set.
    pub kind: PrePlacementKind,
    /// Net label / text note text.
    pub label_text: String,
    /// Component designator override.
    pub designator: String,
    /// Rotation (degrees).
    pub rotation: f64,
    /// Font family (cosmetic until font switching ships).
    pub font: String,
    /// Font size in points (10 pt = Altium default).
    pub font_size_pt: u32,
    /// Horizontal justification.
    pub justify_h: oxide_types::schematic::HAlign,
    /// Vertical justification (TextNote / Component fields).
    pub justify_v: oxide_types::schematic::VAlign,
    /// Style toggles (currently cosmetic — engine wiring tracks v0.7+).
    pub bold: bool,
    pub italic: bool,
    pub underline: bool,
    /// Most-recent cursor world position (for the X/Y readout).
    pub cursor_x_mm: f64,
    pub cursor_y_mm: f64,
    /// Stroke width for the shape tools (Line / Rect / Circle / Arc /
    /// Polygon). 0 = Standard default ≈ 0.15 mm.
    pub shape_width_mm: f64,
    /// Fill style for shapes that support it (Rect / Circle / Polygon).
    pub shape_fill: oxide_types::schematic::FillType,
}

/// Stable identifiers for every numeric drawing-field editor so the
/// panel keeps a transient string buffer per field across rerenders.
/// Erasing a text_input leaves an empty string in the buffer until
/// the user types a valid f64, at which point UpdateDrawingEdit fires.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DrawingFieldId {
    LineStartX,
    LineStartY,
    LineEndX,
    LineEndY,
    LineWidth,
    RectStartX,
    RectStartY,
    RectWidth,
    RectHeight,
    RectBorder,
    CircleCenterX,
    CircleCenterY,
    CircleRadius,
    CircleBorder,
    ArcCenterX,
    ArcCenterY,
    ArcRadius,
    ArcStartAngle,
    ArcEndAngle,
    ArcWidth,
    PolyBorder,
}

/// Distinguishes placement flavors so the pre-placement form only shows
/// fields relevant to what the user is about to drop.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PrePlacementKind {
    Wire,
    Bus,
    BusEntry,
    NoConnect,
    NetLabel,
    GlobalPort,
    HierPort,
    PowerPort,
    TextNote,
    Component,
    Line,
    Rectangle,
    Circle,
    Arc,
    Polygon,
    Other,
}

// ─── Properties Panel (matched to Altium Designer) ───────────

pub const LABEL_W: f32 = 76.0;
pub const PROPERTY_LABEL_PORTION: u16 = 2;
pub const PROPERTY_CONTROL_PORTION: u16 = 5;
pub const PROPERTY_ROW_PAD_X: u16 = 6;

/// Phase 5.3 — the Properties panel's object-properties branch for a
/// selected PCB footprint. Altium's ordering: identity (inline
/// editable), placement (inline editable), the pad table, then the
/// Rotate/Delete actions — an Altium user edits the selected object
/// without ever opening a dialog.
fn view_selected_footprint_properties<'a>(
    fp: &'a oxide_types::pcb::Footprint,
    ctx: &'a PanelContext,
) -> Element<'a, PanelMsg> {
    let palette = PanelPalette::from_tokens(&ctx.tokens);
    let PanelPalette {
        muted,
        primary,
        border: border_c,
        input_bg,
        input_bdr,
        ..
    } = palette;

    let uuid = fp.uuid;
    let mut col = Column::new().spacing(4).padding(8).width(Length::Fill);

    // Header — the selected object's identity. Phase 6.4: clicking
    // it cross-probes the camera onto the footprint (Altium's
    // Properties-header double-click focus, as a single click since
    // iced buttons have no double-click event).
    col = col.push(
        button(
            text(format!("Footprint {}", fp.reference))
                .size(12)
                .color(primary),
        )
        .style(button::text)
        .padding([0, 0])
        .on_press(PanelMsg::FocusSelectedFootprint(uuid)),
    );

    // Identity section — inline-editable (Altium edits in place).
    col = col.push(form_edit_row("Reference", &fp.reference, muted, move |s| {
        PanelMsg::EditFootprintReference(uuid, s)
    }));
    col = col.push(form_edit_row("Value", &fp.value, muted, move |s| {
        PanelMsg::EditFootprintValue(uuid, s)
    }));
    col = col.push(form_input_row(
        "Library",
        &fp.footprint_id,
        muted,
        input_bg,
        input_bdr,
    ));

    // Placement section — inline-editable coordinates + rotation.
    col = col.push(section_title("Placement", &ctx.tokens));
    col = col.push(form_mm_edit_row(
        "X (mm)",
        fp.position.x as f32,
        move |v| PanelMsg::EditFootprintPositionX(uuid, v),
        muted,
        input_bg,
        input_bdr,
    ));
    col = col.push(form_mm_edit_row(
        "Y (mm)",
        fp.position.y as f32,
        move |v| PanelMsg::EditFootprintPositionY(uuid, v),
        muted,
        input_bg,
        input_bdr,
    ));
    col = col.push(form_mm_edit_row(
        "Rotation (°)",
        fp.rotation as f32,
        move |v| PanelMsg::EditFootprintRotation(uuid, v),
        muted,
        input_bg,
        input_bdr,
    ));
    col = col.push(form_input_row(
        "Layer", &fp.layer, muted, input_bg, input_bdr,
    ));

    // Actions — the two existing PcbCommands, surfaced inline.
    let action_btn = |label: &str, msg: PanelMsg| -> Element<'_, PanelMsg> {
        button(text(label.to_string()).size(11).color(primary))
            .padding([3, 8])
            .on_press(msg)
            .style(move |_: &Theme, status: button::Status| button::Style {
                background: if matches!(status, button::Status::Hovered) {
                    Some(Background::Color(crate::styles::ti(ctx.tokens.hover)))
                } else {
                    None
                },
                border: Border {
                    radius: 4.0.into(),
                    width: 1.0,
                    color: border_c,
                },
                text_color: primary,
                ..button::Style::default()
            })
            .into()
    };
    col = col.push(row![
        action_btn("Rotate 90°", PanelMsg::RotateFootprintCmd(uuid)),
        action_btn("Delete", PanelMsg::DeleteFootprintCmd(uuid)),
    ]);

    // P1 #9 — testpoint attribute (AD `adding-testpoints.md`). Shows
    // the current attribute and cycles None → Connect → Thru → None
    // across every pad of the footprint; the Testpoint Manager panel
    // lists the marked pads.
    let tp_label = fp
        .pads
        .first()
        .map(|p| p.testpoint.label().to_string())
        .unwrap_or_else(|| "—".to_string());
    col = col.push(row![
        text("Testpoint").size(11).color(muted),
        Space::new().width(Length::Fill),
        action_btn(&tp_label, PanelMsg::CycleFootprintTestpoint(uuid)),
    ]);

    // P1 #5 — embedded-component cavity (AD `embedded-components.md`).
    let cavity_label = match &fp.cavity {
        Some(c) => format!("Cavity {:.1}×{:.1}×{:.1}mm", c.size.x, c.size.y, c.depth_mm),
        None => "No cavity".to_string(),
    };
    col = col.push(row![
        text("Embedded").size(11).color(muted),
        Space::new().width(Length::Fill),
        action_btn(&cavity_label, PanelMsg::ToggleFootprintCavity(uuid)),
    ]);

    // Pad table — # / Type / Shape / Size / Drill / Net.
    col = col.push(section_title("Pads", &ctx.tokens));
    let header = |label: &str| -> Element<'_, PanelMsg> {
        container(text(label.to_string()).size(10).color(muted))
            .padding([2, 4])
            .into()
    };
    col = col.push(row![
        container(header("#")).width(Length::Fixed(28.0)),
        container(header("Type")).width(Length::Fixed(52.0)),
        container(header("Shape")).width(Length::Fixed(52.0)),
        container(header("Size")).width(Length::Fill),
        container(header("Drill")).width(Length::Fixed(48.0)),
        container(header("Net")).width(Length::Fill),
    ]);
    for pad in &fp.pads {
        let type_label = match pad.pad_type {
            oxide_types::pcb::PadType::Thru => "Thru",
            oxide_types::pcb::PadType::Smd => "SMD",
            oxide_types::pcb::PadType::Connect => "Conn",
            oxide_types::pcb::PadType::NpThru => "Npth",
        };
        let shape_label = match pad.shape {
            oxide_types::pcb::PadShape::Circle => "Circle",
            oxide_types::pcb::PadShape::Rect => "Rect",
            oxide_types::pcb::PadShape::Oval => "Oval",
            oxide_types::pcb::PadShape::Trapezoid => "Trap",
            oxide_types::pcb::PadShape::RoundRect => "RRect",
            oxide_types::pcb::PadShape::Custom => "Custom",
        };
        let size_label = format!("{:.2}×{:.2}", pad.size.x, pad.size.y);
        let drill_label = pad
            .drill
            .as_ref()
            .map(|d| format!("{:.2}", d.diameter))
            .unwrap_or_else(|| "—".to_string());
        let net_label = pad
            .net
            .as_ref()
            .map(|n| n.name.clone())
            .filter(|n| !n.is_empty())
            .unwrap_or_else(|| "—".to_string());
        col = col.push(row![
            container(text(pad.number.clone()).size(10).color(primary))
                .padding([2, 4])
                .width(Length::Fixed(28.0)),
            container(text(type_label.to_string()).size(10).color(muted))
                .padding([2, 4])
                .width(Length::Fixed(52.0)),
            container(text(shape_label.to_string()).size(10).color(muted))
                .padding([2, 4])
                .width(Length::Fixed(52.0)),
            container(text(size_label).size(10).color(muted))
                .padding([2, 4])
                .width(Length::Fill),
            container(text(drill_label).size(10).color(muted))
                .padding([2, 4])
                .width(Length::Fixed(48.0)),
            container(text(net_label).size(10).color(primary))
                .padding([2, 4])
                .width(Length::Fill),
        ]);
    }

    container(col).width(Length::Fill).into()
}

/// P1 #1 — the Properties panel's **via branch**: the selected via's
/// identity + placement + diameters + type/span + the COMMITTED
/// back-drill depth written by Route ▸ Back-drill's geometry commit.
/// Read-only (the engine owns via geometry); the value of the branch
/// is that the committed stub removal is visible and survives
/// save/reload — Altium's "selected = object properties".
fn view_selected_via_properties<'a>(
    v: &'a oxide_types::pcb::Via,
    ctx: &'a PanelContext,
) -> Element<'a, PanelMsg> {
    let palette = PanelPalette::from_tokens(&ctx.tokens);
    let PanelPalette {
        muted,
        primary,
        input_bg,
        input_bdr,
        ..
    } = palette;

    let mut col = Column::new().spacing(4).padding(8).width(Length::Fill);
    col = col.push(text("Via").size(12).color(primary));

    col = col.push(section_title("Placement", &ctx.tokens));
    col = col.push(form_input_row(
        "X (mm)",
        &format!("{:.3}", v.position.x),
        muted,
        input_bg,
        input_bdr,
    ));
    col = col.push(form_input_row(
        "Y (mm)",
        &format!("{:.3}", v.position.y),
        muted,
        input_bg,
        input_bdr,
    ));

    col = col.push(section_title("Electrical", &ctx.tokens));
    col = col.push(form_input_row(
        "Net",
        &format!("#{}", v.net),
        muted,
        input_bg,
        input_bdr,
    ));
    col = col.push(form_input_row(
        "Diameter (mm)",
        &format!("{:.3}", v.diameter),
        muted,
        input_bg,
        input_bdr,
    ));
    col = col.push(form_input_row(
        "Drill (mm)",
        &format!("{:.3}", v.drill),
        muted,
        input_bg,
        input_bdr,
    ));

    col = col.push(section_title("Construction", &ctx.tokens));
    col = col.push(form_input_row(
        "Type",
        &format!("{:?}", v.via_type),
        muted,
        input_bg,
        input_bdr,
    ));
    col = col.push(form_input_row(
        "Span",
        &match v.via_span {
            Some(s) => format!("L{} → L{}", s.start_layer, s.end_layer),
            None => "Full board".to_string(),
        },
        muted,
        input_bg,
        input_bdr,
    ));
    col = col.push(form_input_row(
        "Back-drill depth",
        &match v.back_drill_depth_um {
            Some(d) => format!("{d:.0} µm"),
            None => "not back-drilled".to_string(),
        },
        muted,
        input_bg,
        input_bdr,
    ));

    col.into()
}

pub fn view_properties<'a>(ctx: &'a PanelContext) -> Element<'a, PanelMsg> {
    let palette = PanelPalette::from_tokens(&ctx.tokens);
    let PanelPalette {
        muted,
        primary,
        border: border_c,
        input_bg,
        input_bdr,
        ..
    } = palette;

    // Library Browser tab — Properties panel surfaces the selected
    // row's metadata + Pick Symbol / Pick Footprint. F15 (2026-05-03
    // library polish): "right pane can be opened on properties
    // instead." Takes precedence over the schematic / pre-placement /
    // symbol-editor branches so when a Library Browser tab is active
    // the panel stays focused on it.
    if let Some(detail) = ctx.library_row_detail.as_ref() {
        return view_library_row_properties(detail, muted, primary, border_c);
    }

    // Symbol-editor tab takes precedence — when the user is editing a
    // `.snxsym` the right-dock Properties panel shows symbol/pin
    // properties driven by `panel_ctx.symbol_editor`. Matches Altium's
    // SchLib editor flow where the same Properties panel switches mode
    // based on selection. (#62 / v0.9 phase 1)
    if let Some(sym) = ctx.symbol_editor.as_ref() {
        return view_symbol_editor_properties(sym, muted, primary, border_c);
    }

    // v0.14.2 — Footprint-editor tab. Properties panel switches body
    // based on (mode × selection): Pads-mode pad selected → pad
    // properties; Sketch-mode entity selected → sketch entity
    // properties; nothing selected → footprint summary + solve stats.
    if let Some(fp) = ctx.footprint_editor.as_ref() {
        return view_footprint_editor_properties(
            fp,
            palette,
            ctx.custom_filter_presets.clone(),
            ctx.active_custom_filter_tab,
            &ctx.collapsed_sections,
            ctx.unit,
        );
    }

    if !ctx.has_schematic {
        if ctx.has_pcb {
            // Phase 5.3 — selected = object properties (Altium): the
            // panel switches to the selected footprint's identity +
            // placement + pad table instead of the board summary.
            if let Some(fp) = ctx.selected_footprint.as_ref() {
                return view_selected_footprint_properties(fp, ctx);
            }
            // P1 #1 — selected via = via properties (Altium's
            // "selected = object properties"): position, diameters,
            // type, span and the COMMITTED back-drill depth written
            // by Route ▸ Back-drill.
            if let Some(v) = ctx.selected_via.as_ref() {
                return view_selected_via_properties(v, ctx);
            }
            let mut pcb_col = column![
                text("PCB Properties").size(12).color(primary),
                Space::new().height(8.0),
                text(ctx.paper_size.clone()).size(11).color(primary),
                Space::new().height(6.0),
                row![
                    text("Footprints:").size(11).color(muted),
                    Space::new().width(Length::Fill),
                    text(ctx.sym_count.to_string()).size(11).color(primary),
                ],
                row![
                    text("Tracks:").size(11).color(muted),
                    Space::new().width(Length::Fill),
                    text(ctx.wire_count.to_string()).size(11).color(primary),
                ],
                row![
                    text("Vias:").size(11).color(muted),
                    Space::new().width(Length::Fill),
                    text(ctx.junction_count.to_string()).size(11).color(primary),
                ],
                row![
                    text("Texts:").size(11).color(muted),
                    Space::new().width(Length::Fill),
                    text(ctx.label_count.to_string()).size(11).color(primary),
                ],
                row![
                    text("DRC Violations:").size(11).color(muted),
                    Space::new().width(Length::Fill),
                    text(if !ctx.drc_has_run {
                        "—".to_string()
                    } else {
                        ctx.drc_violations.len().to_string()
                    })
                    .size(11)
                    .color(primary),
                ],
                row![
                    text("Grid:").size(11).color(muted),
                    Space::new().width(Length::Fill),
                    text(format!("{:.3} mm", ctx.grid_size_mm))
                        .size(11)
                        .color(primary),
                ],
            ]
            .spacing(4)
            .padding(8);

            // F5 — Board Insight / Health Check (Altium
            // `Pnl_Properties_Board_HCM_RunCheck`): the live verdict
            // plus a re-run control. The ERC/DRC engines run live;
            // this section reports the current verdict and re-runs
            // both engines on click (one re-entrant update each —
            // their existing handlers stay the single mutation site).
            let drc_count = ctx.drc_violations.len();
            let (verdict, verdict_color) = if !ctx.drc_has_run {
                ("Not run — click Run Check".to_string(), muted)
            } else if drc_count == 0 {
                (
                    "PASS — 0 DRC violations".to_string(),
                    oxide_widgets::theme_ext::success_color(&ctx.tokens),
                )
            } else {
                (
                    format!("{drc_count} DRC violation(s) — review"),
                    oxide_widgets::theme_ext::warning_color(&ctx.tokens),
                )
            };
            pcb_col = pcb_col.push(Space::new().height(8.0));
            pcb_col = pcb_col.push(text("Health Check").size(11).color(primary));
            pcb_col = pcb_col.push(
                row![
                    text(verdict).size(10).color(verdict_color),
                    Space::new().width(Length::Fill),
                    button(text("Run Check").size(10).color(primary))
                        .padding([2, 8])
                        .on_press(PanelMsg::RunHealthCheck)
                        .style(crate::styles::menu_item(&ctx.tokens)),
                ]
                .align_y(iced::Alignment::Center),
            );

            if !ctx.selection_info.is_empty() {
                pcb_col = pcb_col.push(Space::new().height(8.0));
                pcb_col = pcb_col.push(text("Selection").size(11).color(primary));
                for (k, v) in &ctx.selection_info {
                    pcb_col = pcb_col.push(row![
                        text(format!("{k}:")).size(11).color(muted),
                        Space::new().width(Length::Fill),
                        text(v.clone()).size(11).color(primary),
                    ]);
                }
            }

            return container(pcb_col).width(Length::Fill).into();
        }
        return container(
            column![
                text("Properties").size(12).color(primary),
                Space::new().height(12.0),
                text("Open a project").size(11).color(muted),
            ]
            .spacing(4)
            .padding(8),
        )
        .width(Length::Fill)
        .into();
    }

    // ── Pre-placement properties (TAB pressed during tool) ──
    // TAB pauses placement and edits the properties the NEXT click will
    // commit with. We render a full Altium-style Location + Properties
    // form bound to the pre_placement data — not the live engine.
    if let Some(ref pp) = ctx.pre_placement {
        return view_pre_placement(pp, ctx, muted, primary, border_c, input_bg, input_bdr);
    }

    // ── Context-aware: if something is selected, show element properties (Altium style) ──
    if ctx.selection_count == 1 && !ctx.selection_info.is_empty() {
        return view_selected_element_properties(ctx, muted, primary, border_c);
    }
    if ctx.selection_count > 1 {
        let mut col: Column<'a, PanelMsg> = Column::new().spacing(0).width(Length::Fill);
        col = col.push(
            container(text("Multi-Selection").size(11).color(primary))
                .padding([6, 8])
                .width(Length::Fill),
        );
        col = col.push(thin_sep(border_c));
        col = col.push(
            container(
                text(format!("{} objects selected", ctx.selection_count))
                    .size(10)
                    .color(muted),
            )
            .padding([4, 8]),
        );
        for (key, value) in &ctx.selection_info {
            col = col.push(
                container(
                    row![
                        text(key)
                            .size(10)
                            .color(muted)
                            .width(Length::FillPortion(2)),
                        text(value)
                            .size(10)
                            .color(primary)
                            .width(Length::FillPortion(3)),
                    ]
                    .spacing(4),
                )
                .padding([3, 8])
                .width(Length::Fill),
            );
        }
        return scrollable(col).width(Length::Fill).into();
    }

    // ── Nothing selected: show Document Options (Altium default) ──
    let mut col: Column<'a, PanelMsg> = Column::new().spacing(0).width(Length::Fill);

    col = col.push(
        container(text("Document Options").size(11).color(primary))
            .padding([6, 8])
            .width(Length::Fill),
    );

    // ── General | Parameters tab bar ──
    let tab = ctx.properties_tab;
    let tab_hover = crate::styles::ti(ctx.tokens.hover);
    let text_inactive = crate::styles::ti(ctx.tokens.text_secondary);
    col = col.push(
        container(
            row![
                props_tab_btn(
                    "General",
                    tab == 0,
                    PanelMsg::PropertiesTab(0),
                    primary,
                    text_inactive,
                    tab_hover,
                    border_c
                ),
                props_tab_btn(
                    "Parameters",
                    tab == 1,
                    PanelMsg::PropertiesTab(1),
                    primary,
                    text_inactive,
                    tab_hover,
                    border_c
                ),
            ]
            .spacing(2.0),
        )
        .padding([4, 8]),
    );
    col = col.push(thin_sep(border_c));

    // ── Tab content ──
    if tab == 0 {
        col = col.push(view_properties_general(ctx, muted, primary, border_c));
    } else {
        col = col.push(view_properties_parameters(
            muted,
            primary,
            border_c,
            crate::styles::ti(ctx.tokens.selection),
            crate::styles::ti(ctx.tokens.accent),
            crate::styles::ti(ctx.tokens.hover),
        ));
    }

    // ── Status: Nothing selected ──
    col = col.push(Space::new().height(8.0));
    col = col.push(thin_sep(border_c));
    col = col.push(
        container(text("Nothing selected").size(10).color(muted))
            .padding([6, 8])
            .width(Length::Fill),
    );

    scrollable(col).width(Length::Fill).into()
}

/// Pre-placement properties — shown when TAB pressed during a placement tool.
fn view_pre_placement<'a>(
    pp: &PrePlacementData,
    ctx: &'a PanelContext,
    muted: Color,
    primary: Color,
    border_c: Color,
    input_bg: Color,
    input_bdr: Color,
) -> Element<'a, PanelMsg> {
    let label_text = pp.label_text.clone();
    let designator = pp.designator.clone();
    let rotation = pp.rotation;
    let tool_name = pp.tool_name.clone();
    let kind = pp.kind;
    let pos_str = format!("{:.2}, {:.2}", pp.cursor_x_mm, pp.cursor_y_mm);
    let rot_label = format!("{:.0} Degrees", rotation);
    let font = pp.font.clone();
    let font_size_pt = pp.font_size_pt;
    let justify_h = pp.justify_h;

    let mut col: Column<'a, PanelMsg> = Column::new().spacing(0).width(Length::Fill);

    // Header — kind-labelled, Altium style.
    col = col.push(
        container(
            row![
                text(tool_name.clone()).size(12).color(primary),
                Space::new().width(Length::Fill),
                iced::widget::button(text("OK").size(10).color(Color::WHITE))
                    .padding([2, 10])
                    .on_press(PanelMsg::ConfirmPrePlacement)
                    .style(iced::widget::button::primary),
            ]
            .align_y(iced::Alignment::Center),
        )
        .padding([6, 8])
        .width(Length::Fill),
    );

    col = col.push(container(Space::new()).height(1).width(Length::Fill).style(
        move |_: &Theme| container::Style {
            background: Some(Background::Color(border_c)),
            ..container::Style::default()
        },
    ));

    // ── Location ──
    col = col.push(collapsible_section(
        "preplace_location",
        "Location",
        &ctx.collapsed_sections,
        primary,
        border_c,
        move || {
            let mut c = Column::new().spacing(0).width(Length::Fill);
            c = c.push(form_input_row(
                "(X/Y)", &pos_str, muted, input_bg, input_bdr,
            ));
            let rotation_opts: Vec<String> = vec![
                "0 Degrees".into(),
                "90 Degrees".into(),
                "180 Degrees".into(),
                "270 Degrees".into(),
            ];
            c = c.push(form_pick_row(
                "Rotation",
                rotation_opts,
                rot_label.clone(),
                |s| {
                    let deg = s
                        .split_whitespace()
                        .next()
                        .and_then(|n| n.parse::<f64>().ok())
                        .unwrap_or(0.0);
                    PanelMsg::SetPrePlacementRotation(deg)
                },
                muted,
            ));
            c
        },
    ));

    // ── Properties (kind-specific) ──
    let text_label_for_kind = match kind {
        PrePlacementKind::NetLabel => "Net Name",
        PrePlacementKind::GlobalPort => "Port Name",
        PrePlacementKind::HierPort => "Sheet Name",
        PrePlacementKind::PowerPort => "Net Name",
        PrePlacementKind::TextNote => "Text",
        PrePlacementKind::Component => "Value",
        _ => "",
    };

    let show_text_field = !text_label_for_kind.is_empty();
    let show_designator = matches!(kind, PrePlacementKind::Component);
    let show_text_styling = matches!(
        kind,
        PrePlacementKind::NetLabel
            | PrePlacementKind::GlobalPort
            | PrePlacementKind::HierPort
            | PrePlacementKind::PowerPort
            | PrePlacementKind::TextNote
            | PrePlacementKind::Component
    );

    if show_text_field || show_text_styling {
        col = col.push(collapsible_section(
            "preplace_props",
            "Properties",
            &ctx.collapsed_sections,
            primary,
            border_c,
            move || {
                let mut c = Column::new().spacing(0).width(Length::Fill);
                if show_text_field {
                    c = c.push(form_edit_row(
                        text_label_for_kind,
                        &label_text,
                        muted,
                        PanelMsg::SetPrePlacementText,
                    ));
                }
                if show_designator {
                    c = c.push(form_edit_row(
                        "Designator",
                        &designator,
                        muted,
                        PanelMsg::SetPrePlacementDesignator,
                    ));
                }
                if show_text_styling {
                    let font_opts: Vec<String> = crate::fonts::system_font_families().clone();
                    c = c.push(form_pick_row(
                        "Font",
                        font_opts,
                        font.clone(),
                        PanelMsg::SetPrePlacementFont,
                        muted,
                    ));
                    let size_opts: Vec<String> = [6, 8, 10, 12, 14, 16, 18, 20, 24, 28, 36, 48, 72]
                        .iter()
                        .map(|n| n.to_string())
                        .collect();
                    c = c.push(form_pick_row(
                        "Font Size",
                        size_opts,
                        font_size_pt.to_string(),
                        |s| PanelMsg::SetPrePlacementFontSize(s.parse().unwrap_or(10)),
                        muted,
                    ));
                    c = c.push(font_style_row(muted, primary, input_bg, input_bdr));
                    c = c.push(form_label("Justification", muted));
                    c = c.push(
                        container(preplacement_justification_grid(
                            justify_h,
                            input_bg,
                            input_bdr,
                            primary,
                            ctx.theme_id,
                        ))
                        .padding([4, 8]),
                    );
                }
                c
            },
        ));
    } else if matches!(
        kind,
        PrePlacementKind::Line
            | PrePlacementKind::Rectangle
            | PrePlacementKind::Circle
            | PrePlacementKind::Arc
            | PrePlacementKind::Polygon
    ) {
        // Shape tools — Altium-style Width + Fill so users can
        // preconfigure the next placement via TAB.
        let width = pp.shape_width_mm;
        let fill = pp.shape_fill;
        let show_fill = !matches!(kind, PrePlacementKind::Line | PrePlacementKind::Arc);
        col = col.push(collapsible_section(
            "preplace_shape",
            "Properties",
            &ctx.collapsed_sections,
            primary,
            border_c,
            move || {
                let mut c = Column::new().spacing(0).width(Length::Fill);
                c = c.push(form_edit_row_f64(
                    "Width (mm)",
                    width,
                    muted,
                    PanelMsg::SetPrePlacementShapeWidth,
                ));
                if show_fill {
                    c = c.push(shape_fill_row(fill, muted, border_c));
                }
                c
            },
        ));
    } else {
        col = col.push(
            container(
                text("Click to place. No per-instance options.")
                    .size(10)
                    .color(muted),
            )
            .padding([8, PROPERTY_ROW_PAD_X]),
        );
    }

    container(scrollable(col).width(Length::Fill))
        .width(Length::Fill)
        .into()
}
