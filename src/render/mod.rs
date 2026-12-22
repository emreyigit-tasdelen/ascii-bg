//! Soyut renderer arayüzü: tek sınır (gerekirse yalnız bu modül D3D11'e taşınır).
//! Kare: sahne geçişi (hücre dokusu) → ASCII geçişi (swapchain).

pub mod ascii_pass;
pub mod atlas;
pub mod device;
pub mod post;
pub mod scene_pass;
pub mod surface;

use std::collections::HashMap;
use std::io::Write;
use std::time::Instant;
use windows::Win32::Foundation::HWND;

pub(crate) fn uniform_layout_entry(binding: u32, vis: wgpu::ShaderStages) -> wgpu::BindGroupLayoutEntry {
    wgpu::BindGroupLayoutEntry {
        binding,
        visibility: vis,
        ty: wgpu::BindingType::Buffer {
            ty: wgpu::BufferBindingType::Uniform,
            has_dynamic_offset: false,
            min_binding_size: None,
        },
        count: None,
    }
}

/// Üç köşeli tam ekran üçgen (vs/fs giriş noktaları) için pipeline.
pub(crate) fn fullscreen_pipeline(
    device: &wgpu::Device,
    label: &str,
    wgsl: &str,
    bgl: &wgpu::BindGroupLayout,
    format: wgpu::TextureFormat,
) -> wgpu::RenderPipeline {
    let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some(label),
        source: wgpu::ShaderSource::Wgsl(wgsl.into()),
    });
    let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: Some(label),
        bind_group_layouts: &[Some(bgl)],
        immediate_size: 0,
    });
    device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some(label),
        layout: Some(&layout),
        vertex: wgpu::VertexState {
            module: &module,
            entry_point: Some("vs"),
            compilation_options: Default::default(),
            buffers: &[],
        },
        primitive: Default::default(),
        depth_stencil: None,
        multisample: Default::default(),
        fragment: Some(wgpu::FragmentState {
            module: &module,
            entry_point: Some("fs"),
            compilation_options: Default::default(),
            targets: &[Some(wgpu::ColorTargetState {
                format,
                blend: None,
                write_mask: wgpu::ColorWrites::ALL,
            })],
        }),
        multiview_mask: None,
        cache: None,
    })
}

/// Hücre boyutu (px): taban × DPI ölçeği, en az 2.
pub fn cell_px(base_w: u32, base_h: u32, scale: f32) -> (u32, u32) {
    (((base_w as f32 * scale).round() as u32).max(2), ((base_h as f32 * scale).round() as u32).max(2))
}

/// Izgara boyutu: pencereyi örtecek hücre sayısı.
pub fn grid_for(w: u32, h: u32, cell: (u32, u32)) -> (u32, u32) {
    (w.div_ceil(cell.0).max(1), h.div_ceil(cell.1).max(1))
}

const SIGNATURE: &str = "github.com/emreyigit-tasdelen";

struct WinRender {
    ws: surface::WindowSurface,
    p: Passes,
    size: (u32, u32),
}

/// Yüzeyden bağımsız çizim geçişleri: sahne/efekt/ölçek değişince yalnız bunlar yenilenir (yüzey kalır, kararma olmaz).
struct Passes {
    scene: scene_pass::ScenePass,
    ascii: ascii_pass::AsciiPass,
    post: post::Post,
    grid: (u32, u32),
    scale: f32,
    epoch: u32,
}

/// Art arda bu kadar başarısız karede cihaz bozuk sayılır.
const MAX_FAILS: u32 = 90;

