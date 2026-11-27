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

// Arka plan yıldızı (hücre başına hash); q: lensle bükülmüş koordinat.
fn star_at(q: vec2<f32>) -> f32 {
    let c = floor(q * 14.0);
    let h = hash21(c + s.a.w);
    if (h > 0.985) { return 0.25 + 0.5 * hash21(c * 1.7 + 3.0); }
    return 0.0;
}

@fragment
fn fs(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    let res = s.e.xy;
    let R = s.b.x * min(res.x, res.y);
    let cellpos = pos.xy * s.e.zw;
    let p = vec2<f32>(cellpos.x - res.x * 0.5, res.y * 0.5 - cellpos.y) / R; // y yukarı, R_s birimi
    let t = s.a.z;
    let k = s.b.z;
    let rho = length(p);
    var b = 0.0;
    // Arka plan yıldızları, lensle dışa bükülür; gölge içinde yok.
    if (rho > 1.0) {
        b = star_at(p * (1.0 + 1.0 / (rho * rho)) + vec2<f32>(0.0, 0.0)) * 0.9;
    }
    // Arka yarı halka: diskin gölgenin ARKASINDAN bükülüp üstte görünen görüntüsü.
    if (p.y > 0.0 && rho > 1.02) {
        let band = (rho - 1.02) / (s.c.y * 0.20);
        if (band < 1.0) {
            let r_eq = mix(s.c.x, s.c.y * 0.8, band);
            let ph = atan2(p.y, p.x) + 3.14159;
            let g = disk_gas(r_eq, ph, t) * (1.0 - band * band) * 1.1;
            b = max(b, g);
        }
    }
    // Foton halkası: gölge kenarında ince parlak halka.
    b = max(b, 1.25 * exp(-pow((rho - 1.0) / 0.05, 2.0)));
    // Gölge içi karanlık.
    if (rho < 1.0) { b = 0.0; }
    // Ön disk (y<0): gölgenin önünden geçer.
    let dp = vec2<f32>(p.x, p.y / k);
    let r = length(dp);
    if (p.y < 0.0 && r > s.c.x && r < s.c.y) {
        b = max(b, disk_gas(r, atan2(dp.y, dp.x), t));
    }
    let col = mix(vec3<f32>(0.2, 0.02, 0.02), vec3<f32>(1.0, 0.91, 0.66), clamp(b, 0.0, 1.0));
    return vec4<f32>(col, clamp(b, 0.0, 0.999));
}
