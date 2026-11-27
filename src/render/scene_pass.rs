//! Geçiş 1: sahne, hücre çözünürlüğünde offscreen dokuya (rgb = renk, a = parlaklık).

use super::{fullscreen_pipeline, uniform_layout_entry};
use wgpu::util::DeviceExt;

/// Başlık vec4 (pencere ofseti x, y, balık sayısı, _) + balık paketi.
const FISH_BUF_BYTES: u64 = (16 + crate::sim::aquarium::PACK_LEN * 4) as u64;

/// Pencere için balık verisi: dünya ofseti, sayı, paket.
pub struct FishData<'a> {
    pub origin: (f32, f32),
    pub count: u32,
    pub data: &'a [f32],
}

pub struct ScenePass {
    pipeline: wgpu::RenderPipeline,
    ub: wgpu::Buffer,
    fb: wgpu::Buffer,
    bg: wgpu::BindGroup,
    pub view: wgpu::TextureView,
    base: [f32; 20],
}

impl ScenePass {
    /// `kind`: 0 test sahnesi, 1 karadelik, 2 akvaryum, 3 yıldızlar, 4 fenerler.
    pub fn new(device: &wgpu::Device, grid: (u32, u32), res: (u32, u32), cell: (u32, u32), kind: u32) -> Self {
        let format = wgpu::TextureFormat::Rgba8Unorm;
        let bgl = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("scene_bgl"),
            entries: &[uniform_layout_entry(0, wgpu::ShaderStages::FRAGMENT), uniform_layout_entry(1, wgpu::ShaderStages::FRAGMENT)],
        });
        let src: String = match kind {
            1 => [include_str!("../../shaders/noise.wgsl"), include_str!("../../shaders/blackhole.wgsl")].concat(),
            2 => [include_str!("../../shaders/noise.wgsl"), include_str!("../../shaders/aquarium.wgsl")].concat(),
            3 => [include_str!("../../shaders/noise.wgsl"), include_str!("../../shaders/stars.wgsl")].concat(),
            4 => [include_str!("../../shaders/noise.wgsl"), include_str!("../../shaders/lanterns.wgsl")].concat(),
            _ => [include_str!("../../shaders/noise.wgsl"), include_str!("../../shaders/scene_test.wgsl")].concat(),
        };
        let pipeline = fullscreen_pipeline(device, "scene", &src, &bgl, format);
        let ub = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("scene_ub"),
            contents: bytemuck::bytes_of(&[0f32; 20]),
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        });
        let fb = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("scene_fish"),
            size: FISH_BUF_BYTES,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let bg = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("scene_bg"),
            layout: &bgl,
            entries: &[
                wgpu::BindGroupEntry { binding: 0, resource: ub.as_entire_binding() },
                wgpu::BindGroupEntry { binding: 1, resource: fb.as_entire_binding() },
            ],
        });
        let tex = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("scene_tex"),
            size: wgpu::Extent3d { width: grid.0, height: grid.1, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        });
        let mut base = [0f32; 20];
        base[0] = grid.0 as f32;
        base[1] = grid.1 as f32;
        base[4..8].copy_from_slice(&[res.0 as f32, res.1 as f32, cell.0 as f32, cell.1 as f32]);
        Self { pipeline, ub, fb, bg, view: tex.create_view(&Default::default()), base }
    }

    /// `params`: b ve c vec4'leri; `flags`: d (main, others_on, ...).
    pub fn encode(&self, queue: &wgpu::Queue, enc: &mut wgpu::CommandEncoder, ts: (f32, f32), params: &[[f32; 4]; 2], flags: [f32; 4], fish: &FishData) {
        let mut u = self.base;
        u[2] = ts.0;
        u[3] = ts.1;
        u[8..12].copy_from_slice(&params[0]);
        u[12..16].copy_from_slice(&params[1]);
        u[16..20].copy_from_slice(&flags);
        queue.write_buffer(&self.ub, 0, bytemuck::bytes_of(&u));
        use crate::sim::{aquarium as aq, algae};
        let (nf, na) = ((fish.count & 255) as usize, (fish.count >> 8) as usize);
        queue.write_buffer(&self.fb, 0, bytemuck::bytes_of(&[fish.origin.0, fish.origin.1, nf as f32, na as f32]));
        if fish.count > 0 {
            queue.write_buffer(&self.fb, 16, bytemuck::cast_slice(&fish.data[..nf * aq::VEC4_PER_FISH * 4]));
            let off = (16 + aq::FISH_LEN * 4) as u64;
            queue.write_buffer(&self.fb, off, bytemuck::cast_slice(&fish.data[aq::FISH_LEN..aq::FISH_LEN + na * algae::VEC4_PER_CHAIN * 4]));
        }
        let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("scene_pass"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: &self.view,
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
