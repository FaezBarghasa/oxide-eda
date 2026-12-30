//! Thin bridge exposing vendored pure-Rust geometry engines (~150K LOC):
//! - `sculta-core` (MIT): SIMD `bvh4`, localized CSG `boolean`, `cdt`
//! - `ocs_geom` (MPL-2.0, zero `solidcore` git dep): `cavalier_contours` offset, `i_overlay` clip, `spade` CDT
//! - `ocs_constraints` (LGPL-2.1-or-later, `nalgebra`-only): planegcs 2D constraint solver

pub use ocs_constraints;
pub use ocs_geom;
pub use sculta_core::boolean;
pub use sculta_core::bvh4 as simd_bvh4;
pub use sculta_core::math as sculta_math;
pub use sculta_core::primitives as sculta_primitives;
