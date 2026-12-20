// Entropic Pin-Swap Matrix Scaling (Sinkhorn-Knopp) per swappable bank.
// One workgroup per bank; matrix size n_b <= 64.

struct SinkhornParams {
    n_b: u32,
    epsilon: f32,
    iters: u32,
    _pad: u32,
}

@group(0) @binding(0) var<uniform> params: SinkhornParams;
@group(0) @binding(1) var<storage, read> cost_matrix: array<f32>;
@group(0) @binding(2) var<storage, read_write> prob_matrix: array<f32>;

var<workgroup> row_scale: array<f32, 64>;
var<workgroup> col_scale: array<f32, 64>;

@compute @workgroup_size(64, 1, 1)
fn main(
    @builtin(local_invocation_id) lid: vec3<u32>,
    @builtin(workgroup_id) wid: vec3<u32>,
) {
    let tid = lid.x;
    let n = params.n_b;
    let bank_offset = wid.x * n * n;

    if (tid < n) {
        row_scale[tid] = 1.0;
        col_scale[tid] = 1.0;
    }
    workgroupBarrier();

    let eps = max(params.epsilon, 1e-4);

    for (var it: u32 = 0u; it < params.iters; it = it + 1u) {
        if (tid < n) {
            var sum_r: f32 = 0.0;
            for (var c: u32 = 0u; c < n; c = c + 1u) {
                let k = exp(-cost_matrix[bank_offset + tid * n + c] / eps);
                sum_r = sum_r + k * col_scale[c];
            }
            row_scale[tid] = 1.0 / max(sum_r, 1e-12);
        }
        workgroupBarrier();

        if (tid < n) {
            var sum_c: f32 = 0.0;
            for (var r: u32 = 0u; r < n; r = r + 1u) {
                let k = exp(-cost_matrix[bank_offset + r * n + tid] / eps);
                sum_c = sum_c + k * row_scale[r];
            }
            col_scale[tid] = 1.0 / max(sum_c, 1e-12);
        }
        workgroupBarrier();
    }

    if (tid < n) {
        for (var c: u32 = 0u; c < n; c = c + 1u) {
            let k = exp(-cost_matrix[bank_offset + tid * n + c] / eps);
            prob_matrix[bank_offset + tid * n + c] = row_scale[tid] * k * col_scale[c];
        }
    }
}
