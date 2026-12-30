// Block-wire vertex-buffer compatibility fallback shader (used when max_storage_buffers < 1).
// Adapted from HakanSeven12/OpenCADStudio v2026.53.0 (src/shaders/block_wire.wgsl, GPL-3.0-or-later).

struct WireUniforms {
    view_proj: mat4x4<f32>,
    eye_high: vec2<f32>,
    eye_low: vec2<f32>,
}

@group(0) @binding(0) var<uniform> u: WireUniforms;

struct VIn {
    @location(0) pos_hi: vec3<f32>,
    @location(1) pos_lo: vec2<f32>,
    @location(2) color: vec4<f32>,
}

struct VOut {
    @builtin(position) clip: vec4<f32>,
    @location(0) color: vec4<f32>,
}

@vertex
fn vs_main(in: VIn) -> VOut {
    var out: VOut;
    let rel_x = (in.pos_hi.x - u.eye_high.x) + (in.pos_lo.x - u.eye_low.x);
    let rel_y = (in.pos_hi.y - u.eye_high.y) + (in.pos_lo.y - u.eye_low.y);
    out.clip = u.view_proj * vec4<f32>(rel_x, rel_y, in.pos_hi.z, 1.0);
    out.color = in.color;
    return out;
}

@fragment
fn fs_main(in: VOut) -> @location(0) vec4<f32> {
    return in.color;
}
