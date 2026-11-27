// Son işlem: önceki karenin hafif izi (frame blend) + karakter üstüne yumuşak bloom.
struct P {
    a: vec4<f32>, // blend_decay (0=kapalı), bloom_strength (0=kapalı), bloom_radius_px, _
    b: vec4<f32>, // res.xy, _, _
};
@group(0) @binding(0) var<uniform> p: P;
@group(0) @binding(1) var cur: texture_2d<f32>;
@group(0) @binding(2) var prev: texture_2d<f32>;

@vertex
fn vs(@builtin(vertex_index) i: u32) -> @builtin(position) vec4<f32> {
    let q = vec2<f32>(f32((i << 1u) & 2u), f32(i & 2u));
    return vec4<f32>(q * 2.0 - 1.0, 0.0, 1.0);
}

fn load_clamped(t: texture_2d<f32>, q: vec2<i32>) -> vec3<f32> {
    let hi = vec2<i32>(p.b.xy) - vec2<i32>(1, 1);
    return textureLoad(t, clamp(q, vec2<i32>(0, 0), hi), 0).rgb;
}

@fragment
fn fs(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    let q = vec2<i32>(pos.xy);
    var c = load_clamped(cur, q);
    if (p.a.y > 0.0) {
        let r = i32(p.a.z);
        var s = vec3<f32>(0.0);
        s = s + load_clamped(cur, q + vec2<i32>(r, 0));
        s = s + load_clamped(cur, q + vec2<i32>(-r, 0));
        s = s + load_clamped(cur, q + vec2<i32>(0, r));
        s = s + load_clamped(cur, q + vec2<i32>(0, -r));
        s = s + load_clamped(cur, q + vec2<i32>(r, r));
        s = s + load_clamped(cur, q + vec2<i32>(-r, -r));
        s = s + load_clamped(cur, q + vec2<i32>(r, -r));
        s = s + load_clamped(cur, q + vec2<i32>(-r, r));
        c = c + p.a.y * (s / 8.0);
    }
    if (p.a.x > 0.0) {
        c = max(c, load_clamped(prev, q) * p.a.x);
    }
    return vec4<f32>(min(c, vec3<f32>(1.0)), 1.0);
}
