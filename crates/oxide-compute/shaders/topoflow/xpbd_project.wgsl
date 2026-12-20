// Parallel color-batched XPBD clearance projection for elastic ribbon inflation.
// Constraints in the same color batch are disjoint, requiring zero atomics.

struct XpbdConstraint {
    node_a: u32,
    node_b: u32,
    min_dist: f32,
    compliance: f32,
}

struct XpbdParams {
    num_constraints: u32,
    _pad0: u32,
    _pad1: u32,
    _pad2: u32,
}

@group(0) @binding(0) var<uniform> params: XpbdParams;
@group(0) @binding(1) var<storage, read> constraints: array<XpbdConstraint>;
@group(0) @binding(2) var<storage, read_write> positions: array<vec2<f32>>;
@group(0) @binding(3) var<storage, read> inv_mass: array<f32>;

@compute @workgroup_size(64, 1, 1)
fn main(@builtin(global_invocation_id) gid: vec3<u32>) {
    let idx = gid.x;
    if (idx >= params.num_constraints) {
        return;
    }

    let c = constraints[idx];
    let pa = positions[c.node_a];
    let pb = positions[c.node_b];
    let wa = inv_mass[c.node_a];
    let wb = inv_mass[c.node_b];
    let w_sum = wa + wb + c.compliance;
    if (w_sum <= 1e-12) {
        return;
    }

    let diff = pb - pa;
    let dist = length(diff);
    if (dist < c.min_dist && dist > 1e-9) {
        let corr = (c.min_dist - dist) / w_sum;
        let n = diff / dist;
        positions[c.node_a] = pa - n * (corr * wa);
        positions[c.node_b] = pb + n * (corr * wb);
    }
}
