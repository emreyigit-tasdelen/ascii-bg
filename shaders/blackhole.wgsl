// Karadelik sahnesi (T2): hücre çözünürlüğünde parlaklık (a) + renk (rgb). noise.wgsl öne eklenir.
struct S {
    a: vec4<f32>, // grid.xy, time, seed
    e: vec4<f32>, // res.xy, cell.xy (px)
    b: vec4<f32>, // shadow, dir, flat, turb
    c: vec4<f32>, // r_in, r_out, palette, jet
    d: vec4<f32>, // main, others_on, _, _
};
@group(0) @binding(0) var<uniform> s: S;

const TAU: f32 = 6.28318530718;

@vertex
fn vs(@builtin(vertex_index) i: u32) -> @builtin(position) vec4<f32> {
    let p = vec2<f32>(f32((i << 1u) & 2u), f32(i & 2u));
    return vec4<f32>(p * 2.0 - 1.0, 0.0, 1.0);
}

// Disk gazı: r (R_s biriminde), phi (dönmüş açı) -> ham parlaklık 0..1+
fn disk_gas(r: f32, phi: f32, t: f32) -> f32 {
    let r_in = s.c.x;
    let r_out = s.c.y;
    let omega = s.b.y * 0.9 * pow(r / r_in, -1.5); // ω ∝ r^-1.5 (içte hızlı)
    let ph = phi - omega * t;
    let u = vec2<f32>(ph * 2.2 + s.b.w, r * 1.6);
    let n = fbm(u * vec2<f32>(1.0, 1.0)) * 0.65 + fbm(u * 2.7 + 5.0) * 0.35;
    let temp = pow(r_in / r, 0.75); // içte sıcak
    let edge = smoothstep(r_in, r_in * 1.12, r) * (1.0 - smoothstep(r_out * 0.75, r_out, r));
    return (0.25 + 0.95 * n) * temp * 1.25 * edge;
}

@fragment
fn fs(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    let cellpos = (pos.xy) * s.e.zw; // hücre merkezi piksel uzayında
    let res = s.e.xy;
    let R = s.b.x * min(res.x, res.y);
    let p = vec2<f32>(cellpos.x - res.x * 0.5, res.y * 0.5 - cellpos.y) / R; // y yukarı, R_s birimi
    let t = s.a.z;
    var b = 0.0;
    let k = s.b.z;
    // Disk düzlemine ters dönüşüm (ön yarı: y<0).
    let dp = vec2<f32>(p.x, p.y / k);
    let r = length(dp);
    if (p.y < 0.0 && r > s.c.x && r < s.c.y) {
        b = disk_gas(r, atan2(dp.y, dp.x), t);
    }
    let col = mix(vec3<f32>(0.2, 0.02, 0.02), vec3<f32>(1.0, 0.91, 0.66), clamp(b, 0.0, 1.0));
    return vec4<f32>(col, clamp(b, 0.0, 0.999));
}
