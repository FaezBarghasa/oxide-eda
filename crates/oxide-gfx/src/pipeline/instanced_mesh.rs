//! Hardware-instanced 3D component mesh pipeline (`1` draw call per unique
//! canonical STEP/GLB package mesh).
//!
//! CLEAN ROOM DECLARATION
//! Written clean-room under Apache-2.0 using public wgpu/WGSL docs.

use crate::pipeline::mesh::{LightRig, MeshVertex};
use crate::shader;

/// Per-instance TRS matrix + RGBA tint (80 bytes, 16-byte aligned).
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, bytemuck::Pod, bytemuck::Zeroable)]
pub struct MeshInstance {
    pub model_0: [f32; 4],
    pub model_1: [f32; 4],
    pub model_2: [f32; 4],
    pub model_3: [f32; 4],
    pub tint: [f32; 4],
}

impl MeshInstance {
    /// Full TRS instance matrix (Euler XYZ degrees, matching
    /// `ModelTransform` in the renderer) + RGBA tint.
    pub fn from_trs(
        offset_xyz: [f32; 3],
        rotation_xyz_deg: [f32; 3],
        scale_xyz: [f32; 3],
        tint: [f32; 4],
    ) -> Self {
        let rx = crate::glam::Mat4::from_rotation_x(rotation_xyz_deg[0].to_radians());
        let ry = crate::glam::Mat4::from_rotation_y(rotation_xyz_deg[1].to_radians());
        let rz = crate::glam::Mat4::from_rotation_z(rotation_xyz_deg[2].to_radians());
        let m = rz
            * ry
            * rx
            * crate::glam::Mat4::from_scale(crate::glam::Vec3::from(scale_xyz))
            * crate::glam::Mat4::from_translation(crate::glam::Vec3::from(offset_xyz));
        let cols = m.to_cols_array();
        Self {
            model_0: [cols[0], cols[1], cols[2], cols[3]],
            model_1: [cols[4], cols[5], cols[6], cols[7]],
            model_2: [cols[8], cols[9], cols[10], cols[11]],
            model_3: [cols[12], cols[13], cols[14], cols[15]],
            tint,
        }
    }

    pub fn identity_at(x: f32, y: f32, z: f32, tint: [f32; 4]) -> Self {
        Self {
            model_0: [1.0, 0.0, 0.0, 0.0],
            model_1: [0.0, 1.0, 0.0, 0.0],
            model_2: [0.0, 0.0, 1.0, 0.0],
            model_3: [x, y, z, 1.0],
            tint,
        }
    }
}

/// GPU-resident unique model mesh shared across N instances.
pub struct GpuModelMesh {
    pub vertex_buffer: wgpu::Buffer,
    pub index_buffer: wgpu::Buffer,
    pub index_count: u32,
}

impl GpuModelMesh {
    pub fn upload(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        verts: &[MeshVertex],
        indices: &[u32],
    ) -> Self {
        let vertex_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("oxide_gfx_inst_mesh_vb"),
            size: (verts.len().max(1) * std::mem::size_of::<MeshVertex>()) as u64,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let index_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("oxide_gfx_inst_mesh_ib"),
            size: (indices.len().max(1) * std::mem::size_of::<u32>()) as u64,
            usage: wgpu::BufferUsages::INDEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        if !verts.is_empty() {
            queue.write_buffer(&vertex_buffer, 0, bytemuck::cast_slice(verts));
        }
        if !indices.is_empty() {
            queue.write_buffer(&index_buffer, 0, bytemuck::cast_slice(indices));
        }
        Self {
            vertex_buffer,
            index_buffer,
            index_count: indices.len() as u32,
        }
    }
}

/// Render pipeline drawing N TRS instances of each [`GpuModelMesh`].
pub struct InstancedMeshPipeline {
    render_pipeline: wgpu::RenderPipeline,
    light_buffer: wgpu::Buffer,
    light_bind_group: wgpu::BindGroup,
    instance_buffer: wgpu::Buffer,
    instance_capacity: usize,
}

