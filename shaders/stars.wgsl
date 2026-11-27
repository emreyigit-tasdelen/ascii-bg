// Yıldız alanı (T4): dünya koordinatında sürekli, paralaks katmanları. noise.wgsl öne eklenir.
struct S {
    a: vec4<f32>, // grid.xy, time, seed
    e: vec4<f32>, // res.xy, cell.xy (px)
    b: vec4<f32>,
    c: vec4<f32>,
    d: vec4<f32>,
};
struct F {
    hdr: vec4<f32>, // pencere dünya ofseti xy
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
    for (var L = 0u; L < 3u; L = L + 1u) {
        let fl = f32(L);
        let gsz = 7.0 + fl * 5.0;                 // yakın katman daha seyrek ve büyük hücre
        let drift = vec2<f32>(0.9 + 1.4 * (2.0 - fl), 0.12 * (2.0 - fl)); // yakın = hızlı kayma
        let q = wc + drift * s.a.z * 0.5 * (1.0 - fl * 0.25);
        let g = floor(q / gsz);
        let h = hash21(g + fl * 31.0 + s.a.w);
        if (h > 0.55) {
            let sp = floor(vec2<f32>(hash21(g * 1.7 + 3.0), hash21(g * 2.3 + 7.0)) * gsz);
            if (all(floor(q - g * gsz) == sp)) {
                let tw = 0.75 + 0.25 * sin(s.a.z * (1.0 + 3.0 * hash21(g + 9.0)) + h * 50.0);
                let base = (0.25 + 0.7 * hash21(g * 3.1 + 1.0)) * (1.0 - fl * 0.18);
                let v = base * tw;
                if (v > b) {
                    b = v;
                    col = temp_color(hash21(g + 21.0));
                }
            }
        }
    }
    return vec4<f32>(col, clamp(b, 0.0, 0.999));
}
