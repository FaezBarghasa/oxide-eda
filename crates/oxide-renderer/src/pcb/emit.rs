//! PCB scene emitters + snapshot geometry helpers.

use super::*;

pub(super) fn trace_from_segment(
    segment: &Segment,
    layer_ranks: &HashMap<String, u16>,
) -> TraceInput {
    let layer_name = segment.layer.clone();
    let layer_id = layer_ranks
        .get(&layer_name.to_ascii_lowercase())
        .copied()
        .unwrap_or(0) as u8;

    TraceInput {
        p0: point_to_xy(segment.start),
        p1: point_to_xy(segment.end),
        width_mm: mm_with_floor(segment.width, PCB_DEFAULT_TRACE_WIDTH_MM, PCB_TRACK_MIN_MM),
        net: segment.net,
        layer_id,
        layer_name,
        selected: false,
    }
}

pub(super) fn via_from_board_via(via: &Via) -> ViaInput {
    ViaInput {
        center: point_to_xy(via.position),
        diameter_mm: mm_with_floor(
            via.diameter,
            PCB_DEFAULT_VIA_DIAMETER_MM,
            PCB_VIA_MIN_DIAMETER_MM,
        ),
        drill_mm: mm_with_floor(via.drill, PCB_DEFAULT_VIA_DRILL_MM, PCB_VIA_MIN_DRILL_MM),
        net: via.net,
        layers: via.layers.clone(),
        selected: false,
    }
}

pub(super) fn pad_from_footprint(footprint: &Footprint, pad: &Pad) -> PadInput {
    let is_bottom = footprint.layer.to_ascii_lowercase().contains("bottom")
        || footprint.layer.eq_ignore_ascii_case("b.cu");
    let mut local = point_to_xy(pad.position);
    if is_bottom {
        local[0] = -local[0];
    }
    let rotated = rotate_local(local, footprint.rotation as f32);
    let footprint_origin = point_to_xy(footprint.position);

    PadInput {
        center: [
            footprint_origin[0] + rotated[0],
            footprint_origin[1] + rotated[1],
        ],
        size_mm: [
            mm_with_floor(pad.size.x, PCB_DEFAULT_PAD_SIZE_MM, 0.05),
            mm_with_floor(pad.size.y, PCB_DEFAULT_PAD_SIZE_MM, 0.05),
        ],
        shape: pad.shape,
        pad_type: pad.pad_type,
        rotation_deg: footprint.rotation as f32,
        layers: if pad.layers.is_empty() {
            vec![footprint.layer.clone()]
        } else {
            pad.layers.clone()
        },
        net_name: pad.net.as_ref().map(|n| n.name.clone()),
        pad_number: pad.number.clone(),
        drill_mm: pad.drill.as_ref().map(|d| d.diameter as f32),
        selected: false,
    }
}

pub(super) fn graphic_from_board_graphic(
    bg: &oxide_types::pcb::BoardGraphic,
) -> Option<PcbGraphicInput> {
    let mut vertices = Vec::new();
    let mut is_closed = false;

    if !bg.points.is_empty() {
        vertices = bg.points.iter().map(|p| point_to_xy(*p)).collect();
        is_closed = bg.graphic_type.to_ascii_lowercase().contains("poly")
            || bg.graphic_type.to_ascii_lowercase().contains("rect");
    } else if let (Some(s), Some(e)) = (bg.start, bg.end) {
        vertices = vec![point_to_xy(s), point_to_xy(e)];
    } else if let Some(c) = bg.center {
        let r = bg.radius.max(0.1) as f32;
        let c_xy = point_to_xy(c);
        let count = 24;
        for i in 0..count {
            let theta = (i as f32 / count as f32) * std::f32::consts::TAU;
            vertices.push([c_xy[0] + r * theta.cos(), c_xy[1] + r * theta.sin()]);
        }
        is_closed = true;
    }

    if vertices.len() < 2 {
        return None;
    }

    Some(PcbGraphicInput {
        vertices,
        width_mm: if bg.width > 0.0 {
            bg.width as f32
        } else {
            0.15
        },
        layer_name: bg.layer.clone(),
        filled: is_closed && bg.graphic_type.to_ascii_lowercase().contains("fill"),
        is_closed,
    })
}

