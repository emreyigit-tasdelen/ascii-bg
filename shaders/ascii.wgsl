// Geçiş 2: hücre dokusundan glyph seç, atlas'tan örnekle, renkle çarp.
struct U {
    a: vec4<f32>, // res.xy, cell.xy (px)
    b: vec4<f32>, // grid.xy, time, seed
    c: vec4<f32>, // atlas_cols, glyph_w, glyph_h, boil_hz
    table: array<vec4<u32>, 16>, // 21 sınıf x 3 varyant -> atlas indeksi
    ov_p: array<vec4<f32>, 2>, // yer paylaşımı: col, row, len, alpha
    ov_t: array<vec4<u32>, 4>, // 2 yuva x 32 bayt metin
    d: vec4<f32>, // x = oled
};
@group(0) @binding(0) var<uniform> u: U;
@group(0) @binding(1) var scene: texture_2d<f32>;
@group(0) @binding(2) var atlas: texture_2d<f32>;

@vertex
fn vs(@builtin(vertex_index) i: u32) -> @builtin(position) vec4<f32> {
    let p = vec2<f32>(f32((i << 1u) & 2u), f32(i & 2u));
    return vec4<f32>(p * 2.0 - 1.0, 0.0, 1.0);
}

fn ov_char(slot: u32, i: u32) -> u32 {
    let v = u.ov_t[slot * 2u + i / 16u];
    let k = (i / 4u) % 4u;
    var w = v.w;
    if (k == 0u) { w = v.x; } else if (k == 1u) { w = v.y; } else if (k == 2u) { w = v.z; }
    return (w >> (8u * (i % 4u))) & 255u;
}

fn table_at(i: u32) -> u32 {
    let v = u.table[i / 4u];
    let k = i % 4u;
    if (k == 0u) { return v.x; }
    if (k == 1u) { return v.y; }
    if (k == 2u) { return v.z; }
    return v.w;
}

fn dens(c: vec2<i32>, grid: vec2<i32>) -> f32 {
    return textureLoad(scene, clamp(c, vec2<i32>(0), grid - vec2<i32>(1)), 0).a;
}

// 0 = kenar yok; aksi halde ASCII kodu.
fn edge_glyph(c: vec2<i32>, grid: vec2<i32>) -> u32 {
    let tl = dens(c + vec2<i32>(-1, -1), grid);
    let tc = dens(c + vec2<i32>(0, -1), grid);
    let tr = dens(c + vec2<i32>(1, -1), grid);
    let ml = dens(c + vec2<i32>(-1, 0), grid);
    let mr = dens(c + vec2<i32>(1, 0), grid);
    let bl = dens(c + vec2<i32>(-1, 1), grid);
    let bc = dens(c + vec2<i32>(0, 1), grid);
    let br = dens(c + vec2<i32>(1, 1), grid);
    let gx = (tr + 2.0 * mr + br) - (tl + 2.0 * ml + bl);
    let gy = (bl + 2.0 * bc + br) - (tl + 2.0 * tc + tr);
    let ax = abs(gx);
    let ay = abs(gy);
    if (max(ax, ay) < 1.0) { return 0u; }
    if (ay < 0.414 * ax) { return 124u; } // |
    if (ax < 0.414 * ay) { return 45u; }  // -
    if (gx * gy > 0.0) { return 47u; }    // /
    return 92u;                           // \
}

@fragment
fn fs(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    let cell_px = u.a.zw;
    let cell = vec2<i32>(floor(pos.xy / cell_px));
    let grid = vec2<i32>(u.b.xy);
    let lvl = u32(u.d.x + 0.5);
    let bg = mix(vec3<f32>(0.02, 0.024, 0.04), vec3<f32>(0.0), f32(min(lvl, 1u)));
    if (cell.x >= grid.x || cell.y >= grid.y) { return vec4<f32>(bg, 1.0); }
    var sc = textureLoad(scene, cell, 0);
    if (lvl > 0u) {
        // OLED derece 1 hafif, 2 orta, 3 tam siyah: sönük hücreler eşikte kapanır.
        var th = vec2<f32>(0.01, 0.05);
        if (lvl == 2u) { th = vec2<f32>(0.03, 0.10); }
        if (lvl >= 3u) { th = vec2<f32>(0.06, 0.20); }
        let l = max(sc.r, max(sc.g, sc.b)) * sc.a;
        sc = vec4<f32>(sc.rgb * smoothstep(th.x, th.y, l), sc.a);
    }
    let cls = u32(clamp(sc.a, 0.0, 0.999) * 21.0);
    let bin = floor(u.b.z * u.c.w);
    let h = hash21(vec2<f32>(f32(cell.x) + u.b.w, f32(cell.y)) + bin * 0.37);
    let variant = min(u32(h * 3.0), 2u);
    var gi = table_at(cls * 3u + variant);
    // Kenar yönlü glif: komşu yoğunluklardan Sobel; kenara dik yönde - | / \ seç.
    if (cls > 1u) {
        let e = edge_glyph(cell, grid);
        if (e != 0u) { gi = e - 32u; }
    }
    var ova = 1.0;
    for (var s = 0u; s < 2u; s = s + 1u) {
        let o = u.ov_p[s];
        let i = cell.x - i32(o.x);
        if (o.w > 0.0 && cell.y == i32(o.y) && i >= 0 && i < i32(o.z)) {
            let ch = ov_char(s, u32(i));
            gi = clamp(ch, 32u, 126u) - 32u;
            sc = vec4<f32>(0.75, 0.85, 0.95, 1.0);
            ova = o.w;
        }
    }
    let gw = u.c.y;
    let gh = u.c.z;
    let cols = u32(u.c.x);
    let gx = f32(gi % cols) * gw;
    let gy = f32(gi / cols) * gh;
    let local = pos.xy - vec2<f32>(cell) * cell_px;
    let lp = vec2<i32>(vec2<f32>(gx, gy) + clamp(local, vec2<f32>(0.0), vec2<f32>(gw - 1.0, gh - 1.0)));
    let cov = textureLoad(atlas, lp, 0).r;
    return vec4<f32>(mix(bg, sc.rgb, cov * ova), 1.0);
}
