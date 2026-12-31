//! Board stackup extrusion → triangle mesh (PLAN Phase 1).
//!
//! Turns a `PcbBoard` into a [`MeshData`] that
//! `oxide_gfx::pipeline::mesh::MeshPipeline` draws: the FR4 substrate slab
//! (ear-clip-extruded board outline), copper pads and tracks per signal
//! layer, and via barrels. This is the cleanroom Rust path to KiCad's
//! `pcb render` 3D surface — no OCCT tax, sculta-class footprint.
//!
//! CLEAN ROOM DECLARATION
//! This module was written without reference to GPL-licensed software.
//! Sources: IPC-2612-1 layer semantics, wgpu/WGSL public docs, the
//! ear-clip triangulator contract in `oxide_sketch::ear_clip`.
//!
//! ## Z layout (v1)
//!
//! Signal layers are distributed evenly through the board thickness
//! (top signal layer just under the top surface, bottom just over the
//! bottom surface). Copper is extruded `copper_thickness_mm` around each
//! layer's Z. Thru-hole pads span the full copper Z range. Silk and
//! soldermask are not meshed yet (tracked in PLAN Phase 1.3).
//!
//! ## Winding
//!
//! Outward normals + CCW-as-seen-from-outside winding, so `FrontFace::Ccw`
//! and the two-sided Lambert light in `mesh.wgsl` agree.

use oxide_gfx::pipeline::mesh::MeshData;
use oxide_types::bodies::BodyShape;
use oxide_types::pcb::{PadType, PcbBoard};
use std::collections::{HashMap, HashSet};

mod primitives;
pub use primitives::{
    push_beveled_box, push_body_cylinder, push_body_dome, push_rotated_box, push_slab,
};
use primitives::{push_box, push_cylinder, push_rounded_pad, push_track_capsule};

#[cfg(test)]
mod tests;

const DEFAULT_FR4_HEX: u32 = 0x1B4332;
const DEFAULT_COPPER_HEX: u32 = 0xC87D3B;
const DEFAULT_PAD_HEX: u32 = 0xE5C158;
const COLLISION_TINT_HEX: u32 = 0xE64738;

const fn rgba_from_hex(rgb: u32) -> [f32; 4] {
    [
        ((rgb >> 16) & 0xFF) as f32 / 255.0,
        ((rgb >> 8) & 0xFF) as f32 / 255.0,
        (rgb & 0xFF) as f32 / 255.0,
        1.0,
    ]
}

/// Render options for [`build_board_mesh`].
#[derive(Clone, Debug)]
pub struct BoardMeshOptions {
    /// Substrate (FR4) colour, RGBA.
    pub substrate_color: [f32; 4],
    /// Copper colour for signal-layer geometry, RGBA.
    pub copper_color: [f32; 4],
    /// Copper extrusion thickness per layer, mm (0.035 ≈ 1 oz).
    pub copper_thickness_mm: f64,
    /// Mesh via barrels as cylinders.
    pub include_vias: bool,
    /// Via barrel radial segments (8 = cheap, 16 = smooth).
    pub via_segments: u32,
    /// Floor plane beneath the board (H2H-PLAN B2 — KiCad `--floor`
    /// parity). A large darkened slab just below the substrate; KiCad's
    /// `--floor` also enables shadows and post-processing — Oxide ships
    /// the floor geometry now, shadows land with the light rig (B2).
    pub floor: bool,
    /// Footprint bodies (component packages) — H2H-PLAN B1/B3 3D
    /// bodies. Footprints carrying a library `Body3D` extrude it with
    /// its own shape (Extrude/Cylinder/Dome) and face colours; the
    /// rest fall back to the pad-derived box exactly like
    /// `PcbSnapshot::from_board_with_selection` (pad-bbox × 0.72, min
    /// 1.2 mm; height by pad count), so the 3D viewport and `oxide-cli
    /// render` show the same packages the CPU 3D path drew.
    pub include_bodies: bool,
    /// Footprint references in 3D MID DRC collision (Altium
    /// `3DMID_DRC1..3_AD26`, H2H-PLAN B3) — their bodies tint
    /// `COLLISION_COLOR` in the mesh instead of their library colour.
    /// Empty = no collisions (all bodies keep library/neutral colour).
    pub colliding: HashSet<String>,
    /// Optional project directory used to resolve relative / `${KIPRJMOD}`
    /// 3D model paths (`sculta_cad::step_import` / `sculta_core::import`).
    pub project_dir: Option<std::path::PathBuf>,
}

impl Default for BoardMeshOptions {
    fn default() -> Self {
        Self {
            // FR4 substrate: the dark olive-green of a bare board.
            substrate_color: rgba_from_hex(DEFAULT_FR4_HEX),
            // Copper: warm metallic orange, lit by the mesh shader.
            copper_color: rgba_from_hex(DEFAULT_COPPER_HEX),
            copper_thickness_mm: 0.035,
            include_vias: true,
            via_segments: 48,
            floor: false,
            include_bodies: true,
            colliding: HashSet::new(),
            project_dir: None,
        }
    }
}

