//! 3D mesh pipeline — extruded board geometry for the wgpu 3D view
//! (PLAN Phase 1) and headless `oxide-cli render`.
//!
//! CLEAN ROOM DECLARATION
//! This module was written without reference to GPL-licensed software.
//! Sources: wgpu/WGSL public docs, glTF 2.0 coordinate conventions.

use crate::shader;

/// One shaded 3D vertex: position in mm, unit normal, RGBA colour.
///
/// `position` is a `vec3` — unlike every 2D pipeline here, board 3D needs
/// the Z axis (stackup extrusion). The stride (40 bytes) matches the
/// `VertexBufferLayout` built in [`MeshPipeline::new`].
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, bytemuck::Pod, bytemuck::Zeroable)]
pub struct MeshVertex {
    pub position: [f32; 3],
    pub normal: [f32; 3],
    pub color: [f32; 4],
}

/// Light-rig uniform for the mesh fragment stage (H2H-PLAN B2 — KiCad
/// `pcb render` `--light-top/bottom/side/camera` parity).
///
/// Four coloured lights, each a `vec4`: rgb colour × master intensity
/// in `.a` (0 = disabled). Directions are derived on the CPU side —
/// `top_dir` from the mesh's Z-up convention, `side_dir` from
/// `--light-side-elevation`, `cam_pos` from the render's eye.
///
/// The default rig carries every intensity at 0, so shading falls back
/// to the base two-sided Lambert (`0.35 + 0.65·|n·key|`) and existing
/// renders stay byte-identical.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, bytemuck::Pod, bytemuck::Zeroable)]
pub struct LightRig {
    /// `--light-top` — Z+ light.
    pub top: [f32; 4],
    /// `--light-bottom` — Z− light.
    pub bottom: [f32; 4],
    /// `--light-side` — `--light-side-elevation`-oriented X+ light.
    pub side: [f32; 4],
    /// `--light-camera` — eye-position light.
    pub cam: [f32; 4],
    /// Top-light direction (xyz used, w pad). Default Z-up.
    pub top_dir: [f32; 4],
    /// Side-light direction (xyz used, w pad). Default 60° elevation.
    pub side_dir: [f32; 4],
    /// Eye position in mesh space (xyz used, w pad) — camera light.
    pub cam_pos: [f32; 4],
    /// Fixed key-light direction (xyz used, w pad), normalised.
    pub key_dir: [f32; 4],
}

impl Default for LightRig {
    fn default() -> Self {
        // Key direction = the shader's historical fixed light
        // (0.4, 0.65, 0.75), pre-normalised so `normalize()` in WGSL is
        // idempotent and the default look is byte-identical.
        let key = [0.4f32, 0.65, 0.75];
        let len = (key[0] * key[0] + key[1] * key[1] + key[2] * key[2]).sqrt();
        let key_dir = [key[0] / len, key[1] / len, key[2] / len, 0.0];
        // 60° elevation on +X: (cos 60°, 0, sin 60°).
        let el = 60.0f32.to_radians();
        let side_dir = [el.cos(), 0.0, el.sin(), 0.0];
        Self {
            top: [0.0; 4],
            bottom: [0.0; 4],
            side: [0.0; 4],
            cam: [0.0; 4],
            top_dir: [0.0, 0.0, 1.0, 0.0],
            side_dir,
            cam_pos: [0.0; 4],
            key_dir,
        }
    }
}

/// wgpu render pipeline for [`MeshVertex`] triangle lists.
///
/// Depth-tested (`Depth32Float`, `Less`) with two-sided shading
/// (`cull_mode: None` + `abs(dot)` in the fragment stage) so free-orbit
/// board views never show inside-out copper. Upload is grow-only: a
/// buffer is recreated (never shrunk) when a larger mesh arrives.
pub struct MeshPipeline {
    render_pipeline: wgpu::RenderPipeline,
    vertex_buffer: wgpu::Buffer,
    vertex_capacity: usize,
    vertex_count: u32,
    index_buffer: wgpu::Buffer,
    index_capacity: usize,
    index_count: u32,
    /// Light-rig uniform (binding 1) — B2 `--light-*` parity.
    light_buffer: wgpu::Buffer,
    light_bind_group: wgpu::BindGroup,
}

