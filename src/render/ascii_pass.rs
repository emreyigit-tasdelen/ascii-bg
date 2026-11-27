//! Geçiş 2: tam çözünürlükte glyph seçimi + atlas örnekleme.

use super::atlas::{self, Atlas};
use super::{fullscreen_pipeline, uniform_layout_entry};
use wgpu::util::DeviceExt;

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct Uniforms {
    a: [f32; 4],
    b: [f32; 4],
    c: [f32; 4],
    table: [[u32; 4]; 16],
    ov_p: [[f32; 4]; 2],
    ov_t: [[u32; 4]; 4],
    d: [f32; 4], // oled
}

pub struct AsciiPass {
    pipeline: wgpu::RenderPipeline,
    ub: wgpu::Buffer,
    bg: wgpu::BindGroup,
    base: Uniforms,
}

fn tex_entry(binding: u32) -> wgpu::BindGroupLayoutEntry {
    wgpu::BindGroupLayoutEntry {
        binding,
        visibility: wgpu::ShaderStages::FRAGMENT,
        ty: wgpu::BindingType::Texture {
            sample_type: wgpu::TextureSampleType::Float { filterable: false },
            view_dimension: wgpu::TextureViewDimension::D2,
            multisampled: false,
        },
        count: None,
    }
}

impl AsciiPass {
    pub fn new(
        device: &wgpu::Device,
        format: wgpu::TextureFormat,
        scene: &wgpu::TextureView,
        atlas: &Atlas,
        res: (u32, u32),
        cell: (u32, u32),
        grid: (u32, u32),
    ) -> Self {
        let bgl = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("ascii_bgl"),
            entries: &[uniform_layout_entry(0, wgpu::ShaderStages::FRAGMENT), tex_entry(1), tex_entry(2)],
        });
        let src = concat!(include_str!("../../shaders/noise.wgsl"), include_str!("../../shaders/ascii.wgsl"));
        let pipeline = fullscreen_pipeline(device, "ascii", src, &bgl, format);
        let t = atlas::glyph_table();
        let mut table = [[0u32; 4]; 16];
        for (i, v) in t.iter().enumerate() {
            table[i / 4][i % 4] = *v;
        }
        let base = Uniforms {
            a: [res.0 as f32, res.1 as f32, cell.0 as f32, cell.1 as f32],
            b: [grid.0 as f32, grid.1 as f32, 0.0, 0.0],
            c: [atlas::COLS as f32, atlas.glyph_w as f32, atlas.glyph_h as f32, 8.0],
            table,
            ov_p: [[0.0; 4]; 2],
            ov_t: [[0; 4]; 4],
            d: [0.0; 4],
        };
        let ub = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("ascii_ub"),
            contents: bytemuck::bytes_of(&base),
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        });
        let bg = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("ascii_bg"),
            layout: &bgl,
            entries: &[
                wgpu::BindGroupEntry { binding: 0, resource: ub.as_entire_binding() },
                wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::TextureView(scene) },
                wgpu::BindGroupEntry { binding: 2, resource: wgpu::BindingResource::TextureView(&atlas.view) },
            ],
        });
        Self { pipeline, ub, bg, base }
    }

    /// Yer paylaşımı metni (en çok 32 ASCII bayt) hücre (col,row)'dan başlar; alpha 0 = kapalı.
    pub fn set_text(&mut self, slot: usize, col: i32, row: i32, alpha: f32, text: &[u8]) {
        let n = text.len().min(32);
        let mut bytes = [0u8; 32];
        bytes[..n].copy_from_slice(&text[..n]);
        self.base.ov_p[slot] = [col as f32, row as f32, n as f32, alpha];
        for k in 0..8 {
            let w = u32::from_le_bytes([bytes[k * 4], bytes[k * 4 + 1], bytes[k * 4 + 2], bytes[k * 4 + 3]]);
            self.base.ov_t[slot * 2 + k / 4][k % 4] = w;
        }
    }

    pub fn encode(
        &self,
        queue: &wgpu::Queue,
        enc: &mut wgpu::CommandEncoder,
        target: &wgpu::TextureView,
        time: f32,
        seed: f32,
        oled: bool,
    ) {
        let mut u = self.base;
        u.b[2] = time;
        u.b[3] = seed;
        u.d[0] = oled as u8 as f32;
        queue.write_buffer(&self.ub, 0, bytemuck::bytes_of(&u));
        let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("ascii_pass"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: target,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations { load: wgpu::LoadOp::Clear(wgpu::Color::BLACK), store: wgpu::StoreOp::Store },
            })],
            ..Default::default()
        });
        pass.set_pipeline(&self.pipeline);
        pass.set_bind_group(0, &self.bg, &[]);
        pass.draw(0..3, 0..1);
    }
}
