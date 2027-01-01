//! Thin bridge exposing vendored pure-Rust geometry engines (~150K LOC):
//! - `oxide-cad-core` (MIT): SIMD `bvh4`, localized CSG `boolean`, `cdt`
//! - `oxide_geom` (MPL-2.0, zero `solidcore` git dep): `cavalier_contours` offset, `i_overlay` clip, `spade` CDT
//! - `oxide_constraints` (LGPL-2.1-or-later, `nalgebra`-only): planegcs 2D constraint solver

pub use oxide_constraints;
pub use oxide_geom;
pub use oxide_cad_core::boolean;
pub use oxide_cad_core::bvh4 as simd_bvh4;
pub use oxide_cad_core::math as sculta_math;
pub use oxide_cad_core::primitives as sculta_primitives;
