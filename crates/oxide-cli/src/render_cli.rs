//! `oxide-cli render` — headless 3D board render to PNG (PLAN Phase 1.6).
//!
//! KiCad `pcb render` parity subset, cleanroom: `--side` (top/bottom/
//! left/right/front/back/iso), `--background` (transparent/opaque),
//! `--width/--height`, `--perspective`. The mesh comes from
//! `oxide_renderer::pcb3d::board_mesh::build_board_mesh` (stackup
//! extrusion: substrate slab, per-layer copper, via barrels) and draws
//! through `oxide_gfx::pipeline::mesh::MeshPipeline` on a headless wgpu
//! device — no window, no surface, CI-friendly.
//!
//! CLEAN ROOM DECLARATION
//! This module was written without reference to GPL-licensed software.
//! Sources: wgpu 27 public docs, glam camera conventions, KiCad 10
//! `pcb render` CLI surface (observed, not decompiled).

use std::path::PathBuf;

use clap::Args;
use oxide_gfx::camera::{CameraGpu, CameraUniform};
use oxide_gfx::pipeline::mesh::MeshPipeline;
use oxide_renderer::pcb3d::{BoardMeshOptions, board_bounds, build_board_mesh};
use oxide_types::pcb::PcbBoard;

/// Render a board's 3D stackup to a PNG image, headless.
#[derive(Args)]
pub struct RenderArgs {
    /// Input board (`.snxpcb`, or JSON).
    #[arg(short, long)]
    pub board: PathBuf,

    /// Output PNG path.
    #[arg(short, long, default_value = "render.png")]
    pub output: PathBuf,

    /// Image width in pixels.
    #[arg(long, default_value_t = 1600)]
    pub width: u32,

    /// Image height in pixels.
    #[arg(long, default_value_t = 900)]
    pub height: u32,

    /// View side: top | bottom | left | right | front | back | iso.
    #[arg(long, default_value = "iso")]
    pub side: String,

    /// Background: transparent (alpha PNG) or opaque (chrome grey).
    #[arg(long, default_value = "transparent")]
    pub background: String,

    /// Use perspective projection instead of orthographic.
    #[arg(long)]
    pub perspective: bool,

    /// Ortho/perspective camera distance factor around the board extent
    /// (KiCad `--zoom` parity: >1 pulls back, <1 zooms in).
    #[arg(long, default_value_t = 1.35)]
    pub zoom: f32,
}

/// Eye direction per `--side`, board-centre relative. `iso` is the
/// classic upper-front-right trimetric.
fn side_direction(side: &str) -> Option<glam::Vec3> {
    let v = match side {
        "top" => glam::vec3(0.0, 0.0, 1.0),
        "bottom" => glam::vec3(0.0, 0.0, -1.0),
        "left" => glam::vec3(-1.0, 0.0, 0.0),
        "right" => glam::vec3(1.0, 0.0, 0.0),
        "front" => glam::vec3(0.0, -1.0, 0.0),
        "back" => glam::vec3(0.0, 1.0, 0.0),
        "iso" => glam::vec3(1.0, -1.0, 1.0).normalize(),
        _ => return None,
    };
    Some(v)
}

/// Up vector that never degenerates against `forward` (look_at fails
/// when up ∥ forward — front/back views need Z-up).
fn pick_up(forward: glam::Vec3) -> glam::Vec3 {
    if forward.abs().dot(glam::Vec3::Y) > 0.99 {
        glam::Vec3::Z
    } else {
        glam::Vec3::Y
    }
}