/// surface** (`±thickness/2`) — real-stackup semantics, so top/bottom
/// copper is visible in 3D renders instead of buried inside the slab.
/// Inner layers distribute evenly between them; a single-layer board
/// puts its copper on the top surface.
/// Map every signal/jumper layer name to its Z (mm) within the board
/// thickness, top-down. **Outermost signal layers sit ON the board
/// Resolve a signal/copper layer name to its Z (mm) coordinate, accepting
/// exact names, case-insensitive matches, and KiCad/Altium top/bottom aliases
/// (`"F.Cu"` ↔ `"Top Layer"`, `"B.Cu"` ↔ `"Bottom Layer"`).
pub fn resolve_layer_z(
    z_map: &HashMap<String, f64>,
    layer_name: &str,
    thickness: f64,
) -> Option<f64> {
    if let Some(&z) = z_map.get(layer_name) {
        return Some(z);
    }
    let norm = layer_name.trim().to_ascii_lowercase();
    if let Some((_, &z)) = z_map.iter().find(|(k, _)| k.trim().to_ascii_lowercase() == norm) {
        return Some(z);
    }
    let half_t = thickness.max(0.01) * 0.5;
    let is_top = matches!(
        norm.as_str(),
        "f.cu" | "top" | "top layer" | "toplayer" | "l1" | "layer 1"
    );
    let is_bot = matches!(
        norm.as_str(),
        "b.cu" | "bottom" | "bottom layer" | "bottomlayer"
    );
    if is_top {
        return Some(half_t);
    }
    if is_bot {
        return Some(-half_t);
    }
    // Check explicit top/bottom substrings for copper aliases while ignoring
    // solder mask / silkscreen / paste overlays.
    if norm.contains("overlay") || norm.contains("silk") || norm.contains("paste") || norm.contains("solder") || norm.contains("mask") {
        return None;
    }
    if norm.starts_with("mid") || norm.starts_with("in") {
        return Some(0.0);
    }
    None
}

fn layer_z_map(board: &PcbBoard) -> HashMap<String, f64> {
    let signal: Vec<&oxide_types::pcb::LayerDef> = board
        .layers
        .iter()
        .filter(|l| {
            let lt = l.layer_type.trim().to_ascii_lowercase();
            let nm = l.name.trim().to_ascii_lowercase();
            lt == "signal"
                || lt == "jumper"
                || lt == "copper"
                || lt == "power"
                || lt == "mixed"
                || nm == "top layer"
                || nm == "bottom layer"
                || nm == "f.cu"
                || nm == "b.cu"
        })
        .collect();
    let t = if board.thickness > 0.0 {
        board.thickness
    } else {
        1.6
    };
    let mut map = HashMap::new();
    let n = signal.len().max(1);
    let span = (n - 1).max(1) as f64;
    for (i, layer) in signal.iter().enumerate() {
        let z = t / 2.0 - t * (i as f64) / span;
        map.insert(layer.name.clone(), z);
    }
    map
}

/// Board-space bounding box over every placed entity (footprint origin +
/// pad world positions, segments, vias). Used for the substrate fallback
/// and camera framing.
pub fn board_bounds(board: &PcbBoard) -> Option<(f64, f64, f64, f64)> {
    let mut min_x = f64::MAX;
    let mut min_y = f64::MAX;
    let mut max_x = f64::MIN;
    let mut max_y = f64::MIN;
    let mut hit = false;
    let mut extend = |x: f64, y: f64| {
        min_x = min_x.min(x);
        min_y = min_y.min(y);
        max_x = max_x.max(x);
        max_y = max_y.max(y);
        hit = true;
    };
    for p in &board.outline {
        extend(p.x, p.y);
    }
    for fp in &board.footprints {
        let a = (-fp.rotation).to_radians();
        let (cos_a, sin_a) = (a.cos(), a.sin());
        for pad in &fp.pads {
            let wx = fp.position.x + pad.position.x * cos_a - pad.position.y * sin_a;
            let wy = fp.position.y + pad.position.x * sin_a + pad.position.y * cos_a;
            extend(wx, wy);
        }
    }
    for s in &board.segments {
        let dx = s.end.x - s.start.x;
        let dy = s.end.y - s.start.y;
        if dx * dx + dy * dy < 1e-8 {
            continue;
        }
        extend(s.start.x, s.start.y);
        extend(s.end.x, s.end.y);
    }
    for via in &board.vias {
        extend(via.position.x, via.position.y);
    }
    hit.then_some((min_x, min_y, max_x, max_y))
}

/// Real pad-derived 3D clearance AABB `(id, reference, min_xyz, max_xyz)` for DRC,
/// skipping carrier/socket footprints enclosing >= 2 other footprints.
pub fn drc_body_bounds_for_board(board: &PcbBoard) -> Vec<(String, String, [f64; 3], [f64; 3])> {
    let half_t = (if board.thickness > 0.0 {
        board.thickness
    } else {
        1.6
    }) * 0.5;
    board
        .footprints
        .iter()
        .enumerate()
        .filter_map(|(idx, fp)| {
            if fp.pads.is_empty() {
                return None;
            }
            let a = fp.rotation.to_radians();
            let (cos_a, sin_a) = (a.cos(), a.sin());
            let (mut mn_x, mut mx_x) = (f64::INFINITY, f64::NEG_INFINITY);
            let (mut mn_y, mut mx_y) = (f64::INFINITY, f64::NEG_INFINITY);
            for p in &fp.pads {
                let wx = fp.position.x + p.position.x * cos_a - p.position.y * sin_a;
                let wy = fp.position.y + p.position.x * sin_a + p.position.y * cos_a;
                let hx = p.size.x.max(0.1) * 0.5;
                let hy = p.size.y.max(0.1) * 0.5;
                mn_x = mn_x.min(wx - hx);
                mx_x = mx_x.max(wx + hx);
                mn_y = mn_y.min(wy - hy);
                mx_y = mx_y.max(wy + hy);
            }
            let enclosed = board
                .footprints
                .iter()
                .filter(|other| {
                    other.uuid != fp.uuid
                        && other.position.x > mn_x
                        && other.position.x < mx_x
                        && other.position.y > mn_y
                        && other.position.y < mx_y
                })
                .count();
            if enclosed >= 2 {
                return None;
            }
            let cx = (mn_x + mx_x) * 0.5;
            let cy = (mn_y + mx_y) * 0.5;
            let span_x = (mx_x - mn_x).max(0.1);
            let span_y = (mx_y - mn_y).max(0.1);
            // Skip extreme 1-row pin-header spans from synthetic collision boxes.
            if span_x / span_y > 6.0 || span_y / span_x > 6.0 {
                return None;
            }
            let hw = (span_x * 0.36).max(0.25);
            let hh = (span_y * 0.36).max(0.25);
            let is_bot = fp.layer.to_ascii_lowercase().contains("bottom")
                || fp.layer.eq_ignore_ascii_case("b.cu");
            let (z0, z1) = if is_bot {
                (-half_t - 1.0, -half_t - 0.035)
            } else {
                (half_t + 0.035, half_t + 1.0)
            };
            Some((
                format!("fp_{idx}"),
                fp.reference.clone(),
                [cx - hw, cy - hh, z0],
                [cx + hw, cy + hh, z1],
            ))
        })
        .collect()
}

