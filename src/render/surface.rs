//! Pencere başına swapchain. Vsync açık (Fifo), kare gecikmesi 1.

use windows::Win32::Foundation::HWND;

pub struct WindowSurface {
    pub surface: wgpu::Surface<'static>,
    pub config: wgpu::SurfaceConfiguration,
}

/// HWND'den yüzey oluşturur (yalnız oluşturma; yapılandırma `configure`'da).
pub fn create_surface(instance: &wgpu::Instance, hwnd: HWND) -> Result<wgpu::Surface<'static>, String> {
    use raw_window_handle::{
        RawDisplayHandle, RawWindowHandle, Win32WindowHandle, WindowsDisplayHandle,
    };
    use std::num::NonZeroIsize;
    let nz = NonZeroIsize::new(hwnd.0 as isize).ok_or("gecersiz HWND")?;
    let raw_window_handle = RawWindowHandle::Win32(Win32WindowHandle::new(nz));
    let raw_display_handle = Some(RawDisplayHandle::Windows(WindowsDisplayHandle::new()));
    // SAFETY: HWND, yüzey yaşadığı sürece (pencere yok edilmeden önce yüzey düşürülür) geçerli.
    unsafe {
        instance
            .create_surface_unsafe(wgpu::SurfaceTargetUnsafe::RawHandle {
                raw_display_handle,
                raw_window_handle,
            })
            .map_err(|e| format!("yuzey olusturulamadi: {e}"))
    }
}

pub fn configure(
    surface: wgpu::Surface<'static>,
    gpu: &super::device::Gpu,
    width: u32,
    height: u32,
) -> WindowSurface {
    let caps = surface.get_capabilities(&gpu.adapter);
    let format = caps
        .formats
        .iter()
        .copied()
        .find(|f| !f.is_srgb())
        .unwrap_or(caps.formats[0]);
    let config = wgpu::SurfaceConfiguration {
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_DST,
        format,
        width: width.max(1),
        height: height.max(1),
        present_mode: wgpu::PresentMode::Fifo,
        desired_maximum_frame_latency: 1,
        alpha_mode: caps.alpha_modes[0],
        view_formats: vec![],
        color_space: Default::default(),
    };
    surface.configure(&gpu.device, &config);
    WindowSurface { surface, config }
}
