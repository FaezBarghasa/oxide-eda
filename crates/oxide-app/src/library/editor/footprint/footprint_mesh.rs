//! Footprint-local 3D mesh builder — ADR-0009 Phase 3 task 2.
//!
//! [`build_footprint_mesh`] turns a library [`Footprint`] into one
//! [`MeshData`] — exactly the shape `oxide_gfx::pipeline::mesh::
//! MeshPipeline` accepts — so the footprint editor's Body-3D pane can
//! mount the main-canvas mesh shader (task 3) instead of keeping the
//! CPU iso stub in `preview3d.rs`. Per the ADR's REUSE decision: no
//! second pipeline, no second wgpu version; everything that
//! distinguishes the footprint pane (per-layer pad colours, Body3D
//! top/side colours, the courtyard tint) is baked into vertex
//! colours CPU-side before upload, and the tessellation is reused
//! from `oxide_renderer::pcb3d::board_mesh` rather than rewritten.
//!
//! What the mesh contains — the geometry math mirrors the iso stub
//! (`preview3d.rs` is the reference):
//!
//! - **Pads** — one extruded box per pad via [`push_rotated_box`]
//!   (top cap + bottom cap + four side walls), honouring
//!   `Pad::rotation`, coloured by the pad's primary layer via
//!   [`super::preview3d::pad_color`] (F.Cu copper orange, B.Cu blue,
//!   unknown layers generic copper). v1 extrudes every pad upward
//!   from the footprint's z=0 plane by [`PAD_THICKNESS_MM`] — the
//!   stub's convention; top/bottom-side placement needs stackup
//!   context the footprint-local preview doesn't have. Degenerate
//!   pads (zero half-extent) are skipped, like `build_board_mesh`.
//! - **Courtyard** — a thin extruded slab of the courtyard polygon
//!   via [`push_slab`] (the substrate's ear-clip primitive),
//!   [`COURTYARD_THICKNESS_MM`] thick, in the stub's courtyard
//!   yellow. A triangle list has no line primitive, so the outline
//!   becomes a slab, per the ADR.
//! - **Body3D** — `Cylinder`/`Dome` reuse the board mesh's
//!   [`push_body_cylinder`] / [`push_body_dome`] tessellation with
//!   the inscribed-radius rule (min bbox axis × 0.5, same as
//!   `board_mesh.rs`). `Extrude`/`Custom` ear-clip-extrude
//!   `body_3d.outline` with top-cap `top_color` / walls+bottom
//!   `side_color`, falling back to the stub's pad+courtyard bbox
//!   shrunk by 0.5 mm when no outline is set. Body colours floor at
//!   `BODY_ALPHA_FLOOR` alpha, mirroring the stub's `.max(0.85)`.
//!
//! All normals are CPU-side: the box/rotated-box helpers carry
//! explicit face normals, the curved helpers derive them from
//! winding (`push_quad_auto`) — every normal is unit-length. STEP
//! geometry is the ADR's honest floor (`VrmlMesh` carries positions
//! only): its area-weighted normals land with the mount that can
//! resolve `step/<hash>.step` (task 3) — this builder takes
//! `&Footprint` alone and has no library root to resolve the file
//! path from.
//!
//! CLEAN ROOM DECLARATION
//! This module was written without reference to GPL-licensed
//! software. Sources: the oxide-renderer tessellation helpers it
//! reuses, wgpu/WGSL public docs.

use oxide_gfx::pipeline::mesh::MeshData;
use oxide_library::{BodyShape, Footprint};
use oxide_renderer::pcb3d::{push_body_cylinder, push_body_dome, push_rotated_box, push_slab};

use super::preview3d::pad_color;

/// Extruded pad copper thickness (mm) — matches the CPU iso stub's
/// `pad_height` (solder-paste order, `preview3d.rs`).
pub const PAD_THICKNESS_MM: f64 = 0.05;

/// Courtyard slab thickness (mm) — thinner than copper so the
/// boundary reads as a reference layer beneath the pads.
pub const COURTYARD_THICKNESS_MM: f64 = 0.02;

