//! wgpu instance/adapter/device seçimi. Varsayılan güç tercihi LowPower; ayrık GPU'yu
//! kendiliğinden uyandırmayız (NvOptimusEnablement vb. dışa aktarılmaz).

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

pub struct Gpu {
    pub instance: wgpu::Instance,
    pub adapter: wgpu::Adapter,
    pub device: Arc<wgpu::Device>,
    pub queue: Arc<wgpu::Queue>,
    /// Yakalanmamış GPU hatası ya da cihaz kaybı: renderer yeniden kurulmalı.
    pub broken: Arc<AtomicBool>,
}

/// `gpu`: "auto" | "integrated" | "discrete".
pub fn power_preference(gpu: &str) -> wgpu::PowerPreference {
    match gpu {
        "discrete" => wgpu::PowerPreference::HighPerformance,
        _ => wgpu::PowerPreference::LowPower,
    }
}

pub fn new_instance() -> wgpu::Instance {
    let mut desc = wgpu::InstanceDescriptor::new_without_display_handle();
    desc.backends = match std::env::var("ASCIIBG_BACKEND").as_deref() {
        Ok("vulkan") => wgpu::Backends::VULKAN,
        Ok("dx12") => wgpu::Backends::DX12,
        _ => wgpu::Backends::DX12, // DirectComposition yolu yalnız DX12
    };
    wgpu::Instance::new(desc)
}

/// Adapter ve cihazı ister. Uygun adapter yoksa açık hata mesajı döner.
pub fn create(
    instance: wgpu::Instance,
    gpu: &str,
    compatible: Option<&wgpu::Surface<'_>>,
) -> Result<Gpu, String> {
    let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
        power_preference: power_preference(gpu),
        compatible_surface: compatible,
        force_fallback_adapter: false,
        ..Default::default()
    }))
    .map_err(|e| format!("uygun GPU adaptoru bulunamadi: {e}"))?;
    let info = adapter.get_info();
    println!("gpu: {} ({:?}, {:?})", info.name, info.device_type, info.backend);
    let (device, queue) = pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor {
        label: Some("ascii-bg"),
        ..Default::default()
    }))
    .map_err(|e| format!("GPU cihazi olusturulamadi: {e}"))?;
    // Varsayılan işleyici panikler (sürümde süreç ölür); monitör/GPU geçişinde hata olağandır.
    let broken = Arc::new(AtomicBool::new(false));
    let (b1, b2) = (broken.clone(), broken.clone());
    device.on_uncaptured_error(Arc::new(move |e: wgpu::Error| {
        if !b1.swap(true, Ordering::Relaxed) {
            eprintln!("gpu hatasi: {e}");
        }
    }));
    device.set_device_lost_callback(move |why, msg| {
        if why != wgpu::DeviceLostReason::Destroyed {
            eprintln!("gpu cihazi kayboldu: {msg}");
        }
        b2.store(true, Ordering::Relaxed);
    });
    Ok(Gpu { instance, adapter, device: Arc::new(device), queue: Arc::new(queue), broken })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn power_preference_mapping() {
        assert_eq!(power_preference("auto"), wgpu::PowerPreference::LowPower);
        assert_eq!(power_preference("integrated"), wgpu::PowerPreference::LowPower);
        assert_eq!(power_preference("discrete"), wgpu::PowerPreference::HighPerformance);
    }
}
