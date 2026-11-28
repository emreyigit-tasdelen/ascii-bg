// Akvaryum sahnesi (T3): balık gövdeleri kesit hacminden, STYLE §3 ışık. noise.wgsl öne eklenir.
struct S {
    a: vec4<f32>, // grid.xy, time, seed
    e: vec4<f32>, // res.xy, cell.xy (px)
    b: vec4<f32>,
    c: vec4<f32>,
    d: vec4<f32>,
};
struct F {
    hdr: vec4<f32>, // pencere dünya ofseti xy, balık sayısı
    v: array<vec4<f32>, 336>, // 216 balık + 120 yosun (zincir başına 5 vec4)
    // // balık başına 9: 7 omurga çifti, (derinlik, uzunluk, segment, tür), (faz, kuyruk, yelpaze, yüzgeç)
};
@group(0) @binding(0) var<uniform> s: S;
@group(0) @binding(1) var<uniform> fb: F;

@vertex
fn vs(@builtin(vertex_index) i: u32) -> @builtin(position) vec4<f32> {
    let p = vec2<f32>(f32((i << 1u) & 2u), f32(i & 2u));
    return vec4<f32>(p * 2.0 - 1.0, 0.0, 1.0);
}

fn spine(base: u32, j: u32) -> vec2<f32> {
    let v = fb.v[base + j / 2u];
    return select(v.xy, v.zw, (j & 1u) == 1u);
}

// Gövde yarı genişliği (uzunluk oranı), t: 0 baş .. 1 kuyruk.
fn half_width(t: f32) -> f32 {
    let x = clamp(t * 0.92 + 0.04, 0.0, 1.0);
    return 0.115 * pow(sin(3.14159 * x), 0.7) * (1.0 - 0.35 * x);
}

fn species_color(sp: f32) -> vec3<f32> {
    if (sp < 1.0) { return vec3<f32>(1.0, 0.92, 0.85); }  // kohaku: beyaz taban
    if (sp < 2.0) { return vec3<f32>(0.95, 0.85, 0.8); }  // sanke
    if (sp < 3.0) { return vec3<f32>(0.3, 0.28, 0.3); }   // showa: koyu
    if (sp < 4.0) { return vec3<f32>(1.0, 0.75, 0.2); }   // ogon: altın
    if (sp < 7.0) { return vec3<f32>(1.0, 0.45, 0.12); }  // japon
    return vec3<f32>(0.4, 0.5, 1.0);                      // beta
}

// Mesafe/parametre: nokta p, parça a→b; (mesafe, h, işaretli yan).
fn seg_info(p: vec2<f32>, a: vec2<f32>, b: vec2<f32>) -> vec3<f32> {
    let ab = b - a;
    let l2 = max(dot(ab, ab), 1e-6);
    let h = clamp(dot(p - a, ab) / l2, 0.0, 1.0);
    let q = a + ab * h;
    let perp = vec2<f32>(-ab.y, ab.x) * inverseSqrt(l2);
    return vec3<f32>(length(p - q), h, dot(p - q, perp));
}

