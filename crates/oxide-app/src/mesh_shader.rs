//! wgpu 3D viewport shader (H2H-PLAN Phase B1) — the interactive 3D
//! board surface mounted when the PCB canvas flips to `'3'` mode.
//!
//! CLEAN ROOM DECLARATION
//! This module was written without reference to GPL-licensed software.
//! Sources: iced/wgpu public docs, glam camera conventions, glTF 2.0.
//!
//! The mesh comes from `oxide_renderer::pcb3d::build_board_mesh` (the
//! same stackup extrusion `oxide-cli render` uses) and draws through
//! `oxide_gfx::pipeline::mesh::MeshPipeline` on iced's wgpu device —
//! the single renderer stack (AGENTS.md §1: the 3D path adds no second
//! one). Orbit (drag), zoom (wheel) and pan (shift+drag) state lives on
//! the canvas widget's `State`; the app view mirrors it here each frame
//! and rebuilds only the camera uniform, so an orbit frame is ~64 bytes
//! of GPU writes plus a draw — the `3d_frame_orbit` bench measures
//! exactly this and the p99 gate is < 16 ms (60 fps).
//!
//! Why `draw` returns `false`: iced's shared shader pass has **no depth
//! attachment** (`iced_wgpu-0.14.0/src/lib.rs` builds every pass with
//! `depth_stencil_attachment: None`), and a board mesh without depth
//! occlusion reads as flat cardboard. `render` therefore ends iced's
//! pass and opens its own with a `Depth32Float` attachment cached on the
//! pipeline slot.

use std::sync::Arc;

use iced::widget::shader::{self, Viewport};
use iced::{Rectangle, mouse};

use oxide_gfx::camera::{CameraGpu, CameraUniform};
use oxide_gfx::pipeline::instanced_mesh::{GpuModelMesh, InstancedMeshPipeline, MeshInstance};
use oxide_gfx::pipeline::mesh::{LightRig, MeshData, MeshPipeline, MeshVertex};
use oxide_gfx::pipeline::pcb_slab::{PcbSlabPipeline, Stackup25dUniform};
use oxide_gfx::wgpu;

use crate::app::Message;

/// The orbit camera handed to the shader each frame (H2H-PLAN B1:
/// orbit/pan/zoom).
///
/// `yaw`/`pitch` in radians (pitch clamped 0.15..1.45 by the canvas so
/// the view never degenerates), `zoom` a distance factor (wheel),
/// `centre` the look-at point in mm, `extent` the board's larger XY
/// span in mm (framing distance = extent × 1.35 × zoom).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Camera3d {
    pub yaw: f32,
    pub pitch: f32,
    pub zoom: f32,
    pub centre: [f32; 3],
    pub extent: f32,
}

impl Camera3d {
    /// The eye position implied by this camera state — also the camera
    /// light's position (`--light-camera` parity in the CLI rig).
    pub fn eye(&self) -> [f32; 3] {
        let dir = [
            self.pitch.cos() * self.yaw.cos(),
            self.pitch.cos() * self.yaw.sin(),
            self.pitch.sin(),
        ];
        let dist = self.extent.max(1.0) * 1.35 * self.zoom.max(0.1);
        [
            self.centre[0] + dir[0] * dist,
            self.centre[1] + dir[1] * dist,
            self.centre[2] + dir[2] * dist,
        ]
    }

    /// The perspective projection for this camera (40° FOV — the same
    /// value `oxide-cli render` and the bench use).
    pub fn camera_uniform(&self, viewport_px: [f32; 2]) -> CameraUniform {
        CameraUniform::perspective(
            viewport_px,
            oxide_gfx::glam::Vec3::from(self.eye()),
            oxide_gfx::glam::Vec3::from(self.centre),
            40.0f32.to_radians(),
        )
    }
}

