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
    v: array<vec4<f32>, 192>, // balık başına 8: 7 omurga çifti + fm (derinlik, uzunluk, segment, tür)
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

@fragment
fn fs(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    let wp = fb.hdr.xy + pos.xy * s.e.zw;
    let n = u32(fb.hdr.z);
    // Su: üstten alta sönük mavi gradyan, hafif ışık dalgaları.
    let vy = pos.y / s.a.y;
    var b = 0.05 + 0.05 * (1.0 - vy) + 0.03 * fbm(vec2<f32>(pos.x * 0.03 + s.a.z * 0.15, pos.y * 0.05));
    var col = vec3<f32>(0.1, 0.35, 0.6);
    var best_z = 2.0;
    for (var i = 0u; i < n; i = i + 1u) {
        let base = i * 8u;
        let fm = fb.v[base + 7u];
        let z = fm.x;
        if (z >= best_z) { continue; } // daha yakın balık zaten çizildi
        let len = fm.y;
        let nseg = u32(fm.z);
        let sc = 1.0 - 0.45 * z; // derinlik: uzak = küçük
        // Uzak elemesi: başa uzaklık > uzunluk ise atla.
        if (length(wp - spine(base, 0u)) > len * 1.3) { continue; }
        var bestd = 1e9;
        var bt = 0.0;
        var bperp = vec2<f32>(0.0, 1.0);
        var side = 0.0;
        for (var j = 0u; j + 1u < nseg; j = j + 1u) {
            let a = spine(base, j);
            let c = spine(base, j + 1u);
            let ab = c - a;
            let l2 = max(dot(ab, ab), 1e-6);
            let h = clamp(dot(wp - a, ab) / l2, 0.0, 1.0);
            let q = a + ab * h;
            let d = length(wp - q);
            if (d < bestd) {
                bestd = d;
                bt = (f32(j) + h) / f32(nseg - 1u);
                let dir = ab * inverseSqrt(l2);
                bperp = vec2<f32>(-dir.y, dir.x);
                side = dot(wp - q, bperp);
            }
        }
        let w = half_width(bt) * len * sc;
        if (bestd < w) {
            let u = clamp(side / max(w, 1e-3), -1.0, 1.0);
            let nz = sqrt(max(1.0 - u * u, 0.0));
            // Işık sol-üstten (STYLE §3): yüzey normali = (bperp*u, nz).
            let nn = normalize(vec3<f32>(bperp * u, nz));
            let L = normalize(vec3<f32>(-0.5, -0.6, 0.65));
            let lam = max(dot(nn, L), 0.0);
            let rim = pow(1.0 - nz, 2.0) * 0.25;
            let dep = 1.0 - 0.5 * z;
            b = clamp((0.18 + 0.8 * lam + rim) * dep, 0.0, 0.999);
            col = species_color(fm.w);
            best_z = z;
        }
    }
    return vec4<f32>(col, clamp(b, 0.0, 0.999));
}
