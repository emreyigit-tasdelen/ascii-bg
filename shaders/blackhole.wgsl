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

// Disk gazı (r: M biriminde, ISCO=6). phid: diskte açı. -> ham parlaklık
fn disk_emit(r: f32, phid: f32, t: f32) -> f32 {
    let rin = 3.0; // disk gölge kenarına kadar iner (video)
    let rout = rout_m();
    let omega = s.b.y * 1.1 * min(pow(6.0 / r, 1.5), 2.5); // Kepler: içte hızlı; kayma spiral kollar çizer
    let sp = phid - omega * t + 1.6 * log(r / rin); // log-spiral
    // Açıda dönemli (dikiş yok), azimutta uzamış şeritler; ikinci katman içe doğru sürüklenir.
    let ca = vec2<f32>(cos(sp), sin(sp));
    let n1 = fbm(ca * 1.2 + vec2<f32>(r * 2.6, s.b.w));
    let n2 = fbm(ca * 2.4 + vec2<f32>(r * 5.0 + t * 0.35, s.b.w * 0.7 + 5.0));
    let n = smoothstep(0.2, 0.85, n1 * 0.6 + n2 * 0.4);
    let temp = pow(4.0 / r, 0.9);
    let edge = smoothstep(rin, rin * 1.1, r) * (1.0 - smoothstep(rout * 0.7, rout, r));
    return (0.3 + 1.0 * n) * temp * 1.35 * edge;
}

// Video: 20 sn'lik uçuş döngüsü; disk ilk 10 sn'de büyür (yörünge sayısı artar).
fn tloop() -> f32 { return s.a.z - 20.0 * floor(s.a.z / 20.0); }
fn span(t: f32, a: f32, b: f32) -> f32 { return clamp((t - a) / (b - a), 0.0, 1.0); }
fn rout_m() -> f32 { return mix(11.4, 21.0, smoothstep(0.0, 10.0, s.a.z)); }
// Kamera yüksekliği (disk düzleminden, rad): 0-6 sn kenardan, 6-13 sn kutba yükselir, sonra sıyırır.
fn incl_of(t: f32) -> f32 {
    return 0.22 + 0.48 * pow(sin(3.14159265 * span(t, 5.5, 13.8)), 1.1) - 0.12 * smoothstep(13.8, 20.0, t);
}
// Jet şiddeti: 18% taban, 5-12 sn'de ~72%, 17-19 sn'de ~115% parlama.
fn jet_amp(t: f32) -> f32 {
    let a = 0.72 * sin(3.14159265 * span(t, 5.2, 11.8));
    let f = 1.15 * smoothstep(16.3, 18.5, t) * (1.0 - smoothstep(19.3, 20.0, t));
    return max(max(0.18, a), f);
}
fn rout_p() -> f32 { return rout_m() / 5.196; }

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

// Jet: disk eksenine (ekranda dikey) dar sütun, akan düğümler. amp: jet_amp.
fn jet(p: vec2<f32>, t: f32, amp: f32) -> f32 {
    let y = abs(p.y);
    if (y < 0.7) { return 0.0; }
    let w = 0.14 + 0.035 * y;
    let core = exp(-pow(p.x / w, 2.0));
    let flow = fbm(vec2<f32>(p.x * 2.0 + s.b.w, y * 1.4 - t * 1.6 * sign(p.y)));
    return core * (0.35 + 0.9 * flow) * amp * 2.0 * (1.0 - 0.1 * y);
}

fn wrap_pi(a: f32) -> f32 {
    return a - TAU * floor((a + 3.14159265) / TAU);
}

