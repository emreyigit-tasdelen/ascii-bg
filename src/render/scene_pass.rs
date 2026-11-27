//! Geçiş 1: sahne, hücre çözünürlüğünde offscreen dokuya (rgb = renk, a = parlaklık).

use super::{fullscreen_pipeline, uniform_layout_entry};
use wgpu::util::DeviceExt;

pub struct ScenePass {
    pipeline: wgpu::RenderPipeline,
    ub: wgpu::Buffer,
    bg: wgpu::BindGroup,
    pub view: wgpu::TextureView,
    pub grid: (u32, u32),
}

impl ScenePass {
    pub fn new(device: &wgpu::Device, grid: (u32, u32)) -> Self {
        let format = wgpu::TextureFormat::Rgba8Unorm;
        let bgl = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("scene_bgl"),
            entries: &[uniform_layout_entry(0, wgpu::ShaderStages::FRAGMENT)],
        });
        let src = concat!(include_str!("../../shaders/noise.wgsl"), include_str!("../../shaders/scene_test.wgsl"));
        let pipeline = fullscreen_pipeline(device, "scene", src, &bgl, format);
        let ub = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("scene_ub"),
            contents: bytemuck::bytes_of(&[0f32; 4]),
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        });
        let bg = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("scene_bg"),
            layout: &bgl,
            entries: &[wgpu::BindGroupEntry { binding: 0, resource: ub.as_entire_binding() }],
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
        Self { pipeline, ub, bg, view: tex.create_view(&Default::default()), grid }
    }

    pub fn encode(&self, queue: &wgpu::Queue, enc: &mut wgpu::CommandEncoder, time: f32, seed: f32) {
        let u = [self.grid.0 as f32, self.grid.1 as f32, time, seed];
        queue.write_buffer(&self.ub, 0, bytemuck::bytes_of(&u));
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
