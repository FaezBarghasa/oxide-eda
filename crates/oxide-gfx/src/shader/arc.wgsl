// CLEAN ROOM DECLARATION
// This shader was written without reference to GPL-licensed software.
// Sources: IPC-2612-1, IEEE 315, IEC 60617, wgpu/WGSL public docs.

const TAU: f32 = 6.28318530718;

struct Camera {
    view_proj: mat4x4<f32>,
    viewport: vec2<f32>,
    mm_per_px: f32,
    // Screen-space legibility floors, in pixels; 0.0 disables. Mirrors
    // `CameraUniform` — the two layouts must agree byte for byte.
    min_stroke_px: f32,
    min_radius_px: f32,
    // Three scalars, not a vec3: a `vec3<f32>` carries 16-byte alignment in
    // WGSL, which would push the struct to 112 bytes and mismatch the
    // 96-byte `CameraUniform`. wgpu rejects the bind group outright.
    _pad0: f32,
    _pad1: f32,
    _pad2: f32,
}

@group(0) @binding(0)
var<uniform> camera: Camera;

struct ArcInstance {
    @location(0) center: vec2<f32>,
    @location(1) radius: f32,
    @location(2) start_angle: f32,
    @location(3) end_angle: f32,
    @location(4) width: f32,
    @location(5) color: vec4<f32>,
};

struct VertexOut {
    @builtin(position) clip_pos: vec4<f32>,
    @location(0) world_pos: vec2<f32>,
    @location(1) center: vec2<f32>,
    @location(2) radius: f32,
    @location(3) start_angle: f32,
    @location(4) end_angle: f32,
    @location(5) half_width: f32,
    @location(6) color: vec4<f32>,
};

fn normalize_angle(angle: f32) -> f32 {
    return angle - floor(angle / TAU) * TAU;
}

fn sdf_arc(
    p: vec2<f32>,
    center: vec2<f32>,
    radius: f32,
    start_angle: f32,
    end_angle: f32,
    half_width: f32,
) -> f32 {
    let local = p - center;
    let radial = abs(length(local) - radius) - half_width;

    var a = normalize_angle(atan2(local.y, local.x) - start_angle);
    var sweep = normalize_angle(end_angle - start_angle);

    // A span of a whole number of turns is a circle, not a zero-length point.
    let raw_span = end_angle - start_angle;
    if (abs(raw_span) > 1e-4 && sweep < 1e-4) {
        return radial;
    }

    let in_sweep = a <= sweep;

    if (!in_sweep) {
        let p0 = center + vec2<f32>(cos(start_angle), sin(start_angle)) * radius;
        let p1 = center + vec2<f32>(cos(end_angle), sin(end_angle)) * radius;
        return min(length(p - p0), length(p - p1)) - half_width;
    }

    return radial;
}

@vertex
fn vs_main(@builtin(vertex_index) vi: u32, inst: ArcInstance) -> VertexOut {
    // The same screen-space legibility floor the line and circle shaders
    // apply, so an arc thins to the identical minimum as the wire it
    // continues. `mm_per_px` turns the pixel floor into world units; `0.0`
    // disables it.
    let width = max(inst.width, camera.min_stroke_px * camera.mm_per_px);
    // Quad sized from the floored width, or a widened arc gets clipped by an
    // extent computed for the original.
    let half_extent = inst.radius + width * 0.5;
    let c0 = inst.center + vec2<f32>(-half_extent, -half_extent);
    let c1 = inst.center + vec2<f32>(-half_extent, half_extent);
    let c2 = inst.center + vec2<f32>(half_extent, -half_extent);
    let c3 = inst.center + vec2<f32>(half_extent, half_extent);

    var world = c2;
    switch (vi) {
        case 0u: {
            world = c0;
        }
        case 1u: {
            world = c1;
        }
        case 2u: {
            world = c2;
        }
        case 3u: {
            world = c1;
        }
        case 4u: {
            world = c3;
        }
        default: {
            world = c2;
        }
    }

    var out: VertexOut;
    out.clip_pos = camera.view_proj * vec4<f32>(world, 0.0, 1.0);
    out.world_pos = world;
    out.center = inst.center;
    out.radius = inst.radius;
    out.start_angle = inst.start_angle;
    out.end_angle = inst.end_angle;
    out.half_width = width * 0.5;
    out.color = inst.color;
    return out;
}

fn analytic_cov(signed_dist_mm: f32, mm_per_px: f32) -> f32 {
    let aa = max(mm_per_px, 1e-9);
    return clamp(0.5 - signed_dist_mm / aa, 0.0, 1.0);
}

@fragment
fn fs_main(input: VertexOut) -> @location(0) vec4<f32> {
    let d = sdf_arc(
        input.world_pos,
        input.center,
        input.radius,
        input.start_angle,
        input.end_angle,
        input.half_width,
    );

    let alpha = analytic_cov(d, camera.mm_per_px);
    return vec4<f32>(input.color.rgb, input.color.a * alpha);
}

// Analytic signed distance to a stroked quadratic Bezier (zero flattening,
// exact screen-space AA). Used for G1-G5 curved/teardrop/serpentine traces.
fn sdf_quad_bezier(
    pos: vec2<f32>,
    a: vec2<f32>,
    b: vec2<f32>,
    c: vec2<f32>,
    half_width: f32,
) -> f32 {
    let ab = b - a;
    let bc = a - 2.0 * b + c;
    let cc = ab * 2.0;
    let dd = a - pos;
    let kk = 1.0 / max(dot(bc, bc), 1e-12);
    let kx = kk * dot(ab, bc);
    let ky = kk * (2.0 * dot(ab, ab) + dot(dd, bc)) / 3.0;
    let kz = kk * dot(dd, ab);
    let p = ky - kx * kx;
    let p3 = p * p * p;
    let q = kx * (2.0 * kx * kx - 3.0 * ky) + kz;
    let h = q * q + 4.0 * p3;
    var res: f32 = 0.0;
    if (h >= 0.0) {
        let sh = sqrt(h);
        let x = (vec2<f32>(sh, -sh) - q) * 0.5;
        let uv = sign(x) * pow(abs(x), vec2<f32>(1.0 / 3.0));
        let t = clamp(uv.x + uv.y - kx, 0.0, 1.0);
        let v = dd + (cc + bc * t) * t;
        res = dot(v, v);
    } else {
        let z = sqrt(-p);
        let v = acos(clamp(q / (p * z * 2.0), -1.0, 1.0)) / 3.0;
        let m = cos(v);
        let n = sin(v) * 1.732050808;
        let t = clamp(vec2<f32>(m + m, -n - m) * z - kx, vec2<f32>(0.0), vec2<f32>(1.0));
        let qx = dd + (cc + bc * t.x) * t.x;
        let qy = dd + (cc + bc * t.y) * t.y;
        res = min(dot(qx, qx), dot(qy, qy));
    }
    return sqrt(res) - half_width;
}