/// The `shader::Program` mounted by the app view in 3D mode. Holds the
/// built mesh (shared by `Arc` refcount with the canvas cache — building
/// the primitive each frame is a refcount bump, not a deep copy) plus
/// the orbit camera + light rig for this frame.
/// CPU-side textured slab payload (P3): geometry + top/bottom PBR
/// atlases baked once per board generation, uploaded in `prepare`.
#[derive(Debug, Clone)]
pub struct SlabUpload {
    pub vertices: Vec<oxide_gfx::pipeline::pcb_slab::SlabVertex>,
    pub indices: Vec<u32>,
    pub width: u32,
    pub height: u32,
    pub top_albedo: Vec<u8>,
    pub top_mr: Vec<u8>,
    pub bot_albedo: Vec<u8>,
    pub bot_mr: Vec<u8>,
}

impl SlabUpload {
    /// Bake the slab for `board` (2048px-capped atlases). Vertices are
    /// pushed 0.02mm outward in Z so the slab faces never sit coplanar
    /// with the extruded substrate in `build_board_mesh` (z-fighting).
    /// Returns `None` when the board has no bounds or the two faces
    /// bake at different resolutions (the pipeline takes one extent).
    pub fn from_board(board: &oxide_types::pcb::PcbBoard) -> Option<Arc<Self>> {
        use oxide_renderer::pcb3d::surface_atlas::{BoardFace, build_textured_slab_mesh};
        let mut slab = build_textured_slab_mesh(board)?;
        for v in &mut slab.vertices {
            v.position[2] += if v.position[2] >= 0.0 { 0.02 } else { -0.02 };
        }
        let top = bake_face_atlas(board, BoardFace::Top)?;
        let bot = bake_face_atlas(board, BoardFace::Bottom)?;
        if top.width != bot.width || top.height != bot.height {
            return None;
        }
        Some(Arc::new(Self {
            vertices: slab.vertices,
            indices: slab.indices,
            width: top.width,
            height: top.height,
            top_albedo: top.rgba,
            top_mr: top.mr_rgba,
            bot_albedo: bot.rgba,
            bot_mr: bot.mr_rgba,
        }))
    }
}

fn bake_face_atlas(
    board: &oxide_types::pcb::PcbBoard,
    face: oxide_renderer::pcb3d::surface_atlas::BoardFace,
) -> Option<oxide_renderer::pcb3d::surface_atlas::BoardSurfaceAtlas> {
    oxide_renderer::pcb3d::surface_atlas::BoardSurfaceAtlas::bake(board, face, 2048)
}

/// CPU-side instanced model payload (P3 plumbing; populated from
/// staged runtime models now, STEP/GLB streaming in P4): one unique
/// mesh + its instance transforms.
#[derive(Debug, Clone)]
pub struct InstancedUpload {
    pub vertices: Vec<MeshVertex>,
    pub indices: Vec<u32>,
    pub instances: Vec<MeshInstance>,
}

pub struct MeshShaderProgram {
    mesh: Arc<MeshData>,
    generation: Option<u64>,
    camera: Camera3d,
    light: LightRig,
    stackup_25d: Stackup25dUniform,
    slab: Option<Arc<SlabUpload>>,
    instances: Vec<Arc<InstancedUpload>>,
}

impl MeshShaderProgram {
    pub fn new(
        mesh: Arc<MeshData>,
        generation: Option<u64>,
        camera: Camera3d,
        light: LightRig,
    ) -> Self {
        Self {
            mesh,
            generation,
            camera,
            light,
            stackup_25d: Stackup25dUniform::default(),
            slab: None,
            instances: Vec::new(),
        }
    }

    /// Attach live 2.5D stackup cut-plane & opacity state.
    pub fn with_stackup_25d(mut self, stackup_25d: Stackup25dUniform) -> Self {
        self.stackup_25d = stackup_25d;
        self
    }

    /// Attach the textured slab payload (drawn under the extruded
    /// mesh bodies; absent = plain mesh preview).
    pub fn with_slab(mut self, slab: Option<Arc<SlabUpload>>) -> Self {
        self.slab = slab;
        self
    }