pub(super) fn graphic_from_fp_graphic(
    footprint: &Footprint,
    fg: &oxide_types::pcb::FpGraphic,
) -> Option<PcbGraphicInput> {
    let is_bottom = footprint.layer.to_ascii_lowercase().contains("bottom")
        || footprint.layer.eq_ignore_ascii_case("b.cu");
    let origin = point_to_xy(footprint.position);
    let rot = footprint.rotation as f32;
    let transform = |p: Point| -> [f32; 2] {
        let mut local = point_to_xy(p);
        if is_bottom {
            local[0] = -local[0];
        }
        let rotated = rotate_local(local, rot);
        [origin[0] + rotated[0], origin[1] + rotated[1]]
    };

    let mut vertices = Vec::new();
    let mut is_closed = false;

    if !fg.points.is_empty() {
        vertices = fg.points.iter().map(|p| transform(*p)).collect();
        is_closed = fg.graphic_type.to_ascii_lowercase().contains("poly")
            || fg.graphic_type.to_ascii_lowercase().contains("rect");
    } else if let (Some(s), Some(e)) = (fg.start, fg.end) {
        vertices = vec![transform(s), transform(e)];
    } else if let Some(c) = fg.center {
        let c_trans = transform(c);
        let r = fg.radius.max(0.1) as f32;
        let count = 24;
        for i in 0..count {
            let theta = (i as f32 / count as f32) * std::f32::consts::TAU;
            vertices.push([c_trans[0] + r * theta.cos(), c_trans[1] + r * theta.sin()]);
        }
        is_closed = true;
    }

    if vertices.len() < 2 {
        return None;
    }

    Some(PcbGraphicInput {
        vertices,
        width_mm: if fg.width > 0.0 {
            fg.width as f32
        } else {
            0.12
        },
        layer_name: fg.layer.clone(),
        filled: is_closed && fg.fill.to_ascii_lowercase().contains("fill"),
        is_closed,
    })
}

pub(super) fn zone_from_board_zone(
    zone: &Zone,
    source_order: usize,
    layer_ranks: &HashMap<String, u16>,
) -> Option<ZonePolygonInput> {
    if zone.outline.len() < 3 {
        return None;
    }

    let vertices = zone
        .outline
        .iter()
        .map(|point| point_to_xy(*point))
        .collect();
    let layer_name = zone.layer.to_ascii_lowercase();
    let layer_rank = layer_ranks.get(&layer_name).copied().unwrap_or(u16::MAX);

    Some(ZonePolygonInput {
        vertices,
        rule_area: is_rule_area_zone(zone),
        net: zone.net,
        priority: zone.priority,
        layer_rank,
        layer_name,
        source_order,
    })
}

pub(super) fn layer_rank_index(board: &PcbBoard) -> HashMap<String, u16> {
    let mut index = HashMap::with_capacity(board.layers.len());

    for layer in &board.layers {
        index.insert(layer.name.to_ascii_lowercase(), u16::from(layer.id));
    }

    index
}

pub(super) fn sort_zone_stack(zones: &mut [ZonePolygonInput]) {
    zones.sort_by(|a, b| {
        a.layer_rank
            .cmp(&b.layer_rank)
            .then_with(|| a.layer_name.cmp(&b.layer_name))
            .then_with(|| zone_layer_top_composite_key(a).cmp(&zone_layer_top_composite_key(b)))
            .then_with(|| a.source_order.cmp(&b.source_order))
    });
}

pub(super) fn zone_layer_top_composite_key(zone: &ZonePolygonInput) -> (u32, u8, u32) {
    // Ascending order is intentional: lower priority and net bucket are painted first,
    // so higher-priority connected zones land on top in the same layer stack.
    (zone.priority, zone_connected_bucket(zone.net), zone.net)
}

pub(super) fn zone_connected_bucket(net: u32) -> u8 {
    if net == 0 { 0 } else { 1 }
}

pub(super) fn is_rule_area_zone(zone: &Zone) -> bool {
    let fill = zone.fill_type.to_ascii_lowercase();
    let layer = zone.layer.to_ascii_lowercase();

    fill.contains("rule") || fill.contains("keepout") || layer.contains("rule")
}

pub(super) fn point_to_xy(point: Point) -> [f32; 2] {
    [point.x as f32, point.y as f32]
}

pub(super) fn mm_with_floor(value: f64, fallback: f64, floor: f64) -> f32 {
    let candidate = if value > 0.0 { value } else { fallback };
    candidate.max(floor) as f32
}

