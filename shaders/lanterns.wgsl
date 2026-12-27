// Uçan Çin fenerleri (T5): gece gökyüzü, alev titremeli kâğıt gövde, parıltı, ip. noise.wgsl öne eklenir.
struct S {
    a: vec4<f32>, // grid.xy, time, seed
    e: vec4<f32>, // res.xy, cell.xy (px)
    b: vec4<f32>,
    c: vec4<f32>,
    d: vec4<f32>,
};
struct F {
    hdr: vec4<f32>, // pencere dünya ofseti xy, fener sayısı (z)
    v: array<vec4<f32>, 336>,
};
@group(0) @binding(0) var<uniform> s: S;
@group(0) @binding(1) var<uniform> fb: F;

@vertex
fn vs(@builtin(vertex_index) i: u32) -> @builtin(position) vec4<f32> {
    let p = vec2<f32>(f32((i << 1u) & 2u), f32(i & 2u));
    return vec4<f32>(p * 2.0 - 1.0, 0.0, 1.0);
}

@fragment
fn fs(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    let wp = fb.hdr.xy + pos.xy * s.e.zw;
    let n = u32(fb.hdr.z);
    let vy = pos.y / s.a.y;
    // Gece gökyüzü: üst koyu mavi, alt hafif sıcak ufuk; seyrek sönük yıldızlar.
    var b = 0.03 + 0.05 * vy;
    var col = mix(vec3<f32>(0.08, 0.1, 0.3), vec3<f32>(0.35, 0.18, 0.2), vy);
    // Yıldızlar: iki paralaks katmanı dünya koordinatında yavaşça kayar (yakın hızlı) ve titrer.
    let wc = wp / s.e.zw;
    for (var L = 0u; L < 2u; L = L + 1u) {
        let fl = f32(L);
        let q = wc + vec2<f32>(1.2, 0.14) * (1.0 - 0.5 * fl) * s.a.z;
        let g = floor(q / 9.0);
        let h = hash21(g + s.a.w + fl * 31.0);
        let sp = floor(vec2<f32>(hash21(g + 1.0 + fl * 17.0), hash21(g + 2.0 + fl * 17.0)) * 9.0);
        if (h > 0.955 && all(floor(q) == g * 9.0 + sp)) {
            let tw = 0.7 + 0.3 * sin(s.a.z * (1.0 + 2.5 * hash21(g + 9.0)) + h * 900.0);
            b = max(b, (0.42 - 0.12 * fl) * tw);
            col = vec3<f32>(0.9, 0.9, 1.0);
        }
    }
    let hy_c = s.a.y * 0.84;                     // ufuk (hücre satırı)
    let hyw = fb.hdr.y + hy_c * s.e.w;           // ufuk (dünya px)
    for (var ph2 = 0u; ph2 < 2u; ph2 = ph2 + 1u) {
    var wq = wp;
    var pm = 1.0;
    if (ph2 == 1u) {
        if (s.b.y < 0.5 || pos.y < hy_c) { continue; }
        wq = vec2<f32>(wp.x, 2.0 * hyw - wp.y); // su yansıması: dikey çevrilmiş, sönük
        pm = 0.35;
    }
    for (var i = 0u; i < n; i = i + 1u) {
        let m0 = fb.v[i * 9u];
        let m1 = fb.v[i * 9u + 1u];
        let z = m1.z;
        let sc2 = 1.0 - 0.45 * z;
        let w = m0.z * sc2 * 0.5;        // yarı genişlik
        let h = w * m0.w;                 // yarı yükseklik
        let rel0 = wq - m0.xy;
        if (length(rel0) > h * 2.6) { continue; }
        // Eğim (sallanma): yerel koordinata döndür.
        let c = cos(m1.w);
        let sn = sin(m1.w);
        let rel = vec2<f32>(c * rel0.x + sn * rel0.y, -sn * rel0.x + c * rel0.y);
        let fade = m1.x * (0.55 + 0.45 * vy) * (1.0 - 0.45 * z) * pm; // üstte/uzakta sönük
        let flick = m1.y;
        // Gövde: yuvarlatılmış elips (üst-alt hafif sivrilir).
        let uy = rel.y / h;                // -1 üst .. +1 alt
        let ux = rel.x / (w * (1.0 - 0.18 * uy));
        let r2 = ux * ux + uy * uy;
        var v = 0.0;
        var cc = vec3<f32>(1.0, 0.5, 0.12);
        if (r2 < 1.0) {
            // Alev altta: alt iç kısım parlak; kâğıt dikey kaburgalarla hafif modüle.
            let flame = exp(-pow((uy - 0.55) * 1.7, 2.0) - ux * ux * 1.2);
            let rib = 0.88 + 0.12 * cos(ux * 9.0);
            v = (0.28 + 0.75 * flame * flick) * rib * (1.0 - 0.45 * r2 * (1.0 - flame));
            cc = mix(vec3<f32>(1.0, 0.45, 0.1), vec3<f32>(1.0, 0.86, 0.5), clamp(flame * flick, 0.0, 1.0));
            // Alt ve üst halka çerçeve: koyu ince çizgi.
            if (abs(uy) > 0.93) { v = v * 0.5; }
        } else {
            // Parıltı: gövde çevresinde yumuşak halo.
            let d = sqrt(r2) - 1.0;
            v = 0.5 * exp(-d * 3.2) * flick * 0.7;
            cc = vec3<f32>(1.0, 0.4, 0.1);
        }
        // İp: gövde altından aşağı ince çizgi, uçta seyrelir.
        let cord_len = h * 0.9;
        if (rel.y > h && rel.y < h + cord_len && abs(rel.x) < max(0.6 * s.e.z, 1.0)) {
            let k = (rel.y - h) / cord_len;
            let dash = select(0.0, 0.45, fract(rel.y / (s.e.w * 2.0)) < 0.55 * (1.0 - k));
            if (dash > v) { v = dash; cc = vec3<f32>(0.9, 0.7, 0.4); }
        }
        v = v * fade;
        if (v > b) {
            b = v;
            col = cc;
        }
    }
    }
    // İsteğe bağlı manzara (varsayılan kapalı): tepe silueti ve su.
    if (s.b.x > 0.5 || s.b.y > 0.5) {
        let wcx = wp.x / s.e.z;
        let hill_top = hy_c - s.a.y * 0.08 * (0.25 + fbm(vec2<f32>(wcx * 0.012, s.a.w)));
        if (s.b.x > 0.5 && pos.y > hill_top && pos.y <= hy_c) {
            b = 0.05;
            col = vec3<f32>(0.03, 0.04, 0.1);
        } else if (pos.y > hy_c) {
            if (s.b.y > 0.5) {
                if (b < 0.12) { col = vec3<f32>(0.08, 0.2, 0.3); b = max(b, 0.05 + 0.04 * fbm(vec2<f32>(wcx * 0.2, pos.y * 0.6 + s.a.z * 0.8))); }
            } else if (s.b.x > 0.5) {
                b = 0.04;
                col = vec3<f32>(0.03, 0.04, 0.1);
            }
        }
    }
    return vec4<f32>(col, clamp(b, 0.0, 0.999));
}