/// Build the board's triangle mesh. Returns an empty `MeshData` for a
/// board with no outline and no placed geometry.
pub fn build_board_mesh(board: &PcbBoard, options: &BoardMeshOptions) -> MeshData {
    let mut mesh = MeshData::default();
    let z_map = layer_z_map(board);
    let t = if board.thickness > 0.0 {
        board.thickness
    } else {
        1.6
    };
    let ct = options.copper_thickness_mm.max(0.001) / 2.0;

    // 1. Substrate slab: the board outline when present and non-degenerate,
    //    else the bounding box of every placed entity (never empty geometry
    //    gets a slab — an empty board renders as empty).
    let outline_area = if board.outline.len() >= 3 {
        let mut sum = 0.0f64;
        for i in 0..board.outline.len() {
            let a = board.outline[i];
            let b = board.outline[(i + 1) % board.outline.len()];
            sum += a.x * b.y - b.x * a.y;
        }
        (sum * 0.5).abs()
    } else {
        0.0
    };
    let outline_bbox: Option<[f64; 4]> = if outline_area > 1.0 {
        let mut x0 = f64::INFINITY;
        let mut y0 = f64::INFINITY;
        let mut x1 = f64::NEG_INFINITY;
        let mut y1 = f64::NEG_INFINITY;
        for p in &board.outline {
            x0 = x0.min(p.x);
            y0 = y0.min(p.y);
            x1 = x1.max(p.x);
            y1 = y1.max(p.y);
        }
        Some([x0, y0, x1, y1])
    } else {
        None
    };
    let outline: Option<Vec<[f32; 2]>> = if outline_area > 1.0 {
        Some(
            board
                .outline
                .iter()
                .map(|p| [p.x as f32, p.y as f32])
                .collect(),
        )
    } else {
        board_bounds(board).map(|(x0, y0, x1, y1)| {
            let pad = 0.5;
            vec![
                [(x0 - pad) as f32, (y0 - pad) as f32],
                [(x1 + pad) as f32, (y0 - pad) as f32],
                [(x1 + pad) as f32, (y1 + pad) as f32],
                [(x0 - pad) as f32, (y1 + pad) as f32],
            ]
        })
    };
    if let Some(contour) = outline {
        // Collect real circular drill holes from THT/NPTH pads so the FR4 slab
        // is genuinely perforated via `pcb_geom::ocs_ops::triangulate_polygon_with_holes`
        // (`ocs_geom::geom2d::triangulate_rings`).
        let mut rings: Vec<pcb_geom::ocs_ops::RingMm> = Vec::new();
        rings.push(contour.iter().map(|&[x, y]| [x as f64, y as f64]).collect());
        let hole_segs = (options.via_segments.max(16) as usize).min(128);
        for fp in &board.footprints {
            let a = (-fp.rotation).to_radians();
            let (cos_a, sin_a) = (a.cos(), a.sin());
            for pad in &fp.pads {
                if let Some(drill) = &pad.drill
                    && drill.diameter > 0.05
                {
                    let r = drill.diameter * 0.5;
                    let wx = fp.position.x + pad.position.x * cos_a - pad.position.y * sin_a;
                    let wy = fp.position.y + pad.position.x * sin_a + pad.position.y * cos_a;
                    let hole_ring: pcb_geom::ocs_ops::RingMm = (0..hole_segs)
                        .map(|i| {
                            let ang = -std::f64::consts::TAU * (i as f64) / (hole_segs as f64);
                            let pt = [wx + r * ang.cos(), wy + r * ang.sin()];
                            if let Some([x0, y0, x1, y1]) = outline_bbox {
                                [pt[0].clamp(x0, x1), pt[1].clamp(y0, y1)]
                            } else {
                                pt
                            }
                        })
                        .collect();
                    rings.push(hole_ring);
                }
            }
        }
        // Collect free via drills too (capped to keep ear-clipping snappy on
        // very dense boards; larger holes always win).
        if options.include_vias && rings.len() < 129 {
            for via in &board.vias {
                if rings.len() >= 129 {
                    break;
                }
                if via.drill > 0.05 {
                    let r = via.drill * 0.5;
                    let hole_ring: pcb_geom::ocs_ops::RingMm = (0..hole_segs)
                        .map(|i| {
                            let ang = -std::f64::consts::TAU * (i as f64) / (hole_segs as f64);
                            [via.position.x + r * ang.cos(), via.position.y + r * ang.sin()]
                        })
                        .collect();
                    rings.push(hole_ring);
                }
            }
        }
        if rings.len() > 1 {
            push_slab_with_holes(
                &mut mesh,
                &rings,
                -t / 2.0,
                t / 2.0,
                options.substrate_color,
                options.substrate_color,
            );
        } else {
            push_slab(
                &mut mesh,
                &contour,
                -t / 2.0,
                t / 2.0,
                options.substrate_color,
                options.substrate_color,
            );
        }
    }

    // 1b. Floor plane (H2H-PLAN B2 — `--floor` parity with KiCad
    //     `pcb render`): a large darkened slab below the substrate.
    //     KiCad's --floor also enables shadows and post-processing;
    //     Oxide ships the floor geometry now, shadows land with the
    //     light rig (B2).
    if options.floor
        && let Some((x0, y0, x1, y1)) = board_bounds(board)
    {
        let extent = (((x1 - x0).max(y1 - y0)) as f32).max(1.0);
        let cx = ((x0 + x1) / 2.0) as f32;
        let cy = ((y0 + y1) / 2.0) as f32;
        let half = extent * 1.5;
        let z_top = -t / 2.0 - (extent as f64).max(1.0) * 0.05;
        let s = options.substrate_color;
        let floor_color = [s[0] * 0.5, s[1] * 0.5, s[2] * 0.5, 1.0];
        let contour = [
            [cx - half, cy - half],
            [cx + half, cy - half],
            [cx + half, cy + half],
            [cx - half, cy + half],
        ];
        push_slab(
            &mut mesh,
            &contour,
            z_top - 0.05,
            z_top,
            floor_color,
            floor_color,
        );
    }

    // 2. Copper pads per layer.
    for fp in &board.footprints {
        let a = (-fp.rotation).to_radians();
        let (cos_a, sin_a) = (a.cos(), a.sin());
        for pad in &fp.pads {
            let wx = fp.position.x + pad.position.x * cos_a - pad.position.y * sin_a;
            let wy = fp.position.y + pad.position.x * sin_a + pad.position.y * cos_a;
            let hx = pad.size.x.max(0.0) / 2.0;
            let hy = pad.size.y.max(0.0) / 2.0;
            if hx <= 0.0 || hy <= 0.0 {
                continue;
            }
            match pad.pad_type {
                PadType::Smd => {
                    // SMD copper sits on its declared layer(s).
                    let layers: Vec<&str> = if pad.layers.is_empty() {
                        vec![&fp.layer]
                    } else {
                        pad.layers.iter().map(|s| s.as_str()).collect()
                    };
                    for lname in layers {
                        if let Some(z) = resolve_layer_z(&z_map, lname, t) {
                            let corner_r = match pad.shape {
                                oxide_types::pcb::PadShape::Circle => hx.min(hy),
                                oxide_types::pcb::PadShape::Oval => hx.min(hy),
                                oxide_types::pcb::PadShape::RoundRect => (hx.min(hy) * 0.25).min(0.25),
                                _ => 0.0,
                            };
                            push_rounded_pad(
                                &mut mesh,
                                [wx, wy],
                                (z - ct, z + ct),
                                [hx, hy],
                                corner_r,
                                a,
                                (options.via_segments / 4).clamp(6, 32) as usize,
                                options.copper_color,
                            );
                        }
                    }
                }
                // Thru-hole / connect / NPTH: when a drill diameter is present,
                // emit a true perforated annular ring (copper face minus drill
                // hole via `ocs_geom::geom2d::triangulate_rings`) so mounting
                // holes and THT pads are visibly drilled through the PCB.
                _ => {
                    let zs: Vec<f64> = z_map.values().copied().collect();
                    let (z0, z1) = if zs.is_empty() {
                        (-t / 2.0 + ct, t / 2.0 - ct)
                    } else {
                        let lo = zs.iter().copied().fold(f64::MAX, f64::min);
                        let hi = zs.iter().copied().fold(f64::MIN, f64::max);
                        (lo - ct, hi + ct)
                    };
                    if let Some(drill) = &pad.drill
                        && drill.diameter > 0.05
                    {
                        let dr = drill.diameter * 0.5;
                        let segs = (options.via_segments.max(16) as usize).min(128);
                        let clamp_pt = |pt: [f64; 2]| -> [f64; 2] {
                            if let Some([x0, y0, x1, y1]) = outline_bbox {
                                [pt[0].clamp(x0, x1), pt[1].clamp(y0, y1)]
                            } else {
                                pt
                            }
                        };
                        let hole_ring: pcb_geom::ocs_ops::RingMm = (0..segs)
                            .map(|i| {
                                let ang = -std::f64::consts::TAU * (i as f64) / (segs as f64);
                                clamp_pt([wx + dr * ang.cos(), wy + dr * ang.sin()])
                            })
                            .collect();
                        let outer_r = hx.max(hy).max(dr + 0.05);
                        let outer_ring: pcb_geom::ocs_ops::RingMm = (0..segs)
                            .map(|i| {
                                let ang = std::f64::consts::TAU * (i as f64) / (segs as f64);
                                clamp_pt([wx + outer_r * ang.cos(), wy + outer_r * ang.sin()])
                            })
                            .collect();
                        let pad_color = rgba_from_hex(DEFAULT_PAD_HEX);
                        let rings = vec![outer_ring, hole_ring];
                        push_slab_with_holes(&mut mesh, &rings, z0, z1, pad_color, pad_color);
                    } else {
                        push_box(
                            &mut mesh,
                            [wx, wy],
                            (z0, z1),
                            [hx, hy],
                            rgba_from_hex(DEFAULT_PAD_HEX),
                        );
                    }
                }
            }
        }
    }

    // 3. Track ribbons on their layer (capsule endcaps eliminate bend notches).
    let cap_segs = (options.via_segments / 2).clamp(12, 64);
    for seg in &board.segments {
        let dx = seg.end.x - seg.start.x;
        let dy = seg.end.y - seg.start.y;
        // Skip degenerate zero-length tracks (e.g. unparsed (0,0)->(0,0) stubs)
        // so they never emit stray copper dots at the origin.
        if dx * dx + dy * dy < 1e-8 {
            continue;
        }
        let w = if seg.width > 0.0 { seg.width } else { 0.25 };
        if let Some(z) = resolve_layer_z(&z_map, &seg.layer, t) {
            push_track_capsule(
                &mut mesh,
                (seg.start.x, seg.start.y),
                (seg.end.x, seg.end.y),
                w,
                z - ct,
                z + ct,
                cap_segs,
                options.copper_color,
            );
        } else if z_map.is_empty() {
            // No layer info at all: centre copper in the slab.
            push_track_capsule(
                &mut mesh,
                (seg.start.x, seg.start.y),
                (seg.end.x, seg.end.y),
                w,
                -ct,
                ct,
                cap_segs,
                options.copper_color,
            );
        }
    }

    // 4. Via barrels.
    if options.include_vias {
        for via in &board.vias {
            let r = if via.diameter > 0.0 {
                via.diameter / 2.0
            } else {
                0.3
            };
            let zs: Vec<f64> = via
                .layers
                .iter()
                .filter_map(|l| z_map.get(l).copied())
                .collect();
            let (z0, z1) = if zs.is_empty() {
                (-t / 2.0 + ct, t / 2.0 - ct)
            } else {
                let lo = zs.iter().copied().fold(f64::MAX, f64::min);
                let hi = zs.iter().copied().fold(f64::MIN, f64::max);
                (lo - ct, hi + ct)
            };
            push_cylinder(
                &mut mesh,
                [via.position.x, via.position.y],
                (z0, z1),
                r,
                options.via_segments,
                options.copper_color,
            );
        }
    }

    // 5. Footprint bodies (component packages — H2H-PLAN B1 3D
    //    viewport / B3 3D bodies). Shape dispatch honours the
    //    library `Body3D` (H2H-PLAN B3): `Extrude`/`Custom` → rotated
    //    box, `Cylinder` → body cylinder (electrolytics, crystals),
    //    `Dome` → ellipsoidal cap (LEDs, TO-92) — the same primitive
    //    maths sculta's `make_sphere`/`make_cone` use, adapted to the
    //    board's per-face normal convention. Footprints WITHOUT a
    //    library body fall back to the pad-derived box exactly like
    //    `PcbSnapshot::from_board_with_selection`: pad-bbox × 0.72
    //    (min 1.2 mm per axis), or a 2.4×2.4 fallback body for padless
    //    footprints; height 1.4 mm for ≥16-pad packages, else
    //    0.85 mm. Top bodies sit 0.04 mm proud of the slab's +Z face,
    //    bottom bodies flush under −Z — the CPU 3D path's conventions.
    if options.include_bodies {
        // 3D MID DRC collision tint (Altium `3DMID_DRC1..3_AD26`):
        // bodies whose reference is in `options.colliding` paint this
        // instead of their library colour.
        const COLLISION_COLOR: [f32; 4] = rgba_from_hex(COLLISION_TINT_HEX);
        let mut model_cache: HashMap<
            std::path::PathBuf,
            Vec<oxide_3d_model_importer::native_step::TriangulatedPart>,
        > = HashMap::new();
        for fp in &board.footprints {
            let colliding = options.colliding.contains(fp.reference.as_str());
            let is_bottom = fp.layer.to_ascii_lowercase().contains("bottom")
                || fp.layer.eq_ignore_ascii_case("b.cu");
            // Prefer real `.step`/`.glb`/`.stl`/`.obj` 3D bodies via M1
            // (`sculta_cad::step_import` / `sculta_core::import`) when present.
            if let Some(model_path) = fp
                .bodies
                .first()
                .and_then(|b| b.model_path.as_deref())
                && !model_path.is_empty()
                && let Ok(parts) =
                    oxide_3d_model_importer::native_step::load_model_triangles_cached(
                        model_path,
                        options.project_dir.as_deref(),
                        &mut model_cache,
                    )
                && !parts.is_empty()
            {
                let a = (-fp.rotation).to_radians() as f32;
                let (cos_a, sin_a) = (a.cos(), a.sin());
                let z_sign = if is_bottom { -1.0_f32 } else { 1.0_f32 };
                let z_base = z_sign * (t as f32 * 0.5);
                let (tx, ty) = (fp.position.x as f32, fp.position.y as f32);
                for part in parts {
                    let base = mesh.vertices.len() as u32;
                    let color = if colliding {
                        COLLISION_COLOR
                    } else {
                        part.base_color
                    };
                    for (&pos, &nrm) in part.positions.iter().zip(part.normals.iter()) {
                        let rx = pos[0] * cos_a - pos[1] * sin_a;
                        let ry = pos[0] * sin_a + pos[1] * cos_a;
                        let rz = pos[2] * z_sign;
                        let nx = nrm[0] * cos_a - nrm[1] * sin_a;
                        let ny = nrm[0] * sin_a + nrm[1] * cos_a;
                        let nz = nrm[2] * z_sign;
                        mesh.vertices.push(oxide_gfx::pipeline::mesh::MeshVertex {
                            position: [tx + rx, ty + ry, z_base + rz],
                            normal: [nx, ny, nz],
                            color,
                        });
                    }
                    if is_bottom {
                        for tri in part.indices.chunks_exact(3) {
                            mesh.indices.extend_from_slice(&[
                                base + tri[0],
                                base + tri[2],
                                base + tri[1],
                            ]);
                        }
                    } else {
                        for &idx in &part.indices {
                            mesh.indices.push(base + idx);
                        }
                    }
                }
                continue;
            }
            // Compute body extents strictly in footprint-local coordinates
            // so rotated footprints never get double-rotated or inflated
            // into world-space AABB monoliths; then transform the local
            // centroid into world space once.
            let rot_rad = (-fp.rotation).to_radians();
            let (cos_r, sin_r) = (rot_rad.cos(), rot_rad.sin());
            let (body_w, body_h, cx_w, cy_w) = if !fp.pads.is_empty() {
                let mut min_x = f64::MAX;
                let mut min_y = f64::MAX;
                let mut max_x = f64::MIN;
                let mut max_y = f64::MIN;
                for pad in &fp.pads {
                    let hx = pad.size.x.max(0.0) * 0.5;
                    let hy = pad.size.y.max(0.0) * 0.5;
                    min_x = min_x.min(pad.position.x - hx);
                    min_y = min_y.min(pad.position.y - hy);
                    max_x = max_x.max(pad.position.x + hx);
                    max_y = max_y.max(pad.position.y + hy);
                }
                if max_x > min_x && max_y > min_y {
                    let lc_x = (min_x + max_x) * 0.5;
                    let lc_y = (min_y + max_y) * 0.5;
                    let wx = fp.position.x + lc_x * cos_r - lc_y * sin_r;
                    let wy = fp.position.y + lc_x * sin_r + lc_y * cos_r;
                    (
                        ((max_x - min_x) * 0.72).max(1.2),
                        ((max_y - min_y) * 0.72).max(1.2),
                        wx,
                        wy,
                    )
                } else {
                    (2.4, 2.4, fp.position.x, fp.position.y)
                }
            } else {
                (2.4, 2.4, fp.position.x, fp.position.y)
            };
            // Library body (B3) wins over the pad-derived fallback:
            // shape, height, and face colours all come from it.
            let body = fp.bodies.first();
            // Skip carrier/breakout/socket footprints whose pad bbox
            // encloses >= 2 other footprints (or a high-aspect bar enclosing
            // >= 1), preventing board-covering red collision monoliths even
            // when a library body is attached (Track 3).
            if !fp.pads.is_empty() {
                let a = (-fp.rotation).to_radians();
                let (cos_a, sin_a) = (a.cos(), a.sin());
                let (mut mn_x, mut mn_y, mut mx_x, mut mx_y) =
                    (f64::MAX, f64::MAX, f64::MIN, f64::MIN);
                for pad in &fp.pads {
                    let wx = fp.position.x + pad.position.x * cos_a - pad.position.y * sin_a;
                    let wy = fp.position.y + pad.position.x * sin_a + pad.position.y * cos_a;
                    mn_x = mn_x.min(wx);
                    mn_y = mn_y.min(wy);
                    mx_x = mx_x.max(wx);
                    mx_y = mx_y.max(wy);
                }
                let bw = (mx_x - mn_x).max(0.01);
                let bh = (mx_y - mn_y).max(0.01);
                let aspect = bw.max(bh) / bw.min(bh);
                let enclosed = board
                    .footprints
                    .iter()
                    .filter(|other| {
                        other.uuid != fp.uuid
                            && other.position.x > mn_x
                            && other.position.x < mx_x
                            && other.position.y > mn_y
                            && other.position.y < mx_y
                    })
                    .count();
                if enclosed >= 2 || (aspect > 6.0 && enclosed >= 1) {
                    continue;
                }
            }
            // Skip fallback proxy boxes on mounting holes, NPTH/single-drill pads,
            // open tube/valve sockets, testpoints, fiducials, and USB edge fingers so
            // open drills and gold fingers stay visible instead of occluded by grey bricks
            // (applies even if a synthetic library body was attached).
            if should_skip_fallback_proxy(fp) {
                continue;
            }
            let (proc_top, proc_side, proc_shape) = procedural_body_style(fp);
            let body_is_generic = body.is_some_and(|b| {
                let [r, g, bl, _] = b.top_color;
                let spread = r.max(g).max(bl) - r.min(g).min(bl);
                spread < 0.04 && r < 0.45
            });
            let height = body
                .map(|b| (b.height_mm as f64).clamp(0.2, 18.0))
                .unwrap_or(if fp.pads.len() >= 16 { 1.4 } else { 0.85 });
            let (top_color, side_color) = if colliding {
                (COLLISION_COLOR, COLLISION_COLOR)
            } else if let Some(b) = body
                && !body_is_generic
            {
                (b.top_color, b.side_color)
            } else {
                (proc_top, proc_side)
            };
            let (z0, z1) = if is_bottom {
                (-t / 2.0 - height, -t / 2.0)
            } else {
                (t / 2.0 + 0.04, t / 2.0 + 0.04 + height)
            };
            let shape = match body {
                Some(b) if !body_is_generic => b.shape,
                _ => proc_shape,
            };
            match shape {
                BodyShape::Cylinder => {
                    // Cylinder radius: the smaller pad-bbox half-axis —
                    // a cylindrical body inscribes its package.
                    let r = ((body_w.min(body_h)) * 0.5) as f32;
                    push_body_cylinder(
                        &mut mesh,
                        [cx_w as f32, cy_w as f32],
                        (z0 as f32, z1 as f32),
                        r,
                        options.via_segments.max(8) as usize,
                        side_color,
                        top_color,
                    );
                }
                BodyShape::Dome => {
                    let r = ((body_w.min(body_h)) * 0.5) as f32;
                    push_body_dome(
                        &mut mesh,
                        [cx_w as f32, cy_w as f32],
                        z0 as f32,
                        (z1 - z0) as f32,
                        r,
                        options.via_segments.max(8) as usize,
                        top_color,
                    );
                }
                // Extrude, Custom, and any future non-exhaustive
                // variant fall through to the extruded box.
                _ => {
                    push_beveled_box(
                        &mut mesh,
                        [cx_w as f32, cy_w as f32],
                        (z0 as f32, z1 as f32),
                        [(body_w * 0.5) as f32, (body_h * 0.5) as f32],
                        rot_rad as f32,
                        top_color,
                        side_color,
                    );
                }
            }
        }
    }

    // ── 3D Silkscreen designators via embedded `lff_font` (`standard.lff`) ──
    let lff = crate::lff_font::standard_font();
    let silk_color = [0.95_f32, 0.95, 0.92, 1.0];
    for fp in &board.footprints {
        let ref_text = fp.reference.trim();
        if ref_text.is_empty() {
            continue;
        }
        let is_bottom = fp.layer.starts_with('B') || fp.layer.eq_ignore_ascii_case("bottom");
        let z_silk = if is_bottom {
            (-t / 2.0 - 0.045) as f32
        } else {
            (t / 2.0 + 0.045) as f32
        };
        let is_small_smd = fp.pads.len() <= 2
            && fp
                .pads
                .iter()
                .all(|p| p.pad_type == oxide_types::pcb::PadType::Smd);
        let char_h = if is_small_smd { 0.62_f32 } else { 0.95_f32 };
        let half_stroke = if is_small_smd { 0.045_f32 } else { 0.065_f32 };
        let text_w = ref_text.len() as f32 * char_h * 0.65;
        let top_edge_y = if fp.pads.is_empty() {
            fp.position.y
        } else {
            let a = (-fp.rotation).to_radians();
            let (cos_a, sin_a) = (a.cos(), a.sin());
            fp.pads
                .iter()
                .map(|p| {
                    let wy = fp.position.y + p.position.x * sin_a + p.position.y * cos_a;
                    wy + p.size.x.max(p.size.y) * 0.5
                })
                .fold(f64::NEG_INFINITY, f64::max)
        };
        let oy = top_edge_y as f32 + if is_small_smd { 0.35 } else { 0.55 };
        let strokes = crate::lff_font::tessellate_text_run(lff, [0.0, 0.0], char_h, 0.0, 1.0, ref_text);
        let (mut s_min_x, mut s_max_x) = (f32::INFINITY, f32::NEG_INFINITY);
        for stroke in &strokes {
            for pt in stroke {
                s_min_x = s_min_x.min(pt[0]);
                s_max_x = s_max_x.max(pt[0]);
            }
        }
        let actual_w = if s_max_x.is_finite() && s_min_x.is_finite() {
            s_max_x - s_min_x
        } else {
            text_w
        };
        let shift_x = fp.position.x as f32 - actual_w * 0.5 - if s_min_x.is_finite() { s_min_x } else { 0.0 };
        let shift_y = oy;
        for stroke in strokes {
            for pair in stroke.windows(2) {
                let p0 = [pair[0][0] + shift_x, pair[0][1] + shift_y];
                let p1 = [pair[1][0] + shift_x, pair[1][1] + shift_y];
                let dx = p1[0] - p0[0];
                let dy = p1[1] - p0[1];
                if (dx * dx + dy * dy).sqrt() < 0.005 {
                    continue;
                }
                push_track_capsule(
                    &mut mesh,
                    (p0[0] as f64, p0[1] as f64),
                    (p1[0] as f64, p1[1] as f64),
                    (half_stroke * 2.0) as f64,
                    (z_silk - 0.015) as f64,
                    (z_silk + 0.015) as f64,
                    8,
                    silk_color,
                );
            }
        }
    }

    mesh
}

