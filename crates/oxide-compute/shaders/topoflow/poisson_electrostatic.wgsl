// Frequency-domain Poisson solver: psi_hat(kx, ky) = rho_hat(kx, ky) / (kx^2 + ky^2)
// DC mode (0, 0) is zeroed.

struct PoissonParams {
    width: u32,
    height: u32,
    kappa: f32,
    _pad: u32,
}

@group(0) @binding(0) var<uniform> params: PoissonParams;
@group(0) @binding(1) var<storage, read_write> freq_buf: array<vec2<f32>>;

@compute @workgroup_size(16, 16, 1)
fn main(@builtin(global_invocation_id) gid: vec3<u32>) {
    let x = gid.x;
    let y = gid.y;
    if (x >= params.width || y >= params.height) {
        return;
    }

    let idx = y * params.width + x;
    if (x == 0u && y == 0u) {
        freq_buf[idx] = vec2<f32>(0.0, 0.0);
        return;
    }

    let kx = select(f32(x) - f32(params.width), f32(x), x <= params.width / 2u);
    let ky = select(f32(y) - f32(params.height), f32(y), y <= params.height / 2u);
    let k2 = (kx * kx + ky * ky) * max(params.kappa, 1e-6);

    freq_buf[idx] = freq_buf[idx] / k2;
}