// Parlama kıvılcımları: merkezden dışa uçan kısa beyaz çizgiler (video: sparks 0 -> ~300, 16.5-20 sn).
fn burst(p: vec2<f32>, t: f32) -> f32 {
    let ta = t - 16.4;
    if (ta < 0.0 || ta > 3.6) { return 0.0; }
    var acc = 0.0;
    let cell = s.e.zw / (s.b.x * s.e.x);
    for (var i = 0u; i < 56u; i = i + 1u) {
        let h1 = hash21(vec2<f32>(f32(i), 2.3));
        let h2 = hash21(vec2<f32>(f32(i), 7.9));
        let h3 = hash21(vec2<f32>(f32(i), 13.1));
        let dir = vec2<f32>(cos(h1 * TAU), sin(h1 * TAU));
        let head = 1.3 + (0.9 + 2.6 * h2) * (ta - 0.6 * h3);
        if (head < 1.3) { continue; }
        let along = dot(p, dir);
        let perp = length(p - dir * along);
        if (perp < cell.x * 0.6 && along < head && along > head - 0.55 - 0.3 * h2) {
            acc = max(acc, 0.55 + 0.45 * h3);
        }
    }
    return acc;
}

// Arka plan yıldızı (hücre başına hash); q: lensle bükülmüş koordinat.
fn star_at(q: vec2<f32>) -> f32 {
    let c = floor(q * 14.0);
    let h = hash21(c + s.a.w);
    if (h > 0.9945) { return 0.3 + 0.5 * hash21(c * 1.7 + 3.0); }
    return 0.0;
}

// Schwarzschild ışın izi (M=1, gölge yarıçapı b_c=5.196): Binet u''=-u+3u^2, RK2.
// p: ekran (gölge kenarı |p|=1). Dönüş: x=parlaklık, y=kalan geçirgenlik, zw=kaçış yönü açıları.
var<private> gmean: f32 = 1.0;

fn trace(p: vec2<f32>, t: f32) -> vec4<f32> {
    let D = 60.0;
    let rho = max(length(p), 1e-4);
    let bimp = min(rho * 5.196, 0.9 * D);
    let yn = p.y / rho;
    let cth = clamp(sin(incl_of(tloop())), 0.03, 0.98);
    let sth = sqrt(1.0 - cth * cth);
    let o = vec3<f32>(sth, 0.0, cth);
    let n = vec3<f32>(-yn * cth, p.x / rho, yn * sth);
    var u = 1.0 / D;
    var v = sqrt(max(1.0 / (bimp * bimp) - u * u * (1.0 - 2.0 * u), 0.0));
    var phi = 0.0;
    var fprev = cth;
    var acc = 0.0;
    var trans = 1.0;
    var gw = 0.0;
    var ww = 0.0;
    let h = 0.04;
    for (var i = 0; i < 260; i = i + 1) {
        let a1 = -u + 3.0 * u * u;
        let um = u + 0.5 * h * v;
        let vm = v + 0.5 * h * a1;
        let am = -um + 3.0 * um * um;
        let un = u + h * vm;
        let vn = v + h * am;
        let phin = phi + h;
        let f = cos(phin) * cth + sin(phin) * sth * yn;
        if (f * fprev < 0.0) {
            let w = fprev / (fprev - f);
            let r = 1.0 / mix(u, un, w);
            if (r > 3.0 && r < rout_m()) {
                let pc = mix(phi, phin, w);
                let pos = r * (cos(pc) * o + sin(pc) * n);
                let phid = atan2(pos.y, pos.x);
                let beta = min(sqrt(1.0 / max(r - 2.0, 0.6)), 0.7);
                let gam = 1.0 / sqrt(1.0 - beta * beta);
                let bo = -s.b.y * beta * sin(phid) * sth; // β·o (yaklaşan > 0)
                let g = sqrt(1.0 - 2.0 / r) / (gam * (1.0 - bo));
                let fac = clamp(pow(g, 1.4), 0.4, 2.2); // film: ~1.5 / 0.4
                let e = disk_emit(r, phid, t);
                acc = acc + trans * e * fac * 1.9;
                gw = gw + trans * e * fac * g;
                ww = ww + trans * e * fac;
                trans = trans * (1.0 - clamp(e, 0.0, 0.75));
            }
        }
        fprev = f;
        u = un;
        v = vn;
        phi = phin;
        if (u > 0.5) {
            gmean = gw / max(ww, 1e-3);
            return vec4<f32>(acc, 0.0, 0.0, 0.0);
        }
        if (v < 0.0 && u < 0.02) { break; }
    }
    gmean = gw / max(ww, 1e-3);
    let d = cos(phi) * o + sin(phi) * n;
    return vec4<f32>(acc, trans, atan2(d.y, d.x), asin(clamp(d.z, -1.0, 1.0)));
}

