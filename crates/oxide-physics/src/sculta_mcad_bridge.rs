//! Thin bridge exposing vendored `sculta` MCAD co-design addons (MIT, 17.7K LOC):
//! - `sculta_print`: 3MF export, DFM overhang/wall heatmap, auto-orientation for enclosures
//! - `sculta_sheet`: sheet-metal bend/unfold & R12 DXF flat-pattern for RF shields
//! - `sculta_fem`: linear-elastic 3D FEM stress & deflection sanity checker

pub use sculta_fem;
pub use sculta_print;
pub use sculta_sheet;
