//! Pencere başına swapchain. Vsync açık (Fifo), kare gecikmesi 1.

use windows::Win32::Foundation::HWND;

pub struct WindowSurface {
    pub surface: wgpu::Surface<'static>,
    pub config: wgpu::SurfaceConfiguration,
    _keep: Keep,
}

/// DirectComposition nesneleri: yüzey yaşadığı sürece canlı tutulur.
#[allow(dead_code)]
pub struct Keep(Vec<windows::core::IUnknown>);
// SAFETY: yalnız tutulur/bırakılır, tüm kullanım tek (arayüz) iş parçacığında.
unsafe impl Send for Keep {}

/// HWND'den yüzey. DX12 için DirectComposition görseli (Progman çocuk pencerelerinde HWND
/// swapchain'i görünmüyor); `ASCIIBG_BACKEND=vulkan` ise doğrudan HWND.
pub fn create_surface(instance: &wgpu::Instance, hwnd: HWND) -> Result<(wgpu::Surface<'static>, Keep), String> {
    use windows::core::Interface;
    use windows::Win32::Graphics::DirectComposition::{DCompositionCreateDevice, IDCompositionDevice};
    use windows::Win32::Graphics::Dxgi::IDXGIDevice;
    if std::env::var("ASCIIBG_BACKEND").as_deref() == Ok("vulkan") {
        return create_hwnd_surface(instance, hwnd).map(|s| (s, Keep(Vec::new())));
    }
    // SAFETY: yerel COM nesneleri; hwnd geçerli. Nesneler Keep ile yüzeyle birlikte yaşar.
    let (surface, keep) = unsafe {
        let dev: IDCompositionDevice = DCompositionCreateDevice(None::<&IDXGIDevice>).map_err(|e| format!("dcomp device: {e}"))?;
        let target = dev.CreateTargetForHwnd(hwnd, true).map_err(|e| format!("dcomp target: {e}"))?;
        let visual = dev.CreateVisual().map_err(|e| format!("dcomp visual: {e}"))?;
        target.SetRoot(&visual).map_err(|e| format!("dcomp root: {e}"))?;
        dev.Commit().map_err(|e| format!("dcomp commit: {e}"))?;
        let surface = instance
            .create_surface_unsafe(wgpu::SurfaceTargetUnsafe::CompositionVisual(visual.as_raw()))
            .map_err(|e| format!("yuzey olusturulamadi: {e}"))?;
        let keep = Keep(vec![dev.cast().map_err(|e| e.to_string())?, target.cast().map_err(|e| e.to_string())?, visual.cast().map_err(|e| e.to_string())?]);
        (surface, keep)
    };
    Ok((surface, keep))
}

fn create_hwnd_surface(instance: &wgpu::Instance, hwnd: HWND) -> Result<wgpu::Surface<'static>, String> {
    use raw_window_handle::{
        RawDisplayHandle, RawWindowHandle, Win32WindowHandle, WindowsDisplayHandle,
    };
    use std::num::NonZeroIsize;
    let nz = NonZeroIsize::new(hwnd.0 as isize).ok_or("gecersiz HWND")?;
    let mut wh = Win32WindowHandle::new(nz);
    // SAFETY: yalnız modül tutamacı sorgusu (Vulkan hinstance ister).
    let hi = unsafe { windows::Win32::System::LibraryLoader::GetModuleHandleW(None) }.map_err(|e| e.to_string())?;
    wh.hinstance = NonZeroIsize::new(hi.0 as isize);
    let raw_window_handle = RawWindowHandle::Win32(wh);
    let raw_display_handle = Some(RawDisplayHandle::Windows(WindowsDisplayHandle::new()));
    // SAFETY: HWND, yüzey yaşadığı sürece geçerli.
    unsafe {
        instance
            .create_surface_unsafe(wgpu::SurfaceTargetUnsafe::RawHandle { raw_display_handle, raw_window_handle })
            .map_err(|e| format!("yuzey olusturulamadi: {e}"))
    }
}

pub fn configure(
    surface: wgpu::Surface<'static>,
    keep: Keep,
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
    // wgpu swapchain'i görsele bağladı; DirectComposition değişikliği commit edilmeli.
    if let Some(d) = keep.0.first() {
        use windows::core::Interface;
        if let Ok(dev) = d.cast::<windows::Win32::Graphics::DirectComposition::IDCompositionDevice>() {
            // SAFETY: geçerli COM nesnesi.
            unsafe {
                let _ = dev.Commit();
            }
        }
    }
    WindowSurface { surface, config, _keep: keep }
}
