// Double-single Relative-to-Eye (RTE) 3D mesh shader with optional Zebra continuity stripe mode.
// Adapted from HakanSeven12/OpenCADStudio v2026.53.0 (src/shaders/mesh.wgsl, GPL-3.0-or-later).

struct MeshUniforms {
    view_proj: mat4x4<f32>,
    eye_high: vec3<f32>,
    zebra_enable: f32,
    eye_low: vec3<f32>,
    zebra_freq: f32,
    light_dir: vec3<f32>,
    _pad: f32,
}

@group(0) @binding(0) var<uniform> u: MeshUniforms;

struct VIn {
    @location(0) pos_hi: vec3<f32>,
    @location(1) pos_lo: vec3<f32>,
    @location(2) normal: vec3<f32>,
    @location(3) color: vec4<f32>,
}

struct VOut {
    @builtin(position) clip: vec4<f32>,
    @location(0) world_n: vec3<f32>,
    @location(1) view_dir: vec3<f32>,
    @location(2) color: vec4<f32>,
}

@vertex
fn vs_main(in: VIn) -> VOut {
    var out: VOut;
    let rel = (in.pos_hi - u.eye_high) + (in.pos_lo - u.eye_low);
    out.clip = u.view_proj * vec4<f32>(rel, 1.0);
    out.world_n = normalize(in.normal);
    out.view_dir = normalize(-rel);
    out.color = in.color;
    return out;
}

@fragment
fn fs_main(in: VOut) -> @location(0) vec4<f32> {
    let n = normalize(in.world_n);
    if u.zebra_enable > 0.5 {
        let refl = reflect(-normalize(in.view_dir), n);
        let stripe = step(0.0, sin(refl.y * max(u.zebra_freq, 1.0) * 6.2831853));
        let zc = mix(vec3<f32>(0.08, 0.10, 0.13), vec3<f32>(0.94, 0.96, 0.98), stripe);
        return vec4<f32>(zc, 1.0);
    }
    let ndl = max(dot(n, normalize(u.light_dir)), 0.0);
    let shade = 0.25 + 0.75 * ndl;
    return vec4<f32>(in.color.rgb * shade, in.color.a);
}
