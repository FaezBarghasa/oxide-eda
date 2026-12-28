// CLEAN ROOM DECLARATION
// Written clean-room under Apache-2.0 using public wgpu/WGSL and PBR literature.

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

struct VertexIn {
    @location(0) position: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) color: vec4<f32>,
}

struct InstanceIn {
    @location(3) model_0: vec4<f32>,
    @location(4) model_1: vec4<f32>,
    @location(5) model_2: vec4<f32>,
    @location(6) model_3: vec4<f32>,
    @location(7) tint: vec4<f32>,
}

struct VertexOut {
    @builtin(position) clip_pos: vec4<f32>,
    @location(0) color: vec4<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) world_pos: vec3<f32>,
}

fn srgb_to_linear(c: vec3<f32>) -> vec3<f32> {
    let lo = c / 12.92;
    let hi = pow((c + vec3<f32>(0.055)) / 1.055, vec3<f32>(2.4));
    return select(hi, lo, c <= vec3<f32>(0.04045));
}

fn linear_to_srgb(c: vec3<f32>) -> vec3<f32> {
    let lo = c * 12.92;
    let hi = 1.055 * pow(max(c, vec3<f32>(0.0)), vec3<f32>(1.0 / 2.4)) - vec3<f32>(0.055);
    return select(hi, lo, c <= vec3<f32>(0.0031308));
}

fn aces_filmic(x: vec3<f32>) -> vec3<f32> {
    return clamp((x * (2.51 * x + 0.03)) / (x * (2.43 * x + 0.59) + 0.14), vec3<f32>(0.0), vec3<f32>(1.0));
}

@vertex
fn vs_main(v: VertexIn, inst: InstanceIn) -> VertexOut {
    let model = mat4x4<f32>(inst.model_0, inst.model_1, inst.model_2, inst.model_3);
    let world = model * vec4<f32>(v.position, 1.0);
    let world_n = normalize((model * vec4<f32>(v.normal, 0.0)).xyz);
    var out: VertexOut;
    out.clip_pos = camera.view_proj * world;
    out.world_pos = world.xyz;
    out.normal = world_n;
    out.color = v.color * inst.tint;
    return out;
}

@fragment
fn fs_main(in: VertexOut) -> @location(0) vec4<f32> {
    let n = normalize(in.normal);
    let l = normalize(rig.key_dir.xyz);
    let v = normalize(rig.cam_pos.xyz - in.world_pos);
    let h = normalize(l + v);
    let ndl = abs(dot(n, l));
    let spec = pow(max(abs(dot(n, h)), 0.0), 32.0) * 0.28;
    let hemi = 0.5 + 0.5 * clamp(n.z, -1.0, 1.0);
    let ambient = mix(vec3<f32>(0.18, 0.20, 0.24), vec3<f32>(0.36, 0.39, 0.44), hemi);
    let base = srgb_to_linear(in.color.rgb);
    let lit = base * (ambient + 0.72 * ndl) + vec3<f32>(spec);
    return vec4<f32>(linear_to_srgb(aces_filmic(lit)), in.color.a);
}
