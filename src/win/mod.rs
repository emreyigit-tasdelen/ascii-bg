//! Win32 ortak yardımcılar. Yalnız W API'leri kullanılır.

pub mod autostart;
pub mod desktop;
pub mod frame;
pub mod layout;
pub mod monitors;
pub mod placement;
pub mod power;
pub mod tray;
pub mod wallpaper;
pub mod window;

use windows::Win32::UI::HiDpi::{
    SetProcessDpiAwarenessContext, DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2,
};

/// Süreci PerMonitorV2 DPI farkındalıklı yapar. Pencere oluşturmadan önce çağrılmalı.
pub fn enable_per_monitor_dpi_v2() -> Result<(), String> {
    // SAFETY: argüman geçerli bir sabit; yan etkisi yalnız süreç DPI modu.
    unsafe { SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2) }
        .map_err(|e| format!("SetProcessDpiAwarenessContext: {e}"))
}

/// Tek örnek: adlandırılmış mutex. `false` dönerse başka örnek zaten çalışıyor.
/// Tutamaç süreç ömrü boyunca açık bırakılır (bilinçli sızıntı).
/// `ASCIIBG_MULTI` (yalnız test): kilidi atlar, çalışan kopyanın yanında denemeye izin verir.
pub fn single_instance() -> bool {
    if std::env::var_os("ASCIIBG_MULTI").is_some() {
        return true;
    }
    use windows::core::w;
    use windows::Win32::Foundation::{GetLastError, ERROR_ALREADY_EXISTS};
    use windows::Win32::System::Threading::CreateMutexW;
    // SAFETY: sabit ad; dönüş tutamacı bilerek kapatılmaz.
    unsafe {
        match CreateMutexW(None, true, w!(r"Local\ascii-bg-single-instance")) {
            Ok(_h) => GetLastError() != ERROR_ALREADY_EXISTS,
            Err(_) => false,
        }
    }
}
