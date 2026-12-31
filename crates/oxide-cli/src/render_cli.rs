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
///
/// Flag surface = full parity with KiCad `pcb render` (H2H-PLAN B2):
/// every KiCad flag has an Oxide counterpart (pinned by
/// `render_flag_coverage_matches_kicad`). One deliberate difference:
/// the input board is `--board` rather than a positional argument, so
/// `oxide-cli render --board X --output Y` reads like every other
/// Oxide subcommand. `--side` additionally accepts `iso` (the classic
/// trimetric), which KiCad lacks.
#[derive(Args)]
pub struct RenderArgs {
    /// Input board (`.snxpcb`, or JSON). KiCad: positional INPUT_FILE.
    #[arg(short, long)]
    pub board: PathBuf,

    /// Output PNG path. `${VAR}` expands from `--define-var`.
    #[arg(short, long, default_value = "render.png")]
    pub output: PathBuf,

    /// KiCad `-D/--define-var` parity: override or add project
    /// variables, `key=value`, repeatable. Variables expand in the
    /// output path (`${key}`) and are reported when unused.
    #[arg(short = 'D', long = "define-var")]
    pub define_var: Vec<String>,

    /// KiCad `--variant` parity: variant name(s), repeatable. The
    /// `.snxpcb` format carries no variants yet (they live in the GUI
    /// Assembly Variant panel) — rendering warns and draws the base
    /// design. `${VARIANT}` in the output path expands to the first.
    #[arg(long)]
    pub variant: Vec<String>,

    /// Image width in pixels.
    #[arg(long, default_value_t = 1600)]
    pub width: u32,

    /// Image height in pixels.
    #[arg(long, default_value_t = 900)]
    pub height: u32,

    /// View side: top | bottom | left | right | front | back | iso.
    /// (KiCad lacks `iso`; Oxide adds it.)
    #[arg(long, default_value = "iso")]
    pub side: String,

    /// Background: transparent (alpha PNG), opaque (chrome grey), or
    /// default (transparent for PNG, opaque for JPEG — KiCad rule).
    #[arg(long, default_value = "transparent")]
    pub background: String,

    /// Render quality: basic | high | user | job_settings. Maps to via
    /// barrel tessellation (basic 8, high 24 segments, user /
    /// job_settings 12 — the KiCad default band).
    #[arg(long, default_value = "basic")]
    pub quality: String,

    /// Appearance preset: follow_pcb_editor | follow_plot_settings |
    /// user-defined name. Oxide ships one palette; the two known
    /// presets select it, unknown names warn and fall back.
    #[arg(long, default_value = "follow_plot_settings")]
    pub preset: String,

    /// Use colors defined in the board stackup instead of the preset.
    /// The stackup format carries layer names but no per-layer colors
    /// yet — parses, warns, and renders the preset palette.
    #[arg(long)]
    pub use_board_stackup_colors: bool,

    /// Floor plane beneath the board (KiCad `--floor` parity: floor +
    /// shadows + post-processing). Oxide ships the floor geometry;
    /// shadows land with the light rig.
    #[arg(long)]
    pub floor: bool,

    /// 3D MID DRC (Altium `3DMID_DRC1..3_AD26` parity): tint the
    /// footprint bodies that collide in 3D red — the same collision set
    /// the GUI's wgpu 3D viewport tints (`3DMID_DRC` golden).
    #[arg(long)]
    pub mid_drc: bool,

    /// Use perspective projection instead of orthographic.
    #[arg(long)]
    pub perspective: bool,

    /// Ortho/perspective camera distance factor around the board extent
    /// (KiCad `--zoom` parity: >1 pulls back, <1 zooms in).
    #[arg(long, default_value_t = 1.35)]
    pub zoom: f32,

    /// Pan camera, format 'X,Y,Z' (KiCad units: cm), e.g. '3,0,0'.
    #[arg(long, default_value = "")]
    pub pan: String,

