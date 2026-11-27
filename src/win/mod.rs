//! Win32 ortak yardımcılar. Yalnız W API'leri kullanılır.

pub mod desktop;
pub mod monitors;

use windows::Win32::UI::HiDpi::{
    SetProcessDpiAwarenessContext, DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2,
};

/// Süreci PerMonitorV2 DPI farkındalıklı yapar. Pencere oluşturmadan önce çağrılmalı.
pub fn enable_per_monitor_dpi_v2() -> Result<(), String> {
    // SAFETY: argüman geçerli bir sabit; yan etkisi yalnız süreç DPI modu.
    unsafe { SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2) }
        .map_err(|e| format!("SetProcessDpiAwarenessContext: {e}"))
}
