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

struct MeshVertex {
    @location(0) position: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) color: vec4<f32>,
}

struct VertexOut {
    @builtin(position) clip_pos: vec4<f32>,
    @location(0) color: vec4<f32>,
    @location(1) normal: vec3<f32>,
}

@vertex
fn vs_main(v: MeshVertex) -> VertexOut {
    var out: VertexOut;
    out.clip_pos = camera.view_proj * vec4<f32>(v.position, 1.0);
    out.color = v.color;
    out.normal = v.normal;
    return out;
}

@fragment
fn fs_main(in: VertexOut) -> @location(0) vec4<f32> {
    // Two-sided Lambert with a fixed key light + ambient floor. `abs(dot)`
    // keeps back faces lit when cull_mode is None (board 3D views orbit
    // freely; winding discipline is the mesh builder's job, not the
    // light's).
    let light = normalize(vec3<f32>(0.4, 0.65, 0.75));
    let n = normalize(in.normal);
    let ndl = abs(dot(n, light));
    let lambert = 0.35 + 0.65 * ndl;
    return vec4<f32>(in.color.rgb * lambert, in.color.a);
}