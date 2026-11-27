//! Son işlem geçişi: frame blend + bloom (config'den açılır/kapanır). Ping-pong birikim dokuları.

use super::{fullscreen_pipeline, uniform_layout_entry};
use wgpu::util::DeviceExt;

pub struct Post {
    pipeline: wgpu::RenderPipeline,
    ub: wgpu::Buffer,
    /// Ara hedef: ASCII geçişi buraya çizer.
    pub cur_view: wgpu::TextureView,
    acc: [wgpu::Texture; 2],
    acc_views: [wgpu::TextureView; 2],
    bgs: [wgpu::BindGroup; 2],
    flip: usize,
    size: (u32, u32),
}

fn make_tex(device: &wgpu::Device, label: &str, size: (u32, u32), format: wgpu::TextureFormat, copy_src: bool) -> wgpu::Texture {
    let mut usage = wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING;
    if copy_src {
        usage |= wgpu::TextureUsages::COPY_SRC;
    }
    device.create_texture(&wgpu::TextureDescriptor {
        label: Some(label),
        size: wgpu::Extent3d { width: size.0, height: size.1, depth_or_array_layers: 1 },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage,
        view_formats: &[],
    })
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

impl Post {
    pub fn new(device: &wgpu::Device, format: wgpu::TextureFormat, size: (u32, u32), blend: bool, bloom: bool, radius_px: f32) -> Self {
        let bgl = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("post_bgl"),
            entries: &[uniform_layout_entry(0, wgpu::ShaderStages::FRAGMENT), tex_entry(1), tex_entry(2)],
        });
        let pipeline = fullscreen_pipeline(device, "post", include_str!("../../shaders/post.wgsl"), &bgl, format);
        let params: [f32; 8] = [
            if blend { 0.82 } else { 0.0 },
            if bloom { 0.6 } else { 0.0 },
            radius_px,
            0.0,
            size.0 as f32,
            size.1 as f32,
            0.0,
            0.0,
        ];
        let ub = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("post_ub"),
            contents: bytemuck::bytes_of(&params),
            usage: wgpu::BufferUsages::UNIFORM,
        });
        let cur = make_tex(device, "post_cur", size, format, false);
        let acc = [make_tex(device, "post_acc0", size, format, true), make_tex(device, "post_acc1", size, format, true)];
        let cur_view = cur.create_view(&Default::default());
        let acc_views = [acc[0].create_view(&Default::default()), acc[1].create_view(&Default::default())];
        let mk = |prev: &wgpu::TextureView| {
            device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("post_bg"),
                layout: &bgl,
                entries: &[
                    wgpu::BindGroupEntry { binding: 0, resource: ub.as_entire_binding() },
                    wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::TextureView(&cur_view) },
                    wgpu::BindGroupEntry { binding: 2, resource: wgpu::BindingResource::TextureView(prev) },
                ],
            })
        };
        // bgs[i]: acc[i] önceki kare olarak okunur, acc[1-i]'ye yazılır.
        let bgs = [mk(&acc_views[0]), mk(&acc_views[1])];
        Self { pipeline, ub, cur_view, acc, acc_views, bgs, flip: 0, size }
    }

    /// cur → (blend/bloom) → acc[next]; sonra acc[next] → swapchain dokusuna kopya.
    pub fn encode(&mut self, enc: &mut wgpu::CommandEncoder, target: &wgpu::Texture) {
        let next = 1 - self.flip;
        {
            let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("post_pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &self.acc_views[next],
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations { load: wgpu::LoadOp::Clear(wgpu::Color::BLACK), store: wgpu::StoreOp::Store },
                })],
                ..Default::default()
            });
            pass.set_pipeline(&self.pipeline);
            pass.set_bind_group(0, &self.bgs[self.flip], &[]);
            pass.draw(0..3, 0..1);
        }
        enc.copy_texture_to_texture(
            wgpu::TexelCopyTextureInfo {
                texture: &self.acc[next],
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            wgpu::TexelCopyTextureInfo {
                texture: target,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            wgpu::Extent3d { width: self.size.0, height: self.size.1, depth_or_array_layers: 1 },
        );
        self.flip = next;
        let _ = &self.ub;
    }
}
