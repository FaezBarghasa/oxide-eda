//! PCB 2D scene translator for the first Milestone B vertical slice.
//!
//! CLEAN ROOM DECLARATION
//! This module was written without reference to GPL-licensed software.
//! Sources: IPC-2612-1, IEEE 315, IEC 60617, wgpu/WGSL public docs.

use crate::schematic::ViewRenderer;
use crate::theme::ResolvedTheme;
use oxide_gfx::primitive::circle::Circle;
use oxide_gfx::primitive::line::LineSegment;
use oxide_gfx::primitive::polygon::GpuPolygon;
use oxide_gfx::scene::{DirtyFlags, Scene};
use oxide_gfx::style::ColorSlot;
use oxide_types::pcb::{
    Footprint, PCB_DEFAULT_PAD_SIZE_MM, PCB_DEFAULT_TRACE_WIDTH_MM, PCB_DEFAULT_VIA_DIAMETER_MM,
    PCB_DEFAULT_VIA_DRILL_MM, PCB_TRACK_MIN_MM, PCB_VIA_MIN_DIAMETER_MM, PCB_VIA_MIN_DRILL_MM, Pad,
    PadShape, PadType, PcbBoard, Segment, Via, Zone,
};
use oxide_types::schematic::Point;
use oxide_types::violation::{DrcViolationType, Severity};
use std::collections::HashMap;

const PAD_ELLIPSE_SEGMENTS: usize = 18;
const MARKER_POLYGON_SEGMENTS: usize = 14;
const RATSNEST_STYLE_DASHED: u32 = 1;

#[derive(Clone, Debug)]
pub struct TraceInput {
    pub p0: [f32; 2],
    pub p1: [f32; 2],
    pub width_mm: f32,
    pub net: u32,
    pub layer_id: u8,
    pub layer_name: String,
    pub selected: bool,
}

#[derive(Clone, Debug)]
pub struct ViaInput {
    pub center: [f32; 2],
    pub diameter_mm: f32,
    pub drill_mm: f32,
    pub net: u32,
    pub layers: Vec<String>,
    pub selected: bool,
}

#[derive(Clone, Debug)]
pub struct PadInput {
    pub center: [f32; 2],
    pub size_mm: [f32; 2],
    pub shape: PadShape,
    pub pad_type: PadType,
    pub rotation_deg: f32,
    pub layers: Vec<String>,
    pub net_name: Option<String>,
    pub pad_number: String,
    pub drill_mm: Option<f32>,
    pub selected: bool,
}

#[derive(Clone, Debug)]
pub struct FootprintBodyInput {
    pub center: [f32; 2],
    pub size_mm: [f32; 2],
    pub height_mm: f32,
    pub rotation_deg: f32,
    pub is_bottom: bool,
    pub reference: String,
}

#[derive(Clone, Debug)]
pub struct PcbGraphicInput {
    pub vertices: Vec<[f32; 2]>,
    pub width_mm: f32,
    pub layer_name: String,
    pub filled: bool,
    pub is_closed: bool,
}

#[derive(Clone, Debug)]
pub struct PcbTextInput {
    pub text: String,
    pub position: [f32; 2],
    pub font_size_mm: f32,
    pub rotation_deg: f32,
    pub layer_name: String,
}

#[derive(Clone, Debug)]
pub struct ZonePolygonInput {
    pub vertices: Vec<[f32; 2]>,
    pub rule_area: bool,
    pub net: u32,
    pub priority: u32,
    pub layer_rank: u16,
    pub layer_name: String,
    pub source_order: usize,
}

#[derive(Clone, Debug)]
pub struct RatsnestInput {
    pub p0: [f32; 2],
    pub p1: [f32; 2],
    pub net: u32,
}

#[derive(Clone, Debug)]
pub struct DrcMarkerInput {
    pub center: [f32; 2],
    pub radius_mm: f32,
    pub severity: Severity,
    pub violation_type: Option<DrcViolationType>,
}