// Gargantua paleti: kırmızı -> altın -> sıcak beyaz; Doppler: yaklaşan uç mavi-beyaz, uzaklaşan koyu kızıl.
fn garg(b: f32, g: f32) -> vec3<f32> {
    let c_hot = vec3<f32>(1.0, 0.96, 0.88);
    let c_blue = vec3<f32>(0.52, 0.84, 1.0);
    let c_gold = vec3<f32>(1.0, 0.68, 0.24);
    let c_red = vec3<f32>(0.86, 0.22, 0.14);
    var col = mix(vec3<f32>(0.18, 0.04, 0.03), c_red * 0.85, smoothstep(0.0, 0.3, b));
    col = mix(col, c_gold, smoothstep(0.22, 0.5, b));
    col = mix(col, c_hot, smoothstep(0.5, 0.85, b));
    col = mix(col, c_blue, clamp((g - 1.12) * 1.6, 0.0, 0.5) * smoothstep(0.5, 0.9, b));
    return mix(col, col * vec3<f32>(1.0, 0.7, 0.6), clamp((0.9 - g) * 1.5, 0.0, 0.6));
}

@fragment
fn fs(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    let res = s.e.xy;
    let R = s.b.x * res.x; // gölge yarıçapı (px): genişliğin 1/10'u (çap 1/5)
    let cellpos = pos.xy * s.e.zw;
    let p = vec2<f32>(cellpos.x - res.x * 0.5, res.y * 0.5 - cellpos.y) / R; // y yukarı, gölge=1
    let t = s.a.z;
    let tl = tloop();
    let rho = length(p);
    // Ana olmayan monitör: seyrek sönük yıldız alanı (others=stars) ya da boşluk.
    if (s.d.x < 0.5) {
        if (s.d.y > 0.5) {
            let sb = star_at(p * 0.8 + vec2<f32>(7.0, 3.0)) * 0.7;
            return vec4<f32>(select(palette(sb), garg(sb, 1.0), s.c.z > 2.5), clamp(sb, 0.0, 0.999));
        }
        return vec4<f32>(0.0, 0.0, 0.0, 0.0);
    }
    // Kamera yuvarlanması (video: roll = 0.11 sin(0.45 t)).
    let rl = 0.11 * sin(0.45 * t);
    let q = vec2<f32>(cos(rl) * p.x + sin(rl) * p.y, -sin(rl) * p.x + cos(rl) * p.y);
    let tr = trace(q, t);
    var b = tr.x;
    var sb = 0.0;
    if (tr.y > 0.0) { sb = tr.y * star_at(vec2<f32>(tr.z, tr.w) * 30.0) * 0.9; }
    b = b + sb;
    // Foton halkası vurgusu (ASCII'de okunur olsun).
    b = max(b, 0.85 * exp(-pow((rho - 1.0) / 0.03, 2.0)));
    let jb = jet(q, t, jet_amp(tl)) * select(0.0, 1.0, rho > 1.0) * (1.0 - clamp(tr.x * 1.6, 0.0, 0.85));
    let bu = burst(p, tl) * select(0.0, 1.0, rho > 1.0);
    let disk_b = b;
    b = max(b, max(jb, bu));
    let bb = clamp(b, 0.0, 1.0);
    var col = select(palette(bb), garg(bb, gmean), s.c.z > 2.5);
    col = mix(col, vec3<f32>(0.75, 0.85, 1.0), clamp(sb / (sb + disk_b + 1e-3), 0.0, 1.0)); // yıldızlar soğuk beyaz
    col = mix(col, vec3<f32>(0.46, 0.84, 1.0), clamp(jb / (jb + disk_b + 1e-3), 0.0, 1.0));
    col = mix(col, vec3<f32>(0.9, 0.96, 1.0), clamp(bu / (bu + disk_b + 1e-3), 0.0, 1.0));
    return vec4<f32>(col, clamp(b, 0.0, 0.999));
}