@fragment
fn fs(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    let wp = fb.hdr.xy + pos.xy * s.e.zw;
    let n = u32(fb.hdr.z);
    // Su: üstten alta sönük mavi gradyan, hafif ışık dalgaları.
    let vy = pos.y / s.a.y;
    var b = 0.05 + 0.05 * (1.0 - vy) + 0.03 * fbm(vec2<f32>(pos.x * 0.03 + s.a.z * 0.15, pos.y * 0.05));
    var col = vec3<f32>(0.1, 0.35, 0.6);
    // Kostik ışık: kayan iki gürültü katmanının kesiştiği ince parlak ağ (yüzeye yakın daha güçlü).
    let cq = pos.xy * 0.045;
    let c1 = fbm(cq + vec2<f32>(s.a.z * 0.10, s.a.z * 0.06));
    let c2 = fbm(cq * 1.3 - vec2<f32>(s.a.z * 0.07, -s.a.z * 0.09) + 9.0);
    let caus = pow(1.0 - abs(c1 - c2) * 3.2, 6.0);
    b = b + clamp(caus, 0.0, 1.0) * 0.10 * (1.0 - 0.6 * vy);
    // Kum zemin: her monitörde alttan sabit 13 hücre (görev çubuğu ~5 hücreyi örter), ince noktalı doku.
    let sand_top = s.a.y - 13.0;
    if (pos.y > sand_top) {
        let k = (pos.y - sand_top) / (s.a.y - sand_top);
        let grain = hash21(floor(pos.xy * 1.0) + 3.0);
        b = 0.12 + 0.18 * grain + 0.1 * caus * (1.0 - k);
        col = vec3<f32>(0.85, 0.75, 0.5);
    }
    // Kabarcıklar: sütun başına yükselen halkalar (hash'ten yatay konum, hız, faz).
    for (var bi = 0u; bi < 10u; bi = bi + 1u) {
        let h1 = hash21(vec2<f32>(f32(bi) * 7.7, s.a.w));
        let h2 = hash21(vec2<f32>(f32(bi) * 3.1, s.a.w + 5.0));
        let spd = 0.03 + 0.05 * h2;
        let ph = fract(s.a.z * spd + h1 * 5.0);
        let bx = h1 * s.a.x + sin(s.a.z * 0.8 + h2 * 20.0) * 3.0;
        let by = s.a.y * (1.0 - ph);
        let rr = 1.2 + 1.5 * h2;
        let d = length(pos.xy - vec2<f32>(bx, by));
        if (abs(d - rr) < 0.7 && by < sand_top) {
            b = max(b, 0.55);
            col = vec3<f32>(0.7, 0.9, 1.0);
        }
    }
    var best_z = 2.0;
    // Yosunlar: köke doğru ince, yeşil, balıkların arkasında.
    let na = u32(fb.hdr.w);
    var algae_hit = false;
    for (var c = 0u; c < na; c = c + 1u) {
        let ab = 216u + c * 5u;
        let top = fb.v[ab + 4u].zw;
        if (length(wp - top) > 480.0) { continue; }
        for (var j = 0u; j < 9u; j = j + 1u) {
            let pa = spine(ab, j);
            let pb = spine(ab, j + 1u);
            let si = seg_info(wp, pa, pb);
            let wd = mix(10.5, 3.0, (f32(j) + si.y) / 9.0);
            if (si.x < wd) {
                let u = si.z / wd;
                b = 0.22 + 0.35 * sqrt(max(1.0 - u * u, 0.0)) * (0.7 + 0.3 * f32(j) / 9.0);
                col = vec3<f32>(0.2, 0.75, 0.3);
                algae_hit = true;
            }
        }
    }
    var pts: array<vec2<f32>, 14>;
    for (var i = 0u; i < n; i = i + 1u) {
        let base = i * 9u;
        let fm = fb.v[base + 7u];
        let fx = fb.v[base + 8u];
        let z = fm.x;
        if (z >= best_z) { continue; } // daha yakın balık zaten çizildi
        let len = fm.y;
        let nseg = u32(fm.z);
        let sc = 1.0 - 0.45 * z; // derinlik: uzak = küçük
        if (length(wp - spine(base, 0u)) > len * 1.5) { continue; }
        // Yüzme dalgası: omurga yanal salınır, genlik kuyruğa doğru artar, faz baştan kuyruğa akar.
        for (var j = 0u; j < nseg; j = j + 1u) {
            let t = f32(j) / f32(nseg - 1u);
            let pa = spine(base, max(j, 1u) - 1u);
            let pb = spine(base, min(j + 1u, nseg - 1u));
            let dir = normalize(pb - pa + vec2<f32>(1e-5, 0.0));
            let amp = len * 0.05 * t * t;
            pts[j] = spine(base, j) + vec2<f32>(-dir.y, dir.x) * amp * sin(fx.x - t * 4.0);
        }
        var bestd = 1e9;
        var bt = 0.0;
        var bperp = vec2<f32>(0.0, 1.0);
        var side = 0.0;
        for (var j = 0u; j + 1u < nseg; j = j + 1u) {
            let si = seg_info(wp, pts[j], pts[j + 1u]);
            if (si.x < bestd) {
                bestd = si.x;
                bt = (f32(j) + si.y) / f32(nseg - 1u);
                let ab = pts[j + 1u] - pts[j];
                let dir = ab * inverseSqrt(max(dot(ab, ab), 1e-6));
                bperp = vec2<f32>(-dir.y, dir.x);
                side = si.z;
            }
        }
        let w = half_width(bt) * len * sc;
        var hit = false;
        var fcol = species_color(fm.w);
        if (bestd < w) {
            let u = clamp(side / max(w, 1e-3), -1.0, 1.0);
            let nz = sqrt(max(1.0 - u * u, 0.0));
            // Işık sol-üstten (STYLE §3): yüzey normali = (bperp*u, nz).
            let nn = normalize(vec3<f32>(bperp * u, nz));
            let L = normalize(vec3<f32>(-0.5, -0.6, 0.65));
            let lam = max(dot(nn, L), 0.0);
            let rim = pow(1.0 - nz, 2.0) * 0.25;
            b = clamp((0.18 + 0.8 * lam + rim) * (1.0 - 0.5 * z), 0.0, 0.999);
            // Desen: UV'de eşiklenmiş gürültü; tohum balık başına (uzunluk + indeks).
            let sd = fm.y * 0.137 + f32(i) * 3.1;
            let uv = vec2<f32>(bt * 7.0, u * 1.6);
            let n1 = fbm(uv * 1.3 + sd);
            let n2 = fbm(uv * 1.9 + sd + 17.0);
            let red = vec3<f32>(1.0, 0.28, 0.1);
            let sp = fm.w;
            var dark = 1.0;
            if (sp < 1.0) {
                if (n1 > 0.55) { fcol = red; }
            } else if (sp < 2.0) {
                if (n1 > 0.58) { fcol = red; }
                if (n2 > 0.66) { fcol = vec3<f32>(0.2, 0.2, 0.25); dark = 0.5; }
            } else if (sp < 3.0) {
                if (n1 > 0.52) { fcol = red; }
                if (n2 > 0.6) { fcol = vec3<f32>(1.0, 0.95, 0.9); }
            } else if (sp < 4.0) {
                fcol = vec3<f32>(1.0, 0.78, 0.2) * (0.85 + 0.3 * n1);
            } else if (sp < 7.0) {
                if (n1 > 0.62 && sp < 5.0) { fcol = vec3<f32>(1.0, 0.95, 0.9); }
            } else {
                fcol = mix(vec3<f32>(0.35, 0.45, 1.0), vec3<f32>(0.7, 0.3, 0.9), n1);
            }
            b = b * dark;
            // Pul parıltısı: hücre başına ara sıra yanıp sönen kıvılcım.
            let cell = floor(uv * 14.0);
            let sh = hash21(cell + sd);
            b = b + select(0.0, 0.25 * max(sin(s.a.z * 3.0 + sh * 40.0), 0.0) * lam, sh > 0.82);
            // Göz: baş yakınında iki yanda koyu nokta, çevresi ışıklı.
            let ed = length(vec2<f32>(bt - 0.07, abs(u) - 0.55) * vec2<f32>(len * 0.06, w * 0.55));
            if (ed < w * 0.22) { b = 0.05; fcol = vec3<f32>(0.05); }
            // Ağız: baş ucunda koyu çizgi.
            if (bt < 0.012 && abs(u) < 0.35) { b = b * 0.4; }
            b = clamp(b, 0.0, 0.999);
            hit = true;
        }
        // Kuyruk yelpazesi: son noktadan, son segment yönünde; ışınlar ve kenarda seyrelme.
        let tl = len * fx.y * sc;
        let e1 = pts[nseg - 1u];
        let e0 = pts[nseg - 2u];
        let td = normalize(e1 - e0);
        let tip = e1 + td * tl;
        let ti = seg_info(wp, e1, tip);
        let tw = half_width(1.0) * len * sc + ti.y * tl * tan(fx.z * 0.5) * 1.0;
        if (ti.x < tw && !hit) {
            let u = clamp(ti.z / max(tw, 1e-3), -1.0, 1.0);
            let ray = 0.55 + 0.45 * abs(sin(u * 7.0 + 0.5));
            let edge = 1.0 - smoothstep(0.6, 1.0, abs(u)) * 0.6;
            let fade = 1.0 - ti.y * 0.35;
            b = clamp(0.5 * ray * edge * fade * (1.0 - 0.5 * z), 0.0, 0.999);
            hit = true;
        }
        // Göğüs yüzgeçleri: gövdenin iki yanından geriye, çırpma ile.
        if (!hit) {
            let jf = u32(0.26 * f32(nseg - 1u));
            let fp = pts[jf];
            let ab = pts[jf + 1u] - fp;
            let fdir = normalize(ab);
            let fperp = vec2<f32>(-fdir.y, fdir.x);
            let hw = half_width(0.26) * len * sc;
            let fl = len * 0.15 * fx.w * sc;
            for (var sgn = -1.0; sgn < 1.5; sgn = sgn + 2.0) {
                let flap = 0.35 * sin(fx.x * 0.5 + sgn);
                let od = normalize(fdir * 0.9 + fperp * sgn * (0.6 + flap));
                let fa = fp + fperp * sgn * hw * 0.9;
                let fi = seg_info(wp, fa, fa + od * fl);
                let fw = fl * (0.10 + 0.28 * sin(fi.y * 2.6));
                if (fi.x < fw) {
                    let ray = 0.6 + 0.4 * abs(sin(fi.z / max(fw, 1e-3) * 4.0));
                    b = clamp(0.42 * ray * (1.0 - 0.5 * z), 0.0, 0.999);
                    hit = true;
                }
            }
        }
        if (hit) {
            col = fcol;
            best_z = z;
        }
    }
    return vec4<f32>(col, clamp(b, 0.0, 0.999));
}
