// Yıldız alanı (T4): dünya koordinatında sürekli, paralaks katmanları. noise.wgsl öne eklenir.
struct S {
    a: vec4<f32>, // grid.xy, time, seed
    e: vec4<f32>, // res.xy, cell.xy (px)
    b: vec4<f32>,
    c: vec4<f32>,
    d: vec4<f32>,
};
struct F {
    hdr: vec4<f32>, // pencere dünya ofseti xy, meteor sayısı (z)
    v: array<vec4<f32>, 336>,
};
@group(0) @binding(0) var<uniform> s: S;
@group(0) @binding(1) var<uniform> fb: F;

@vertex
fn vs(@builtin(vertex_index) i: u32) -> @builtin(position) vec4<f32> {
    let p = vec2<f32>(f32((i << 1u) & 2u), f32(i & 2u));
    return vec4<f32>(p * 2.0 - 1.0, 0.0, 1.0);
}

// Renk sıcaklığı: 0 mavi-beyaz .. 1 turuncu (STYLE: yıldız renkleri sönük, doygun değil).
fn temp_color(k: f32) -> vec3<f32> {
    let cold = vec3<f32>(0.65, 0.78, 1.0);
    let white = vec3<f32>(1.0, 0.97, 0.92);
    let warm = vec3<f32>(1.0, 0.72, 0.4);
    return select(mix(cold, white, k * 2.0), mix(white, warm, (k - 0.5) * 2.0), k > 0.5);
}

@fragment
fn fs(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    // Dünya (hücre birimi): monitörler arası kesintisiz.
    let wc = (fb.hdr.xy + pos.xy * s.e.zw) / s.e.zw;
    var b = 0.0;
    var col = vec3<f32>(0.0);
    // Samanyolu bandı: dünyada eğik şerit; içinde yoğun toz/gaz dokusu ve bulutsu renk geçişi.
    let nrm = normalize(vec2<f32>(0.42, 0.91));
    let along = dot(wc, vec2<f32>(-nrm.y, nrm.x));
    let dist = dot(wc, nrm) + 40.0 * sin(along * 0.004 + s.a.w);
    let band = exp(-pow(dist / 160.0, 2.0));
    let dust = fbm(wc * 0.035 + vec2<f32>(s.a.z * 0.01, 0.0)) * 0.7 + fbm(wc * 0.12 + 4.0) * 0.3;
    let lane = smoothstep(0.35, 0.6, fbm(wc * 0.05 + 11.0)); // karanlık toz şeridi
    let mw = band * dust * (1.0 - 0.7 * lane);
    b = mw * 0.34;
    col = mix(vec3<f32>(0.35, 0.4, 0.9), vec3<f32>(0.85, 0.45, 0.7), fbm(wc * 0.02 + 23.0));
    // Bulutsu: bantın dışında iki yumuşak leke.
    let neb = smoothstep(0.64, 0.86, fbm(wc * 0.018 + 71.0 + s.a.w)) * 0.16;
    if (neb > b) {
        b = neb;
        col = mix(vec3<f32>(0.2, 0.6, 0.8), vec3<f32>(0.8, 0.3, 0.5), fbm(wc * 0.03 + 5.0));
    }
    for (var L = 0u; L < 3u; L = L + 1u) {
        let fl = f32(L);
        let gsz = 7.0 + fl * 5.0;                 // yakın katman daha seyrek ve büyük hücre
        let drift = vec2<f32>(0.9 + 1.4 * (2.0 - fl), 0.12 * (2.0 - fl)); // yakın = hızlı kayma
        let q = wc + drift * s.a.z * 0.5 * (1.0 - fl * 0.25);
        let g = floor(q / gsz);
        let h = hash21(g + fl * 31.0 + s.a.w);
        if (h > 0.55 - 0.3 * band * (1.0 - lane)) {
            let sp = floor(vec2<f32>(hash21(g * 1.7 + 3.0), hash21(g * 2.3 + 7.0)) * gsz);
            if (all(floor(q - g * gsz) == sp)) {
                let tw = 0.75 + 0.25 * sin(s.a.z * (1.0 + 3.0 * hash21(g + 9.0)) + h * 50.0);
                let base = (0.25 + 0.7 * hash21(g * 3.1 + 1.0)) * (1.0 - fl * 0.18);
                let v = base * tw;
                if (v > b * 1.2) {
                    b = v;
                    col = temp_color(hash21(g + 21.0));
                }
            }
        }
    }
    // Kayan yıldız / kuyruklu yıldız: dünya px'inde baş + arkaya sönen kuyruk.
    let wpx = fb.hdr.xy + pos.xy * s.e.zw;
    let nm = u32(fb.hdr.z);
    for (var i = 0u; i < nm; i = i + 1u) {
        let m0 = fb.v[i * 9u];
        let m1 = fb.v[i * 9u + 1u];
        let vel = m0.zw;
        let sp = max(length(vel), 1.0);
        let dir = vel / sp;
        let comet = m1.z > 0.5;
        let tail = select(sp * 0.18, 340.0, comet);
        let wdt = select(7.0, 12.0, comet);
        let rel = wpx - m0.xy;
        let along = dot(rel, -dir);          // başın arkası pozitif
        let across = abs(dot(rel, vec2<f32>(-dir.y, dir.x)));
        if (along > -wdt && along < tail) {
            let k = clamp(along / tail, 0.0, 1.0);
            let wd = wdt * (1.0 - k * 0.85);
            if (across < wd) {
                let fadein = min(m1.x / 0.15, 1.0) * min((m1.y - m1.x) / 0.3, 1.0);
                let v = (1.0 - k) * (1.0 - across / wd) * fadein * select(0.95, 0.75, comet);
                if (v > b) {
                    b = v;
                    col = select(vec3<f32>(0.9, 0.95, 1.0), mix(vec3<f32>(0.6, 0.9, 1.0), vec3<f32>(0.9, 0.95, 1.0), 1.0 - k), comet);
                }
            }
        }
    }
    return vec4<f32>(col, clamp(b, 0.0, 0.999));
}