    /// Pivot point relative to the board center in centimeters, format
    /// 'X,Y,Z', e.g. '-10,2,0' — the `--rotate` rotation center.
    #[arg(long, default_value = "")]
    pub pivot: String,

    /// Rotate board, format 'X,Y,Z' degrees, e.g. '-45,0,45' for an
    /// isometric view. Applied around the `--pivot` point.
    #[arg(long, default_value = "")]
    pub rotate: String,

    /// Top light intensity, format 'R,G,B' or a single number (0–1).
    #[arg(long, default_value = "")]
    pub light_top: String,

    /// Bottom light intensity, format 'R,G,B' or a single number (0–1).
    #[arg(long, default_value = "")]
    pub light_bottom: String,

    /// Side light intensity, format 'R,G,B' or a single number (0–1).
    #[arg(long, default_value = "")]
    pub light_side: String,

    /// Camera light intensity, format 'R,G,B' or a single number (0–1).
    #[arg(long, default_value = "")]
    pub light_camera: String,

    /// Side lights elevation angle in degrees (0–90, default 60).
    #[arg(long, default_value_t = 60.0)]
    pub light_side_elevation: f64,

    /// Enable studio 3-point lighting rig (auto-enabled for high/ultra/cinema).
    #[arg(long)]
    pub studio_light: bool,

    /// Render with the pure-Rust BVH ray-tracer (shadows, AO, metallic reflections, ACES).
    #[arg(long)]
    pub raytrace: bool,

    /// Ray-tracer samples per pixel (anti-aliasing + soft shadows).
    #[arg(long, default_value_t = 1)]
    pub spp: u32,

    /// Ray-tracer max recursive reflection bounces.
    #[arg(long, default_value_t = 2)]
    pub bounces: u32,

    /// Ray-tracer ambient occlusion hemisphere samples per pixel.
    #[arg(long, default_value_t = 8)]
    pub ao_samples: u32,
}

/// KiCad light-intensity spec: `'R,G,B'` or a single number (grayscale,
/// 0–1). Returns `[r, g, b, 1.0]`; `None` when the spec is empty or
/// unparseable (the flag was not given).
fn parse_light(spec: &str) -> Option<[f32; 4]> {
    let s = spec.trim();
    if s.is_empty() {
        return None;
    }
    if s.contains(',') {
        let mut it = s.split(',');
        let r: f32 = it.next()?.trim().parse().ok()?;
        let g: f32 = it.next()?.trim().parse().ok()?;
        let b: f32 = it.next()?.trim().parse().ok()?;
        if it.next().is_some() {
            return None; // more than 3 channels
        }
        Some([r, g, b, 1.0])
    } else {
        let n: f32 = s.parse().ok()?;
        Some([n, n, n, 1.0])
    }
}

/// `'X,Y,Z'` spec → `[x, y, z]` (raw units; callers scale cm → mm).
/// `None` when empty (flag not given) or malformed.
fn parse_vec3(spec: &str) -> Option<[f32; 3]> {
    let s = spec.trim();
    if s.is_empty() {
        return None;
    }
    let mut it = s.split(',');
    let x: f32 = it.next()?.trim().parse().ok()?;
    let y: f32 = it.next()?.trim().parse().ok()?;
    let z: f32 = it.next()?.trim().parse().ok()?;
    if it.next().is_some() {
        return None;
    }
    Some([x, y, z])
}

/// Via barrel radial segments per KiCad `--quality` band.
fn quality_segments(quality: &str) -> u32 {
    match quality {
        "basic" => 24,
        "high" => 64,
        "ultra" => 96,
        "cinema" => 128,
        // `user` / `job_settings` default to smooth 48-segment tessellation.
        _ => 48,
    }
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
        "iso" => glam::vec3(0.55, -0.95, 0.85).normalize(),
        _ => return None,
    };
    Some(v)
}