/// Radial segment count for `Cylinder`/`Dome` bodies. `board_mesh`
/// takes this from `BoardMeshOptions::via_segments` (max 8); the
/// footprint preview has no options channel, so it is a constant.
pub const BODY_SEGMENTS: usize = 16;

/// Courtyard colour — the stub's `preview3d.rs` yellow at its 0.85
/// alpha, baked into vertex colours.
const COURTYARD_COLOR: [f32; 4] = [0.95, 0.85, 0.20, 0.85];

/// Minimum alpha for body colours — mirrors the stub's `.max(0.85)`
/// so a zero-alpha `Body3D` colour never renders invisible.
const BODY_ALPHA_FLOOR: f32 = 0.85;

/// Build the footprint's triangle mesh: extruded pads (per-layer
/// colour), the courtyard slab, and the Body3D body. One sub-mesh
/// per part, composed into a single `MeshData` — the accepted shape
/// of `MeshPipeline`. See the module docs for each part's geometry.
pub fn build_footprint_mesh(fp: &Footprint) -> MeshData {
    let mut mesh = MeshData::default();
    push_pads(&mut mesh, fp);
    push_courtyard(&mut mesh, fp);
    push_body(&mut mesh, fp);
    mesh
}

/// Extruded pads — one rotated box per pad, coloured by the pad's
/// primary layer via the stub's `pad_color` mapping (single source
/// of truth: `preview3d::pad_color`).
fn push_pads(mesh: &mut MeshData, fp: &Footprint) {
    for pad in &fp.pads {
        let hx = pad.size[0] * 0.5;
        let hy = pad.size[1] * 0.5;
        if hx <= 0.0 || hy <= 0.0 {
            // Degenerate pad — nothing to extrude (board_mesh guard).
            continue;
        }
        let c = pad_color(pad);
        let color = [c.r, c.g, c.b, c.a];
        push_rotated_box(
            mesh,
            [pad.position[0] as f32, pad.position[1] as f32],
            (0.0, PAD_THICKNESS_MM as f32),
            [hx as f32, hy as f32],
            pad.rotation.to_radians() as f32,
            color, // top cap
            color, // bottom cap + side walls
        );
    }
}

/// Courtyard outline → thin extruded slab at z=0 (the stub strokes
/// it; a triangle list has no line primitive, so the ADR chose the
/// `push_slab` primitive — the same one the substrate uses).
fn push_courtyard(mesh: &mut MeshData, fp: &Footprint) {
    let points = &fp.courtyard.points;
    if points.len() < 3 {
        return;
    }
    let contour: Vec<[f32; 2]> = points.iter().map(|[x, y]| [*x as f32, *y as f32]).collect();
    push_slab(
        mesh,
        &contour,
        0.0,
        COURTYARD_THICKNESS_MM,
        COURTYARD_COLOR, // top cap
        COURTYARD_COLOR, // bottom cap + side walls
    );
}