#[derive(Clone, Debug, Default)]
pub struct PcbSnapshot {
    pub traces: Vec<TraceInput>,
    pub vias: Vec<ViaInput>,
    pub pads: Vec<PadInput>,
    pub zones: Vec<ZonePolygonInput>,
    pub rule_areas: Vec<ZonePolygonInput>,
    pub graphics: Vec<PcbGraphicInput>,
    pub texts: Vec<PcbTextInput>,
    pub footprint_bodies: Vec<FootprintBodyInput>,
    pub net_names: HashMap<u32, String>,
    pub ratsnest_lines: Vec<RatsnestInput>,
    pub drc_markers: Vec<DrcMarkerInput>,
    pub active_layer: Option<String>,
    pub single_layer_mode: bool,
    /// P2: board outline polygon (world mm) copied from
    /// `PcbBoard.outline`. Framing (`fit_to_board`) prioritises this
    /// over content bounds so fab notes / stray primitives can't drag
    /// the initial view off the physical board.
    pub board_outline: Vec<[f32; 2]>,
    /// v0.16 (Phase 1.3 enabler) — the board's layer definitions, so
    /// consumers like the interactive 3D viewport can build a real
    /// stackup Z-map instead of guessing layer order from trace names.
    pub layers: Vec<oxide_types::pcb::LayerDef>,
}

impl PcbSnapshot {
    pub fn from_board(board: &PcbBoard) -> Self {
        Self::from_board_with_selection(board, &[])
    }

    pub fn from_board_with_selection(
        board: &PcbBoard,
        selected_uuids: &[oxide_types::Uuid],
    ) -> Self {
        let is_selected = |id: oxide_types::Uuid| selected_uuids.contains(&id);
        let layer_ranks = layer_rank_index(board);
        let traces = board
            .segments
            .iter()
            .map(|s| {
                let mut t = trace_from_segment(s, &layer_ranks);
                t.selected = is_selected(s.uuid);
                t
            })
            .collect();
        let vias = board
            .vias
            .iter()
            .map(|v| {
                let mut vi = via_from_board_via(v);
                vi.selected = is_selected(v.uuid);
                vi
            })
            .collect();

        let mut pads = Vec::new();
        let mut graphics = Vec::new();
        let mut texts = Vec::new();
        let mut footprint_bodies = Vec::new();
        let net_names: HashMap<u32, String> = board
            .nets
            .iter()
            .map(|n| (n.number, n.name.clone()))
            .collect();

        // 1. Board-level outline, graphics, and texts
        if board.outline.len() >= 3 {
            graphics.push(PcbGraphicInput {
                vertices: board.outline.iter().map(|p| point_to_xy(*p)).collect(),
                width_mm: 0.15,
                layer_name: "Edge.Cuts".to_string(),
                filled: false,
                is_closed: true,
            });
        }

        for bg in &board.graphics {
            if let Some(gi) = graphic_from_board_graphic(bg) {
                graphics.push(gi);
            }
        }

        for bt in &board.texts {
            texts.push(PcbTextInput {
                text: bt.text.clone(),
                position: point_to_xy(bt.position),
                font_size_mm: if bt.font_size > 0.0 {
                    bt.font_size as f32
                } else {
                    1.2
                },
                rotation_deg: bt.rotation as f32,
                layer_name: bt.layer.clone(),
            });
        }

        // 2. Footprint pads, silkscreen graphics, reference designators, and 3D bodies
        for footprint in &board.footprints {
            let fp_selected = is_selected(footprint.uuid);
            let mut min_x = f32::MAX;
            let mut min_y = f32::MAX;
            let mut max_x = f32::MIN;
            let mut max_y = f32::MIN;
            for pad in &footprint.pads {
                let mut pi = pad_from_footprint(footprint, pad);
                pi.selected = fp_selected || is_selected(pad.uuid);
                min_x = min_x.min(pi.center[0] - pi.size_mm[0] * 0.5);
                min_y = min_y.min(pi.center[1] - pi.size_mm[1] * 0.5);
                max_x = max_x.max(pi.center[0] + pi.size_mm[0] * 0.5);
                max_y = max_y.max(pi.center[1] + pi.size_mm[1] * 0.5);
                pads.push(pi);
            }

            let is_bottom = footprint.layer.to_ascii_lowercase().contains("bottom")
                || footprint.layer.eq_ignore_ascii_case("b.cu");
            let (body_w, body_h) = if !footprint.pads.is_empty() && max_x > min_x && max_y > min_y {
                (
                    ((max_x - min_x) * 0.72).max(1.2),
                    ((max_y - min_y) * 0.72).max(1.2),
                )
            } else {
                (2.4, 2.4)
            };
            footprint_bodies.push(FootprintBodyInput {
                center: [footprint.position.x as f32, footprint.position.y as f32],
                size_mm: [body_w, body_h],
                height_mm: if footprint.pads.len() >= 16 {
                    1.4
                } else {
                    0.85
                },
                rotation_deg: footprint.rotation as f32,
                is_bottom,
                reference: footprint.reference.clone(),
            });

            for fg in &footprint.graphics {
                if let Some(gi) = graphic_from_fp_graphic(footprint, fg) {
                    graphics.push(gi);
                }
            }

            if !footprint.reference.is_empty() {
                texts.push(PcbTextInput {
                    text: footprint.reference.clone(),
                    position: [
                        footprint.position.x as f32,
                        (footprint.position.y - 1.2) as f32,
                    ],
                    font_size_mm: 1.0,
                    rotation_deg: footprint.rotation as f32,
                    layer_name: if footprint.layer.to_ascii_lowercase().contains("bottom")
                        || footprint.layer.eq_ignore_ascii_case("b.cu")
                    {
                        "B.SilkS".to_string()
                    } else {
                        "F.SilkS".to_string()
                    },
                });
            }
        }

        let mut zones = Vec::new();
        let mut rule_areas = Vec::new();

        for (source_order, zone) in board.zones.iter().enumerate() {
            if let Some(zone_polygon) = zone_from_board_zone(zone, source_order, &layer_ranks) {
                if zone_polygon.rule_area {
                    rule_areas.push(zone_polygon);
                } else {
                    zones.push(zone_polygon);
                }
            }
        }

        sort_zone_stack(&mut zones);
        sort_zone_stack(&mut rule_areas);

        Self {
            traces,
            vias,
            pads,
            zones,
            rule_areas,
            graphics,
            layers: board.layers.clone(),
            texts,
            footprint_bodies,
            net_names,
            ratsnest_lines: Vec::new(),
            drc_markers: Vec::new(),
            active_layer: None,
            single_layer_mode: false,
            board_outline: board.outline.iter().map(|p| point_to_xy(*p)).collect(),
        }
    }