pub struct Renderer {
    gpu: device::Gpu,
    wins: HashMap<isize, WinRender>,
    /// Geçişlerin sürümü: artınca pencereler geçişlerini yeniler.
    epoch: u32,
    fails: u32,
    start: Instant,
    seed: f32,
    cell_base: (u32, u32),
    fx: (bool, bool),
    /// HUD: açık mı, sahne adı, öğe sayısı (win katmanı doldurur).
    pub hud: (bool, &'static str, u32),
    /// OLED derecesi (0-3).
    pub oled: u32,
    /// Balık paketi (sim doldurur) ve sayısı; açılışta ayrılır.
    pub fish: (Vec<f32>, u32),
    /// Sahne seçimi: (tür, genom parametreleri, diğer monitörlerde yıldız).
    scene: (u32, [[f32; 4]; 2], bool, [f32; 2]),
    fps_frames: u32,
    fps_since: Instant,
    fps: u32,
}

/// Render edilecek pencere: tutamaç, piksel boyutu, DPI ölçeği.
#[derive(Clone, Copy)]
pub struct WinDesc {
    pub hwnd: isize,
    /// Tam ekran/maksimize pencere altında: kaynaklar korunur, çizilmez.
    pub paused: bool,
    pub w: u32,
    pub h: u32,
    pub scale: f32,
    /// Çalışma alanı dışı sağ/alt pay (px): görev çubuğu.
    pub inset: (u32, u32),
    /// İmza bu pencerenin sağ altına çizilsin mi?
    pub sig: bool,
    /// Karadelik bu pencerede mi (diğerlerinde yıldız)?
    pub main: bool,
    /// Pencerenin dünya koordinatındaki sol-üst köşesi.
    pub origin: (i32, i32),
}

impl Renderer {
    /// İlk pencerenin yüzeyiyle uyumlu adapter seçilir.
    pub fn new(gpu_pref: &str, first: HWND, seed: u64, cell_base: (u32, u32), fx: (bool, bool)) -> Result<Self, String> {
        let instance = device::new_instance();
        let (probe, keep) = surface::create_surface(&instance, first)?;
        let gpu = device::create(instance, gpu_pref, Some(&probe))?;
        drop(probe);
        drop(keep);
        Ok(Self {
            gpu,
            wins: HashMap::new(),
            epoch: 0,
            fails: 0,
            start: Instant::now(),
            seed: (seed % 1000) as f32 * 0.137,
            cell_base,
            fx,
            hud: (false, "", 0),
            oled: 0,
            fish: (vec![0.0; crate::sim::aquarium::PACK_LEN], 0),
            scene: (0, [[0.0; 4]; 2], false, [-1.0; 2]),
            fps_frames: 0,
            fps_since: Instant::now(),
            fps: 0,
        })
    }

    /// Sahne türü değişirse pencere kaynakları yeniden kurulur; parametreler her karede güncellenir.
    pub fn set_scene(&mut self, kind: u32, params: [[f32; 4]; 2], others_on: bool, events: [f32; 2]) {
        if self.scene.0 != kind {
            self.epoch += 1;
        }
        self.scene = (kind, params, others_on, events);
    }

    /// Blend/bloom değişimi (kalite kademesi): pencere kaynakları yeniden kurulur.
    pub fn set_fx(&mut self, fx: (bool, bool)) {
        if self.fx != fx {
            self.fx = fx;
            self.epoch += 1;
        }
    }

    /// Pencere yok edilmeden önce yüzeyini bırakır.
    pub fn forget(&mut self, hwnd: isize) {
        self.wins.remove(&hwnd);
    }

    /// GPU kullanılamaz durumda mı? (çağıran renderer'ı yeniden kurar)
    pub fn broken(&self) -> bool {
        self.fails >= MAX_FAILS || self.gpu.broken.load(std::sync::atomic::Ordering::Relaxed)
    }

    fn build_win(&self, d: &WinDesc) -> Result<WinRender, String> {
        let (surf, keep) = surface::create_surface(&self.gpu.instance, HWND(d.hwnd as *mut _))?;
        let ws = surface::configure(surf, keep, &self.gpu, d.w, d.h);
        let p = self.build_passes(d, ws.config.format);
        Ok(WinRender { ws, p, size: (d.w, d.h) })
    }

    fn build_passes(&self, d: &WinDesc, fmt: wgpu::TextureFormat) -> Passes {
        let cell = cell_px(self.cell_base.0, self.cell_base.1, d.scale);
        let grid = grid_for(d.w, d.h, cell);
        let atlas = atlas::build(&self.gpu.device, &self.gpu.queue, cell.0, cell.1);
        let scene = scene_pass::ScenePass::new(&self.gpu.device, grid, (d.w, d.h), cell, self.scene.0);
        let post = post::Post::new(&self.gpu.device, fmt, (d.w, d.h), self.fx.0, self.fx.1, 2.0 * d.scale);
        let ascii = ascii_pass::AsciiPass::new(&self.gpu.device, fmt, &scene.view, &atlas, (d.w, d.h), cell, grid);
        Passes { scene, ascii, post, grid, scale: d.scale, epoch: self.epoch }
    }

