// CLEAN ROOM DECLARATION
// This shader was written without reference to GPL-licensed software.
// Sources: wgpu/WGSL public docs, glTF 2.0 coordinate conventions.

// Mirrors `oxide_gfx::camera::CameraUniform` byte for byte (96 bytes):
// mat4x4<f32> (64) + vec2<f32> (8) + f32 (4) + f32 (4) + f32 (4) + 3×f32 pad.
struct Camera {
    view_proj: mat4x4<f32>,
    viewport: vec2<f32>,
    mm_per_px: f32,
    min_stroke_px: f32,
    min_radius_px: f32,
    _pad0: f32,
    _pad1: f32,
    _pad2: f32,
}

@group(0) @binding(0)
var<uniform> camera: Camera;

/// H2H-PLAN B2 — light rig for `oxide-cli render` parity with KiCad
/// `pcb render`'s `--light-top/bottom/side/camera`. Every light is a
/// `vec4`: rgb colour × master intensity in `.a` (0 = disabled). The
/// directions are derived on the CPU side (`--light-side-elevation`,
/// eye position). With the default rig (all intensities 0) shading is
/// exactly the base two-sided Lambert below, so existing renders are
/// byte-identical.
struct LightRig {
    top: vec4<f32>,
    bottom: vec4<f32>,
    side: vec4<f32>,
    cam: vec4<f32>,
    top_dir: vec4<f32>,
    side_dir: vec4<f32>,
    cam_pos: vec4<f32>,
    key_dir: vec4<f32>,
}

@group(1) @binding(0)
var<uniform> rig: LightRig;

struct MeshVertex {
    @location(0) position: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) color: vec4<f32>,
}

struct VertexOut {
    @builtin(position) clip_pos: vec4<f32>,
    @location(0) color: vec4<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) world_pos: vec3<f32>,
}

@vertex
fn vs_main(v: MeshVertex) -> VertexOut {
    var out: VertexOut;
    out.clip_pos = camera.view_proj * vec4<f32>(v.position, 1.0);
    out.color = v.color;
    out.normal = v.normal;
    out.world_pos = v.position;
    return out;
}

@fragment
fn fs_main(in: VertexOut) -> @location(0) vec4<f32> {
    // Two-sided Lambert + clean studio hemisphere fill & subtle rim highlight.
    // `abs(dot)` keeps back faces lit when cull_mode is None.
    let light = normalize(rig.key_dir.xyz);
    let n = normalize(in.normal);
    let ndl = abs(dot(n, light));
    let hemi = 0.5 + 0.5 * clamp(n.z, -1.0, 1.0);
    let ambient = mix(vec3<f32>(0.24, 0.27, 0.32), vec3<f32>(0.42, 0.44, 0.48), hemi);
    var lambert = ambient + vec3<f32>(0.62 * ndl);
    // Rig lights add on top of the base look (B2). Each contributes
    // colour × intensity × |n·dir|; intensity 0 (default) skips it.
    if rig.top.a > 0.0 {
        lambert += rig.top.rgb * (rig.top.a * abs(dot(n, normalize(rig.top_dir.xyz))));
    }
    if rig.bottom.a > 0.0 {
        lambert += rig.bottom.rgb * (rig.bottom.a * abs(dot(n, -normalize(rig.top_dir.xyz))));
    }
    if rig.side.a > 0.0 {
        lambert += rig.side.rgb * (rig.side.a * abs(dot(n, normalize(rig.side_dir.xyz))));
    }
    if rig.cam.a > 0.0 {
        let cam_dir = normalize(rig.cam_pos.xyz - in.world_pos);
        lambert += rig.cam.rgb * (rig.cam.a * abs(dot(n, cam_dir)));
    }
    let lit = in.color.rgb * lambert;
    // Soft ACES-style highlight rolloff so metallic/bright pads never clip harshly.
    let mapped = (lit * (2.51 * lit + 0.03)) / (lit * (2.43 * lit + 0.59) + 0.14);
    return vec4<f32>(clamp(mapped, vec3<f32>(0.0), vec3<f32>(1.0)), in.color.a);
}