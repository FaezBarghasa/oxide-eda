// Silhouette edge highlight shader for 3D PCB bodies and enclosures.
// Adapted from HakanSeven12/OpenCADStudio v2026.53.0 (src/shaders/silhouette.wgsl, GPL-3.0-or-later).

struct Uniforms {
    view_proj: mat4x4<f32>,
    color: vec4<f32>,
}

@group(0) @binding(0) var<uniform> u: Uniforms;

@vertex
fn vs_main(@location(0) pos: vec3<f32>) -> @builtin(position) vec4<f32> {
    return u.view_proj * vec4<f32>(pos, 1.0);
}

@fragment
fn fs_main() -> @location(0) vec4<f32> {
    return u.color;
}
