//! Glyph atlas: gömülü OFL fonttan açılışta üretilir. Yazdırılabilir ASCII 32..126, indeks = kod − 32.

const FONT: &[u8] = include_bytes!("../../assets/font/CascadiaMono.ttf");
pub const FIRST: u32 = 32;
pub const COUNT: u32 = 95;
pub const COLS: u32 = 16;

/// Parlaklık rampası: 21 yoğunluk sınıfı, her biri 3 "eş yoğunluk" glyph (kaynama için).
pub const GROUPS: [[char; 3]; 21] = [
    [' ', ' ', ' '],
    ['.', '\'', '`'],
    [',', '-', '~'],
    [':', '"', '!'],
    [';', '!', '|'],
    ['i', 'j', '!'],
    ['l', 't', 'I'],
    ['1', '7', 'f'],
    ['+', '<', '>'],
    ['=', 'e', 'c'],
    ['*', 'a', 's'],
    ['x', 'v', 'y'],
    ['z', 'n', 'u'],
    ['o', 'e', 'a'],
    ['0', 'Q', 'D'],
    ['O', 'G', 'C'],
    ['8', 'S', 'R'],
    ['B', 'E', 'K'],
    ['$', 'H', 'N'],
    ['#', 'M', 'W'],
    ['@', '&', '%'],
];

pub fn glyph_index(c: char) -> u32 {
    (c as u32).clamp(FIRST, FIRST + COUNT - 1) - FIRST
}

/// 21×3 sınıf→atlas indeksi tablosu, shader için 64 girişe (16×vec4<u32>) doldurulmuş.
pub fn glyph_table() -> [u32; 64] {
    let mut t = [0u32; 64];
    for (k, g) in GROUPS.iter().enumerate() {
        for (v, c) in g.iter().enumerate() {
            t[k * 3 + v] = glyph_index(*c);
        }
    }
    t
}

pub struct Atlas {
    pub view: wgpu::TextureView,
    pub glyph_w: u32,
    pub glyph_h: u32,
}

/// Atlas dokusunun piksel boyutu (genişlik, yükseklik).
pub fn atlas_size(cell_w: u32, cell_h: u32) -> (u32, u32) {
    (COLS * cell_w, COUNT.div_ceil(COLS) * cell_h)
}

/// Hücreye sığan yazı boyutu (px): genişlik ve satır yüksekliğine göre küçük olan.
fn fit_px(font: &fontdue::Font, cell_w: u32, cell_h: u32) -> f32 {
    let adv = font.metrics('M', 100.0).advance_width / 100.0;
    let lm = font
        .horizontal_line_metrics(100.0)
        .map(|l| (l.ascent - l.descent) / 100.0)
        .unwrap_or(1.2);
    (cell_w as f32 / adv).min(cell_h as f32 / lm)
}

pub fn build(device: &wgpu::Device, queue: &wgpu::Queue, cell_w: u32, cell_h: u32) -> Atlas {
    let font = fontdue::Font::from_bytes(FONT, fontdue::FontSettings::default()).expect("font");
    let px = fit_px(&font, cell_w, cell_h);
    let ascent = font.horizontal_line_metrics(px).map(|l| l.ascent).unwrap_or(px * 0.8);
    let (tw, th) = atlas_size(cell_w, cell_h);
    let mut data = vec![0u8; (tw * th) as usize];
    for i in 0..COUNT {
        let c = char::from_u32(FIRST + i).unwrap();
        let (m, bmp) = font.rasterize(c, px);
        let (ox, oy) = ((i % COLS) * cell_w, (i / COLS) * cell_h);
        let top = (ascent - (m.ymin as f32 + m.height as f32)).round() as i32;
        for row in 0..m.height as i32 {
            for col in 0..m.width as i32 {
                let (x, y) = (m.xmin + col, top + row);
                if x < 0 || y < 0 || x >= cell_w as i32 || y >= cell_h as i32 {
                    continue;
                }
                data[((oy + y as u32) * tw + ox + x as u32) as usize] =
                    bmp[(row * m.width as i32 + col) as usize];
            }
        }
    }
    let tex = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("atlas"),
        size: wgpu::Extent3d { width: tw, height: th, depth_or_array_layers: 1 },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::R8Unorm,
        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        view_formats: &[],
    });
    queue.write_texture(
        wgpu::TexelCopyTextureInfo {
            texture: &tex,
            mip_level: 0,
            origin: wgpu::Origin3d::ZERO,
            aspect: wgpu::TextureAspect::All,
        },
        &data,
        wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(tw), rows_per_image: Some(th) },
        wgpu::Extent3d { width: tw, height: th, depth_or_array_layers: 1 },
    );
    Atlas { view: tex.create_view(&Default::default()), glyph_w: cell_w, glyph_h: cell_h }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn table_maps_ramp_into_atlas() {
        let t = glyph_table();
        assert_eq!(t[0], glyph_index(' '));
        assert_eq!(t[20 * 3], glyph_index('@'));
        assert!(t.iter().all(|i| *i < COUNT));
    }

    #[test]
    fn atlas_size_fits_all_glyphs() {
        let (w, h) = atlas_size(6, 10);
        assert_eq!((w, h), (96, 60));
    }
}