    pub fn with_ratsnest_lines(mut self, ratsnest_lines: Vec<RatsnestInput>) -> Self {
        self.ratsnest_lines = ratsnest_lines;
        self
    }

    pub fn with_drc_markers(mut self, drc_markers: Vec<DrcMarkerInput>) -> Self {
        self.drc_markers = drc_markers;
        self
    }

    pub fn with_active_layer(mut self, layer: Option<String>, single_layer_mode: bool) -> Self {
        self.active_layer = layer;
        self.single_layer_mode = single_layer_mode;
        self
    }
}

mod emit;
use emit::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PcbSliceFamily {
    Traces,
    Vias,
    Pads,
    Zones,
    RuleAreas,
    Ratsnest,
    Drc,
    Theme,
    Camera,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PcbAppEvent {
    TraceEdited,
    ViaEdited,
    PadEdited,
    FootprintMoved,
    ZoneRefilled,
    RuleAreaUpdated,
    RatsnestRebuilt,
    DrcResultsUpdated,
    ThemeChanged,
    CameraMoved,
}

const FAMILIES_TRACE_EDITED: &[PcbSliceFamily] =
    &[PcbSliceFamily::Traces, PcbSliceFamily::Ratsnest];
const FAMILIES_VIA_EDITED: &[PcbSliceFamily] = &[PcbSliceFamily::Vias, PcbSliceFamily::Traces];
const FAMILIES_PAD_EDITED: &[PcbSliceFamily] = &[PcbSliceFamily::Pads, PcbSliceFamily::Traces];
const FAMILIES_FOOTPRINT_MOVED: &[PcbSliceFamily] = &[PcbSliceFamily::Pads, PcbSliceFamily::Traces];
const FAMILIES_ZONE_REFILLED: &[PcbSliceFamily] = &[PcbSliceFamily::Zones];
const FAMILIES_RULE_AREA_UPDATED: &[PcbSliceFamily] =
    &[PcbSliceFamily::RuleAreas, PcbSliceFamily::Drc];
const FAMILIES_RATSNEST_REBUILT: &[PcbSliceFamily] = &[PcbSliceFamily::Ratsnest];
const FAMILIES_DRC_RESULTS_UPDATED: &[PcbSliceFamily] = &[PcbSliceFamily::Drc];
const FAMILIES_THEME_CHANGED: &[PcbSliceFamily] = &[PcbSliceFamily::Theme];
const FAMILIES_CAMERA_MOVED: &[PcbSliceFamily] = &[PcbSliceFamily::Camera];

pub fn families_for_event(event: PcbAppEvent) -> &'static [PcbSliceFamily] {
    match event {
        PcbAppEvent::TraceEdited => FAMILIES_TRACE_EDITED,
        PcbAppEvent::ViaEdited => FAMILIES_VIA_EDITED,
        PcbAppEvent::PadEdited => FAMILIES_PAD_EDITED,
        PcbAppEvent::FootprintMoved => FAMILIES_FOOTPRINT_MOVED,
        PcbAppEvent::ZoneRefilled => FAMILIES_ZONE_REFILLED,
        PcbAppEvent::RuleAreaUpdated => FAMILIES_RULE_AREA_UPDATED,
        PcbAppEvent::RatsnestRebuilt => FAMILIES_RATSNEST_REBUILT,
        PcbAppEvent::DrcResultsUpdated => FAMILIES_DRC_RESULTS_UPDATED,
        PcbAppEvent::ThemeChanged => FAMILIES_THEME_CHANGED,
        PcbAppEvent::CameraMoved => FAMILIES_CAMERA_MOVED,
    }
}

