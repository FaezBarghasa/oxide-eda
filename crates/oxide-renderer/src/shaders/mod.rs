//! Standalone `naga`-validated WGSL shader suite adapted from `OpenCADStudio` (GPL-3.0-or-later).
//!
//! All shaders target single `wgpu v27.0.1` (`naga 27.0.3`) with zero `iced` git forks.

/// Storage-buffer pull wire shader: **64 B/segment** (6× VRAM cut vs expanded quad vertices).
pub const BLOCK_WIRE_STORAGE_WGSL: &str = include_str!("block_wire_storage.wgsl");

/// Vertex-buffer compatibility fallback wire shader (used when `max_storage_buffers < 1`).
pub const BLOCK_WIRE_COMPAT_WGSL: &str = include_str!("block_wire.wgsl");

/// Double-single Relative-to-Eye (RTE) 3D mesh shader with optional Zebra continuity stripes.
pub const MESH_RTE_WGSL: &str = include_str!("mesh_rte.wgsl");

/// Corner ViewCube flat-fill, hover highlight, and edge-line shader.
pub const VIEWCUBE_WGSL: &str = include_str!("viewcube.wgsl");

/// 3D silhouette edge highlight shader.
pub const SILHOUETTE_WGSL: &str = include_str!("silhouette.wgsl");

/// Exact scalar storage stride for `WireSegment` (`16 * sizeof(f32) = 64 B`).
pub const WIRE_STORAGE_SEGMENT_STRIDE_BYTES: usize = 64;

/// Expanded 6-vertex quad stride (`6 * 64 B = 384 B`).
pub const WIRE_LEGACY_SEGMENT_STRIDE_BYTES: usize = 384;

/// Select the storage-buffer wire shader when available, else the vertex-buffer fallback.
#[inline]
pub fn wire_shader_for_storage_limit(max_storage_buffers_per_stage: u32) -> &'static str {
    if max_storage_buffers_per_stage >= 1 {
        BLOCK_WIRE_STORAGE_WGSL
    } else {
        BLOCK_WIRE_COMPAT_WGSL
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn selects_storage_or_compat_wire_shader_by_hardware_limit() {
        assert_eq!(wire_shader_for_storage_limit(0), BLOCK_WIRE_COMPAT_WGSL);
        assert_eq!(wire_shader_for_storage_limit(1), BLOCK_WIRE_STORAGE_WGSL);
        assert_eq!(
            WIRE_LEGACY_SEGMENT_STRIDE_BYTES / WIRE_STORAGE_SEGMENT_STRIDE_BYTES,
            6
        );
    }
}
