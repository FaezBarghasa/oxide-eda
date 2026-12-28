// CLEAN ROOM DECLARATION
// Written clean-room under Apache-2.0 using public wgpu/WGSL and PBR literature
// (Cook-Torrance GGX, IEC 61966-2-1 sRGB, Narkowicz ACES filmic curve).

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

struct Stackup25dUniform {
    // x = cut_x_mm, y = cut_y_mm, z = cut_x_enabled (>0.5), w = cut_y_enabled (>0.5)
    cut_planes: vec4<f32>,
    // x = opacity, y..w reserved
    params: vec4<f32>,
}

@group(1) @binding(0)
var<uniform> rig: LightRig;
@group(1) @binding(1)
var<uniform> stackup: Stackup25dUniform;

@group(2) @binding(0)
var top_albedo: texture_2d<f32>;
@group(2) @binding(1)
var top_mr: texture_2d<f32>;
@group(2) @binding(2)
var bot_albedo: texture_2d<f32>;
@group(2) @binding(3)
var bot_mr: texture_2d<f32>;
@group(2) @binding(4)
var atlas_sampler: sampler;

struct SlabVertex {
    @location(0) position: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) uv: vec2<f32>,
}

struct VertexOut {
    @builtin(position) clip_pos: vec4<f32>,
    @location(0) world_pos: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) uv: vec2<f32>,
}

const PI: f32 = 3.14159265359;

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

fn distribution_ggx(ndh: f32, roughness: f32) -> f32 {
    let a = roughness * roughness;
    let a2 = a * a;
    let denom = ndh * ndh * (a2 - 1.0) + 1.0;
    return a2 / max(PI * denom * denom, 1e-5);
}

fn geometry_schlick_ggx(ndv: f32, roughness: f32) -> f32 {
    let r = roughness + 1.0;
    let k = (r * r) / 8.0;
    return ndv / max(ndv * (1.0 - k) + k, 1e-5);
}

fn studio_softbox_env(r: vec3<f32>, roughness: f32) -> vec3<f32> {
    let up = clamp(r.z * 0.5 + 0.5, 0.0, 1.0);
    let base = mix(vec3<f32>(0.10, 0.12, 0.15), vec3<f32>(0.42, 0.45, 0.50), up);
    // Two soft studio overhead key strips for crisp metallic ENIG/shield sheen.
    let strip1 = smoothstep(0.65, 0.96, dot(r, normalize(vec3<f32>(0.35, 0.45, 0.82))));
    let strip2 = smoothstep(0.70, 0.97, dot(r, normalize(vec3<f32>(-0.55, -0.25, 0.80))));
    let spec_weight = mix(1.0, 0.25, roughness);
    return base + vec3<f32>(0.55 * strip1 + 0.35 * strip2) * spec_weight;
}

@vertex
fn vs_main(v: SlabVertex) -> VertexOut {
    var out: VertexOut;
    out.clip_pos = camera.view_proj * vec4<f32>(v.position, 1.0);
    out.world_pos = v.position;
    out.normal = v.normal;
    out.uv = v.uv;
    return out;
}

@fragment
fn fs_main(in: VertexOut) -> @location(0) vec4<f32> {
    // 2.5D cross-section cut planes.
    if stackup.cut_planes.z > 0.5 && in.world_pos.x > stackup.cut_planes.x {
        discard;
    }
    if stackup.cut_planes.w > 0.5 && in.world_pos.y > stackup.cut_planes.y {
        discard;
    }

    let n = normalize(in.normal);
    var albedo_srgb: vec4<f32>;
    var mr: vec4<f32>;
    if n.z > 0.5 {
        albedo_srgb = textureSample(top_albedo, atlas_sampler, in.uv);
        mr = textureSample(top_mr, atlas_sampler, in.uv);
    } else if n.z < -0.5 {
        albedo_srgb = textureSample(bot_albedo, atlas_sampler, in.uv);
        mr = textureSample(bot_mr, atlas_sampler, in.uv);
    } else {
        // FR4 perimeter edge skirt (warm fiberglass green-tan).
        albedo_srgb = vec4<f32>(0.38, 0.42, 0.30, 1.0);
        mr = vec4<f32>(0.0, 0.72, 0.0, 1.0);
    }

    if albedo_srgb.a < 0.25 {
        discard;
    }

    let albedo = srgb_to_linear(albedo_srgb.rgb);
    let roughness = clamp(mr.g, 0.08, 1.0);
    let metallic = clamp(mr.b, 0.0, 1.0);
    let v = normalize(rig.cam_pos.xyz - in.world_pos);
    let l = normalize(rig.key_dir.xyz);
    let h = normalize(v + l);
    let ndl = max(abs(dot(n, l)), 0.0);
    let ndv = max(abs(dot(n, v)), 1e-4);
    let ndh = max(abs(dot(n, h)), 0.0);
    let vdh = max(dot(v, h), 0.0);

    let f0 = mix(vec3<f32>(0.04), albedo, metallic);
    let fresnel = f0 + (1.0 - f0) * pow(clamp(1.0 - vdh, 0.0, 1.0), 5.0);
    let ndf = distribution_ggx(ndh, roughness);
    let g = geometry_schlick_ggx(ndv, roughness) * geometry_schlick_ggx(ndl, roughness);
    let spec = (ndf * g * fresnel) / max(4.0 * ndv * ndl, 1e-4);
    let kd = (vec3<f32>(1.0) - fresnel) * (1.0 - metallic);
    let direct = (kd * albedo / PI + spec) * ndl * 2.2;

    let r = reflect(-v, n);
    let env = studio_softbox_env(r, roughness);
    let ambient = kd * albedo * 0.32 + fresnel * env * (1.0 - roughness * 0.65) * 0.55;

    let color = linear_to_srgb(aces_filmic(ambient + direct));
    return vec4<f32>(color, albedo_srgb.a * stackup.params.x);
}