pub async fn run_render_command(args: RenderArgs) -> Result<(), String> {
    let board = load_render_board(&args.board)?;
    let options = BoardMeshOptions::default();
    let mesh = build_board_mesh(&board, &options);
    if mesh.is_empty() {
        return Err(format!(
            "board {} has no meshable geometry (no outline, footprints, tracks, or vias)",
            args.board.display()
        ));
    }

    // ── Camera framing ────────────────────────────────────────────────
    let viewport = [args.width as f32, args.height as f32];
    let (x0, y0, x1, y1) = board_bounds(&board).ok_or("board has no placed geometry to frame")?;
    let centre = glam::vec3(((x0 + x1) / 2.0) as f32, ((y0 + y1) / 2.0) as f32, 0.0);
    let extent = (((x1 - x0).max(y1 - y0)).max(1.0)) as f32;
    let dir =
        side_direction(&args.side).ok_or_else(|| format!("unknown --side '{}'", args.side))?;
    let dist = extent * args.zoom.max(0.1);
    let eye = centre + dir * dist;

    let camera = if args.perspective {
        // `CameraUniform::perspective` is Y-up; front/back views would
        // degenerate — lift the eye a hair so look_at stays defined.
        let lifted = if args.side == "front" || args.side == "back" {
            eye + glam::Vec3::Z * (dist * 0.02)
        } else {
            eye
        };
        CameraUniform::perspective(viewport, lifted, centre, 40.0f32.to_radians())
    } else {
        // Exact ortho: project the board's bounding-box corners into
        // view space and frame whatever they cover (+5% margin).
        let view = glam::camera::rh::view::look_at_mat4(eye, centre, pick_up(-dir));
        let mut min_x = f32::MAX;
        let mut min_y = f32::MAX;
        let mut max_x = f32::MIN;
        let mut max_y = f32::MIN;
        for cx in [x0 as f32, x1 as f32] {
            for cy in [y0 as f32, y1 as f32] {
                for cz in [
                    -board.thickness.max(0.1) as f32 / 2.0,
                    board.thickness.max(0.1) as f32 / 2.0,
                ] {
                    let p = view.project_point3(glam::vec3(cx, cy, cz));
                    min_x = min_x.min(p.x);
                    max_x = max_x.max(p.x);
                    min_y = min_y.min(p.y);
                    max_y = max_y.max(p.y);
                }
            }
        }
        let margin = 1.05;
        let half_w = ((max_x - min_x) / 2.0 * margin).max(0.5);
        let half_h = ((max_y - min_y) / 2.0 * margin).max(0.5);
        let mid_x = (min_x + max_x) / 2.0;
        let mid_y = (min_y + max_y) / 2.0;
        if std::env::var("OXIDE_RENDER_DEBUG").is_ok() {
            eprintln!(
                "[render-debug] eye={eye:?} centre={centre:?} dist={dist} extent={extent} \
                 mid=({mid_x},{mid_y}) half=({half_w},{half_h}) \
                 min=({min_x},{min_y}) max=({max_x},{max_y})"
            );
        }
        CameraUniform {
            // glam's rh-opengl ortho takes SIGNED view-space Z (same
            // convention as `CameraUniform::ortho`'s `-1.0` near): the
            // visible range is `[near, far]` directly, not distances.
            view_proj: (glam::camera::rh::proj::opengl::orthographic(
                mid_x - half_w,
                mid_x + half_w,
                mid_y - half_h,
                mid_y + half_h,
                -(dist * 3.0 + extent * 2.0),
                dist * 3.0 + extent * 2.0,
            ) * view)
                .to_cols_array_2d(),
            viewport,
            mm_per_px: 0.0,
            min_stroke_px: 0.0,
            min_radius_px: 0.0,
            _pad: [0.0; 3],
        }
    };

    // ── Headless device (debug_pass pattern: no surface, downlevel) ───
    let instance = wgpu::Instance::default();
    let adapter = instance
        .request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::LowPower,
            compatible_surface: None,
            force_fallback_adapter: false,
        })
        .await
        .map_err(|e| format!("no GPU adapter: {e}"))?;
    let (device, queue) = adapter
        .request_device(&wgpu::DeviceDescriptor {
            label: Some("oxide_cli_render_device"),
            required_features: wgpu::Features::empty(),
            required_limits: wgpu::Limits::downlevel_defaults(),
            experimental_features: wgpu::ExperimentalFeatures::disabled(),
            memory_hints: wgpu::MemoryHints::Performance,
            trace: wgpu::Trace::Off,
        })
        .await
        .map_err(|e| format!("device request failed: {e}"))?;

    let target_format = wgpu::TextureFormat::Bgra8Unorm;
    let texture = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("oxide_cli_render_target"),
        size: wgpu::Extent3d {
            width: args.width,
            height: args.height,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: target_format,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
    });
    let depth = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("oxide_cli_render_depth"),
        size: wgpu::Extent3d {
            width: args.width,
            height: args.height,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Depth32Float,
        // wgpu 27 folded the depth-stencil-attachment usage into
        // RENDER_ATTACHMENT (no separate flag on TextureUsages).
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
        view_formats: &[],
    });

    let camera_gpu = CameraGpu::new(&device, camera);
    let mut pipeline = MeshPipeline::new(&device, target_format, camera_gpu.bind_group_layout());
    pipeline.upload(&device, &queue, &mesh);

    let clear = match args.background.as_str() {
        "opaque" => wgpu::Color {
            // Chrome token (#404040) — DESIGN.md's top-bar surface.
            r: 0.251,
            g: 0.251,
            b: 0.251,
            a: 1.0,
        },
        _ => wgpu::Color {
            r: 0.0,
            g: 0.0,
            b: 0.0,
            a: 0.0,
        },
    };

    let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
        label: Some("oxide_cli_render_encoder"),
    });
    {
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("oxide_cli_render_pass"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: &texture.create_view(&wgpu::TextureViewDescriptor::default()),
                resolve_target: None,
                depth_slice: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(clear),
                    store: wgpu::StoreOp::Store,
                },
            })],
            depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                view: &depth.create_view(&wgpu::TextureViewDescriptor::default()),
                depth_ops: Some(wgpu::Operations {
                    load: wgpu::LoadOp::Clear(1.0),
                    store: wgpu::StoreOp::Store,
                }),
                stencil_ops: None,
            }),
            timestamp_writes: None,
            occlusion_query_set: None,
        });
        pipeline.draw(&mut pass, camera_gpu.bind_group());
    }
    queue.submit([encoder.finish()]);

    // ── Readback → PNG ────────────────────────────────────────────────
    // wgpu requires `bytes_per_row` to be a multiple of
    // COPY_BYTES_PER_ROW_ALIGNMENT (256) — pad the row stride and read
    // back with that stride.
    let row_bytes = (args.width * 4).next_multiple_of(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT);
    let byte_len = row_bytes as u64 * (args.height as u64);
    let readback = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("oxide_cli_render_readback"),
        size: byte_len,
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
        label: Some("oxide_cli_readback_encoder"),
    });
    encoder.copy_texture_to_buffer(
        wgpu::TexelCopyTextureInfo {
            texture: &texture,
            mip_level: 0,
            origin: wgpu::Origin3d::ZERO,
            aspect: wgpu::TextureAspect::All,
        },
        wgpu::TexelCopyBufferInfo {
            buffer: &readback,
            layout: wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(row_bytes),
                rows_per_image: Some(args.height),
            },
        },
        wgpu::Extent3d {
            width: args.width,
            height: args.height,
            depth_or_array_layers: 1,
        },
    );
    queue.submit([encoder.finish()]);

    let slice = readback.slice(..);
    let (tx, rx) = std::sync::mpsc::channel();
    slice.map_async(wgpu::MapMode::Read, move |result| {
        let _ = tx.send(result);
    });
    let _ = device.poll(wgpu::PollType::Wait {
        submission_index: None,
        timeout: None,
    });
    rx.recv()
        .map_err(|e| format!("map_async channel closed: {e}"))?
        .map_err(|e| format!("readback map failed: {e}"))?;
    let rgba: Vec<u8> = {
        let mapped = slice.get_mapped_range();
        (0..args.height)
            .flat_map(|row| {
                let start = (row * row_bytes) as usize;
                mapped[start..start + (args.width * 4) as usize]
                    .chunks_exact(4)
                    .flat_map(|bgra| [bgra[2], bgra[1], bgra[0], bgra[3]])
                    .collect::<Vec<_>>()
            })
            .collect()
    };
    readback.unmap();
    let image = image::RgbaImage::from_raw(args.width, args.height, rgba)
        .ok_or("readback produced no image")?;
    if let Some(parent) = args.output.parent().filter(|p| !p.as_os_str().is_empty()) {
        let _ = std::fs::create_dir_all(parent);
    }
    image
        .save(&args.output)
        .map_err(|e| format!("PNG save failed: {e}"))?;

    println!(
        "Rendered {} → {} ({}×{}, side={}, {} background, {} verts, {} tris)",
        args.board.display(),
        args.output.display(),
        args.width,
        args.height,
        args.side,
        args.background,
        mesh.vertices.len(),
        mesh.indices.len() / 3
    );
    Ok(())
}

fn load_render_board(path: &PathBuf) -> Result<PcbBoard, String> {
    let content =
        std::fs::read_to_string(path).map_err(|e| format!("read {}: {e}", path.display()))?;
    if let Ok(snx) = oxide_types::format::SnxPcb::parse(&content) {
        return Ok(snx.board);
    }
    serde_json::from_str(&content).map_err(|e| format!("parse {}: {e}", path.display()))
}