pub(super) fn rotate_local(point: [f32; 2], rotation_deg: f32) -> [f32; 2] {
    let angle = rotation_deg.to_radians();
    let cos_a = angle.cos();
    let sin_a = angle.sin();

    [
        point[0] * cos_a - point[1] * sin_a,
        point[0] * sin_a + point[1] * cos_a,
    ]
}

pub(super) fn rectangle_vertices(center: [f32; 2], size_mm: [f32; 2]) -> Vec<[f32; 2]> {
    let half_w = (size_mm[0] * 0.5).max(0.01);
    let half_h = (size_mm[1] * 0.5).max(0.01);

    vec![
        [center[0] - half_w, center[1] - half_h],
        [center[0] + half_w, center[1] - half_h],
        [center[0] + half_w, center[1] + half_h],
        [center[0] - half_w, center[1] + half_h],
    ]
}

pub(super) fn ellipse_vertices(
    center: [f32; 2],
    radius_xy: [f32; 2],
    segments: usize,
) -> Vec<[f32; 2]> {
    let count = segments.max(8);
    let mut vertices = Vec::with_capacity(count);

    for i in 0..count {
        let t = (i as f32 / count as f32) * std::f32::consts::TAU;
        vertices.push([
            center[0] + radius_xy[0] * t.cos(),
            center[1] + radius_xy[1] * t.sin(),
        ]);
    }

    vertices
}

pub(super) fn pad_vertices(pad: &PadInput) -> Vec<[f32; 2]> {
    let half_w = (pad.size_mm[0] * 0.5).max(0.01);
    let half_h = (pad.size_mm[1] * 0.5).max(0.01);

    let raw_vertices = match pad.shape {
        PadShape::Circle => ellipse_vertices(
            pad.center,
            [half_w.min(half_h), half_w.min(half_h)],
            PAD_ELLIPSE_SEGMENTS,
        ),
        PadShape::Oval => ellipse_vertices(pad.center, [half_w, half_h], PAD_ELLIPSE_SEGMENTS),
        PadShape::Rect | PadShape::RoundRect | PadShape::Trapezoid | PadShape::Custom => {
            rectangle_vertices(pad.center, pad.size_mm)
        }
    };

    // If pad rotation is non-zero, rotate around pad.center
    if pad.rotation_deg.abs() > 0.001 && pad.shape != PadShape::Circle {
        let angle = pad.rotation_deg.to_radians();
        let cos_a = angle.cos();
        let sin_a = angle.sin();
        raw_vertices
            .into_iter()
            .map(|v| {
                let dx = v[0] - pad.center[0];
                let dy = v[1] - pad.center[1];
                [
                    pad.center[0] + dx * cos_a - dy * sin_a,
                    pad.center[1] + dx * sin_a + dy * cos_a,
                ]
            })
            .collect()
    } else {
        raw_vertices
    }
}

pub(super) fn pad_alpha_mul(pad_type: PadType) -> f32 {
    match pad_type {
        PadType::Connect => 0.8,
        PadType::NpThru => 0.7,
        PadType::Thru | PadType::Smd => 1.0,
    }
}

pub(super) fn with_alpha_mul(mut color: [f32; 4], alpha_mul: f32) -> [f32; 4] {
    color[3] = (color[3] * alpha_mul.clamp(0.0, 1.0)).clamp(0.0, 1.0);
    color
}

pub(super) fn emit_traces(snapshot: &PcbSnapshot, theme: &ResolvedTheme, scene: &mut Scene) {
    scene.lines.clear();
    scene.lines.reserve(snapshot.traces.len());

    let default_trace_color = theme.color(ColorSlot::Wire);

    for trace in &snapshot.traces {
        let is_active_layer = snapshot
            .active_layer
            .as_ref()
            .map(|l| l.eq_ignore_ascii_case(&trace.layer_name))
            .unwrap_or(true);

        if snapshot.single_layer_mode && !is_active_layer {
            continue;
        }

        let mut color =
            oxide_types::layer::layer_color_rgba(&trace.layer_name, Some(trace.layer_id));
        // Fallback to theme Wire color if alpha is zero or unknown
        if color[3] == 0.0 {
            color = default_trace_color;
        }

        // Selection highlight override
        if trace.selected {
            color = theme.color(ColorSlot::Selection);
        } else if let Some(active) = &snapshot.active_layer {
            // Single-layer or active layer dimming
            if !active.eq_ignore_ascii_case(&trace.layer_name) {
                color[3] *= 0.25; // Altium-style inactive layer dimming
            }
        }

        scene.lines.push(LineSegment {
            p0: trace.p0,
            p1: trace.p1,
            width: trace.width_mm,
            color,
            // Bit 0 of `style` is the dash flag; routed copper must stay solid.
            style: 0,
            _pad: 0,
        });
    }
}