/// True when a footprint without a STEP model or library body should NOT emit a
/// solid dark-grey fallback brick (mounting holes, lone THT/NPTH pads, sockets,
/// fiducials, testpoints, and edge-connector fingers).
pub(crate) fn should_skip_fallback_proxy(fp: &oxide_types::pcb::Footprint) -> bool {
    let pkg = fp.footprint_id.to_ascii_lowercase();
    for pat in [
        "mountinghole",
        "mounting_hole",
        "fiducial",
        "testpoint",
        "test_point",
        "tube",
        "valve",
        "socket",
        "usb_a_plug",
        "edge_connector",
        "edgeconnector",
        "gold_finger",
    ] {
        if pkg.contains(pat) {
            return true;
        }
    }
    if fp.pads.len() == 1 {
        let p = &fp.pads[0];
        if p.pad_type == oxide_types::pcb::PadType::NpThru
            || p.pad_type == oxide_types::pcb::PadType::Thru
        {
            return true;
        }
    }
    false
}

/// Procedural fallback body color & shape for unmodeled passives/ICs so boards
/// distinguish capacitors, resistors, inductors, and ICs instead of rendering
/// every unmodeled part as an identical charcoal brick.
pub(crate) fn procedural_body_style(
    fp: &oxide_types::pcb::Footprint,
) -> ([f32; 4], [f32; 4], BodyShape) {
    let ref_upper = fp.reference.trim().to_ascii_uppercase();
    let pkg = fp.footprint_id.to_ascii_lowercase();
    let has_tht = fp
        .pads
        .iter()
        .any(|p| p.pad_type == oxide_types::pcb::PadType::Thru);
    if ref_upper.starts_with('C') {
        if has_tht && (pkg.contains("radial") || pkg.contains("cp_")) {
            let blue = [0.16, 0.36, 0.72, 1.0];
            let silver_top = [0.76, 0.78, 0.80, 1.0];
            return (silver_top, blue, BodyShape::Cylinder);
        }
        let mlcc_tan = [0.62, 0.44, 0.24, 1.0];
        return (mlcc_tan, [0.52, 0.36, 0.20, 1.0], BodyShape::Extrude);
    }
    if ref_upper.starts_with('R') {
        if has_tht {
            let beige = [0.78, 0.66, 0.44, 1.0];
            return (beige, [0.68, 0.56, 0.36, 1.0], BodyShape::Extrude);
        }
        return ([0.14, 0.15, 0.17, 1.0], [0.11, 0.12, 0.14, 1.0], BodyShape::Extrude);
    }
    if ref_upper.starts_with('L') {
        let ferrite = [0.28, 0.30, 0.33, 1.0];
        return (ferrite, [0.22, 0.24, 0.27, 1.0], BodyShape::Extrude);
    }
    ([0.16, 0.17, 0.19, 1.0], [0.12, 0.13, 0.15, 1.0], BodyShape::Extrude)
}

