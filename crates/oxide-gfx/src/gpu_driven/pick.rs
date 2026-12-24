//! O(1) GPU object-ID picking query and compute hit-test shader.

use bytemuck::{Pod, Zeroable};

#[repr(C)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Pod, Zeroable)]
pub struct PickQuery {
    pub cursor_mm: [f32; 2],
    pub pick_radius_mm: f32,
    pub prim_count: u32,
}

/// WGSL compute shader performing parallel hit-testing against `GpuPrim32` storage buffer.
pub const PICK_WGSL: &str = r#"
struct GpuPrim32 {
    p0: vec2<f32>,
    p1: vec2<f32>,
    half_width_mm: f32,
    clearance_mm: f32,
    meta: u32,
    object_id: u32,
};

struct PickQuery {
    cursor_mm: vec2<f32>,
    pick_radius_mm: f32,
    prim_count: u32,
};

@group(0) @binding(0) var<uniform> query: PickQuery;
@group(0) @binding(1) var<storage, read> prims: array<GpuPrim32>;
@group(0) @binding(2) var<storage, read_write> best_hit: atomic<u32>;

fn dist_seg(p: vec2<f32>, a: vec2<f32>, b: vec2<f32>) -> f32 {
    let pa = p - a;
    let ba = b - a;
    let denom = max(dot(ba, ba), 1e-6);
    let t = clamp(dot(pa, ba) / denom, 0.0, 1.0);
    return length(pa - ba * t);
}

@compute @workgroup_size(64)
fn cs_pick(@builtin(global_invocation_id) gid: vec3<u32>) {
    let idx = gid.x;
    if (idx >= query.prim_count) {
        return;
    }
    let p = prims[idx];
    let d = dist_seg(query.cursor_mm, p.p0, p.p1) - p.half_width_mm;
    if (d <= query.pick_radius_mm) {
        atomicMin(&best_hit, p.object_id);
    }
}
"#;
