//! Thin bridge exposing vendored `oxide-cad-core` & `oxide-cad` (MIT, 120K LOC)
//! for analytic STEP AP203/AP214/AP242 import/export, NURBS, instancing, and CPU PBR rendering.

pub use oxide_cad::nurbs as sculta_nurbs;
pub use oxide_cad::step_import;
pub use oxide_cad::trimmed_solid;
pub use oxide_cad_core::instancing as sculta_instancing;
pub use oxide_cad_core::render as sculta_render;
pub use oxide_cad_core::step_brep;
pub use oxide_cad_core::{PolyMesh, Scene};