#[cfg(test)]
mod r4_tests {
    use super::should_skip_fallback_proxy;
    use oxide_types::pcb::{DrillDef, Footprint, Pad, PadShape, PadType};
    use oxide_types::schematic::Point;
    use uuid::Uuid;

    fn mk_fp(reference: &str, footprint_id: &str, pads: Vec<Pad>) -> Footprint {
        Footprint {
            uuid: Uuid::new_v4(),
            reference: reference.to_string(),
            value: String::new(),
            footprint_id: footprint_id.to_string(),
            position: Point::new(0.0, 0.0),
            rotation: 0.0,
            layer: "F.Cu".to_string(),
            pads,
            graphics: Vec::new(),
            bodies: Vec::new(),
            properties: Vec::new(),
            cavity: None,
            locked: false,
        }
    }

    #[test]
    fn skips_proxy_box_for_mounting_holes_sockets_and_single_tht_pad() {
        let mh = mk_fp("P5", "MountingHole_3.2mm_M3", Vec::new());
        assert!(should_skip_fallback_proxy(&mh));
        let sock = mk_fp("U1", "Valve_ECC83_Socket", Vec::new());
        assert!(should_skip_fallback_proxy(&sock));
        let single_tht = mk_fp(
            "P6",
            "Pin_Custom",
            vec![Pad {
                uuid: Uuid::new_v4(),
                number: "1".into(),
                pad_type: PadType::Thru,
                shape: PadShape::Circle,
                position: Point::new(0.0, 0.0),
                size: Point::new(3.0, 3.0),
                drill: Some(DrillDef {
                    diameter: 1.6,
                    shape: String::new(),
                }),
                layers: vec!["F.Cu".into(), "B.Cu".into()],
                net: None,
                roundrect_ratio: 0.0,
                testpoint: Default::default(),
            }],
        );
        assert!(should_skip_fallback_proxy(&single_tht));
        let ic = mk_fp("U2", "QFN-24", Vec::new());
        assert!(!should_skip_fallback_proxy(&ic));
    }
}

