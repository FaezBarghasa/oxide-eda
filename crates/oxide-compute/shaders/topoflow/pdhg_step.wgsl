// Primal-Dual Hybrid Gradient (PDHG / Chambolle-Pock) step for Multi-Commodity Optimal Transport.
// Updates dual potential phi and primal flux J = (Jx, Jy) with return-plane cost mask and
// BGA channel capacity barrier.

struct PdhgParams {
    width: u32,
    height: u32,
    num_layers: u32,
    num_bundles: u32,
    tau: f32,
    sigma: f32,
    theta: f32,
    lambda_cap: f32,
}

@group(0) @binding(0) var<uniform> params: PdhgParams;
@group(0) @binding(1) var<storage, read_write> flux_j: array<vec2<f32>>;
@group(0) @binding(2) var<storage, read_write> flux_bar: array<vec2<f32>>;
@group(0) @binding(3) var<storage, read_write> dual_phi: array<f32>;
@group(0) @binding(4) var<storage, read> cost_mask: array<f32>;
@group(0) @binding(5) var<storage, read> pin_rho: array<f32>;
@group(0) @binding(6) var<storage, read> cap_limit: array<f32>;

@compute @workgroup_size(8, 8, 1)
fn main(@builtin(global_invocation_id) gid: vec3<u32>) {
    let x = gid.x;
    let y = gid.y;
    let kl = gid.z; // bundle * num_layers + layer
    if (x >= params.width || y >= params.height || kl >= params.num_bundles * params.num_layers) {
        return;
    }

    let stride_xy = params.width * params.height;
    let cell = y * params.width + x;
    let idx = kl * stride_xy + cell;

    // 1. Dual update: phi <- phi + sigma * (div(J_bar) - rho)
    let j_c = flux_bar[idx];
    let j_l = select(vec2<f32>(0.0), flux_bar[idx - 1u], x > 0u);
    let j_d = select(vec2<f32>(0.0), flux_bar[idx - params.width], y > 0u);
    let div_j = (j_c.x - j_l.x) + (j_c.y - j_d.y);
    let phi_new = dual_phi[idx] + params.sigma * (div_j - pin_rho[idx]);
    dual_phi[idx] = phi_new;

    // 2. Primal update: J <- shrink(J + tau * grad(phi), tau * cost)
    let phi_r = select(phi_new, dual_phi[idx + 1u], x + 1u < params.width);
    let phi_u = select(phi_new, dual_phi[idx + params.width], y + 1u < params.height);
    let grad_phi = vec2<f32>(phi_r - phi_new, phi_u - phi_new);

    let j_old = flux_j[idx];
    let j_cand = j_old + params.tau * grad_phi;
    let norm_j = length(j_cand);
    let layer = kl % params.num_layers;
    let cap_cell = layer * stride_xy + cell;
    let cost = cost_mask[cap_cell] + params.lambda_cap * max(0.0, norm_j - cap_limit[cap_cell]);
    let thresh = params.tau * cost;

    var j_new = vec2<f32>(0.0, 0.0);
    if (norm_j > thresh && norm_j > 1e-8) {
        j_new = j_cand * ((norm_j - thresh) / norm_j);
    }

    flux_j[idx] = j_new;
    flux_bar[idx] = j_new + params.theta * (j_new - j_old);
}
