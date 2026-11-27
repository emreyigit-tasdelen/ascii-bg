// Geçiş 2: hücre dokusundan glyph seç, atlas'tan örnekle, renkle çarp.
struct U {
    a: vec4<f32>, // res.xy, cell.xy (px)
    b: vec4<f32>, // grid.xy, time, seed
    c: vec4<f32>, // atlas_cols, glyph_w, glyph_h, boil_hz
    table: array<vec4<u32>, 16>, // 21 sınıf x 3 varyant -> atlas indeksi
};
@group(0) @binding(0) var<uniform> u: U;
@group(0) @binding(1) var scene: texture_2d<f32>;
@group(0) @binding(2) var atlas: texture_2d<f32>;

@vertex
fn vs(@builtin(vertex_index) i: u32) -> @builtin(position) vec4<f32> {
    let p = vec2<f32>(f32((i << 1u) & 2u), f32(i & 2u));
    return vec4<f32>(p * 2.0 - 1.0, 0.0, 1.0);
}

fn table_at(i: u32) -> u32 {
    let v = u.table[i / 4u];
    let k = i % 4u;
    if (k == 0u) { return v.x; }
    if (k == 1u) { return v.y; }
    if (k == 2u) { return v.z; }
    return v.w;
}

@fragment
fn fs(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
    let cell_px = u.a.zw;
    let cell = vec2<i32>(floor(pos.xy / cell_px));
    let grid = vec2<i32>(u.b.xy);
    if (cell.x >= grid.x || cell.y >= grid.y) { return vec4<f32>(0.02, 0.024, 0.04, 1.0); }
    let sc = textureLoad(scene, cell, 0);
    let cls = u32(clamp(sc.a, 0.0, 0.999) * 21.0);
    let bin = floor(u.b.z * u.c.w);
    let h = hash21(vec2<f32>(f32(cell.x) + u.b.w, f32(cell.y)) + bin * 0.37);
    let variant = min(u32(h * 3.0), 2u);
    let gi = table_at(cls * 3u + variant);
    let gw = u.c.y;
    let gh = u.c.z;
    let cols = u32(u.c.x);
    let gx = f32(gi % cols) * gw;
    let gy = f32(gi / cols) * gh;
    let local = pos.xy - vec2<f32>(cell) * cell_px;
    let lp = vec2<i32>(vec2<f32>(gx, gy) + clamp(local, vec2<f32>(0.0), vec2<f32>(gw - 1.0, gh - 1.0)));
    let cov = textureLoad(atlas, lp, 0).r;
    let bg = vec3<f32>(0.02, 0.024, 0.04);
    return vec4<f32>(mix(bg, sc.rgb, cov), 1.0);
}