pub(super) fn emit_vias(snapshot: &PcbSnapshot, theme: &ResolvedTheme, scene: &mut Scene) {
    scene.circles.clear();
    scene.circles.reserve(snapshot.vias.len());

    let via_color = theme.color(ColorSlot::Junction);

    for via in &snapshot.vias {
        let outer = (via.diameter_mm * 0.5).max(0.01);
        let hole = (via.drill_mm * 0.5).clamp(0.0, outer);
        let color = if via.selected {
            theme.color(ColorSlot::Selection)
        } else {
            via_color
        };

        // Stroke the annulus at the midpoint between the hole edge and the outer edge.
        scene.circles.push(Circle {
            center: via.center,
            radius: (outer + hole) * 0.5,
            stroke_width: outer - hole,
            color,
        });

        // Dark drill hole cutout for thru-hole via
        let drill_radius = (via.drill_mm * 0.5).max(0.005);
        let drill_color = with_alpha_mul(theme.color(ColorSlot::Grid), 0.15);
        scene.circles.push(Circle {
            center: via.center,
            radius: drill_radius,
            stroke_width: 0.0,
            color: drill_color,
        });
    }
}

pub(super) fn emit_static_polygons(
    snapshot: &PcbSnapshot,
    theme: &ResolvedTheme,
    scene: &mut Scene,
) {
    scene.polygons.clear();
    scene.polygons.reserve(
        snapshot.pads.len()
            + snapshot.zones.len()
            + snapshot.rule_areas.len()
            + snapshot.graphics.len(),
    );

    let base_fill = theme.color(ColorSlot::Pin);
    let stroke_color = theme.color(ColorSlot::SymbolBody);
    let _zone_fill = with_alpha_mul(theme.color(ColorSlot::Ghost), 0.38);
    let zone_stroke = theme.color(ColorSlot::Bus);
    let rule_area_fill = with_alpha_mul(theme.color(ColorSlot::LassoFill), 0.32);
    let rule_area_stroke = theme.color(ColorSlot::LassoStroke);

    for pad in &snapshot.pads {
        let pad_layer = pad.layers.first().map(|s| s.as_str()).unwrap_or("F.Cu");
        let is_active = snapshot
            .active_layer
            .as_ref()
            .map(|l| l.eq_ignore_ascii_case(pad_layer))
            .unwrap_or(true);

        if snapshot.single_layer_mode && !is_active {
            continue;
        }

        let mut fill_color = oxide_types::layer::layer_color_rgba(pad_layer, None);
        if fill_color[3] == 0.0 {
            fill_color = with_alpha_mul(base_fill, pad_alpha_mul(pad.pad_type));
        }

        if let Some(active) = &snapshot.active_layer
            && !active.eq_ignore_ascii_case(pad_layer)
        {
            fill_color[3] *= 0.25;
        }

        let stroke_color = if pad.selected {
            theme.color(ColorSlot::Selection)
        } else {
            stroke_color
        };
        let stroke_width = if pad.selected {
            (pad.size_mm[0].min(pad.size_mm[1]) * 0.15).max(0.06)
        } else {
            (pad.size_mm[0].min(pad.size_mm[1]) * 0.08).max(0.02)
        };

        scene.polygons.push(GpuPolygon {
            vertices: pad_vertices(pad),
            fill_color,
            stroke_color: Some(stroke_color),
            stroke_width,
        });

        // Thru-hole pad drill cutout (rendered on top of pad polygon in both CPU & GPU paths)
        if let Some(drill) = pad.drill_mm
            && drill > 0.0
        {
            let drill_r = (drill * 0.5).max(0.05);
            let drill_fill = with_alpha_mul(theme.color(ColorSlot::Grid), 0.15);
            let drill_ring = with_alpha_mul(theme.color(ColorSlot::SymbolBody), 0.8);
            scene.polygons.push(GpuPolygon {
                vertices: ellipse_vertices(pad.center, [drill_r, drill_r], 12),
                fill_color: drill_fill,
                stroke_color: Some(drill_ring),
                stroke_width: 0.02,
            });
        }
    }

    for zone in &snapshot.zones {
        let is_active = snapshot
            .active_layer
            .as_ref()
            .map(|l| l.eq_ignore_ascii_case(&zone.layer_name))
            .unwrap_or(true);

        if snapshot.single_layer_mode && !is_active {
            continue;
        }

        let mut z_fill =
            oxide_types::layer::layer_color_rgba(&zone.layer_name, Some(zone.layer_rank as u8));
        z_fill[3] = 0.35; // Semi-transparent plane fill

        if let Some(active) = &snapshot.active_layer
            && !active.eq_ignore_ascii_case(&zone.layer_name)
        {
            z_fill[3] *= 0.25;
        }

        scene.polygons.push(GpuPolygon {
            vertices: zone.vertices.clone(),
            fill_color: z_fill,
            stroke_color: Some(zone_stroke),
            stroke_width: 0.06,
        });
    }

    for rule_area in &snapshot.rule_areas {
        scene.polygons.push(GpuPolygon {
            vertices: rule_area.vertices.clone(),
            fill_color: rule_area_fill,
            stroke_color: Some(rule_area_stroke),
            stroke_width: 0.08,
        });
    }

    // Footprint & Board Outline Graphics (Edge.Cuts, Silkscreen outlines, courtyards)
    for g in &snapshot.graphics {
        let is_active = snapshot
            .active_layer
            .as_ref()
            .map(|l| l.eq_ignore_ascii_case(&g.layer_name))
            .unwrap_or(true);

        if snapshot.single_layer_mode && !is_active {
            continue;
        }

        let mut g_color = oxide_types::layer::layer_color_rgba(&g.layer_name, None);
        if let Some(active) = &snapshot.active_layer
            && !active.eq_ignore_ascii_case(&g.layer_name)
        {
            g_color[3] *= 0.25;
        }

        if g.is_closed && g.filled {
            scene.polygons.push(GpuPolygon {
                vertices: g.vertices.clone(),
                fill_color: g_color,
                stroke_color: Some(g_color),
                stroke_width: g.width_mm,
            });
        } else if g.vertices.len() >= 2 {
            for win in g.vertices.windows(2) {
                scene.lines.push(LineSegment {
                    p0: win[0],
                    p1: win[1],
                    width: g.width_mm,
                    color: g_color,
                    style: 0,
                    _pad: 0,
                });
            }
            if g.is_closed
                && let (Some(first), Some(last)) = (g.vertices.first(), g.vertices.last())
            {
                scene.lines.push(LineSegment {
                    p0: *last,
                    p1: *first,
                    width: g.width_mm,
                    color: g_color,
                    style: 0,
                    _pad: 0,
                });
            }
        }
    }
}