    /// Attach instanced model payloads (one draw per entry).
    pub fn with_instances(mut self, instances: Vec<Arc<InstancedUpload>>) -> Self {
        self.instances = instances;
        self
    }
}

impl shader::Program<crate::library::messages::LibraryMessage> for MeshShaderProgram {
    type State = ();
    type Primitive = MeshPrimitive;

    fn draw(
        &self,
        _state: &Self::State,
        _cursor: mouse::Cursor,
        _bounds: Rectangle,
    ) -> Self::Primitive {
        MeshPrimitive {
            mesh: Arc::clone(&self.mesh),
            generation: self.generation,
            camera: self.camera,
            light: self.light,
            stackup_25d: self.stackup_25d,
            slab: self.slab.clone(),
            instances: self.instances.clone(),
        }
    }
}

impl shader::Program<Message> for MeshShaderProgram {
    type State = ();
    type Primitive = MeshPrimitive;

    fn draw(
        &self,
        _state: &Self::State,
        _cursor: mouse::Cursor,
        _bounds: Rectangle,
    ) -> Self::Primitive {
        MeshPrimitive {
            mesh: Arc::clone(&self.mesh),
            generation: self.generation,
            camera: self.camera,
            light: self.light,
            stackup_25d: self.stackup_25d,
            slab: self.slab.clone(),
            instances: self.instances.clone(),
        }
    }
}

/// One frame's worth of 3D viewport: the mesh, the orbit camera, the
/// light rig. [`shader::Primitive::draw`] returns `false` so iced hands
/// the encoder to [`render`](Self::render), which opens a depth-attached
/// pass (iced's own passes carry none — see the module docs).
#[derive(Debug)]
pub struct MeshPrimitive {
    pub mesh: Arc<MeshData>,
    pub generation: Option<u64>,
    pub camera: Camera3d,
    pub light: LightRig,
    pub stackup_25d: Stackup25dUniform,
    pub slab: Option<Arc<SlabUpload>>,
    pub instances: Vec<Arc<InstancedUpload>>,
}

/// The pipeline slot for [`MeshPrimitive`]: camera + mesh pipelines,
/// the cached depth texture, and the upload generation gate. iced keys
/// one of these per primitive `TypeId`, process-wide — the same sharing
/// contract [`crate::scene_shader::ScenePipeline`] documents.
pub struct Mesh3dPipeline {
    camera: CameraGpu,
    mesh: MeshPipeline,
    slab: PcbSlabPipeline,
    instanced: InstancedMeshPipeline,
    /// `(width, height, texture)` — recreated when the surface resizes.
    depth: Option<(u32, u32, wgpu::Texture)>,
    /// Mesh generation resident in the vertex/index buffers (upload
    /// gate — identical to the scene path's contract).
    uploaded_generation: Option<u64>,
    /// GPU-resident instanced meshes for the resident generation
    /// (rebuilt when the gate flips; instance buffers are shared —
    /// see `prepare`).
    resident_models: Vec<GpuModelMesh>,
    resident_instance_counts: Vec<u32>,
}

impl shader::Pipeline for Mesh3dPipeline {
    fn new(device: &wgpu::Device, queue: &wgpu::Queue, format: wgpu::TextureFormat) -> Self {
        // The camera bind-group layout is shared by the mesh pipeline's
        // group 0 (same pattern as ScenePipeline::new).
        let camera = CameraGpu::new(device, CameraUniform::ortho([1.0, 1.0], [0.0, 0.0], 1.0));
        let mesh = MeshPipeline::new(device, format, camera.bind_group_layout());
        let slab = PcbSlabPipeline::new(device, format, camera.bind_group_layout());
        let instanced = InstancedMeshPipeline::new(device, format, camera.bind_group_layout());
        let mut pipeline = Self {
            camera,
            mesh,
            slab,
            instanced,
            depth: None,
            uploaded_generation: None,
            resident_models: Vec::new(),
            resident_instance_counts: Vec::new(),
        };
        // Seed the default light rig so a frame rendered before any
        // `set_light_rig` call still shades deterministically.
        pipeline.mesh.set_light_rig(queue, &LightRig::default());
        pipeline
            .slab
            .update_uniforms(queue, &LightRig::default(), &Stackup25dUniform::default());
        pipeline.instanced.update_light(queue, &LightRig::default());
        pipeline
    }
}