/// Emit a top/bottom perforated slab + outer skirt + inner hole barrel walls
/// using `pcb_geom::ocs_ops::triangulate_polygon_with_holes` (`ocs_geom`).
fn push_slab_with_holes(
    mesh: &mut MeshData,
    rings: &[pcb_geom::ocs_ops::RingMm],
    z0: f64,
    z1: f64,
    cap_color: [f32; 4],
    wall_color: [f32; 4],
) {
    use oxide_gfx::pipeline::mesh::MeshVertex;
    let (verts2d, tris) = pcb_geom::ocs_ops::triangulate_polygon_with_holes(rings);
    let (z0f, z1f) = (z0 as f32, z1 as f32);
    if !tris.is_empty() {
        let base_top = mesh.vertices.len() as u32;
        for &[x, y] in &verts2d {
            mesh.vertices.push(MeshVertex {
                position: [x as f32, y as f32, z1f],
                normal: [0.0, 0.0, 1.0],
                color: cap_color,
            });
        }
        for &[i, j, k] in &tris {
            mesh.indices
                .extend_from_slice(&[base_top + i as u32, base_top + j as u32, base_top + k as u32]);
        }

        let base_bot = mesh.vertices.len() as u32;
        for &[x, y] in &verts2d {
            mesh.vertices.push(MeshVertex {
                position: [x as f32, y as f32, z0f],
                normal: [0.0, 0.0, -1.0],
                color: cap_color,
            });
        }
        for &[i, j, k] in &tris {
            mesh.indices
                .extend_from_slice(&[base_bot + i as u32, base_bot + k as u32, base_bot + j as u32]);
        }
    }

    // Perimeter skirts (outer contour + each drilled hole barrel).
    for (ring_idx, ring) in rings.iter().enumerate() {
        let n = ring.len();
        if n < 3 {
            continue;
        }
        let inward = ring_idx > 0;
        for i in 0..n {
            let a = ring[i];
            let b = ring[(i + 1) % n];
            let dx = b[0] - a[0];
            let dy = b[1] - a[1];
            let len = (dx * dx + dy * dy).sqrt();
            if len < 1e-9 {
                continue;
            }
            let (mut nx, mut ny) = (dy / len, -dx / len);
            if inward {
                nx = -nx;
                ny = -ny;
            }
            let norm = [nx as f32, ny as f32, 0.0];
            let base = mesh.vertices.len() as u32;
            mesh.vertices.push(MeshVertex {
                position: [a[0] as f32, a[1] as f32, z0f],
                normal: norm,
                color: wall_color,
            });
            mesh.vertices.push(MeshVertex {
                position: [b[0] as f32, b[1] as f32, z0f],
                normal: norm,
                color: wall_color,
            });
            mesh.vertices.push(MeshVertex {
                position: [b[0] as f32, b[1] as f32, z1f],
                normal: norm,
                color: wall_color,
            });
            mesh.vertices.push(MeshVertex {
                position: [a[0] as f32, a[1] as f32, z1f],
                normal: norm,
                color: wall_color,
            });
            mesh.indices
                .extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
        }
    }
}