pub fn dirty_flags_for_families(families: &[PcbSliceFamily]) -> DirtyFlags {
    let mut dirty = DirtyFlags::empty();

    for family in families {
        dirty |= match family {
            PcbSliceFamily::Traces => DirtyFlags::LINES,
            PcbSliceFamily::Vias => DirtyFlags::CIRCLES,
            PcbSliceFamily::Pads | PcbSliceFamily::Zones | PcbSliceFamily::RuleAreas => {
                DirtyFlags::POLYGONS
            }
            PcbSliceFamily::Ratsnest | PcbSliceFamily::Drc => DirtyFlags::OVERLAY,
            PcbSliceFamily::Theme => DirtyFlags::THEME,
            PcbSliceFamily::Camera => DirtyFlags::empty(),
        };
    }

    dirty
}

pub fn dirty_flags_for_event(event: PcbAppEvent) -> DirtyFlags {
    dirty_flags_for_families(families_for_event(event))
}

pub fn dirty_flags_for_events(events: &[PcbAppEvent]) -> DirtyFlags {
    let mut dirty = DirtyFlags::empty();

    for event in events {
        dirty |= dirty_flags_for_event(*event);
    }

    dirty
}

pub struct PcbRenderer;

impl ViewRenderer for PcbRenderer {
    type Snapshot = PcbSnapshot;

    fn build_scene(
        snapshot: &Self::Snapshot,
        theme: &ResolvedTheme,
        dirty: DirtyFlags,
        scene: &mut Scene,
    ) {
        if dirty.contains(DirtyFlags::LINES) {
            emit_traces(snapshot, theme, scene);
        }

        if dirty.contains(DirtyFlags::CIRCLES) {
            emit_vias(snapshot, theme, scene);
        }

        if dirty.contains(DirtyFlags::POLYGONS) {
            emit_static_polygons(snapshot, theme, scene);
        }

        if dirty.contains(DirtyFlags::TEXT) {
            emit_texts(snapshot, theme, scene);
        }

        if dirty.contains(DirtyFlags::OVERLAY) {
            emit_overlays(snapshot, theme, scene);
        }

        scene.dirty |= dirty;
    }
}

