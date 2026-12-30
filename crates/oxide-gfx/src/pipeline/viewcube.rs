//! Live `wgpu v27.0.1` corner ViewCube shader module (hover picking + edge lines).
//!
//! Adapted from `HakanSeven12/OpenCADStudio` v2026.53.0
//! (`src/shaders/viewcube.wgsl`, GPL-3.0-or-later).

/// ViewCube WGSL shader source (single source of truth with `oxide-renderer`).
pub const VIEWCUBE_WGSL: &str =
    include_str!("../../../oxide-renderer/src/shaders/viewcube.wgsl");

/// Silhouette edge highlight WGSL shader source.
pub const SILHOUETTE_WGSL: &str =
    include_str!("../../../oxide-renderer/src/shaders/silhouette.wgsl");

/// Double-single RTE 3D mesh + Zebra continuity stripe WGSL shader source.
pub const MESH_RTE_WGSL: &str =
    include_str!("../../../oxide-renderer/src/shaders/mesh_rte.wgsl");

/// GPU uniform layout matching `struct MeshUniforms` in `mesh_rte.wgsl`.
#[repr(C)]
#[derive(Clone, Copy, Debug, bytemuck::Pod, bytemuck::Zeroable)]
pub struct MeshRteUniform {
    pub view_proj: [[f32; 4]; 4],
    pub eye_high: [f32; 3],
    pub zebra_enable: f32,
    pub eye_low: [f32; 3],
    pub zebra_freq: f32,
    pub light_dir: [f32; 3],
    pub _pad: f32,
}

/// Live `wgpu v27.0.1` shader modules for ViewCube, Silhouette, and RTE+Zebra passes.
pub struct ViewCubePipeline {
    pub viewcube_module: wgpu::ShaderModule,
    pub silhouette_module: wgpu::ShaderModule,
    pub mesh_rte_module: wgpu::ShaderModule,
}

impl ViewCubePipeline {
    pub fn new(device: &wgpu::Device) -> Self {
        Self {
            viewcube_module: device.create_shader_module(wgpu::ShaderModuleDescriptor {
                label: Some("oxide_viewcube_wgsl"),
                source: wgpu::ShaderSource::Wgsl(VIEWCUBE_WGSL.into()),
            }),
            silhouette_module: device.create_shader_module(wgpu::ShaderModuleDescriptor {
                label: Some("oxide_silhouette_wgsl"),
                source: wgpu::ShaderSource::Wgsl(SILHOUETTE_WGSL.into()),
            }),
            mesh_rte_module: device.create_shader_module(wgpu::ShaderModuleDescriptor {
                label: Some("oxide_mesh_rte_wgsl"),
                source: wgpu::ShaderSource::Wgsl(MESH_RTE_WGSL.into()),
            }),
        }
    }
}