impl InstancedMeshPipeline {
    pub fn new(
        device: &wgpu::Device,
        target_format: wgpu::TextureFormat,
        camera_bind_group_layout: &wgpu::BindGroupLayout,
    ) -> Self {
        let shader_module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("oxide_gfx_instanced_mesh_shader"),
            source: wgpu::ShaderSource::Wgsl(shader::INSTANCED_MESH_WGSL.into()),
        });
        let light_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("oxide_gfx_instanced_light_layout"),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: wgpu::BufferSize::new(std::mem::size_of::<LightRig>() as u64),
                },
                count: None,
            }],
        });
        let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("oxide_gfx_instanced_mesh_layout"),
            bind_group_layouts: &[camera_bind_group_layout, &light_layout],
            push_constant_ranges: &[],
        });
        let render_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("oxide_gfx_instanced_mesh_pipeline"),
            layout: Some(&layout),
            vertex: wgpu::VertexState {
                module: &shader_module,
                entry_point: Some("vs_main"),
                buffers: &[
                    wgpu::VertexBufferLayout {
                        array_stride: std::mem::size_of::<MeshVertex>() as u64,
                        step_mode: wgpu::VertexStepMode::Vertex,
                        attributes: &wgpu::vertex_attr_array![
                            0 => Float32x3,
                            1 => Float32x3,
                            2 => Float32x4
                        ],
                    },
                    wgpu::VertexBufferLayout {
                        array_stride: std::mem::size_of::<MeshInstance>() as u64,
                        step_mode: wgpu::VertexStepMode::Instance,
                        attributes: &wgpu::vertex_attr_array![
                            3 => Float32x4,
                            4 => Float32x4,
                            5 => Float32x4,
                            6 => Float32x4,
                            7 => Float32x4
                        ],
                    },
                ],
                compilation_options: wgpu::PipelineCompilationOptions::default(),
            },
            fragment: Some(wgpu::FragmentState {
                module: &shader_module,
                entry_point: Some("fs_main"),
                targets: &[Some(wgpu::ColorTargetState {
                    format: target_format,
                    blend: Some(wgpu::BlendState::ALPHA_BLENDING),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
                compilation_options: wgpu::PipelineCompilationOptions::default(),
            }),
            primitive: wgpu::PrimitiveState {
                topology: wgpu::PrimitiveTopology::TriangleList,
                cull_mode: None,
                ..Default::default()
            },
            depth_stencil: Some(wgpu::DepthStencilState {
                format: wgpu::TextureFormat::Depth32Float,
                depth_write_enabled: true,
                depth_compare: wgpu::CompareFunction::Less,
                stencil: wgpu::StencilState::default(),
                bias: wgpu::DepthBiasState::default(),
            }),
            multisample: wgpu::MultisampleState::default(),
            multiview: None,
            cache: None,
        });
        let light_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("oxide_gfx_inst_light_buf"),
            size: std::mem::size_of::<LightRig>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let light_bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("oxide_gfx_inst_light_bg"),
            layout: &light_layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: light_buffer.as_entire_binding(),
            }],
        });
        let instance_capacity = 256;
        let instance_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("oxide_gfx_inst_buf"),
            size: (instance_capacity * std::mem::size_of::<MeshInstance>()) as u64,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        Self {
            render_pipeline,
            light_buffer,
            light_bind_group,
            instance_buffer,
            instance_capacity,
        }
    }

    pub fn update_light(&self, queue: &wgpu::Queue, rig: &LightRig) {
        queue.write_buffer(&self.light_buffer, 0, bytemuck::bytes_of(rig));
    }

    pub fn upload_instances(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        instances: &[MeshInstance],
    ) {
        if instances.len() > self.instance_capacity {
            self.instance_capacity = instances.len().next_power_of_two();
            self.instance_buffer = device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("oxide_gfx_inst_buf"),
                size: (self.instance_capacity * std::mem::size_of::<MeshInstance>()) as u64,
                usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            });
        }
        if !instances.is_empty() {
            queue.write_buffer(&self.instance_buffer, 0, bytemuck::cast_slice(instances));
        }
    }

    pub fn draw_mesh<'a>(
        &'a self,
        pass: &mut wgpu::RenderPass<'a>,
        camera_bind_group: &'a wgpu::BindGroup,
        mesh: &'a GpuModelMesh,
        instance_range: std::ops::Range<u32>,
    ) {
        if mesh.index_count == 0 || instance_range.is_empty() {
            return;
        }
        pass.set_pipeline(&self.render_pipeline);
        pass.set_bind_group(0, camera_bind_group, &[]);
        pass.set_bind_group(1, &self.light_bind_group, &[]);
        pass.set_vertex_buffer(0, mesh.vertex_buffer.slice(..));
        pass.set_vertex_buffer(1, self.instance_buffer.slice(..));
        pass.set_index_buffer(mesh.index_buffer.slice(..), wgpu::IndexFormat::Uint32);
        pass.draw_indexed(0..mesh.index_count, 0, instance_range);
    }
}
