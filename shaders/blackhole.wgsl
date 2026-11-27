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

fn pal(i: u32, k: u32) -> vec3<f32> {
    // STYLE §7: 3 palet x 5 basamak.
    if (i == 0u) {
        if (k == 0u) { return vec3<f32>(0.165, 0.020, 0.020); }
        if (k == 1u) { return vec3<f32>(0.545, 0.102, 0.039); }
        if (k == 2u) { return vec3<f32>(0.910, 0.329, 0.102); }
        if (k == 3u) { return vec3<f32>(0.961, 0.651, 0.137); }
        return vec3<f32>(1.000, 0.914, 0.659);
    }
    if (i == 1u) {
        if (k == 0u) { return vec3<f32>(0.016, 0.071, 0.169); }
        if (k == 1u) { return vec3<f32>(0.043, 0.227, 0.478); }
        if (k == 2u) { return vec3<f32>(0.180, 0.525, 0.871); }
        if (k == 3u) { return vec3<f32>(0.612, 0.827, 1.000); }
        return vec3<f32>(0.949, 0.980, 1.000);
    }
    if (k == 0u) { return vec3<f32>(0.071, 0.016, 0.122); }
    if (k == 1u) { return vec3<f32>(0.247, 0.059, 0.420); }
    if (k == 2u) { return vec3<f32>(0.557, 0.176, 0.886); }
    if (k == 3u) { return vec3<f32>(0.835, 0.545, 1.000); }
    return vec3<f32>(1.000, 0.918, 1.000);
}

fn palette(b: f32) -> vec3<f32> {
    let i = u32(s.c.z);
    var col = mix(pal(i, 0u), pal(i, 1u), smoothstep(0.0, 0.25, b));
    col = mix(col, pal(i, 2u), smoothstep(0.25, 0.5, b));
    col = mix(col, pal(i, 3u), smoothstep(0.5, 0.75, b));
    return mix(col, pal(i, 4u), smoothstep(0.75, 1.0, b));
}

// Doppler: yaklaşan taraf parlak, uzaklaşan sönük. cphi = disk düzleminde cos(açı).
fn doppler(r: f32, cphi: f32) -> f32 {
    let beta = clamp(0.55 * pow(s.c.x / r, 0.5), 0.0, 0.8);
    return 1.0 + 0.6 * beta * s.b.y * cphi * 1.6;
}

// Jet: disk eksenine (ekranda dikey) dar koni, yukarı akan düğümler.
fn jet(p: vec2<f32>, t: f32) -> f32 {
    let L = s.c.w;
    if (L <= 0.0) { return 0.0; }
    let y = abs(p.y);
    if (y < 0.8 || y > L) { return 0.0; }
    let w = 0.10 + 0.045 * y;
    let core = exp(-pow(p.x / w, 2.0));
    let flow = fbm(vec2<f32>(p.x * 2.0 + s.b.w, y * 1.4 - t * 0.9 * sign(p.y)));
    return core * (1.0 - y / L) * (0.35 + 0.9 * flow) * 0.9;
}

fn wrap_pi(a: f32) -> f32 {
    return a - TAU * floor((a + 3.14159265) / TAU);
}

// Madde akıntısı: dışarıdan içe spiral kuyruklu parlak yay. age: sn (negatif = yok).
fn stream(p: vec2<f32>, age: f32) -> f32 {
    if (age < 0.0) { return 0.0; }
    let rho = length(p);
    if (rho < 1.1 || rho > 12.0) { return 0.0; }
    let sp = 1.0 - pow((rho - 1.1) / 12.0, 1.0 / 1.3); // 0 dışta, 1 içte
    let head = age / 11.0;
    let trail = head - sp;
    if (trail < 0.0 || trail > 0.28) { return 0.0; }
    let th0 = s.b.w * 0.013;
    let th = th0 + sp * 2.6 * s.b.y;
    let d = wrap_pi(atan2(p.y, p.x) - th);
    let w = 0.05 + 0.10 * (trail / 0.28);
    return exp(-pow(d / w, 2.0)) * (1.0 - trail / 0.28) * 1.0;
}

// Parlama: genişleyen şok halkası + diske geçici ışık patlaması.
fn shock(rho: f32, age: f32) -> f32 {
    if (age < 0.0) { return 0.0; }
    let rf = 1.0 + age * 2.2;
    return exp(-pow((rho - rf) / (0.18 + 0.05 * age), 2.0)) * (1.0 - age / 7.0) * 1.3;
}

// Yörüngede dolaşan kıvılcımlar (hash ile, 32 nokta).
fn sparks(p: vec2<f32>, t: f32) -> f32 {
    var acc = 0.0;
    let cell = s.e.zw / (s.b.x * min(s.e.x, s.e.y)); // hücre boyu R_s biriminde
    for (var i = 0u; i < 32u; i = i + 1u) {
        let h1 = hash21(vec2<f32>(f32(i), 1.7 + s.a.w));
        let h2 = hash21(vec2<f32>(f32(i), 9.1 + s.a.w));
        let r = mix(s.c.x * 0.95, s.c.y * 0.9, h1);
        let ph = h2 * TAU + s.b.y * 1.1 * pow(r / s.c.x, -1.5) * t;
        let q = vec2<f32>(r * cos(ph), r * sin(ph) * s.b.z);
        let d = (p - q) / cell;
        if (dot(d, d) < 0.45) { acc = max(acc, 0.85); }
    }
    return acc;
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
    // Ana olmayan monitör: seyrek sönük yıldız alanı (others=stars) ya da boşluk.
    if (s.d.x < 0.5) {
        if (s.d.y > 0.5) {
            let sb = star_at(p * 0.8 + vec2<f32>(7.0, 3.0)) * 0.7;
            return vec4<f32>(palette(sb), clamp(sb, 0.0, 0.999));
        }
        return vec4<f32>(0.0, 0.0, 0.0, 0.0);
    }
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
            let g = disk_gas(r_eq, ph, t) * (1.0 - band * band) * 1.1 * doppler(r_eq, cos(ph));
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
        b = max(b, disk_gas(r, atan2(dp.y, dp.x), t) * doppler(r, dp.x / r));
    }
    b = max(b, jet(p, t));
    b = max(b, sparks(p, t) * select(0.0, 1.0, rho > 1.0));
    b = max(b, stream(p, s.d.z));
    let fl = s.d.w;
    b = max(b, shock(rho, fl));
    if (fl >= 0.0) { b = b * (1.0 + 1.2 * exp(-fl * 1.3)); }
    let bb = clamp(b, 0.0, 1.0);
    return vec4<f32>(palette(bb), clamp(b, 0.0, 0.999));
}