impl shader::Primitive for MeshPrimitive {
    type Pipeline = Mesh3dPipeline;

    fn prepare(
        &self,
        pipeline: &mut Self::Pipeline,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        bounds: &Rectangle,
        viewport: &Viewport,
    ) {
        let dpi = viewport.scale_factor();
        let vp_px = [bounds.width * dpi, bounds.height * dpi];

        // The camera changes on every orbit frame — always refresh it.
        // `vp_px` is the primitive's physical size: the projection's
        // aspect must match the clip bounds the pass viewport maps to
        // (`render` sets `pass.set_viewport(clip_bounds)`).
        pipeline
            .camera
            .update(queue, self.camera.camera_uniform(vp_px));

        // Light rig: the camera light sits at the eye (B2 `--light-camera`
        // parity); the GUI ships the default rig until a 3D light-rig UI
        // lands.
        let mut light = self.light;
        let eye = self.camera.eye();
        light.cam_pos = [eye[0], eye[1], eye[2], 0.0];
        pipeline.mesh.set_light_rig(queue, &light);
        pipeline
            .slab
            .update_uniforms(queue, &light, &self.stackup_25d);
        pipeline.instanced.update_light(queue, &light);

        // Skip re-uploading identical geometry (generation gate — same
        // contract as `ScenePrimitive::prepare`).
        let geometry_is_current = matches!(
            (self.generation, pipeline.uploaded_generation),
            (Some(current), Some(resident)) if current == resident
        );
        if !geometry_is_current {
            pipeline.mesh.upload(device, queue, &self.mesh);
            // P3: textured slab upload once per generation (no-op
            // draw until atlases land — `PcbSlabPipeline::draw`
            // guards on the atlas bind group).
            if let Some(slab) = &self.slab {
                pipeline
                    .slab
                    .upload_slab(device, queue, &slab.vertices, &slab.indices);
                pipeline.slab.upload_atlases(
                    device,
                    queue,
                    slab.width,
                    slab.height,
                    &slab.top_albedo,
                    &slab.top_mr,
                    &slab.bot_albedo,
                    &slab.bot_mr,
                );
            }
            // P3: instanced model meshes. Instance data is uploaded
            // per model into the shared instance buffer in turn —
            // `draw_mesh` takes a range, and all models here carry
            // exactly one instance each (staged runtime models), so
            // ranges are 0..1 after each upload in `render` order.
            // To keep ranges honest with >1 model, instances are
            // concatenated and ranges tracked cumulatively.
            pipeline.resident_models.clear();
            pipeline.resident_instance_counts.clear();
            let mut all_instances: Vec<MeshInstance> = Vec::new();
            for upload in &self.instances {
                pipeline.resident_models.push(GpuModelMesh::upload(
                    device,
                    queue,
                    &upload.vertices,
                    &upload.indices,
                ));
                pipeline
                    .resident_instance_counts
                    .push(upload.instances.len() as u32);
                all_instances.extend_from_slice(&upload.instances);
            }
            pipeline
                .instanced
                .upload_instances(device, queue, &all_instances);
            pipeline.uploaded_generation = self.generation;
        }

        // Depth texture: the pass's color attachment is the WINDOW's
        // frame target, and both attachments of one pass must share an
        // extent — so the depth texture matches the window's physical
        // size, not the primitive's bounds. Recreated on resize.
        let w = viewport.physical_width();
        let h = viewport.physical_height();
        let needs_depth = pipeline
            .depth
            .as_ref()
            .map(|(dw, dh, _)| *dw != w || *dh != h)
            .unwrap_or(true);
        if needs_depth {
            let depth = device.create_texture(&wgpu::TextureDescriptor {
                label: Some("oxide_3d_viewport_depth"),
                size: wgpu::Extent3d {
                    width: w,
                    height: h,
                    depth_or_array_layers: 1,
                },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: wgpu::TextureFormat::Depth32Float,
                usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
                view_formats: &[],
            });
            pipeline.depth = Some((w, h, depth));
        }
    }