impl MeshPipeline {
    pub fn new(
        device: &wgpu::Device,
        target_format: wgpu::TextureFormat,
        camera_bind_group_layout: &wgpu::BindGroupLayout,
    ) -> Self {
        let shader_module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("oxide_gfx_mesh_shader"),
            source: wgpu::ShaderSource::Wgsl(shader::MESH_WGSL.into()),
        });

        let light_bind_group_layout =
            device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: Some("oxide_gfx_mesh_light_layout"),
                entries: &[wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: wgpu::BufferSize::new(
                            std::mem::size_of::<LightRig>() as u64
                        ),
                    },
                    count: None,
                }],
            });

        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("oxide_gfx_mesh_pipeline_layout"),
            bind_group_layouts: &[camera_bind_group_layout, &light_bind_group_layout],
            push_constant_ranges: &[],
        });

        let render_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("oxide_gfx_mesh_pipeline"),
            layout: Some(&pipeline_layout),
            vertex: wgpu::VertexState {
                module: &shader_module,
                entry_point: Some("vs_main"),
                compilation_options: wgpu::PipelineCompilationOptions::default(),
                buffers: &[wgpu::VertexBufferLayout {
                    array_stride: std::mem::size_of::<MeshVertex>() as wgpu::BufferAddress,
                    step_mode: wgpu::VertexStepMode::Vertex,
                    attributes: &[
                        wgpu::VertexAttribute {
                            offset: 0,
                            shader_location: 0,
                            format: wgpu::VertexFormat::Float32x3,
                        },
                        wgpu::VertexAttribute {
                            offset: 12,
                            shader_location: 1,
                            format: wgpu::VertexFormat::Float32x3,
                        },
                        wgpu::VertexAttribute {
                            offset: 24,
                            shader_location: 2,
                            format: wgpu::VertexFormat::Float32x4,
                        },
                    ],
                }],
            },
            primitive: wgpu::PrimitiveState {
                topology: wgpu::PrimitiveTopology::TriangleList,
                strip_index_format: None,
                front_face: wgpu::FrontFace::Ccw,
                cull_mode: None,
                unclipped_depth: false,
                polygon_mode: wgpu::PolygonMode::Fill,
                conservative: false,
            },
            depth_stencil: Some(wgpu::DepthStencilState {
                format: wgpu::TextureFormat::Depth32Float,
                depth_write_enabled: true,
                depth_compare: wgpu::CompareFunction::Less,
                stencil: wgpu::StencilState::default(),
                bias: wgpu::DepthBiasState::default(),
            }),
            multisample: wgpu::MultisampleState::default(),
            fragment: Some(wgpu::FragmentState {
                module: &shader_module,
                entry_point: Some("fs_main"),
                compilation_options: wgpu::PipelineCompilationOptions::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format: target_format,
                    blend: Some(wgpu::BlendState::ALPHA_BLENDING),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            multiview: None,
            cache: None,
        });

        let vertex_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("oxide_gfx_mesh_vertices"),
            size: std::mem::size_of::<MeshVertex>() as wgpu::BufferAddress,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let index_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("oxide_gfx_mesh_indices"),
            size: 4,
            usage: wgpu::BufferUsages::INDEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });

        let light_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("oxide_gfx_mesh_light_rig"),
            size: std::mem::size_of::<LightRig>() as wgpu::BufferAddress,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let light_bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("oxide_gfx_mesh_light_bind_group"),
            layout: &light_bind_group_layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: light_buffer.as_entire_binding(),
            }],
        });

        Self {
            render_pipeline,
            vertex_buffer,
            vertex_capacity: 1,
            vertex_count: 0,
            index_buffer,
            index_capacity: 1,
            index_count: 0,
            light_buffer,
            light_bind_group,
        }
    }

    /// Grow-and-write `vertices`/`indices` into the pipeline's buffers.
    /// Buffers are recreated only when the existing capacity is exceeded,
    /// so per-frame uploads of a static mesh reuse their allocations.
    pub fn upload(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, mesh: &MeshData) {
        let vbytes = mesh.vertices.len() * std::mem::size_of::<MeshVertex>();
        if vbytes > self.vertex_capacity {
            self.vertex_buffer = device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("oxide_gfx_mesh_vertices"),
                size: vbytes.max(std::mem::size_of::<MeshVertex>()) as wgpu::BufferAddress,
                usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            });
            self.vertex_capacity = vbytes.max(std::mem::size_of::<MeshVertex>());
        }
        if !mesh.vertices.is_empty() {
            queue.write_buffer(&self.vertex_buffer, 0, bytemuck::cast_slice(&mesh.vertices));
        }
        let ibytes = mesh.indices.len() * std::mem::size_of::<u32>();
        if ibytes > self.index_capacity {
            self.index_buffer = device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("oxide_gfx_mesh_indices"),
                size: ibytes.max(4) as wgpu::BufferAddress,
                usage: wgpu::BufferUsages::INDEX | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            });
            self.index_capacity = ibytes.max(4);
        }
        if !mesh.indices.is_empty() {
            queue.write_buffer(&self.index_buffer, 0, bytemuck::cast_slice(&mesh.indices));
        }
        self.vertex_count = mesh.vertices.len() as u32;
        self.index_count = mesh.indices.len() as u32;
    }

    /// Draw the uploaded mesh. The pass must provide a `Depth32Float`
    /// depth-stencil attachment matching the pipeline.
    pub fn draw(
        &self,
        render_pass: &mut wgpu::RenderPass<'_>,
        camera_bind_group: &wgpu::BindGroup,
    ) {
        if self.index_count == 0 || self.vertex_count == 0 {
            return;
        }
        render_pass.set_pipeline(&self.render_pipeline);
        render_pass.set_bind_group(0, camera_bind_group, &[]);
        render_pass.set_bind_group(1, &self.light_bind_group, &[]);
        render_pass.set_vertex_buffer(0, self.vertex_buffer.slice(..));
        render_pass.set_index_buffer(self.index_buffer.slice(..), wgpu::IndexFormat::Uint32);
        render_pass.draw_indexed(0..self.index_count, 0, 0..1);
    }

    /// Write a light rig into the pipeline's uniform buffer (B2 —
    /// `--light-top/bottom/side/camera` + `--light-side-elevation`).
    ///
    /// [`LightRig::default`] carries every intensity at 0, so callers
    /// that set nothing keep the base two-sided Lambert look.
    pub fn set_light_rig(&mut self, queue: &wgpu::Queue, rig: &LightRig) {
        queue.write_buffer(&self.light_buffer, 0, bytemuck::bytes_of(rig));
    }

    pub fn vertex_count(&self) -> u32 {
        self.vertex_count
    }

    pub fn index_count(&self) -> u32 {
        self.index_count
    }
}

