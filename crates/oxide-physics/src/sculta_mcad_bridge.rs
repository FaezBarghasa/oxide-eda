//! Thin bridge exposing vendored `sculta` MCAD co-design addons (MIT, 17.7K LOC):
//! - `oxide_cad_print`: 3MF export, DFM overhang/wall heatmap, auto-orientation for enclosures
//! - `oxide_cad_sheet`: sheet-metal bend/unfold & R12 DXF flat-pattern for RF shields
//! - `oxide_cad_fem`: linear-elastic 3D FEM stress & deflection sanity checker

pub use oxide_cad_fem;
pub use oxide_cad_print;
pub use oxide_cad_sheet;