    /// `false` — the mesh needs a depth attachment iced's shared pass
    /// does not provide, so [`render`](Self::render) opens its own.
    fn draw(&self, _pipeline: &Self::Pipeline, _render_pass: &mut wgpu::RenderPass<'_>) -> bool {
        false
    }

    fn render(
        &self,
        pipeline: &Self::Pipeline,
        encoder: &mut wgpu::CommandEncoder,
        target: &wgpu::TextureView,
        clip_bounds: &Rectangle<u32>,
    ) {
        let Some((_w, _h, depth)) = pipeline.depth.as_ref() else {
            // prepare always runs first; a missing depth texture means
            // this frame has no depth to test against — draw without one
            // rather than panic the render thread.
            return;
        };
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("oxide_3d_viewport_pass"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: target,
                resolve_target: None,
                depth_slice: None,
                // Load — the CPU canvas below painted the background
                // (and the badge above it is a later stack layer); the
                // mesh composites over what is already there.
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Load,
                    store: wgpu::StoreOp::Store,
                },
            })],
            depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                view: &depth.create_view(&wgpu::TextureViewDescriptor::default()),
                depth_ops: Some(wgpu::Operations {
                    load: wgpu::LoadOp::Clear(1.0),
                    store: wgpu::StoreOp::Discard,
                }),
                stencil_ops: None,
            }),
            timestamp_writes: None,
            occlusion_query_set: None,
        });
        pass.set_viewport(
            clip_bounds.x as f32,
            clip_bounds.y as f32,
            clip_bounds.width as f32,
            clip_bounds.height as f32,
            0.0,
            1.0,
        );
        pass.set_scissor_rect(
            clip_bounds.x,
            clip_bounds.y,
            clip_bounds.width,
            clip_bounds.height,
        );
        // P3 draw order: textured slab (substrate skin) first, then
        // instanced component models, then the extruded mesh bodies
        // (copper, vias, footprint volumes) on top. Both slab and
        // instanced draws no-op safely when nothing was uploaded.
        pipeline.slab.draw(&mut pass, pipeline.camera.bind_group());
        let mut start = 0u32;
        for (model, count) in pipeline
            .resident_models
            .iter()
            .zip(pipeline.resident_instance_counts.iter())
        {
            pipeline.instanced.draw_mesh(
                &mut pass,
                pipeline.camera.bind_group(),
                model,
                start..start + count,
            );
            start += count;
        }
        pipeline.mesh.draw(&mut pass, pipeline.camera.bind_group());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The orbit camera's eye sits `extent × 1.35 × zoom` from the
    /// centre along the yaw/pitch direction — the same framing
    /// `oxide-cli render` and the `3d_frame_orbit` bench use. Pin the
    /// algebra so a camera refactor cannot silently change framing.
    #[test]
    fn camera3d_eye_follows_yaw_pitch_zoom() {
        let camera = Camera3d {
            yaw: 0.0,
            pitch: 0.0,
            zoom: 1.0,
            centre: [10.0, 20.0, 0.0],
            extent: 100.0,
        };
        // yaw=0, pitch=0 → eye on +X: centre + [1,0,0] × 135 = [145, 20, 0].
        let eye = camera.eye();
        assert!((eye[0] - 145.0).abs() < 1e-4, "eye x = {}", eye[0]);
        assert!((eye[1] - 20.0).abs() < 1e-4, "eye y = {}", eye[1]);
        assert!(eye[2].abs() < 1e-4, "eye z = {}", eye[2]);

        // Zoom 2× doubles the distance (135 → 270); yaw 90° swings it to +Y.
        let zoomed = Camera3d {
            zoom: 2.0,
            ..camera
        };
        let eye = zoomed.eye();
        assert!((eye[0] - 280.0).abs() < 1e-3, "zoomed eye x = {}", eye[0]);
        let turned = Camera3d {
            yaw: std::f32::consts::FRAC_PI_2,
            ..camera
        };
        let eye = turned.eye();
        assert!((eye[0] - 10.0).abs() < 1e-3, "turned eye x = {}", eye[0]);
        assert!((eye[1] - 155.0).abs() < 1e-3, "turned eye y = {}", eye[1]);
    }

    /// The primitive's `draw` must return `false` — iced's shared pass
    /// carries no depth attachment, and the mesh needs one. A future
    /// edit that "optimises" this to `true` flattens the board.
    #[test]
    fn mesh_primitive_draw_returns_false_so_render_owns_the_depth_pass() {
        // Source scan: the impl's `draw` body returns false.
        let src = include_str!("mesh_shader.rs");
        let start = src
            .find("fn draw(&self, _pipeline: &Self::Pipeline")
            .expect("MeshPrimitive::draw moved — update this guard");
        let body = &src[start..start + 200];
        assert!(
            body.contains("false"),
            "MeshPrimitive::draw must return false (depth pass lives in render): {body}"
        );
    }
}