/// Up vector that never degenerates against `forward` (Z-up for PCB 3D
/// views so the XY board sits flat like a tabletop; `-Y` for straight
/// top/bottom orthographic views so `+Y` points down like KiCad).
fn pick_up(forward: glam::Vec3) -> glam::Vec3 {
    if forward.abs().dot(glam::Vec3::Z) > 0.99 {
        -glam::Vec3::Y
    } else {
        glam::Vec3::Z
    }
}

pub async fn run_render_command(args: RenderArgs) -> Result<(), String> {
    // ── KiCad `--define-var` parity: project variables ────────────────
    let mut variables: std::collections::BTreeMap<String, String> =
        std::collections::BTreeMap::new();
    for spec in &args.define_var {
        let Some((key, value)) = spec.split_once('=') else {
            return Err(format!("--define-var '{spec}' is not 'key=value'"));
        };
        variables.insert(key.trim().to_string(), value.trim().to_string());
    }
    // `${VAR}` expansion in the output path (KiCad rule).
    let mut output = args.output.to_string_lossy().to_string();
    for (key, value) in &variables {
        output = output.replace(&format!("${{{key}}}"), value);
    }
    let output = PathBuf::from(output);
    if !args.define_var.is_empty() {
        let used: Vec<&str> = variables
            .keys()
            .map(|k| k.as_str())
            .filter(|k| args.output.to_string_lossy().contains(&format!("${{{k}}}")))
            .collect();
        if used.is_empty() {
            eprintln!(
                "[render] --define-var set {} variable(s) but the output path uses none \
                 of them ({})",
                variables.len(),
                variables
                    .keys()
                    .map(|k| k.as_str())
                    .collect::<Vec<_>>()
                    .join(", ")
            );
        }
    }

    // ── KiCad `--variant` parity: variants live in the GUI panel ──────
    if !args.variant.is_empty() {
        eprintln!(
            "[render] --variant {}: the .snxpcb format carries no variants yet \
             (Assembly Variant panel owns them) — rendering the base design",
            args.variant.join(", ")
        );
    }

    // ── KiCad `--preset` parity ────────────────────────────────────────
    match args.preset.as_str() {
        "follow_plot_settings" | "follow_pcb_editor" => {}
        other => eprintln!(
            "[render] unknown --preset '{other}' — Oxide ships one palette; \
             using it (known: follow_plot_settings, follow_pcb_editor)"
        ),
    }

    // ── KiCad `--use-board-stackup-colors` parity ──────────────────────
    if args.use_board_stackup_colors {
        eprintln!(
            "[render] --use-board-stackup-colors: the stackup carries layer names \
             but no per-layer colors yet — rendering the preset palette"
        );
    }

    // ── KiCad `--quality` parity ───────────────────────────────────────
    let segments = quality_segments(&args.quality);
    let board = load_render_board(&args.board)?;
    let options = BoardMeshOptions {
        via_segments: segments,
        floor: args.floor,
        // Altium `3DMID_DRC` parity: colliding bodies tint red.
        colliding: if args.mid_drc {
            oxide_physics::clearance_3d::board_mid_drc_collisions(&board)
        } else {
            std::collections::HashSet::new()
        },
        project_dir: args.board.parent().map(|p| p.to_path_buf()),
        ..BoardMeshOptions::default()
    };

    let mut mesh = build_board_mesh(&board, &options);
    if mesh.is_empty() {
        return Err(format!(
            "board {} has no meshable geometry (no outline, footprints, tracks, or vias)",
            args.board.display()
        ));
    }

    // ── KiCad `--rotate` / `--pivot` parity: mesh transform ────────────
    let (x0, y0, x1, y1) = board_bounds(&board).ok_or("board has no placed geometry to frame")?;
    let mut centre = glam::vec3(((x0 + x1) / 2.0) as f32, ((y0 + y1) / 2.0) as f32, 0.0);
    let mut pivot = centre;
    if let Some([px, py, pz]) = parse_vec3(&args.pivot) {
        // KiCad: pivot is relative to the board center, in centimeters.
        pivot += glam::vec3(px, py, pz) * 10.0;
    }
    let rot_m: Option<glam::Mat3> = if let Some([rx, ry, rz]) = parse_vec3(&args.rotate) {
        let (sx, cx) = (rx.to_radians().sin(), rx.to_radians().cos());
        let (sy, cy) = (ry.to_radians().sin(), ry.to_radians().cos());
        let (sz, cz) = (rz.to_radians().sin(), rz.to_radians().cos());
        // Right-hand rotations, column-major (glam `from_cols_array`):
        // R = Rz · Ry · Rx, i.e. X first, then Y, then Z — the KiCad
        // `--rotate 'X,Y,Z'` order.
        let rx_m = glam::Mat3::from_cols_array(&[
            1.0, 0.0, 0.0, // prettier-ignore
            0.0, cx, sx, // prettier-ignore
            0.0, -sx, cx, // prettier-ignore
        ]);
        let ry_m = glam::Mat3::from_cols_array(&[
            cy, 0.0, -sy, // prettier-ignore
            0.0, 1.0, 0.0, // prettier-ignore
            sy, 0.0, cy, // prettier-ignore
        ]);
        let rz_m = glam::Mat3::from_cols_array(&[
            cz, sz, 0.0, // prettier-ignore
            -sz, cz, 0.0, // prettier-ignore
            0.0, 0.0, 1.0, // prettier-ignore
        ]);
        Some(rz_m * ry_m * rx_m)
    } else {
        None
    };
    if let Some(m) = rot_m {
        for v in mesh.vertices.iter_mut() {
            let p = glam::vec3(v.position[0], v.position[1], v.position[2]);
            let rp = pivot + m * (p - pivot);
            v.position = [rp.x, rp.y, rp.z];
            let n = glam::vec3(v.normal[0], v.normal[1], v.normal[2]);
            let rn = m * n;
            v.normal = [rn.x, rn.y, rn.z];
        }
    }

    // ── KiCad `--pan` parity: camera target offset (cm → mm) ───────────
    if let Some([px, py, pz]) = parse_vec3(&args.pan) {
        centre += glam::vec3(px, py, pz) * 10.0;
    }

    // ── Camera framing ────────────────────────────────────────────────
    // `centre` already carries the `--pan` offset; `x0..y1` were bound
    // above (rotation block) for the pivot/extent algebra.
    let viewport = [args.width as f32, args.height as f32];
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
        CameraUniform::perspective(
            viewport,
            oxide_gfx::glam::vec3(lifted.x, lifted.y, lifted.z),
            oxide_gfx::glam::vec3(centre.x, centre.y, centre.z),
            40.0f32.to_radians(),
        )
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
                    let mut corner = glam::vec3(cx, cy, cz);
                    // Frame the ROTATED board, not the stale bbox
                    // (KiCad `--rotate` parity): same pivot transform
                    // the mesh vertices got.
                    if let Some(m) = rot_m {
                        corner = pivot + m * (corner - pivot);
                    }
                    let p = view.project_point3(corner);
                    min_x = min_x.min(p.x);
                    max_x = max_x.max(p.x);
                    min_y = min_y.min(p.y);
                    max_y = max_y.max(p.y);
                }
            }
        }
        let margin = 1.05;
        let raw_half_w = ((max_x - min_x) / 2.0 * margin).max(0.5);
        let raw_half_h = ((max_y - min_y) / 2.0 * margin).max(0.5);
        let (half_w, half_h) =
            fit_ortho_half_extents(raw_half_w, raw_half_h, args.width, args.height);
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

    // ── Optional BVH Ray-Tracing path (shadows, AO, reflections, ACES) ──
    if args.raytrace {
        let up_v = pick_up(-dir);
        let rt_view = glam::camera::rh::view::look_at_mat4(eye, centre, up_v);
        let mut rmin_x = f32::MAX;
        let mut rmin_y = f32::MAX;
        let mut rmax_x = f32::MIN;
        let mut rmax_y = f32::MIN;
        for cx in [x0 as f32, x1 as f32] {
            for cy in [y0 as f32, y1 as f32] {
                for cz in [
                    -board.thickness.max(0.1) as f32 / 2.0,
                    board.thickness.max(0.1) as f32 / 2.0,
                ] {
                    let mut corner = glam::vec3(cx, cy, cz);
                    if let Some(m) = rot_m {
                        corner = pivot + m * (corner - pivot);
                    }
                    let p = rt_view.project_point3(corner);
                    rmin_x = rmin_x.min(p.x);
                    rmax_x = rmax_x.max(p.x);
                    rmin_y = rmin_y.min(p.y);
                    rmax_y = rmax_y.max(p.y);
                }
            }
        }
        let margin = 1.05;
        let raw_hw = ((rmax_x - rmin_x) / 2.0 * margin).max(0.5);
        let raw_hh = ((rmax_y - rmin_y) / 2.0 * margin).max(0.5);
        let (half_w, half_h) = fit_ortho_half_extents(raw_hw, raw_hh, args.width, args.height);
        let cam = oxide_renderer::pcb3d::raytracer::RayCamera {
            eye: [eye.x, eye.y, eye.z],
            target: [centre.x, centre.y, centre.z],
            up: [up_v.x, up_v.y, up_v.z],
            half_w,
            half_h,
            perspective: args.perspective,
            fov_y_rad: 45_f32.to_radians(),
        };
        let is_jpeg = output
            .extension()
            .map(|e| e.eq_ignore_ascii_case("jpg") || e.eq_ignore_ascii_case("jpeg"))
            .unwrap_or(false);
        let transparent_bg = match args.background.as_str() {
            "opaque" => false,
            "default" => !is_jpeg,
            _ => true,
        };
        let rgba = oxide_renderer::pcb3d::raytracer::raytrace_mesh_rgba(
            &mesh,
            cam,
            oxide_renderer::pcb3d::raytracer::RayTraceConfig {
                width: args.width,
                height: args.height,
                spp: args.spp.max(1),
                bounces: args.bounces,
                ao_samples: args.ao_samples,
                ao_radius_mm: 5.0,
                transparent_bg,
                bg_color: [0.16, 0.17, 0.19],
            },
        );
        let image = image::RgbaImage::from_raw(args.width, args.height, rgba)
            .ok_or("raytracer produced no image")?;
        if let Some(parent) = output.parent().filter(|p| !p.as_os_str().is_empty()) {
            let _ = std::fs::create_dir_all(parent);
        }
        image
            .save(&output)
            .map_err(|e| format!("PNG save failed: {e}"))?;
        println!(
            "Ray-traced {} → {} ({}×{}, side={}, spp={}, ao={}, bounces={}, {} verts, {} tris)",
            args.board.display(),
            output.display(),
            args.width,
            args.height,
            args.side,
            args.spp.max(1),
            args.ao_samples,
            args.bounces,
            mesh.vertices.len(),
            mesh.indices.len() / 3
        );
        return Ok(());
    }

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

    // ── KiCad `--light-*` parity: light rig ────────────────────────────
    // Every light defaults to intensity 0 → base two-sided Lambert, so
    // a render without light flags is byte-identical to the pre-B2 look.
    let mut rig = oxide_gfx::pipeline::mesh::LightRig::default();
    let any_explicit_light = !args.light_top.trim().is_empty()
        || !args.light_bottom.trim().is_empty()
        || !args.light_side.trim().is_empty()
        || !args.light_camera.trim().is_empty();
    let use_studio = args.studio_light
        || (!any_explicit_light
            && matches!(args.quality.as_str(), "high" | "ultra" | "cinema"));
    if use_studio {
        // Balanced studio 3-point rig preserving deep emerald FR4 & rich gold contrast.
        rig.top = [0.50, 0.48, 0.45, 1.0];
        rig.side = [0.22, 0.25, 0.30, 1.0];
        rig.bottom = [0.08, 0.09, 0.11, 1.0];
        rig.cam = [0.14, 0.14, 0.16, 1.0];
    }
    for (spec, slot) in [
        (args.light_top.as_str(), &mut rig.top),
        (args.light_bottom.as_str(), &mut rig.bottom),
        (args.light_side.as_str(), &mut rig.side),
        (args.light_camera.as_str(), &mut rig.cam),
    ] {
        match parse_light(spec) {
            Some(light) => *slot = light,
            None if spec.trim().is_empty() => {}
            None => eprintln!("[render] unparseable light spec '{spec}' (want 'R,G,B' or 'n')"),
        }
    }
    // `--light-side-elevation` (degrees, 0–90) orients the side light.
    let el = args.light_side_elevation.clamp(0.0, 90.0).to_radians();
    rig.side_dir = [el.cos() as f32, 0.0, el.sin() as f32, 0.0];
    // The camera light sits at the eye.
    rig.cam_pos = [eye.x, eye.y, eye.z, 0.0];
    pipeline.set_light_rig(&queue, &rig);

    // KiCad background rule: "default" = transparent for PNG, opaque
    // for JPEG.
    let is_jpeg = output
        .extension()
        .map(|e| e.eq_ignore_ascii_case("jpg") || e.eq_ignore_ascii_case("jpeg"))
        .unwrap_or(false);
    let clear = match args.background.as_str() {
        "opaque" => wgpu::Color {
            // Chrome token (#404040) — DESIGN.md's top-bar surface.
            r: 0.251,
            g: 0.251,
            b: 0.251,
            a: 1.0,
        },
        "transparent" => wgpu::Color {
            r: 0.0,
            g: 0.0,
            b: 0.0,
            a: 0.0,
        },
        "default" if is_jpeg => wgpu::Color {
            r: 0.251,
            g: 0.251,
            b: 0.251,
            a: 1.0,
        },
        "default" => wgpu::Color {
            r: 0.0,
            g: 0.0,
            b: 0.0,
            a: 0.0,
        },
        other => {
            return Err(format!(
                "unknown --background '{other}' (want transparent | opaque | default)"
            ));
        }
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
    if let Some(parent) = output.parent().filter(|p| !p.as_os_str().is_empty()) {
        let _ = std::fs::create_dir_all(parent);
    }
    image
        .save(&output)
        .map_err(|e| format!("PNG save failed: {e}"))?;

    println!(
        "Rendered {} → {} ({}×{}, side={}, {} background, {} verts, {} tris)",
        args.board.display(),
        output.display(),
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
    crate::load_board(path).map_err(|e| format!("load {}: {e}", path.display()))
}

/// Expand orthographic half-extents to match the viewport aspect ratio so boards
/// always render with true `1:1` mm proportions instead of stretching.
pub(crate) fn fit_ortho_half_extents(
    half_w: f32,
    half_h: f32,
    width: u32,
    height: u32,
) -> (f32, f32) {
    let aspect = (width as f32 / height.max(1) as f32).max(1e-3);
    if half_w / half_h < aspect {
        (half_h * aspect, half_h)
    } else {
        (half_w, half_w / aspect)
    }
}

#[cfg(test)]
mod r4_tests {
    use super::fit_ortho_half_extents;

    #[test]
    fn preserves_one_to_one_aspect_for_portrait_and_landscape() {
        let (hw, hh) = fit_ortho_half_extents(8.25, 20.0, 1280, 800);
        assert!(((hw / hh) - (1280.0 / 800.0)).abs() < 1e-4);
        assert!(hw >= 8.25 && hh >= 20.0);

        let (hw2, hh2) = fit_ortho_half_extents(30.0, 11.5, 1280, 800);
        assert!(((hw2 / hh2) - (1280.0 / 800.0)).abs() < 1e-4);
        assert!(hw2 >= 30.0 && hh2 >= 11.5);
    }
}