pub(super) fn drc_slot(severity: Severity) -> ColorSlot {
    match severity {
        Severity::Error => ColorSlot::ErcError,
        Severity::Warning => ColorSlot::ErcWarning,
        Severity::Info => ColorSlot::ErcInfo,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum DrcMarkerKind {
    Generic,
    Clearance,
    ShortCircuit,
    Unrouted,
    Dimensional,
}

pub(super) fn drc_marker_kind(marker: &DrcMarkerInput) -> DrcMarkerKind {
    match marker.violation_type {
        Some(DrcViolationType::ShortCircuit) => DrcMarkerKind::ShortCircuit,
        Some(DrcViolationType::UnroutedNet) => DrcMarkerKind::Unrouted,
        Some(
            DrcViolationType::MinTrackWidth
            | DrcViolationType::MinViaDiameter
            | DrcViolationType::MinViaDrill
            | DrcViolationType::MinHoleToHole
            | DrcViolationType::MinAnnularRing
            | DrcViolationType::MinDrill,
        ) => DrcMarkerKind::Dimensional,
        Some(
            DrcViolationType::Clearance
            | DrcViolationType::BoardOutlineClearance
            | DrcViolationType::SilkToMask
            | DrcViolationType::SilkToSilk,
        ) => DrcMarkerKind::Clearance,
        Some(
            DrcViolationType::AcuteAngle
            | DrcViolationType::AcidTrap
            | DrcViolationType::CopperSliver,
        )
        | None => DrcMarkerKind::Generic,
    }
}

pub(super) fn drc_marker_vertices(marker: &DrcMarkerInput) -> Vec<[f32; 2]> {
    let severity = marker.severity;
    let center = marker.center;
    let radius_mm = marker.radius_mm;
    let radius = radius_mm.max(0.05);
    let cx = center[0];
    let cy = center[1];

    match drc_marker_kind(marker) {
        DrcMarkerKind::ShortCircuit => vec![
            [cx, cy - radius],
            [cx + radius, cy],
            [cx, cy + radius],
            [cx - radius, cy],
        ],
        DrcMarkerKind::Unrouted => {
            ellipse_vertices(center, [radius, radius], MARKER_POLYGON_SEGMENTS)
        }
        DrcMarkerKind::Dimensional => vec![
            [cx - radius, cy - radius],
            [cx + radius, cy - radius],
            [cx + radius, cy + radius],
            [cx - radius, cy + radius],
        ],
        DrcMarkerKind::Clearance => {
            let tri_half_width = radius * 0.92;
            vec![
                [cx, cy - radius],
                [cx + tri_half_width, cy + radius * 0.5],
                [cx - tri_half_width, cy + radius * 0.5],
            ]
        }
        DrcMarkerKind::Generic => match severity {
            Severity::Error => {
                let tri_half_width = radius * 0.8660254;
                vec![
                    [cx, cy - radius],
                    [cx + tri_half_width, cy + radius * 0.5],
                    [cx - tri_half_width, cy + radius * 0.5],
                ]
            }
            Severity::Warning => vec![
                [cx, cy - radius],
                [cx + radius, cy],
                [cx, cy + radius],
                [cx - radius, cy],
            ],
            Severity::Info => ellipse_vertices(center, [radius, radius], MARKER_POLYGON_SEGMENTS),
        },
    }
}

pub(super) fn drc_marker_lines(marker: &DrcMarkerInput) -> Vec<([f32; 2], [f32; 2])> {
    let radius = marker.radius_mm.max(0.05);
    let half = radius * 0.5;
    let cx = marker.center[0];
    let cy = marker.center[1];

    match drc_marker_kind(marker) {
        DrcMarkerKind::ShortCircuit => vec![
            ([cx - half, cy - half], [cx + half, cy + half]),
            ([cx - half, cy + half], [cx + half, cy - half]),
        ],
        DrcMarkerKind::Clearance => vec![([cx, cy - half], [cx, cy + half])],
        DrcMarkerKind::Unrouted => vec![([cx - half, cy], [cx + half, cy])],
        DrcMarkerKind::Dimensional => vec![([cx - half, cy], [cx + half, cy])],
        DrcMarkerKind::Generic => match marker.severity {
            Severity::Error => vec![([cx - half, cy - half], [cx + half, cy + half])],
            Severity::Warning => vec![([cx - half, cy + half * 0.2], [cx + half, cy + half * 0.2])],
            Severity::Info => vec![([cx - half, cy], [cx + half, cy])],
        },
    }
}

pub(super) fn emit_overlays(snapshot: &PcbSnapshot, theme: &ResolvedTheme, scene: &mut Scene) {
    scene.overlay_lines.clear();
    scene.overlay_circles.clear();
    scene.overlay_polygons.clear();

    scene
        .overlay_lines
        .reserve(snapshot.ratsnest_lines.len() + snapshot.drc_markers.len());
    scene.overlay_circles.reserve(snapshot.drc_markers.len());
    scene.overlay_polygons.reserve(snapshot.drc_markers.len());

    let ratsnest_color = with_alpha_mul(theme.color(ColorSlot::Selection), 0.72);

    for ratsnest in &snapshot.ratsnest_lines {
        scene.overlay_lines.push(LineSegment {
            p0: ratsnest.p0,
            p1: ratsnest.p1,
            width: 0.12,
            color: ratsnest_color,
            style: RATSNEST_STYLE_DASHED | (ratsnest.net << 8),
            _pad: 0,
        });
    }

    for marker in &snapshot.drc_markers {
        let stroke_color = theme.color(drc_slot(marker.severity));
        let fill_color = with_alpha_mul(stroke_color, 0.28);

        scene.overlay_polygons.push(GpuPolygon {
            vertices: drc_marker_vertices(marker),
            fill_color,
            stroke_color: Some(stroke_color),
            stroke_width: (marker.radius_mm * 0.12).max(0.03),
        });

        scene.overlay_circles.push(Circle {
            center: marker.center,
            radius: marker.radius_mm.max(0.05),
            stroke_width: (marker.radius_mm * 0.18).max(0.04),
            color: stroke_color,
        });

        for (p0, p1) in drc_marker_lines(marker) {
            scene.overlay_lines.push(LineSegment {
                p0,
                p1,
                width: (marker.radius_mm * 0.14).max(0.04),
                color: stroke_color,
                style: 0,
                _pad: 0,
            });
        }
    }
}

pub(super) fn emit_texts(snapshot: &PcbSnapshot, theme: &ResolvedTheme, scene: &mut Scene) {
    use oxide_gfx::primitive::text::{TextHAlign, TextItem, TextVAlign};

    scene.texts.clear();
    scene.texts.reserve(snapshot.texts.len() + snapshot.pads.len());

    let silkscreen_color = oxide_types::layer::layer_color_rgba("F.SilkS", None);
    let pad_text_color = with_alpha_mul(theme.color(ColorSlot::SymbolBody), 0.92);
    let net_text_color = with_alpha_mul(theme.color(ColorSlot::ErcInfo), 0.9);
    let trace_net_color = with_alpha_mul(theme.color(ColorSlot::ErcInfo), 0.82);

    // 1. Board & Footprint Silkscreen texts
    for t in &snapshot.texts {
        scene.texts.push(TextItem {
            content: t.text.clone(),
            position: t.position,
            size_mm: t.font_size_mm,
            color: silkscreen_color,
            bold: false,
            italic: false,
            rotation: t.rotation_deg,
            h_align: TextHAlign::Left,
            v_align: TextVAlign::Bottom,
        });
    }

    // 2. Pad numbers & net names inside pads
    for pad in &snapshot.pads {
        let pad_w = pad.size_mm[0];
        let pad_h = pad.size_mm[1];
        let font_size = (pad_w.min(pad_h) * 0.38).clamp(0.2, 1.2);

        if !pad.pad_number.is_empty() {
            let offset_y = if pad.net_name.is_some() {
                font_size * 0.55
            } else {
                0.0
            };
            scene.texts.push(TextItem {
                content: pad.pad_number.clone(),
                position: [pad.center[0], pad.center[1] - offset_y],
                size_mm: font_size,
                color: pad_text_color,
                bold: true,
                italic: false,
                rotation: pad.rotation_deg,
                h_align: TextHAlign::Center,
                v_align: TextVAlign::Center,
            });
        }

        if let Some(net) = &pad.net_name
            && !net.is_empty()
            && font_size >= 0.25
        {
            scene.texts.push(TextItem {
                content: net.clone(),
                position: [pad.center[0], pad.center[1] + font_size * 0.55],
                size_mm: font_size * 0.8,
                color: net_text_color,
                bold: false,
                italic: false,
                rotation: pad.rotation_deg,
                h_align: TextHAlign::Center,
                v_align: TextVAlign::Center,
            });
        }
    }

    // 3. Dynamic trace net names along segments
    for trace in &snapshot.traces {
        if trace.net > 0 && trace.width_mm >= 0.2 {
            let dx = trace.p1[0] - trace.p0[0];
            let dy = trace.p1[1] - trace.p0[1];
            let len = (dx * dx + dy * dy).sqrt();
            if len >= 3.0 {
                let mid = [
                    (trace.p0[0] + trace.p1[0]) * 0.5,
                    (trace.p0[1] + trace.p1[1]) * 0.5,
                ];
                let rot = dy.atan2(dx).to_degrees();
                let label = snapshot
                    .net_names
                    .get(&trace.net)
                    .filter(|s| !s.is_empty())
                    .cloned()
                    .unwrap_or_else(|| format!("Net_{}", trace.net));
                scene.texts.push(TextItem {
                    content: label,
                    position: mid,
                    size_mm: (trace.width_mm * 0.65).clamp(0.2, 0.8),
                    color: trace_net_color,
                    bold: false,
                    italic: false,
                    rotation: rot,
                    h_align: TextHAlign::Center,
                    v_align: TextVAlign::Center,
                });
            }
        }
    }
}
