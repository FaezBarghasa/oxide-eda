//! 3D body objects — the procedural 3D body model shared by the
//! footprint library and the board mesh (H2H-PLAN B3).
//!
//! Home is `oxide-types` because BOTH consumers need it: the library
//! editor mints bodies (`oxide-library::primitive::footprint::Body3D`,
//! re-exported here for compatibility) and the 3D viewport /
//! `oxide-cli render` extrude them (`oxide-renderer::pcb3d::
//! board_mesh`). Altium's library carries these as first-class body
//! objects (extruded / spherical / cylindrical); before B3 the board
//! footprint carried none, so the 3D viewport could only ever draw
//! neutral pad-derived boxes.
//!
//! Serde note: `#[serde(default)]` on every field keeps pre-B3 `.snxpcb`
//! files and library JSON loading unchanged.

use serde::{Deserialize, Serialize};

/// 3D body shape — drives the procedural render (no STEP required).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub enum BodyShape {
    /// Extrude the fab outline (or `Body3D::outline` override) up by `height_mm`.
    #[default]
    Extrude,
    /// Spherical-cap dome — common for LEDs / TO-92.
    Dome,
    /// Cylindrical body — through-hole electrolytics, crystals.
    Cylinder,
    /// Custom shape provided by the renderer (currently a stub).
    Custom,
}

impl BodyShape {
    pub const ALL: &'static [BodyShape] = &[
        BodyShape::Extrude,
        BodyShape::Dome,
        BodyShape::Cylinder,
        BodyShape::Custom,
    ];
}

/// Closed polygon — points in mm. Used for courtyards, custom pads,
/// and `Body3D` outline overrides.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Polygon {
    pub points: Vec<[f64; 2]>,
}

impl Polygon {
    pub fn new(points: Vec<[f64; 2]>) -> Self {
        Self { points }
    }
}

/// Embedded 3D body description. Lives on both the library `Footprint`
/// (so two MPNs that share a footprint also share the same procedural
/// 3D render) and the board `Footprint` (so the 3D viewport and
/// `oxide-cli render` extrude what the library says, not a pad-derived
/// guess).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Body3D {
    pub shape: BodyShape,
    pub height_mm: f32,
    /// Body sits this far above the PCB surface.
    pub offset_z_mm: f32,
    /// RGBA top color (typically the body face).
    pub top_color: [f32; 4],
    /// RGBA side color.
    pub side_color: [f32; 4],
    /// Optional outline override; defaults to `fab_f` convex hull when `None`.
    #[serde(default)]
    pub outline: Option<Polygon>,
    /// Optional external 3D model path (`.step`, `.wrl`, `.glb`) parsed from
    /// source CAD files for `oxide-3d-model-importer` (C3).
    #[serde(default)]
    pub model_path: Option<String>,
}

impl Default for Body3D {
    fn default() -> Self {
        Self {
            shape: BodyShape::default(),
            height_mm: 1.0,
            offset_z_mm: 0.0,
            // Mid-grey defaults so an empty body renders visibly.
            top_color: [0.20, 0.20, 0.20, 1.0],
            side_color: [0.30, 0.30, 0.30, 1.0],
            outline: None,
            model_path: None,
        }
    }
}
