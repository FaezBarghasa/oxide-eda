// CLEAN ROOM DECLARATION
// Analytical SDF clearance halo shader matching exact rule values from `pcb-geom`.
// Sources: wgpu/WGSL public docs.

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

struct HaloInstance {
    @location(0) p0: vec2<f32>,
    @location(1) p1: vec2<f32>,
    @location(2) radius_mm: f32,
    @location(3) clearance_mm: f32,
    @location(4) color: vec4<f32>,
};

struct VertexOut {
    @builtin(position) clip_pos: vec4<f32>,
    @location(0) world_pos: vec2<f32>,
    @location(1) p0: vec2<f32>,
    @location(2) p1: vec2<f32>,
    @location(3) outer_r: f32,
    @location(4) color: vec4<f32>,
};

fn sdf_segment(p: vec2<f32>, a: vec2<f32>, b: vec2<f32>) -> f32 {
    let pa = p - a;
    let ba = b - a;
    let denom = max(dot(ba, ba), 1e-6);
    let t = clamp(dot(pa, ba) / denom, 0.0, 1.0);
    return length(pa - ba * t);
}

@vertex
fn vs_main(@builtin(vertex_index) vi: u32, inst: HaloInstance) -> VertexOut {
    let outer_r = inst.radius_mm + inst.clearance_mm;
    let dir_raw = inst.p1 - inst.p0;
    let len = max(length(dir_raw), 1e-6);
    let dir = dir_raw / len;
    let normal = vec2<f32>(-dir.y, dir.x);
    let ext = dir * outer_r;

    var world = inst.p1 + ext - normal * outer_r;
    switch (vi) {
        case 0u: { world = inst.p0 - ext + normal * outer_r; }
        case 1u: { world = inst.p0 - ext - normal * outer_r; }
        case 2u: { world = inst.p1 + ext + normal * outer_r; }
        case 3u: { world = inst.p1 + ext - normal * outer_r; }
        case 4u: { world = inst.p1 + ext + normal * outer_r; }
        default: { world = inst.p0 - ext - normal * outer_r; }
    }

    var out: VertexOut;
    out.clip_pos = camera.view_proj * vec4<f32>(world, 0.0, 1.0);
    out.world_pos = world;
    out.p0 = inst.p0;
    out.p1 = inst.p1;
    out.outer_r = outer_r;
    out.color = inst.color;
    return out;
}

fn analytic_cov(signed_dist_mm: f32, mm_per_px: f32) -> f32 {
    let aa = max(mm_per_px, 1e-9);
    return clamp(0.5 - signed_dist_mm / aa, 0.0, 1.0);
}

@fragment
fn fs_main(input: VertexOut) -> @location(0) vec4<f32> {
    let d = sdf_segment(input.world_pos, input.p0, input.p1) - input.outer_r;
    let ring = abs(d);
    let stroke = max(camera.mm_per_px * 1.25, 0.002);
    let alpha = analytic_cov(ring - stroke, camera.mm_per_px);
    if (alpha <= 0.001) {
        discard;
    }
    return vec4<f32>(input.color.rgb, input.color.a * alpha);
}
