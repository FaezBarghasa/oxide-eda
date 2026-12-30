//! Pipeline module namespace.
//!
//! CLEAN ROOM DECLARATION
//! This module was written without reference to GPL-licensed software.
//! Sources: IPC-2612-1, IEEE 315, IEC 60617, wgpu/WGSL public docs.

pub mod arc;
pub mod circle;
pub mod grid;
pub(crate) mod growth;
pub mod instanced_mesh;
pub mod line;
pub mod mesh;
pub mod pcb_slab;
pub mod polygon;
pub mod text;
pub mod viewcube;
pub mod wire_storage;
