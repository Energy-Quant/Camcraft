//! Amanatides–Woo voxel traversal and separable Sobel occupancy shading from published grid methods.

// The host supplies the inverse view-projection and stock transforms, and stores
// cells with x as the fastest axis. Depth is written in WebGPU's 0..1 range.
pub const SHADER: &str = r#"
struct Params {
    inverse_vp: mat4x4<f32>,
    inverse_stock: mat4x4<f32>,
    stock_vp: mat4x4<f32>,
    eye: vec4<f32>,
    low_pitch: vec4<f32>,
    dims_frame: vec4<u32>,
    flags: vec4<u32>, // model, allowance, section, packed viewport size
};
@group(0) @binding(0) var<uniform> p: Params;
@group(0) @binding(1) var cells: texture_3d<u32>;

struct VertexOut { @builtin(position) position: vec4<f32> };
@vertex fn vertex(@builtin(vertex_index) i: u32) -> VertexOut {
    var positions = array<vec2<f32>, 3>(vec2(-1.0, -1.0), vec2(3.0, -1.0), vec2(-1.0, 3.0));
    var out: VertexOut;
    out.position = vec4(positions[i], 0.0, 1.0);
    return out;
}
fn word(c: vec3<i32>) -> u32 {
    let dims = vec3<i32>(p.dims_frame.xyz);
    if (any(c < vec3(0)) || any(c >= dims)) { return 0u; }
    let center_y = p.low_pitch.y + (f32(c.y) + 0.5) * p.low_pitch.w;
    if (p.flags.z != 0u && center_y < 0.0) { return 0u; }
    return textureLoad(cells, c, 0).x;
}
fn occupied(c: vec3<i32>) -> bool {
    let w = word(c);
    if (p.flags.x != 0u) { return (w & 65536u) != 0u; }
    return (w & 65535u) > p.dims_frame.w;
}
struct Surface {
    normal: vec3<f32>,
    occlusion: f32,
    recent: f32,
};
fn surface_shading(cell: vec3<i32>, fallback_normal: vec3<f32>) -> Surface {
    // A [1,2,1] smoothing kernel on each axis suppresses voxel-face normals.
    // Geometry and fragment depth still use the exact DDA intersection.
    var gradient = vec3(0.0);
    var coverage = 0.0;
    var recent_weight = 0.0;
    for (var iz = -1; iz <= 1; iz++) {
        for (var iy = -1; iy <= 1; iy++) {
            for (var ix = -1; ix <= 1; ix++) {
                let offset = vec3(ix, iy, iz);
                let weight = f32((2-abs(ix)) * (2-abs(iy)) * (2-abs(iz)));
                let bits = word(cell + offset);
                var solid = (bits & 65535u) > p.dims_frame.w;
                if (p.flags.x != 0u) { solid = (bits & 65536u) != 0u; }
                let density = select(0.0, 1.0, solid);
                gradient -= vec3<f32>(offset) * density * weight;
                coverage += density * weight;
                let removed_at = bits & 65535u;
                if (p.flags.x == 0u && removed_at > 0u && removed_at <= p.dims_frame.w) {
                    let age = p.dims_frame.w - removed_at;
                    if (age < 20u) {
                        recent_weight += weight * (1.0 - f32(age)/20.0);
                    }
                }
            }
        }
    }
    var result: Surface;
    let magnitude = dot(gradient, gradient);
    result.normal = fallback_normal;
    if (magnitude > 1e-8) { result.normal = gradient * inverseSqrt(magnitude); }
    result.occlusion = 1.0 - 0.16 * clamp((coverage/64.0 - 0.35)/0.65, 0.0, 1.0);
    result.recent = clamp(recent_weight/16.0, 0.0, 1.0);
    return result;
}
struct FragmentOut { @location(0) color: vec4<f32>, @builtin(frag_depth) depth: f32 };
@fragment fn fragment(@builtin(position) pos: vec4<f32>) -> FragmentOut {
    // flags.w packs width and height as two 16-bit integers.
    let size = vec2<f32>(f32(p.flags.w & 65535u), f32(p.flags.w >> 16u));
    let ndc = vec2(2.0 * pos.x / size.x - 1.0, 1.0 - 2.0 * pos.y / size.y);
    let far_h = p.inverse_vp * vec4(ndc, 1.0, 1.0);
    let far = far_h.xyz / far_h.w;
    let origin = (p.inverse_stock * vec4(p.eye.xyz, 1.0)).xyz;
    let direction = normalize((p.inverse_stock * vec4(normalize(far - p.eye.xyz), 0.0)).xyz);
    let lo = p.low_pitch.xyz;
    let hi = lo + vec3<f32>(p.dims_frame.xyz) * p.low_pitch.w;
    // Clamp near-zero components to avoid NaNs on slab boundaries.
    let signs = select(vec3(-1.0), vec3(1.0), direction >= vec3(0.0));
    let safe_dir = signs * max(abs(direction), vec3(1e-8));
    let a = (lo - origin) / safe_dir;
    let b = (hi - origin) / safe_dir;
    let near = max(max(min(a.x,b.x), min(a.y,b.y)), min(a.z,b.z));
    let far_t = min(min(max(a.x,b.x), max(a.y,b.y)), max(a.z,b.z));
    var t = max(near, 0.0);
    if (far_t < t) { discard; }
    let q = origin + direction * (t + p.low_pitch.w * 0.0001);
    var cell = clamp(vec3<i32>(floor((q-lo)/p.low_pitch.w)), vec3(0), vec3<i32>(p.dims_frame.xyz)-vec3(1));
    let step = vec3<i32>(signs);
    let boundary = lo + (vec3<f32>(cell) + select(vec3(0.0),vec3(1.0),step > vec3(0))) * p.low_pitch.w;
    var next = (boundary-origin)/safe_dir;
    let delta = abs(vec3(p.low_pitch.w)/safe_dir);
    var face = -direction;
    let max_steps = p.dims_frame.x + p.dims_frame.y + p.dims_frame.z + 3u;
    for (var n = 0u; n < max_steps && t <= far_t; n++) {
        if (occupied(cell)) {
            let hit = origin + direction * t;
            let clip = p.stock_vp * vec4(hit, 1.0);
            let depth = clip.z / clip.w;
            if (clip.w <= 0.0 || depth < 0.0 || depth > 1.0) { discard; }
            let shading = surface_shading(cell, face);
            let normal = shading.normal;
            let light = normalize(vec3(0.4, -0.5, 0.8));
            let diffuse = max(dot(normal, light), 0.0);
            let rim = pow(max(1.0 - max(dot(normal, -direction), 0.0), 0.0), 2.0);
            let half_sum = light - direction;
            let half_vector = half_sum * inverseSqrt(max(dot(half_sum,half_sum), 1e-8));
            let specular = pow(max(dot(normal, half_vector), 0.0), 40.0);
            let w = word(cell);
            var base = vec3(0.63, 0.68, 0.73);
            if (p.flags.x == 0u) { base = mix(base, vec3(0.38,0.70,0.70), shading.recent * 0.32); }
            if (p.flags.x == 0u && p.flags.y != 0u && (w & 65536u) == 0u) { base = vec3(0.8, 0.48, 0.16); }
            let lighting = (0.32 + 0.65 * diffuse) * shading.occlusion;
            var out: FragmentOut;
            out.color = vec4(clamp(base * lighting + vec3(0.16)*specular + vec3(0.10)*rim,vec3(0.0),vec3(1.0)), 1.0);
            out.depth = depth;
            return out;
        }
        if (next.x <= next.y && next.x <= next.z) {
            t = next.x; next.x += delta.x; cell.x += step.x; face = vec3(-f32(step.x),0.0,0.0);
        } else if (next.y <= next.z) {
            t = next.y; next.y += delta.y; cell.y += step.y; face = vec3(0.0,-f32(step.y),0.0);
        } else {
            t = next.z; next.z += delta.z; cell.z += step.z; face = vec3(0.0,0.0,-f32(step.z));
        }
    }
    discard;
}
"#;
