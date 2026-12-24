//! GPU-driven analytical rendering backend (`StorageBuffer` SoA + compute cull +
//! `multi_draw_indirect` + O(1) GPU picking) aligned strictly to `wgpu@27.0.1`.
//!
//! At `N = 200,000` primitives (`32 B` each), the entire board resides in `6.4 MB` VRAM.
//! Steady pan/zoom performs zero heap allocations and zero full-buffer re-uploads.

pub mod indirect;
pub mod pick;
pub mod soa_buffers;

pub use indirect::{CULL_WGSL, CullUniform, DrawIndirectArgs};
pub use pick::{PICK_WGSL, PickQuery};
pub use soa_buffers::{GpuPrim32, GpuSoaBuffers, PRIMS_BYTES_PER_200K};
