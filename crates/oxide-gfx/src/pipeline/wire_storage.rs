//! Live `wgpu v27.0.1` 6× VRAM storage-buffer wire pipeline (64 B/segment) with compat fallback.
//!
//! Adapted from `HakanSeven12/OpenCADStudio` v2026.53.0
//! (`src/shaders/block_wire_storage.wgsl` + `block_wire.wgsl`, GPL-3.0-or-later).

/// Storage-buffer pull WGSL shader (exact 64 B/segment scalar stride).
pub const BLOCK_WIRE_STORAGE_WGSL: &str =
    include_str!("../../../oxide-renderer/src/shaders/block_wire_storage.wgsl");

/// Vertex-buffer fallback WGSL shader (used when `max_storage_buffers < 1`).
pub const BLOCK_WIRE_COMPAT_WGSL: &str =
    include_str!("../../../oxide-renderer/src/shaders/block_wire.wgsl");

/// Exact GPU storage-buffer stride matching `struct WireSegment` in `block_wire_storage.wgsl`.
#[repr(C)]
#[derive(Clone, Copy, Debug, bytemuck::Pod, bytemuck::Zeroable)]
pub struct WireSegmentGpu {
    pub ax: f32,
    pub ay: f32,
    pub az: f32,
    pub bx: f32,
    pub by: f32,
    pub bz: f32,
    pub ax_lo: f32,
    pub ay_lo: f32,
    pub bx_lo: f32,
    pub by_lo: f32,
    pub width_px: f32,
    pub r: f32,
    pub g: f32,
    pub b: f32,
    pub a: f32,
    pub bg_rule: u32,
}

const _: () = assert!(core::mem::size_of::<WireSegmentGpu>() == 64);

/// Compiled shader module pair selecting the 6× VRAM storage path or compat fallback.
pub struct WireStoragePipeline {
    pub shader_module: wgpu::ShaderModule,
    pub using_storage_path: bool,
}

impl WireStoragePipeline {
    pub fn new(device: &wgpu::Device) -> Self {
        let using_storage_path = device.limits().max_storage_buffers_per_shader_stage >= 1;
        let (label, source) = if using_storage_path {
            ("oxide_wire_storage_wgsl", BLOCK_WIRE_STORAGE_WGSL)
        } else {
            ("oxide_wire_compat_wgsl", BLOCK_WIRE_COMPAT_WGSL)
        };
        let shader_module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some(label),
            source: wgpu::ShaderSource::Wgsl(source.into()),
        });
        Self {
            shader_module,
            using_storage_path,
        }
    }
}
