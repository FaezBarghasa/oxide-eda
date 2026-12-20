// Batched 1D Radix-2 FFT pass in workgroup shared memory (for 2D Stockham/Cooley-Tukey FFT).
// Supports up to N = 256 per axis in a single workgroup.

struct FftParams {
    n: u32,
    direction: f32, // 1.0 for forward, -1.0 for inverse
    axis: u32,      // 0 = horizontal (rows), 1 = vertical (cols)
    scale: f32,     // 1.0 for forward, 1.0 / f32(n) for inverse
}

@group(0) @binding(0) var<uniform> params: FftParams;
@group(0) @binding(1) var<storage, read> input_buf: array<vec2<f32>>;
@group(0) @binding(2) var<storage, read_write> output_buf: array<vec2<f32>>;

var<workgroup> smem: array<vec2<f32>, 256>;

fn bit_reverse(x: u32, log2n: u32) -> u32 {
    var v = x;
    var r: u32 = 0u;
    for (var i: u32 = 0u; i < log2n; i = i + 1u) {
        r = (r << 1u) | (v & 1u);
        v = v >> 1u;
    }
    return r;
}

@compute @workgroup_size(256, 1, 1)
fn main(
    @builtin(local_invocation_id) lid: vec3<u32>,
    @builtin(workgroup_id) wid: vec3<u32>,
) {
    let tid = lid.x;
    let n = params.n;
    if (tid >= n) {
        return;
    }

    let row_or_col = wid.x;
    var log2n: u32 = 0u;
    var tmp = n;
    while (tmp > 1u) {
        tmp = tmp >> 1u;
        log2n = log2n + 1u;
    }

    let rev = bit_reverse(tid, log2n);
    let idx_in = select(rev * n + row_or_col, row_or_col * n + rev, params.axis == 0u);
    smem[tid] = input_buf[idx_in];
    workgroupBarrier();

    let pi = 3.14159265358979323846;
    var step: u32 = 1u;
    for (var s: u32 = 0u; s < log2n; s = s + 1u) {
        let half = step;
        let full = step << 1u;
        let group = tid / full;
        let pos = tid % full;
        if (pos < half) {
            let i0 = group * full + pos;
            let i1 = i0 + half;
            let angle = -params.direction * 2.0 * pi * f32(pos) / f32(full);
            let w = vec2<f32>(cos(angle), sin(angle));
            let a = smem[i0];
            let b = smem[i1];
            let wb = vec2<f32>(w.x * b.x - w.y * b.y, w.x * b.y + w.y * b.x);
            smem[i0] = a + wb;
            smem[i1] = a - wb;
        }
        workgroupBarrier();
        step = full;
    }

    let idx_out = select(tid * n + row_or_col, row_or_col * n + tid, params.axis == 0u);
    output_buf[idx_out] = smem[tid] * params.scale;
}