#[cfg(test)]
mod tests {
    use super::{
        DrcMarkerInput, PcbAppEvent, PcbRenderer, PcbSliceFamily, PcbSnapshot, RatsnestInput,
        ZonePolygonInput, dirty_flags_for_event, dirty_flags_for_events, dirty_flags_for_families,
        sort_zone_stack,
    };
    use crate::schematic::ViewRenderer;
    use crate::theme::ResolvedTheme;
    use oxide_gfx::scene::{DirtyFlags, Scene};
    use oxide_types::pcb::PcbBoard;
    use oxide_types::violation::{DrcViolationType, Severity};

    fn sample_board() -> PcbBoard {
        serde_json::from_str(
            r#"
            {
              "uuid": "8d15b2f9-8f86-41d7-9ec4-0f54a4f3a651",
              "version": 1,
              "generator": "test",
              "thickness": 1.6,
              "outline": [],
                            "layers": [
                                { "id": 0, "name": "F.Cu", "layer_type": "signal" },
                                { "id": 31, "name": "B.Cu", "layer_type": "signal" }
                            ],
              "setup": null,
              "nets": [
                { "number": 1, "name": "VCC" },
                { "number": 2, "name": "GND" }
              ],
              "footprints": [
                {
                  "uuid": "8e98ba95-1d0f-4d9f-84e0-27ddf90e10b5",
                  "reference": "U1",
                  "value": "MCU",
                  "footprint_id": "QFN-16",
                  "position": { "x": 10.0, "y": 20.0 },
                  "rotation": 90.0,
                  "layer": "F.Cu",
                  "locked": false,
                  "pads": [
                    {
                      "uuid": "47ceef20-d496-4e62-b8d8-7c34195c6818",
                      "number": "1",
                      "pad_type": "smd",
                      "shape": "rect",
                      "position": { "x": 2.0, "y": 0.0 },
                      "size": { "x": 1.5, "y": 0.8 },
                      "drill": null,
                      "layers": ["F.Cu"],
                      "net": { "number": 1, "name": "VCC" },
                      "roundrect_ratio": 0.0
                    }
                  ],
                  "graphics": [],
                  "properties": []
                }
              ],
              "segments": [
                {
                  "uuid": "f5ea9948-4c2f-4501-b647-4047f6eefca9",
                  "start": { "x": 0.0, "y": 0.0 },
                  "end": { "x": 5.0, "y": 0.0 },
                  "width": 0.25,
                  "layer": "F.Cu",
                  "net": 1
                }
              ],
              "vias": [
                {
                  "uuid": "7f2eb13d-a3d6-47e6-84f7-3b27240a95f3",
                  "position": { "x": 2.5, "y": 1.0 },
                  "diameter": 0.8,
                  "drill": 0.4,
                  "layers": ["F.Cu", "B.Cu"],
                  "net": 2
                }
              ],
                            "zones": [
                                {
                                    "uuid": "d26f3069-2d89-4f44-ab9a-24a583fde0d7",
                                    "net": 1,
                                    "net_name": "VCC",
                                    "layer": "F.Cu",
                                    "outline": [
                                        { "x": 0.0, "y": 0.0 },
                                        { "x": 4.0, "y": 0.0 },
                                        { "x": 4.0, "y": 2.0 },
                                        { "x": 0.0, "y": 2.0 }
                                    ],
                                    "priority": 7,
                                    "fill_type": "solid"
                                },
                                {
                                    "uuid": "4cec6cfd-a5d8-450d-bf31-c8f2fd8f5b39",
                                    "net": 2,
                                    "net_name": "GND",
                                    "layer": "F.Cu",
                                    "outline": [
                                        { "x": 0.5, "y": 0.5 },
                                        { "x": 2.0, "y": 0.5 },
                                        { "x": 2.0, "y": 1.5 },
                                        { "x": 0.5, "y": 1.5 }
                                    ],
                                    "priority": 2,
                                    "fill_type": "solid"
                                },
                                {
                                    "uuid": "9d40ec94-a20d-4a89-9a6c-a3124ccf4c40",
                                    "net": 0,
                                    "net_name": "",
                                    "layer": "Cmts.User",
                                    "outline": [
                                        { "x": 6.0, "y": 1.0 },
                                        { "x": 9.0, "y": 1.0 },
                                        { "x": 9.0, "y": 3.0 },
                                        { "x": 6.0, "y": 3.0 }
                                    ],
                                    "priority": 2,
                                    "fill_type": "rule_area"
                                }
                            ],
              "graphics": [],
              "texts": []
            }
            "#,
        )
        .expect("valid sample pcb board")
    }