    /// Verilen pencere setini çizer; artık olmayanları (yüzeyleriyle) bırakır.
    pub fn render(&mut self, descs: &[WinDesc]) {
        self.wins.retain(|k, _| descs.iter().any(|d| d.hwnd == *k));
        let t = self.start.elapsed().as_secs_f32();
        self.fps_frames += 1;
        if self.fps_since.elapsed().as_secs_f32() >= 1.0 {
            self.fps = (self.fps_frames as f32 / self.fps_since.elapsed().as_secs_f32()).round() as u32;
            self.fps_frames = 0;
            self.fps_since = Instant::now();
        }
        let mut hud_buf = [0u8; 32];
        let mut hud_len = 0;
        if self.hud.0 {
            let mut cur = &mut hud_buf[..];
            let _ = write!(cur, "{} | letters {} | fps {}", self.hud.1, self.hud.2, self.fps);
            hud_len = 32 - cur.len();
        }
        // Karadelik ana monitörün merkezinde; diğer monitörlerde etkileri sürer (dünya px farkı).
        let mc = descs.iter().find(|d| d.main).or(descs.first()).map_or((0.0, 0.0), |d| (d.origin.0 as f32 + d.w as f32 * 0.5, d.origin.1 as f32 + d.h as f32 * 0.5));
        for d in descs.iter().filter(|d| !d.paused) {
            let stale = self.wins.get(&d.hwnd).is_none_or(|w| w.size != (d.w, d.h));
            if stale {
                self.wins.remove(&d.hwnd);
                match self.build_win(d) {
                    Ok(w) => {
                        self.wins.insert(d.hwnd, w);
                    }
                    Err(e) => {
                        self.fails += 1;
                        if self.fails == 1 {
                            eprintln!("render: {e}");
                        }
                        continue;
                    }
                }
            }
            let old = self.wins.get(&d.hwnd).filter(|w| w.p.scale != d.scale || w.p.epoch != self.epoch).map(|w| w.ws.config.format);
            let fresh = old.map(|fmt| self.build_passes(d, fmt));
            let Some(w) = self.wins.get_mut(&d.hwnd) else { continue };
            if let Some(p) = fresh {
                w.p = p;
            }
            let frame = match w.ws.surface.get_current_texture() {
                wgpu::CurrentSurfaceTexture::Success(f) | wgpu::CurrentSurfaceTexture::Suboptimal(f) => f,
                // Geçici (örtülü/zaman aşımı): kareyi atla, yüzeyi koru.
                wgpu::CurrentSurfaceTexture::Timeout | wgpu::CurrentSurfaceTexture::Occluded => continue,
                _ => {
                    self.fails += 1;
                    self.wins.remove(&d.hwnd); // sonraki karede yeniden kurulur
                    continue;
                }
            };
            self.fails = 0;
            let w = &mut w.p;
            let mut enc = self.gpu.device.create_command_encoder(&Default::default());
            // Çalışma alanının sağ altı (görev çubuğunun üstü): pay gerçek px'ten hücreye çevrilir.
            let g = w.grid;
            let (cw, ch) = cell_px(self.cell_base.0, self.cell_base.1, d.scale);
            let rows = d.inset.1.div_ceil(ch.max(1)) as i32;
            let cols = d.inset.0.div_ceil(cw.max(1)) as i32;
            if d.sig {
                let n = SIGNATURE.len() as i32;
                w.ascii.set_text(0, g.0 as i32 - n - 2 - cols, g.1 as i32 - 2 - rows, 0.9, SIGNATURE.as_bytes());
            } else {
                w.ascii.set_text(0, 0, 0, 0.0, b"");
            }
            // HUD: imzanın bir satır üstünde, sağa hizalı.
            if hud_len > 0 {
                w.ascii.set_text(1, g.0 as i32 - hud_len as i32 - 2 - cols, g.1 as i32 - 3 - rows, 0.8, &hud_buf[..hud_len]);
            } else {
                w.ascii.set_text(1, 0, 0, 0.0, b"");
            }
            let flags = [d.main as u32 as f32, self.scene.2 as u32 as f32, mc.0 - (d.origin.0 as f32 + d.w as f32 * 0.5), mc.1 - (d.origin.1 as f32 + d.h as f32 * 0.5)];
            let fd = scene_pass::FishData { origin: (d.origin.0 as f32, d.origin.1 as f32), count: self.fish.1, data: &self.fish.0 };
            w.scene.encode(&self.gpu.queue, &mut enc, (t, self.seed), &self.scene.1, flags, &fd);
            w.ascii.encode(&self.gpu.queue, &mut enc, &w.post.cur_view, t, self.seed, self.oled.min(3));
            w.post.encode(&mut enc, &frame.texture);
            self.gpu.queue.submit(Some(enc.finish()));
            self.gpu.queue.present(frame);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cell_and_grid_math() {
        assert_eq!(cell_px(6, 10, 1.0), (6, 10));
        assert_eq!(cell_px(6, 10, 1.25), (8, 13));
        assert_eq!(grid_for(1920, 1080, (6, 10)), (320, 108));
        assert_eq!(grid_for(1921, 1081, (6, 10)), (321, 109));
    }
}
