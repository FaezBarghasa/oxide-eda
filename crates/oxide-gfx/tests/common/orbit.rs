//! Shared orbit-frame setup for the B1 judge (`3d_frame_orbit` bench +
//! its tests). Included by both via `#[path]` — one source of truth for
//! what an orbit frame is.
//!
//! CLEAN ROOM DECLARATION
//! This module was written without reference to GPL-licensed software.
//! Sources: wgpu/WGSL public docs, glam camera conventions.

use oxide_gfx::camera::{CameraGpu, CameraUniform};
use oxide_gfx::pipeline::mesh::{LightRig, MeshPipeline};
use oxide_gfx::wgpu;
use oxide_renderer::pcb3d::{BoardMeshOptions, board_bounds, build_board_mesh};

/// The spine board: the 2-layer analog-synth fixture every other gate
/// (DRC T1, CAM T1, startup) measures against.
pub fn spine_board() -> oxide_types::pcb::PcbBoard {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../fixtures/verifiable/real_analog_synth_2layer.snxpcb");
    let content = std::fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("spine board {}: {e}", path.display()));
    oxide_types::format::SnxPcb::parse(&content)
        .expect("spine board parses")
        .board
}

/// Everything an orbit frame needs, built once: headless device, the
/// spine-board mesh uploaded through the real `MeshPipeline`, and the
/// camera state the orbit mutates.
pub struct OrbitState {
    device: wgpu::Device,
    queue: wgpu::Queue,
    pipeline: MeshPipeline,
    camera_gpu: CameraGpu,
    color_texture: wgpu::Texture,
    depth_texture: wgpu::Texture,
    centre: glam::Vec3,
    extent: f32,
    yaw: f32,
    pitch: f32,
}

impl OrbitState {
    pub fn new() -> Self {
        let board = spine_board();
        let (x0, y0, x1, y1) = board_bounds(&board).expect("spine board has placed geometry");
        let centre = glam::vec3(((x0 + x1) / 2.0) as f32, ((y0 + y1) / 2.0) as f32, 0.0);
        let extent = (((x1 - x0).max(y1 - y0)) as f32).max(1.0);

        // Headless device — the render_cli/debug_pass pattern: no
        // surface, downlevel defaults, CI-friendly (lavapipe).
        let instance = wgpu::Instance::default();
        let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::LowPower,
            compatible_surface: None,
            force_fallback_adapter: false,
        }))
        .expect("Vulkan adapter (lavapipe on CI)");
        let (device, queue) = pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor {
            label: Some("bench_3d_orbit_device"),
            required_features: wgpu::Features::empty(),
            required_limits: wgpu::Limits::downlevel_defaults(),
            experimental_features: wgpu::ExperimentalFeatures::disabled(),
            memory_hints: wgpu::MemoryHints::Performance,
            trace: wgpu::Trace::Off,
        }))
        .expect("bench device");

        let viewport = [1280.0f32, 800.0];
        let camera = CameraUniform::perspective(
            viewport,
            centre + glam::vec3(1.0, -1.0, 1.0).normalize() * extent * 1.35,
            centre,
            40.0f32.to_radians(),
        );
        let camera_gpu = CameraGpu::new(&device, camera);
        let mut pipeline = MeshPipeline::new(
            &device,
            wgpu::TextureFormat::Bgra8Unorm,
            camera_gpu.bind_group_layout(),
        );

        let mesh = build_board_mesh(&board, &BoardMeshOptions::default());
        assert!(!mesh.is_empty(), "spine board must mesh");
        pipeline.upload(&device, &queue, &mesh);
        pipeline.set_light_rig(&queue, &LightRig::default());

        let color_texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("bench_3d_orbit_color"),
            size: wgpu::Extent3d {
                width: viewport[0] as u32,
                height: viewport[1] as u32,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Bgra8Unorm,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            view_formats: &[],
        });
        let depth_texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("bench_3d_orbit_depth"),
            size: wgpu::Extent3d {
                width: viewport[0] as u32,
                height: viewport[1] as u32,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Depth32Float,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            view_formats: &[],
        });

        Self {
            device,
            queue,
            pipeline,
            camera_gpu,
            color_texture,
            depth_texture,
            centre,
            extent,
            yaw: std::f32::consts::FRAC_PI_4,
            pitch: 0.615,
        }
    }

    /// One orbit frame: advance yaw 1.5° (240 frames = a full turn),
    /// rebuild the camera uniform, and draw. This is the GUI 3D
    /// viewport's per-pointer-move work, unchanged.
    pub fn orbit_frame(&mut self) {
        self.yaw += 1.5f32.to_radians();
        let dir = glam::vec3(
            self.pitch.cos() * self.yaw.cos(),
            self.pitch.cos() * self.yaw.sin(),
            self.pitch.sin(),
        );
        let eye = self.centre + dir * self.extent * 1.35;
        let camera =
            CameraUniform::perspective([1280.0, 800.0], eye, self.centre, 40.0f32.to_radians());
        self.camera_gpu.update(&self.queue, camera);

        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("bench_3d_orbit_encoder"),
            });
        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("bench_3d_orbit_pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &self
                        .color_texture
                        .create_view(&wgpu::TextureViewDescriptor::default()),
                    resolve_target: None,
                    depth_slice: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color {
                            r: 0.03,
                            g: 0.04,
                            b: 0.07,
                            a: 1.0,
                        }),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &self
                        .depth_texture
                        .create_view(&wgpu::TextureViewDescriptor::default()),
                    depth_ops: Some(wgpu::Operations {
                        load: wgpu::LoadOp::Clear(1.0),
                        store: wgpu::StoreOp::Store,
                    }),
                    stencil_ops: None,
                }),
                timestamp_writes: None,
                occlusion_query_set: None,
            });
            self.pipeline.draw(&mut pass, self.camera_gpu.bind_group());
        }
        self.queue.submit([encoder.finish()]);
    }
}
