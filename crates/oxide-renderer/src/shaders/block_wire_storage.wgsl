// Block-wire storage-buffer vertex/fragment shader (6x VRAM reduction: 64 B/segment vs 384 B/segment).
// Adapted from HakanSeven12/OpenCADStudio v2026.53.0 (src/shaders/block_wire_storage.wgsl, GPL-3.0-or-later).

struct WireUniforms {
    view_proj: mat4x4<f32>,
    viewport_size: vec2<f32>,
    eye_high: vec2<f32>,
    eye_low: vec2<f32>,
    pixel_scale: f32,
    bg_packed: u32,
}

// All-scalar layout avoids vec3 16-byte storage padding: exact 64-byte stride per segment.
struct WireSegment {
    ax: f32, ay: f32, az: f32,
    bx: f32, by: f32, bz: f32,
    ax_lo: f32, ay_lo: f32,
    bx_lo: f32, by_lo: f32,
    width_px: f32,
    r: f32, g: f32, b: f32, a: f32,
    bg_rule: u32,
}

@group(0) @binding(0) var<uniform> u: WireUniforms;
@group(0) @binding(1) var<storage, read> segments: array<WireSegment>;

struct VOut {
    @builtin(position) clip: vec4<f32>,
    @location(0) color: vec4<f32>,
    @location(1) edge_dist: f32,
}

fn resolve_bg(color: vec4<f32>, rule: u32) -> vec4<f32> {
    if rule == 0u || u.bg_packed == 0u {
        return color;
    }
    let p = u.bg_packed - 1u;
    let bg = vec3<f32>(
        f32((p >> 16u) & 255u),
        f32((p >> 8u) & 255u),
        f32(p & 255u),
    ) / 255.0;
    let lum = dot(bg, vec3<f32>(0.299, 0.587, 0.114));
    var rgb = color.rgb;
    if (rule & 1u) != 0u {
        if all(rgb == vec3<f32>(1.0)) && lum > 0.5 {
            rgb = vec3<f32>(0.0);
        } else if all(rgb == vec3<f32>(0.0)) && lum <= 0.5 {
            rgb = vec3<f32>(1.0);
        }
    }
    return vec4<f32>(rgb, color.a);
}

@vertex
fn vs_main(@builtin(vertex_index) vid: u32) -> VOut {
    let seg_idx = vid / 6u;
    let corner = vid % 6u;
    let s = segments[seg_idx];

    // Quad corner mapping: 2 triangles per segment.
    let end_t = select(0.0, 1.0, corner == 1u || corner == 2u || corner == 4u);
    let side = select(-1.0, 1.0, corner == 2u || corner == 3u || corner == 5u);

    let px_hi = mix(s.ax, s.bx, end_t);
    let py_hi = mix(s.ay, s.by, end_t);
    let px_lo = mix(s.ax_lo, s.bx_lo, end_t);
    let py_lo = mix(s.ay_lo, s.by_lo, end_t);
    let pz = mix(s.az, s.bz, end_t);

    // Double-single Relative-to-Eye (RTE) subtraction for sub-micron precision on large panels.
    let rel_x = (px_hi - u.eye_high.x) + (px_lo - u.eye_low.x);
    let rel_y = (py_hi - u.eye_high.y) + (py_lo - u.eye_low.y);

    let dir = vec2<f32>(s.bx - s.ax, s.by - s.ay);
    let len = max(length(dir), 1e-6);
    let perp = vec2<f32>(-dir.y, dir.x) / len;
    let half_w = max(s.width_px * 0.5, 0.5 / max(u.pixel_scale, 1e-3));

    var out: VOut;
    let world = vec4<f32>(rel_x + perp.x * side * half_w, rel_y + perp.y * side * half_w, pz, 1.0);
    out.clip = u.view_proj * world;
    out.color = resolve_bg(vec4<f32>(s.r, s.g, s.b, s.a), s.bg_rule);
    out.edge_dist = side;
    return out;
}

@fragment
fn fs_main(in: VOut) -> @location(0) vec4<f32> {
    let aa = 1.0 - smoothstep(0.75, 1.0, abs(in.edge_dist));
    return vec4<f32>(in.color.rgb, in.color.a * aa);
}
