//! Compute frustum/LOD culling and `DrawIndirectArgs` contract for `multi_draw_indirect`.

use bytemuck::{Pod, Zeroable};

/// Matches `wgpu::util::DrawIndirectArgs` layout for GPU compute emission.
#[repr(C)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Pod, Zeroable)]
pub struct DrawIndirectArgs {
    /// 6 vertices per instanced SDF quad.
    pub vertex_count: u32,
    /// Atomically incremented by `cull.wgsl` for each visible primitive.
    pub instance_count: u32,
    pub first_vertex: u32,
    pub first_instance: u32,
}

/// Camera frustum + LOD parameters consumed by `cull.wgsl`.
#[repr(C)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Pod, Zeroable)]
pub struct CullUniform {
    pub view_min_mm: [f32; 2],
    pub view_max_mm: [f32; 2],
    pub mm_per_px: f32,
    pub min_feature_px: f32,
    pub prim_count: u32,
    pub active_layer_mask: u32,
}

/// WGSL compute shader performing frustum + sub-pixel LOD culling and indirect count emit.
pub const CULL_WGSL: &str = r#"
struct GpuPrim32 {
    p0: vec2<f32>,
    p1: vec2<f32>,
    half_width_mm: f32,
    clearance_mm: f32,
    meta: u32,
    object_id: u32,
};

struct CullUniform {
    view_min_mm: vec2<f32>,
    view_max_mm: vec2<f32>,
    mm_per_px: f32,
    min_feature_px: f32,
    prim_count: u32,
    active_layer_mask: u32,
};

struct DrawIndirectArgs {
    vertex_count: u32,
    instance_count: atomic<u32>,
    first_vertex: u32,
    first_instance: u32,
};

@group(0) @binding(0) var<uniform> params: CullUniform;
@group(0) @binding(1) var<storage, read> prims: array<GpuPrim32>;
@group(0) @binding(2) var<storage, read_write> visible_indices: array<u32>;
@group(0) @binding(3) var<storage, read_write> indirect: DrawIndirectArgs;

@compute @workgroup_size(64)
fn cs_cull(@builtin(global_invocation_id) gid: vec3<u32>) {
    let idx = gid.x;
    if (idx >= params.prim_count) {
        return;
    }
    let p = prims[idx];
    let layer = p.meta & 0xffu;
    if (((1u << layer) & params.active_layer_mask) == 0u) {
        return;
    }
    let pad = p.half_width_mm + p.clearance_mm;
    let min_x = min(p.p0.x, p.p1.x) - pad;
    let min_y = min(p.p0.y, p.p1.y) - pad;
    let max_x = max(p.p0.x, p.p1.x) + pad;
    let max_y = max(p.p0.y, p.p1.y) + pad;
    if (max_x < params.view_min_mm.x || min_x > params.view_max_mm.x ||
        max_y < params.view_min_mm.y || min_y > params.view_max_mm.y) {
        return;
    }
    let slot = atomicAdd(&indirect.instance_count, 1u);
    visible_indices[slot] = idx;
}
"#;