    #[test]
    fn pcb_snapshot_collects_trace_via_pad_and_zone_inputs() {
        let board = sample_board();
        let snapshot = PcbSnapshot::from_board(&board);

        assert_eq!(snapshot.traces.len(), 1);
        assert_eq!(snapshot.vias.len(), 1);
        assert_eq!(snapshot.pads.len(), 1);
        assert_eq!(snapshot.zones.len(), 2);
        assert_eq!(snapshot.rule_areas.len(), 1);

        assert_eq!(snapshot.traces[0].width_mm, 0.25);
        assert_eq!(snapshot.vias[0].diameter_mm, 0.8);
        assert_eq!(snapshot.pads[0].center[0], 10.0);
        // KiCad PCB coords are Y-down with positive rotation CCW: (2, 0) rotated +90° -> (0, -2).
        assert_eq!(snapshot.pads[0].center[1], 18.0);
        assert_eq!(snapshot.zones[0].vertices.len(), 4);
        assert_eq!(snapshot.rule_areas[0].vertices.len(), 4);
        assert_eq!(snapshot.zones[0].priority, 2);
        assert_eq!(snapshot.zones[1].priority, 7);
        assert!(snapshot.rule_areas[0].rule_area);
    }

    #[test]
    fn pcb_renderer_updates_each_family_with_matching_dirty_flag() {
        let board = sample_board();
        let snapshot = PcbSnapshot::from_board(&board);
        let theme = ResolvedTheme::builtin_default();
        let mut scene = Scene::default();

        PcbRenderer::build_scene(&snapshot, &theme, DirtyFlags::LINES, &mut scene);
        assert_eq!(scene.lines.len(), 1);
        assert_eq!(scene.circles.len(), 0);
        assert_eq!(scene.polygons.len(), 0);

        PcbRenderer::build_scene(&snapshot, &theme, DirtyFlags::CIRCLES, &mut scene);
        assert_eq!(scene.lines.len(), 1);
        assert_eq!(scene.circles.len(), 2);
        assert_eq!(scene.polygons.len(), 0);

        PcbRenderer::build_scene(&snapshot, &theme, DirtyFlags::POLYGONS, &mut scene);
        assert_eq!(scene.lines.len(), 1);
        assert_eq!(scene.circles.len(), 2);
        assert_eq!(scene.polygons.len(), 4);
        assert_eq!(scene.lines[0].style, 0);
    }

    #[test]
    fn pcb_overlay_slice_emits_ratsnest_and_drc_primitives() {
        let board = sample_board();
        let snapshot = PcbSnapshot::from_board(&board)
            .with_ratsnest_lines(vec![RatsnestInput {
                p0: [0.0, 0.0],
                p1: [3.0, 2.0],
                net: 1,
            }])
            .with_drc_markers(vec![DrcMarkerInput {
                center: [2.0, 2.0],
                radius_mm: 0.35,
                severity: Severity::Error,
                violation_type: None,
            }]);

        let theme = ResolvedTheme::builtin_default();
        let mut scene = Scene::default();

        PcbRenderer::build_scene(&snapshot, &theme, DirtyFlags::OVERLAY, &mut scene);

        assert_eq!(scene.overlay_lines.len(), 2);
        assert_eq!(scene.overlay_circles.len(), 1);
        assert_eq!(scene.overlay_polygons.len(), 1);
        assert_eq!(scene.overlay_lines[0].style & 1, 1);
    }