#[cfg(test)]
mod slab_tests {
    use super::*;
    use oxide_types::pcb::PcbBoard;
    use oxide_types::schematic::Point;

    #[test]
    fn slab_upload_bakes_matching_atlases_and_offsets_z() {
        let board = PcbBoard {
            outline: vec![
                Point::new(0.0, 0.0),
                Point::new(20.0, 0.0),
                Point::new(20.0, 10.0),
                Point::new(0.0, 10.0),
            ],
            thickness: 1.6,
            ..Default::default()
        };
        let slab = SlabUpload::from_board(&board).expect("slab bake");
        assert!(slab.width >= 16 && slab.height >= 16);
        let px = (slab.width * slab.height * 4) as usize;
        assert_eq!(slab.top_albedo.len(), px);
        assert_eq!(slab.top_mr.len(), px);
        assert_eq!(slab.bot_albedo.len(), px);
        assert_eq!(slab.bot_mr.len(), px);
        assert_eq!(slab.indices.len(), 36);
        // Z expanded outward by 0.02 (top 0.8 -> 0.82).
        let top_z = slab
            .vertices
            .iter()
            .map(|v| v.position[2])
            .fold(f32::MIN, f32::max);
        assert!((top_z - 0.82).abs() < 1e-6, "top_z={top_z}");
        assert!(slab.top_albedo.iter().any(|b| b != &0), "albedo not blank");
    }

    #[test]
    fn trs_instance_places_translation_in_last_column() {
        let inst = oxide_gfx::pipeline::instanced_mesh::MeshInstance::from_trs(
            [5.0, -3.0, 2.5],
            [0.0, 0.0, 0.0],
            [1.0, 1.0, 1.0],
            [1.0, 1.0, 1.0, 1.0],
        );
        assert_eq!(inst.model_3, [5.0, -3.0, 2.5, 1.0]);
        let scaled = oxide_gfx::pipeline::instanced_mesh::MeshInstance::from_trs(
            [0.0, 0.0, 0.0],
            [0.0, 0.0, 0.0],
            [2.0, 3.0, 4.0],
            [1.0; 4],
        );
        assert_eq!(scaled.model_0[0], 2.0);
        assert_eq!(scaled.model_1[1], 3.0);
        assert_eq!(scaled.model_2[2], 4.0);
    }
}