/// CPU-side triangle mesh: vertices + u32 indices into them.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MeshData {
    pub vertices: Vec<MeshVertex>,
    pub indices: Vec<u32>,
}

impl MeshData {
    pub fn is_empty(&self) -> bool {
        self.vertices.is_empty() || self.indices.is_empty()
    }

    /// Append another mesh, rebasing its indices.
    pub fn extend(&mut self, other: MeshData) {
        let base = self.vertices.len() as u32;
        self.vertices.extend(other.vertices);
        self.indices.extend(other.indices.iter().map(|i| i + base));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mesh_vertex_stride_matches_wgsl_layout() {
        // vs_main reads position (loc 0, Float32x3 @0), normal (loc 1,
        // Float32x3 @12), color (loc 2, Float32x4 @24). A stride or offset
        // drift silently corrupts every draw, so pin the layout here.
        assert_eq!(std::mem::size_of::<MeshVertex>(), 40);
        let v = MeshVertex {
            position: [1.0, 2.0, 3.0],
            normal: [0.0, 0.0, 1.0],
            color: [0.1, 0.2, 0.3, 1.0],
        };
        let bytes = bytemuck::bytes_of(&v);
        assert_eq!(bytes[0..12], bytemuck::bytes_of(&[1.0f32, 2.0, 3.0])[0..12]);
        assert_eq!(
            bytes[24..40],
            bytemuck::bytes_of(&[0.1f32, 0.2, 0.3, 1.0])[0..16]
        );
    }

    #[test]
    fn mesh_extend_rebases_indices() {
        let mk = |n: u32| MeshData {
            vertices: (0..n)
                .map(|i| MeshVertex {
                    position: [i as f32, 0.0, 0.0],
                    normal: [0.0, 0.0, 1.0],
                    color: [1.0, 1.0, 1.0, 1.0],
                })
                .collect(),
            indices: (0..n).collect(),
        };
        let mut a = mk(3);
        a.extend(mk(2));
        assert_eq!(a.vertices.len(), 5);
        assert_eq!(a.indices, vec![0, 1, 2, 3, 4]);
        // Second mesh's indices must point into the first mesh's tail.
        let b = mk(2);
        let mut c = MeshData::default();
        c.extend(b);
        c.extend(mk(3));
        assert_eq!(c.indices, vec![0, 1, 2, 3, 4]);
        // Rebasing is correct: vertices[2..5] belong to the second mesh
        // (positions 0.0, 1.0, 2.0), and indices 2..5 address them.
        assert_eq!(c.vertices[2].position[0], 0.0);
        assert_eq!(c.vertices[4].position[0], 2.0);
    }
}
