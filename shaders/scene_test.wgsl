// T1.4/T1.6 test sahnesi: hücre çözünürlüğünde parlaklık (a) + renk (rgb). Gerçek sahneler F2+.
struct S {
    a: vec4<f32>, // grid.xy, time, seed
};
@group(0) @binding(0) var<uniform> s: S;

@vertex
fn vs(@builtin(vertex_index) i: u32) -> @builtin(position) vec4<f32> {
    let p = vec2<f32>(f32((i << 1u) & 2u), f32(i & 2u));
    return vec4<f32>(p * 2.0 - 1.0, 0.0, 1.0);
}

@fragment
fn fs(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    let grid = s.a.xy;
    let t = s.a.z * 0.15;
    let uv = pos.xy / grid;
    let n = fbm(uv * 4.0 + vec2<f32>(t, -t * 0.7) + s.a.w);
    let b = clamp(n * 1.4 - 0.15, 0.0, 1.0);
    // Sıcak palet (STYLE §7): koyu kırmızı → kırmızı → turuncu → kehribar → soluk altın.
    let c0 = vec3<f32>(0.165, 0.020, 0.020);
    let c1 = vec3<f32>(0.545, 0.102, 0.039);
    let c2 = vec3<f32>(0.910, 0.329, 0.102);
    let c3 = vec3<f32>(0.961, 0.651, 0.137);
    let c4 = vec3<f32>(1.000, 0.914, 0.659);
    var col = mix(c0, c1, smoothstep(0.0, 0.25, b));
    col = mix(col, c2, smoothstep(0.25, 0.5, b));
    col = mix(col, c3, smoothstep(0.5, 0.75, b));
    col = mix(col, c4, smoothstep(0.75, 1.0, b));
    return vec4<f32>(col, b);
}