    #[test]
    fn pcb_drc_violation_type_expands_overlay_line_patterns() {
        let board = sample_board();
        let snapshot = PcbSnapshot::from_board(&board).with_drc_markers(vec![
            DrcMarkerInput {
                center: [2.0, 2.0],
                radius_mm: 0.35,
                severity: Severity::Error,
                violation_type: Some(DrcViolationType::ShortCircuit),
            },
            DrcMarkerInput {
                center: [3.5, 2.0],
                radius_mm: 0.3,
                severity: Severity::Warning,
                violation_type: Some(DrcViolationType::MinTrackWidth),
            },
        ]);

        let theme = ResolvedTheme::builtin_default();
        let mut scene = Scene::default();
        PcbRenderer::build_scene(&snapshot, &theme, DirtyFlags::OVERLAY, &mut scene);

        assert_eq!(scene.overlay_polygons.len(), 2);
        assert_eq!(scene.overlay_circles.len(), 2);
        assert_eq!(scene.overlay_lines.len(), 3);
    }

    #[test]
    fn pcb_zone_sort_prefers_priority_then_connected_net_for_layer_top() {
        let mut zones = vec![
            ZonePolygonInput {
                vertices: vec![[0.0, 0.0], [1.0, 0.0], [1.0, 1.0]],
                rule_area: false,
                net: 3,
                priority: 2,
                layer_rank: 0,
                layer_name: "f.cu".to_string(),
                source_order: 2,
            },
            ZonePolygonInput {
                vertices: vec![[2.0, 0.0], [3.0, 0.0], [3.0, 1.0]],
                rule_area: false,
                net: 0,
                priority: 2,
                layer_rank: 0,
                layer_name: "f.cu".to_string(),
                source_order: 1,
            },
            ZonePolygonInput {
                vertices: vec![[4.0, 0.0], [5.0, 0.0], [5.0, 1.0]],
                rule_area: false,
                net: 5,
                priority: 1,
                layer_rank: 0,
                layer_name: "f.cu".to_string(),
                source_order: 0,
            },
        ];

        sort_zone_stack(&mut zones);

        let ordered: Vec<(u32, u32)> = zones.iter().map(|zone| (zone.priority, zone.net)).collect();
        assert_eq!(ordered, vec![(1, 5), (2, 0), (2, 3)]);
    }

    #[test]
    fn pcb_slice_dirty_mapping_resolves_expected_flags() {
        let dirty = dirty_flags_for_families(&[
            PcbSliceFamily::Traces,
            PcbSliceFamily::Zones,
            PcbSliceFamily::Ratsnest,
            PcbSliceFamily::Theme,
        ]);

        assert!(dirty.contains(DirtyFlags::LINES));
        assert!(dirty.contains(DirtyFlags::POLYGONS));
        assert!(dirty.contains(DirtyFlags::OVERLAY));
        assert!(dirty.contains(DirtyFlags::THEME));
        assert!(!dirty.contains(DirtyFlags::CIRCLES));
    }

    #[test]
    fn pcb_event_mapping_routes_to_expected_dirty_flags() {
        let trace_dirty = dirty_flags_for_event(PcbAppEvent::TraceEdited);
        assert!(trace_dirty.contains(DirtyFlags::LINES));
        assert!(trace_dirty.contains(DirtyFlags::OVERLAY));

        let zone_dirty = dirty_flags_for_event(PcbAppEvent::ZoneRefilled);
        assert!(zone_dirty.contains(DirtyFlags::POLYGONS));
        assert!(!zone_dirty.contains(DirtyFlags::LINES));

        let camera_dirty = dirty_flags_for_event(PcbAppEvent::CameraMoved);
        assert_eq!(camera_dirty, DirtyFlags::empty());

        let combined = dirty_flags_for_events(&[
            PcbAppEvent::ViaEdited,
            PcbAppEvent::DrcResultsUpdated,
            PcbAppEvent::ThemeChanged,
        ]);

        assert!(combined.contains(DirtyFlags::LINES));
        assert!(combined.contains(DirtyFlags::CIRCLES));
        assert!(combined.contains(DirtyFlags::OVERLAY));
        assert!(combined.contains(DirtyFlags::THEME));
    }
}