/// Body3D → body geometry. `Cylinder`/`Dome` reuse the board mesh's
/// tessellation verbatim; `Extrude`/`Custom` (and any future
/// non-exhaustive variant) ear-clip-extrude the outline, falling
/// back to the stub's shrunken content bbox when no outline is set.
fn push_body(mesh: &mut MeshData, fp: &Footprint) {
    let body = &fp.body_3d;
    let height = body.height_mm;
    if height <= 0.0 {
        // Zero-height body — no extrusion.
        return;
    }
    let (x0, y0, x1, y1) = body_bbox(fp);
    let w = x1 - x0;
    let h = y1 - y0;
    if w <= 0.0 || h <= 0.0 {
        // Degenerate bbox — nothing to place.
        return;
    }
    let centre = [(x0 + x1) * 0.5, (y0 + y1) * 0.5];
    let z0 = body.offset_z_mm;
    let z1 = z0 + height;
    let top_color = with_alpha_floor(body.top_color);
    let side_color = with_alpha_floor(body.side_color);
    match body.shape {
        BodyShape::Cylinder => {
            // Cylindrical body inscribes its bbox — the board mesh's
            // rule (board_mesh.rs:952-965).
            let radius = (w.min(h) * 0.5) as f32;
            if radius > 1e-6 {
                push_body_cylinder(
                    mesh,
                    centre.map(|v| v as f32),
                    (z0, z1),
                    radius,
                    BODY_SEGMENTS,
                    side_color,
                    top_color,
                );
            }
        }
        BodyShape::Dome => {
            let radius = (w.min(h) * 0.5) as f32;
            if radius > 1e-6 {
                push_body_dome(
                    mesh,
                    centre.map(|v| v as f32),
                    z0,
                    height,
                    radius,
                    BODY_SEGMENTS,
                    top_color,
                );
            }
        }
        // Extrude, Custom, and any future variant: ear-clip-extrude
        // the outline (or the fallback rectangle).
        _ => {
            let contour: Option<Vec<[f32; 2]>> = match body.outline.as_ref() {
                Some(outline) if outline.points.len() >= 3 => Some(
                    outline
                        .points
                        .iter()
                        .map(|[x, y]| [*x as f32, *y as f32])
                        .collect(),
                ),
                None => Some(vec![
                    [x0 as f32, y0 as f32],
                    [x1 as f32, y0 as f32],
                    [x1 as f32, y1 as f32],
                    [x0 as f32, y1 as f32],
                ]),
                // <3-point outline — degenerate, skip.
                Some(_) => None,
            };
            if let Some(contour) = contour {
                push_slab(mesh, &contour, z0 as f64, z1 as f64, top_color, side_color);
            }
        }
    }
}

/// Body footprint bbox — mirrors the stub's `preview3d::body_bbox`:
/// the `Body3D::outline` bbox when set, else the pad+courtyard bbox
/// shrunk by 0.5 mm per side (so the body doesn't crash through the
/// courtyard), else the stub's default content box.
fn body_bbox(fp: &Footprint) -> (f64, f64, f64, f64) {
    if let Some(outline) = fp.body_3d.outline.as_ref().filter(|o| !o.points.is_empty()) {
        let mut bbox: Option<(f64, f64, f64, f64)> = None;
        for [x, y] in &outline.points {
            bbox = Some(match bbox {
                Some((a, b, c, d)) => (a.min(*x), b.min(*y), c.max(*x), d.max(*y)),
                None => (*x, *y, *x, *y),
            });
        }
        if let Some(bb) = bbox {
            return bb;
        }
    }
    let (x0, y0, x1, y1) = content_bbox(fp);
    let mx = 0.5_f64;
    (x0 + mx, y0 + mx, x1 - mx, y1 - mx)
}

/// Pad+courtyard bbox — mirrors the stub's `preview3d::compute_bbox`
/// (pads + courtyard points; default `(-3, -2, 3, 2)`).
fn content_bbox(fp: &Footprint) -> (f64, f64, f64, f64) {
    let mut bbox: Option<(f64, f64, f64, f64)> = None;
    let mut grow = |x: f64, y: f64| {
        bbox = Some(match bbox {
            Some((a, b, c, d)) => (a.min(x), b.min(y), c.max(x), d.max(y)),
            None => (x, y, x, y),
        });
    };
    for pad in &fp.pads {
        grow(
            pad.position[0] - pad.size[0] * 0.5,
            pad.position[1] - pad.size[1] * 0.5,
        );
        grow(
            pad.position[0] + pad.size[0] * 0.5,
            pad.position[1] + pad.size[1] * 0.5,
        );
    }
    for [x, y] in &fp.courtyard.points {
        grow(*x, *y);
    }
    bbox.unwrap_or((-3.0, -2.0, 3.0, 2.0))
}

/// Floor a colour's alpha at [`BODY_ALPHA_FLOOR`] — the stub's
/// `.max(0.85)` so a zero-alpha body colour still renders.
fn with_alpha_floor(color: [f32; 4]) -> [f32; 4] {
    [color[0], color[1], color[2], color[3].max(BODY_ALPHA_FLOOR)]
}
