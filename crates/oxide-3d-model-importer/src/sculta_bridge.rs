//! Thin bridge exposing vendored `sculta-core` & `sculta-cad` (MIT, 120K LOC)
//! for analytic STEP AP203/AP214/AP242 import/export, NURBS, instancing, and CPU PBR rendering.

pub use sculta_cad::nurbs as sculta_nurbs;
pub use sculta_cad::step_import;
pub use sculta_cad::trimmed_solid;
pub use sculta_core::instancing as sculta_instancing;
pub use sculta_core::render as sculta_render;
pub use sculta_core::step_brep;
pub use sculta_core::{PolyMesh, Scene};
