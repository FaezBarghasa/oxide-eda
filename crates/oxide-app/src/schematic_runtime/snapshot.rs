use super::*;

pub(super) fn build_renderer_snapshot(
    snapshot: &SchematicRenderSnapshot,
    transform: &ScreenTransform,
    colors: &CanvasColors,
    bounds: Rectangle,
    focus_set: Option<&HashSet<uuid::Uuid>>,
    wire_color_overrides: Option<&HashMap<uuid::Uuid, ThemeColor>>,
    net_highlight: Option<&HashSet<uuid::Uuid>>,
) -> RendererSnapshot {
    let mut wires = Vec::new();
    let mut junctions = Vec::with_capacity(snapshot.junctions.len());
    let mut arcs = Vec::new();
    let mut polygons = Vec::new();
    let mut labels = Vec::new();
    let mut pin_texts = Vec::new();
    let mut reference_value_texts = Vec::new();
    let mut parameter_texts = Vec::new();

    for wire in &snapshot.wires {
        let p0 = transform.world_to_screen((wire.start.x, wire.start.y));
        let p1 = transform.world_to_screen((wire.end.x, wire.end.y));
        if !line_visible(p0, p1, bounds) {
            continue;
        }

        let color = if net_highlight.is_some_and(|set| set.contains(&wire.uuid)) {
            to_iced(&colors.selection)
        } else {
            let base_color = wire_color_overrides
                .and_then(|map| map.get(&wire.uuid))
                .map(to_iced)
                .unwrap_or_else(|| to_iced(&colors.wire));
            focus_color(base_color, focus_set, wire.uuid)
        };
        wires.push(WireInput {
            id: renderer_id(wire.uuid),
            p0: [wire.start.x as f32, wire.start.y as f32],
            p1: [wire.end.x as f32, wire.end.y as f32],
            width_mm: wire
                .stroke_width
                .max(oxide_types::schematic::SCHEMATIC_RENDER_MIN_STROKE_MM)
                as f32,
            explicit_color: Some(to_rgba(color)),
        });
    }

    for bus in &snapshot.buses {
        let p0 = transform.world_to_screen((bus.start.x, bus.start.y));
        let p1 = transform.world_to_screen((bus.end.x, bus.end.y));
        if !line_visible(p0, p1, bounds) {
            continue;
        }

        wires.push(WireInput {
            id: renderer_id(bus.uuid),
            p0: [bus.start.x as f32, bus.start.y as f32],
            p1: [bus.end.x as f32, bus.end.y as f32],
            width_mm: oxide_types::schematic::SCHEMATIC_RENDER_BUS_STROKE_MM as f32,
            explicit_color: Some(to_rgba(focus_color(
                to_iced(&colors.bus),
                focus_set,
                bus.uuid,
            ))),
        });
    }

    for no_connect in &snapshot.no_connects {
        let center = transform.world_to_screen((no_connect.position.x, no_connect.position.y));
        if !point_visible(center, bounds, 10.0) {
            continue;
        }

        let color = focus_color(to_iced(&colors.body), focus_set, no_connect.uuid);
        let len_mm = oxide_types::schematic::SCHEMATIC_RENDER_NO_CONNECT_HALF_LEN_MM.max(
            screen_px_to_world_mm(
                oxide_types::schematic::SCHEMATIC_RENDER_NO_CONNECT_MIN_HALF_LEN_PX,
                transform.scale,
            ),
        );
        let width_mm = stroke_world_mm(
            oxide_types::schematic::SCHEMATIC_RENDER_NO_CONNECT_STROKE_PX,
            transform.scale,
        );
        let (cx, cy) = (no_connect.position.x as f32, no_connect.position.y as f32);
        let len = len_mm as f32;
        wires.push(WireInput {
            id: renderer_id(no_connect.uuid),
            p0: [cx - len, cy - len],
            p1: [cx + len, cy + len],
            width_mm,
            explicit_color: Some(to_rgba(color)),
        });
        wires.push(WireInput {
            id: renderer_id(no_connect.uuid).saturating_add(1),
            p0: [cx - len, cy + len],
            p1: [cx + len, cy - len],
            width_mm,
            explicit_color: Some(to_rgba(color)),
        });
    }

    for junction in &snapshot.junctions {
        let center = transform.world_to_screen((junction.position.x, junction.position.y));
        if !point_visible(center, bounds, 6.0) {
            continue;
        }

        junctions.push(JunctionInput {
            center: [junction.position.x as f32, junction.position.y as f32],
            radius_mm: (junction.diameter * 0.5)
                .max(oxide_types::schematic::SCHEMATIC_RENDER_JUNCTION_MIN_RADIUS_MM)
                as f32,
            color: to_rgba(
                if net_highlight.is_some_and(|set| set.contains(&junction.uuid)) {
                    to_iced(&colors.selection)
                } else {
                    focus_color(to_iced(&colors.junction), focus_set, junction.uuid)
                },
            ),
        });
    }

    for symbol in &snapshot.symbols {
        let stroke_color = focus_color(to_iced(&colors.body), focus_set, symbol.uuid);
        let fill_color = focus_color(to_iced(&colors.body_fill), focus_set, symbol.uuid);
        let stroke_w = stroke_world_mm(
            oxide_types::schematic::SCHEMATIC_RENDER_SYMBOL_BODY_STROKE_PX,
            transform.scale,
        );

        // Power symbols: draw clean GND/supply glyph, hide internal `#PWR*` reference.
        if symbol.is_power {
            let pwr_color = focus_color(to_iced(&colors.power), focus_set, symbol.uuid);
            let pwr_rgba = to_rgba(pwr_color);
            let (sx, sy) = (symbol.position.x as f32, symbol.position.y as f32);
            let is_gnd = symbol.value.to_ascii_uppercase().contains("GND")
                || symbol.value.to_ascii_uppercase().contains("VSS")
                || symbol.lib_id.to_ascii_uppercase().contains("GND");
            if is_gnd {
                wires.push(WireInput {
                    id: renderer_id(symbol.uuid),
                    p0: [sx, sy],
                    p1: [sx, sy + 1.27],
                    width_mm: stroke_w,
                    explicit_color: Some(pwr_rgba),
                });
                wires.push(WireInput {
                    id: renderer_id(symbol.uuid).saturating_add(1),
                    p0: [sx - 1.27, sy + 1.27],
                    p1: [sx + 1.27, sy + 1.27],
                    width_mm: stroke_w,
                    explicit_color: Some(pwr_rgba),
                });
                wires.push(WireInput {
                    id: renderer_id(symbol.uuid).saturating_add(2),
                    p0: [sx - 0.76, sy + 1.9],
                    p1: [sx + 0.76, sy + 1.9],
                    width_mm: stroke_w,
                    explicit_color: Some(pwr_rgba),
                });
                wires.push(WireInput {
                    id: renderer_id(symbol.uuid).saturating_add(3),
                    p0: [sx - 0.3, sy + 2.54],
                    p1: [sx + 0.3, sy + 2.54],
                    width_mm: stroke_w,
                    explicit_color: Some(pwr_rgba),
                });
            } else {
                wires.push(WireInput {
                    id: renderer_id(symbol.uuid),
                    p0: [sx, sy],
                    p1: [sx, sy - 1.27],
                    width_mm: stroke_w,
                    explicit_color: Some(pwr_rgba),
                });
                wires.push(WireInput {
                    id: renderer_id(symbol.uuid).saturating_add(1),
                    p0: [sx - 1.27, sy - 1.27],
                    p1: [sx + 1.27, sy - 1.27],
                    width_mm: stroke_w,
                    explicit_color: Some(pwr_rgba),
                });
            }
            if !symbol.value.is_empty() && !symbol.value.starts_with('#') {
                reference_value_texts.push(TextInput {
                    content: symbol.value.clone(),
                    position: [sx, if is_gnd { sy + 3.2 } else { sy - 2.0 }],
                    size_mm: 0.95,
                    color: pwr_rgba,
                    bold: false,
                    italic: false,
                    rotation_rad: 0.0,
                    h_align: HAlign::Center,
                    v_align: if is_gnd { VAlign::Top } else { VAlign::Bottom },
                });
            }
            continue;
        }

        let lib_sym = snapshot.lib_symbols.get(&symbol.lib_id);
        let has_lib_geom = lib_sym.is_some_and(|l| !l.graphics.is_empty() || !l.pins.is_empty());

        if let Some(lib) = lib_sym
            && has_lib_geom
        {
            use oxide_types::schematic::Graphic;
            let body_rgba = to_rgba(stroke_color);
            let fill_rgba = to_rgba(fill_color);
            let pin_color = focus_color(to_iced(&colors.pin), focus_set, symbol.uuid);
            let pin_rgba = to_rgba(pin_color);

            for (gi, lg) in lib.graphics.iter().enumerate() {
                if lg.unit != 0 && lg.unit != symbol.unit {
                    continue;
                }
                match &lg.graphic {
                    Graphic::Rectangle {
                        start,
                        end,
                        width,
                        fill,
                    } => {
                        let p0 = instance_transform(symbol, start);
                        let p1 = instance_transform(symbol, &Point::new(end.x, start.y));
                        let p2 = instance_transform(symbol, end);
                        let p3 = instance_transform(symbol, &Point::new(start.x, end.y));
                        let fc = if matches!(fill, FillType::None) {
                            [0.0, 0.0, 0.0, 0.0]
                        } else {
                            fill_rgba
                        };
                        polygons.push(PolygonInput {
                            vertices: vec![
                                [p0.0 as f32, p0.1 as f32],
                                [p1.0 as f32, p1.1 as f32],
                                [p2.0 as f32, p2.1 as f32],
                                [p3.0 as f32, p3.1 as f32],
                            ],
                            fill_color: fc,
                            stroke_color: Some(body_rgba),
                            stroke_width_mm: width.max(stroke_w as f64) as f32,
                        });
                    }
                    Graphic::Polyline {
                        points,
                        width,
                        fill,
                    } => {
                        if points.len() < 2 {
                            continue;
                        }
                        let w = width.max(stroke_w as f64) as f32;
                        let verts: Vec<[f32; 2]> = points
                            .iter()
                            .map(|p| {
                                let tp = instance_transform(symbol, p);
                                [tp.0 as f32, tp.1 as f32]
                            })
                            .collect();
                        if matches!(fill, FillType::None) {
                            for (pi, seg) in verts.windows(2).enumerate() {
                                wires.push(WireInput {
                                    id: renderer_id(symbol.uuid)
                                        .saturating_add((gi * 64 + pi) as u64),
                                    p0: seg[0],
                                    p1: seg[1],
                                    width_mm: w,
                                    explicit_color: Some(body_rgba),
                                });
                            }
                        } else {
                            polygons.push(PolygonInput {
                                vertices: verts,
                                fill_color: fill_rgba,
                                stroke_color: Some(body_rgba),
                                stroke_width_mm: w,
                            });
                        }
                    }
                    Graphic::Circle {
                        center,
                        radius,
                        width,
                        fill,
                    } => {
                        let tc = instance_transform(symbol, center);
                        let fc = if matches!(fill, FillType::None) {
                            [0.0, 0.0, 0.0, 0.0]
                        } else {
                            fill_rgba
                        };
                        polygons.push(PolygonInput {
                            vertices: circle_vertices([tc.0, tc.1], (*radius).max(0.05) as f32, 24),
                            fill_color: fc,
                            stroke_color: Some(body_rgba),
                            stroke_width_mm: width.max(stroke_w as f64) as f32,
                        });
                    }
                    Graphic::Arc {
                        start,
                        mid,
                        end,
                        width,
                        ..
                    } => {
                        let s = instance_transform(symbol, start);
                        let m = instance_transform(symbol, mid);
                        let e = instance_transform(symbol, end);
                        let w = width.max(stroke_w as f64) as f32;
                        if let Some((cx, cy, r)) = circumcircle(
                            Point::new(s.0, s.1),
                            Point::new(m.0, m.1),
                            Point::new(e.0, e.1),
                        ) {
                            let a0 = (s.1 - cy).atan2(s.0 - cx);
                            let am = (m.1 - cy).atan2(m.0 - cx);
                            let a1 = (e.1 - cy).atan2(e.0 - cx);
                            let (sa, ea) = if arc_sweeps_through_mid(a0, am, a1) {
                                (a0, a1)
                            } else {
                                (a1, a0)
                            };
                            arcs.push(ArcInput {
                                center: [cx as f32, cy as f32],
                                radius_mm: r as f32,
                                start_angle_rad: sa as f32,
                                end_angle_rad: ea as f32,
                                width_mm: w,
                                color: body_rgba,
                            });
                        } else {
                            wires.push(WireInput {
                                id: renderer_id(symbol.uuid).saturating_add((gi * 64) as u64),
                                p0: [s.0 as f32, s.1 as f32],
                                p1: [e.0 as f32, e.1 as f32],
                                width_mm: w,
                                explicit_color: Some(body_rgba),
                            });
                        }
                    }
                    _ => {}
                }
            }

            for (pi, lp) in lib.pins.iter().enumerate() {
                if lp.unit != 0 && lp.unit != symbol.unit {
                    continue;
                }
                let p = &lp.pin;
                if !p.visible {
                    continue;
                }
                let a = p.rotation.to_radians();
                let tip_local = p.position;
                let end_local = Point::new(
                    p.position.x + p.length * a.cos(),
                    p.position.y + p.length * a.sin(),
                );
                let tip = instance_transform(symbol, &tip_local);
                let end = instance_transform(symbol, &end_local);
                wires.push(WireInput {
                    id: renderer_id(symbol.uuid).saturating_add(10_000 + pi as u64),
                    p0: [tip.0 as f32, tip.1 as f32],
                    p1: [end.0 as f32, end.1 as f32],
                    width_mm: stroke_w,
                    explicit_color: Some(pin_rgba),
                });
                let mid_x = ((tip.0 + end.0) * 0.5) as f32;
                let mid_y = ((tip.1 + end.1) * 0.5) as f32;
                if lib.show_pin_numbers && p.number_visible && !p.number.is_empty() {
                    pin_texts.push(TextInput {
                        content: p.number.clone(),
                        position: [mid_x, mid_y - 0.35],
                        size_mm: 0.72,
                        color: pin_rgba,
                        bold: false,
                        italic: false,
                        rotation_rad: 0.0,
                        h_align: HAlign::Center,
                        v_align: VAlign::Bottom,
                    });
                }
                if lib.show_pin_names && p.name_visible && !p.name.is_empty() && p.name != "~" {
                    let dx = end.0 - tip.0;
                    let dy = end.1 - tip.1;
                    let len = (dx * dx + dy * dy).sqrt().max(0.001);
                    let nx = dx / len;
                    let ny = dy / len;
                    // Align pin names inward from the pin stub so dense ICs
                    // (`U1`, `U2`, `U4`) do not collide across the body center.
                    let (h_align, v_align) = if nx.abs() >= ny.abs() {
                        if nx > 0.0 {
                            (HAlign::Left, VAlign::Center)
                        } else {
                            (HAlign::Right, VAlign::Center)
                        }
                    } else if ny > 0.0 {
                        (HAlign::Center, VAlign::Top)
                    } else {
                        (HAlign::Center, VAlign::Bottom)
                    };
                    pin_texts.push(TextInput {
                        content: p.name.clone(),
                        position: [(end.0 + nx * 0.45) as f32, (end.1 + ny * 0.45) as f32],
                        size_mm: 0.68,
                        color: body_rgba,
                        bold: false,
                        italic: false,
                        rotation_rad: 0.0,
                        h_align,
                        v_align,
                    });
                }
            }
        } else {
            let bbox = symbol_body_aabb(symbol);
            let min = transform.world_to_screen((bbox.min_x, bbox.min_y));
            let max = transform.world_to_screen((bbox.max_x, bbox.max_y));
            let rect_min = iced::Point::new(min.x.min(max.x), min.y.min(max.y));
            let size = iced::Size::new((max.x - min.x).abs(), (max.y - min.y).abs());
            if !rect_visible(rect_min, size, bounds) {
                continue;
            }
            polygons.push(PolygonInput {
                vertices: vec![
                    [bbox.min_x as f32, bbox.min_y as f32],
                    [bbox.max_x as f32, bbox.min_y as f32],
                    [bbox.max_x as f32, bbox.max_y as f32],
                    [bbox.min_x as f32, bbox.max_y as f32],
                ],
                fill_color: to_rgba(fill_color),
                stroke_color: Some(to_rgba(stroke_color)),
                stroke_width_mm: stroke_w,
            });
        }

        let upright_rot = normalize_upright_rad(symbol.rotation.to_radians() as f32);
        if !symbol.reference.is_empty() && !symbol.reference.starts_with('#') {
            reference_value_texts.push(TextInput {
                content: symbol.reference.clone(),
                position: [symbol.position.x as f32, (symbol.position.y - 3.5) as f32],
                size_mm: 1.05,
                color: to_rgba(stroke_color),
                bold: false,
                italic: false,
                rotation_rad: upright_rot,
                h_align: HAlign::Center,
                v_align: VAlign::Bottom,
            });
        }
        if !symbol.value.is_empty() && !symbol.value.starts_with('#') {
            reference_value_texts.push(TextInput {
                content: symbol.value.clone(),
                position: [symbol.position.x as f32, (symbol.position.y + 3.6) as f32],
                size_mm: 1.05,
                color: to_rgba(focus_color(to_iced(&colors.value), focus_set, symbol.uuid)),
                bold: false,
                italic: false,
                rotation_rad: upright_rot,
                h_align: HAlign::Center,
                v_align: VAlign::Top,
            });
        }
    }

    for sheet in &snapshot.child_sheets {
        let x0 = sheet.position.x;
        let y0 = sheet.position.y;
        let x1 = sheet.position.x + sheet.size.0;
        let y1 = sheet.position.y + sheet.size.1;
        let min = transform.world_to_screen((x0, y0));
        let max = transform.world_to_screen((x1, y1));
        let rect_min = iced::Point::new(min.x.min(max.x), min.y.min(max.y));
        let size = iced::Size::new((max.x - min.x).abs(), (max.y - min.y).abs());
        if !rect_visible(rect_min, size, bounds) {
            continue;
        }

        let color = focus_color(to_iced(&colors.global_label), focus_set, sheet.uuid);
        let min_x = x0.min(x1) as f32;
        let min_y = y0.min(y1) as f32;
        let max_x = x0.max(x1) as f32;
        let max_y = y0.max(y1) as f32;
        polygons.push(PolygonInput {
            vertices: vec![
                [min_x, min_y],
                [max_x, min_y],
                [max_x, max_y],
                [min_x, max_y],
            ],
            fill_color: [0.0, 0.0, 0.0, 0.0],
            stroke_color: Some(to_rgba(color)),
            stroke_width_mm: stroke_world_mm(
                oxide_types::schematic::SCHEMATIC_RENDER_CHILD_SHEET_STROKE_PX,
                transform.scale,
            ),
        });

        parameter_texts.push(TextInput {
            content: sheet.name.clone(),
            position: [
                min_x + screen_px_to_world_mm(6.0, transform.scale) as f32,
                min_y + screen_px_to_world_mm(6.0, transform.scale) as f32,
            ],
            size_mm: 1.05,
            color: to_rgba(color),
            bold: false,
            italic: false,
            rotation_rad: 0.0,
            h_align: HAlign::Left,
            v_align: VAlign::Top,
        });

        for pin in &sheet.pins {
            junctions.push(JunctionInput {
                center: [pin.position.x as f32, pin.position.y as f32],
                radius_mm: screen_px_to_world_mm(
                    oxide_types::schematic::SCHEMATIC_RENDER_CHILD_SHEET_PIN_RADIUS_PX,
                    transform.scale,
                ) as f32,
                color: to_rgba(Color { a: 0.3, ..color }),
            });
        }
    }

    for drawing in &snapshot.drawings {
        let uuid = match drawing {
            SchDrawing::Line { uuid, .. }
            | SchDrawing::Rect { uuid, .. }
            | SchDrawing::Circle { uuid, .. }
            | SchDrawing::Arc { uuid, .. }
            | SchDrawing::Polyline { uuid, .. } => *uuid,
        };
        let bbox = drawing_aabb(drawing);
        let min = transform.world_to_screen((bbox.min_x, bbox.min_y));
        let max = transform.world_to_screen((bbox.max_x, bbox.max_y));
        let rect_min = iced::Point::new(min.x.min(max.x), min.y.min(max.y));
        let size = iced::Size::new((max.x - min.x).abs(), (max.y - min.y).abs());
        if !rect_visible(rect_min, size, bounds) {
            continue;
        }

        let base_color = focus_color(to_iced(&colors.body), focus_set, uuid);
        match drawing {
            SchDrawing::Line {
                start,
                end,
                width,
                stroke_color,
                ..
            } => {
                wires.push(WireInput {
                    id: renderer_id(uuid),
                    p0: [start.x as f32, start.y as f32],
                    p1: [end.x as f32, end.y as f32],
                    width_mm: width.max(oxide_types::schematic::SCHEMATIC_RENDER_MIN_STROKE_MM)
                        as f32,
                    explicit_color: Some(to_rgba(resolve_stroke_color(stroke_color, base_color))),
                });
            }
            SchDrawing::Rect {
                start,
                end,
                width,
                fill,
                stroke_color,
                ..
            } => {
                polygons.push(PolygonInput {
                    vertices: vec![
                        [start.x as f32, start.y as f32],
                        [end.x as f32, start.y as f32],
                        [end.x as f32, end.y as f32],
                        [start.x as f32, end.y as f32],
                    ],
                    fill_color: fill_color_for(*fill, stroke_color, colors)
                        .map(to_rgba)
                        .unwrap_or([0.0, 0.0, 0.0, 0.0]),
                    stroke_color: Some(to_rgba(resolve_stroke_color(stroke_color, base_color))),
                    stroke_width_mm: width
                        .max(oxide_types::schematic::SCHEMATIC_RENDER_MIN_STROKE_MM)
                        as f32,
                });
            }
            SchDrawing::Circle {
                center,
                radius,
                width,
                fill,
                stroke_color,
                ..
            } => {
                polygons.push(PolygonInput {
                    vertices: circle_vertices(
                        [center.x, center.y],
                        radius.max(screen_px_to_world_mm(
                            oxide_types::schematic::SCHEMATIC_RENDER_DRAWING_MIN_CIRCLE_RADIUS_PX,
                            transform.scale,
                        )) as f32,
                        40,
                    ),
                    fill_color: fill_color_for(*fill, stroke_color, colors)
                        .map(to_rgba)
                        .unwrap_or([0.0, 0.0, 0.0, 0.0]),
                    stroke_color: Some(to_rgba(resolve_stroke_color(stroke_color, base_color))),
                    stroke_width_mm: width
                        .max(oxide_types::schematic::SCHEMATIC_RENDER_MIN_STROKE_MM)
                        as f32,
                });
            }
            SchDrawing::Arc {
                start,
                mid,
                end,
                width,
                stroke_color,
                ..
            } => {
                if let Some((cx, cy, r)) = circumcircle(*start, *mid, *end) {
                    let a0 = (start.y - cy).atan2(start.x - cx);
                    let am = (mid.y - cy).atan2(mid.x - cx);
                    let a1 = (end.y - cy).atan2(end.x - cx);
                    let (start_angle, end_angle) = if arc_sweeps_through_mid(a0, am, a1) {
                        (a0, a1)
                    } else {
                        (a1, a0)
                    };
                    arcs.push(ArcInput {
                        center: [cx as f32, cy as f32],
                        radius_mm: r.max(screen_px_to_world_mm(
                            oxide_types::schematic::SCHEMATIC_RENDER_DRAWING_MIN_ARC_RADIUS_PX,
                            transform.scale,
                        )) as f32,
                        start_angle_rad: start_angle as f32,
                        end_angle_rad: end_angle as f32,
                        width_mm: width.max(oxide_types::schematic::SCHEMATIC_RENDER_MIN_STROKE_MM)
                            as f32,
                        color: to_rgba(resolve_stroke_color(stroke_color, base_color)),
                    });
                } else {
                    let stroke_color = to_rgba(resolve_stroke_color(stroke_color, base_color));
                    let width_mm =
                        width.max(oxide_types::schematic::SCHEMATIC_RENDER_MIN_STROKE_MM) as f32;
                    wires.push(WireInput {
                        id: renderer_id(uuid),
                        p0: [start.x as f32, start.y as f32],
                        p1: [mid.x as f32, mid.y as f32],
                        width_mm,
                        explicit_color: Some(stroke_color),
                    });
                    wires.push(WireInput {
                        id: renderer_id(uuid).saturating_add(1),
                        p0: [mid.x as f32, mid.y as f32],
                        p1: [end.x as f32, end.y as f32],
                        width_mm,
                        explicit_color: Some(stroke_color),
                    });
                }
            }
            SchDrawing::Polyline {
                points,
                width,
                fill,
                stroke_color,
                ..
            } => {
                if points.len() < 2 {
                    continue;
                }

                let stroke = to_rgba(resolve_stroke_color(stroke_color, base_color));
                let width_mm =
                    width.max(oxide_types::schematic::SCHEMATIC_RENDER_MIN_STROKE_MM) as f32;
                if matches!(fill, FillType::None) {
                    for idx in 1..points.len() {
                        let p0 = points[idx - 1];
                        let p1 = points[idx];
                        wires.push(WireInput {
                            id: renderer_id(uuid).saturating_add(idx as u64),
                            p0: [p0.x as f32, p0.y as f32],
                            p1: [p1.x as f32, p1.y as f32],
                            width_mm,
                            explicit_color: Some(stroke),
                        });
                    }
                } else {
                    polygons.push(PolygonInput {
                        vertices: points
                            .iter()
                            .map(|point| [point.x as f32, point.y as f32])
                            .collect(),
                        fill_color: fill_color_for(*fill, stroke_color, colors)
                            .map(to_rgba)
                            .unwrap_or([0.0, 0.0, 0.0, 0.0]),
                        stroke_color: Some(stroke),
                        stroke_width_mm: width_mm,
                    });
                }
            }
        }
    }

    for label in &snapshot.labels {
        let screen = transform.world_to_screen((label.position.x, label.position.y));
        if !point_visible(screen, bounds, 22.0) {
            continue;
        }

        let color = focus_color(label_color(label, colors), focus_set, label.uuid);
        let size_mm = label
            .font_size
            .max(oxide_types::schematic::SCHEMATIC_TEXT_MM) as f32;
        let (clean_text, overbar_spans) = super::sheet_frame::parse_overbar_text(&label.text);
        let rgba = to_rgba(color);
        let pos_mm = [label.position.x as f32, label.position.y as f32];
        if matches!(
            label.label_type,
            LabelType::Global | LabelType::Hierarchical
        ) {
            polygons.push(label_marker_polygon(
                label,
                color,
                [0.0, 0.0, 0.0, 0.0],
                transform,
            ));
            super::sheet_frame::emit_overbar_strokes(
                &clean_text,
                &overbar_spans,
                pos_mm,
                size_mm,
                HAlign::Center,
                rgba,
                &mut wires,
            );
            labels.push(TextInput {
                content: clean_text,
                position: pos_mm,
                size_mm,
                color: rgba,
                bold: false,
                italic: false,
                rotation_rad: normalize_upright_rad(label.rotation.to_radians() as f32),
                h_align: HAlign::Center,
                v_align: VAlign::Center,
            });
        } else {
            super::sheet_frame::emit_overbar_strokes(
                &clean_text,
                &overbar_spans,
                pos_mm,
                size_mm,
                label.justify,
                rgba,
                &mut wires,
            );
            labels.push(TextInput {
                content: clean_text,
                position: pos_mm,
                size_mm,
                color: rgba,
                bold: false,
                italic: false,
                rotation_rad: normalize_upright_rad(label.rotation.to_radians() as f32),
                h_align: label.justify,
                v_align: label.justify_v,
            });
        }
    }

    for note in &snapshot.text_notes {
        let pos = transform.world_to_screen((note.position.x, note.position.y));
        if !point_visible(pos, bounds, 28.0) {
            continue;
        }

        parameter_texts.push(TextInput {
            content: note.text.clone(),
            position: [note.position.x as f32, note.position.y as f32],
            size_mm: note
                .font_size
                .max(oxide_types::schematic::SCHEMATIC_TEXT_MM) as f32,
            color: to_rgba(focus_color(to_iced(&colors.value), focus_set, note.uuid)),
            bold: false,
            italic: false,
            rotation_rad: note.rotation.to_radians() as f32,
            h_align: note.justify_h,
            v_align: note.justify_v,
        });
    }

    // Sheet frame, zone grid (1-6, A-D), and bottom-right title block.
    // Skip Oxide's synthetic frame when an imported sheet (e.g. Altium `.SchDoc`)
    // already carries its own full-size border polygon/drawing or >= 2 full-span
    // border lines (> 200 mm wide / > 140 mm tall) to prevent double nested
    // sheet frames (`S01`, `S03`, `LcdKey2V1`).
    let mut long_h_lines = 0usize;
    let mut long_v_lines = 0usize;
    for d in &snapshot.drawings {
        if let oxide_types::schematic::SchDrawing::Line { start, end, .. } = d {
            let dx = (end.x - start.x).abs();
            let dy = (end.y - start.y).abs();
            if dx > 200.0 && dy < 1.0 {
                long_h_lines += 1;
            }
            if dy > 140.0 && dx < 1.0 {
                long_v_lines += 1;
            }
        }
    }
    let has_imported_border = (long_h_lines >= 2 && long_v_lines >= 2)
        || polygons.iter().any(|p| {
            if p.vertices.len() < 4 {
                return false;
            }
            let (mut mn_x, mut mx_x) = (f32::INFINITY, f32::NEG_INFINITY);
            let (mut mn_y, mut mx_y) = (f32::INFINITY, f32::NEG_INFINITY);
            for v in &p.vertices {
                mn_x = mn_x.min(v[0]);
                mx_x = mx_x.max(v[0]);
                mn_y = mn_y.min(v[1]);
                mx_y = mx_y.max(v[1]);
            }
            (mx_x - mn_x) > 180.0 && (mx_y - mn_y) > 120.0
        })
        || snapshot.drawings.iter().any(|d| match d {
            oxide_types::schematic::SchDrawing::Rect { start, end, .. } => {
                (end.x - start.x).abs() > 180.0 && (end.y - start.y).abs() > 120.0
            }
            _ => false,
        });
    if !has_imported_border {
        super::sheet_frame::emit_sheet_frame(
            &snapshot.paper_size,
            &snapshot.title_block,
            to_rgba(to_iced(&colors.body)),
            to_rgba(to_iced(&colors.body_fill)),
            to_rgba(to_iced(&colors.value)),
            &mut wires,
            &mut polygons,
            &mut parameter_texts,
        );
    }

    RendererSnapshot {
        wires,
        junctions,
        arcs,
        polygons,
        labels,
        pin_texts,
        reference_value_texts,
        parameter_texts,
        overlays: OverlayInputs::default(),
        erc_markers: Vec::new(),
        wire_color_overrides: HashMap::new(),
    }
}

/// Normalize text angle to stay upright and human-readable (`[-π/2, π/2]`).
#[inline]
fn normalize_upright_rad(rad: f32) -> f32 {
    let mut a = rad.rem_euclid(std::f32::consts::TAU);
    if a > std::f32::consts::FRAC_PI_2 && a <= 3.0 * std::f32::consts::FRAC_PI_2 {
        a -= std::f32::consts::PI;
    } else if a > 3.0 * std::f32::consts::FRAC_PI_2 {
        a -= std::f32::consts::TAU;
    }
    a
}
