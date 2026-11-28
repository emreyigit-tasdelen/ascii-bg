//! Monitör numaralandırma. Sıra/birincillik `\\.\DISPLAYn` adından ÇIKARILMAZ:
//! konum (x, sonra y) ve MONITORINFOF_PRIMARY bayrağı kullanılır.

use windows::core::BOOL;
use windows::Win32::Foundation::{HWND, LPARAM, RECT};
use windows::Win32::Graphics::Gdi::{
    EnumDisplayMonitors, GetMonitorInfoW, MonitorFromWindow, HDC, HMONITOR, MONITORINFO, MONITOR_DEFAULTTONEAREST,
};
use windows::Win32::UI::HiDpi::{GetDpiForMonitor, MDT_EFFECTIVE_DPI};

const MONITORINFOF_PRIMARY: u32 = 1;

/// Pencerenin monitörünün ANLIK ölçeği ve çalışma alanı dışında kalan sağ/alt pay (px; görev çubuğu).
/// Ölçek veya görev çubuğu çalışma sırasında değişse de doğru kalır.
pub fn live_metrics(hwnd: HWND) -> (f32, (u32, u32)) {
    // SAFETY: hwnd bu süreçte yaratıldı; MONITORINFO boyutu doğru kurulur.
    unsafe {
        let hmon = MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST);
        let mut mi = MONITORINFO { cbSize: std::mem::size_of::<MONITORINFO>() as u32, ..Default::default() };
        let (mut dx, mut dy) = (96u32, 96u32);
        let _ = GetDpiForMonitor(hmon, MDT_EFFECTIVE_DPI, &mut dx, &mut dy);
        let inset = if GetMonitorInfoW(hmon, &mut mi).as_bool() {
            ((mi.rcMonitor.right - mi.rcWork.right).max(0) as u32, (mi.rcMonitor.bottom - mi.rcWork.bottom).max(0) as u32)
        } else {
            (0, 0)
        };
        (dx.max(48) as f32 / 96.0, inset)
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct MonitorInfo {
    /// Sanal masaüstü, fiziksel piksel.
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
    pub dpi: u32,
    pub scale: f32,
    pub primary: bool,
}

/// Monitörleri soldan sağa, eşitse yukarıdan aşağıya sıralar.
pub fn sort_by_position(list: &mut [MonitorInfo]) {
    list.sort_by_key(|m| (m.x, m.y));
}

pub fn enumerate() -> Vec<MonitorInfo> {
    let mut out: Vec<MonitorInfo> = Vec::new();
    // SAFETY: callback yalnız bu çağrı süresince yaşayan `out`'a yazar.
    unsafe {
        let _ = EnumDisplayMonitors(
            None,
            None,
            Some(enum_proc),
            LPARAM(&mut out as *mut Vec<MonitorInfo> as isize),
        );
    }
    sort_by_position(&mut out);
    out
}

unsafe extern "system" fn enum_proc(
    hmon: HMONITOR,
    _hdc: HDC,
    _rect: *mut RECT,
    data: LPARAM,
) -> BOOL {
    let out = &mut *(data.0 as *mut Vec<MonitorInfo>);
    let mut mi = MONITORINFO {
        cbSize: std::mem::size_of::<MONITORINFO>() as u32,
        ..Default::default()
    };
    if GetMonitorInfoW(hmon, &mut mi).as_bool() {
        let (mut dx, mut dy) = (96u32, 96u32);
        let _ = GetDpiForMonitor(hmon, MDT_EFFECTIVE_DPI, &mut dx, &mut dy);
        let r = mi.rcMonitor;
        out.push(MonitorInfo {
            x: r.left,
            y: r.top,
            w: r.right - r.left,
            h: r.bottom - r.top,
            dpi: dx,
            scale: dx as f32 / 96.0,
            primary: mi.dwFlags & MONITORINFOF_PRIMARY != 0,
        });
    }
    BOOL(1)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn m(x: i32, y: i32, primary: bool) -> MonitorInfo {
        MonitorInfo { x, y, w: 1920, h: 1080, dpi: 96, scale: 1.0, primary }
    }

    #[test]
    fn sorted_by_position_not_by_primary() {
        let mut v = vec![m(1920, 0, false), m(0, 0, true), m(0, 1080, false)];
        sort_by_position(&mut v);
        assert_eq!((v[0].x, v[0].y), (0, 0));
        assert_eq!((v[1].x, v[1].y), (0, 1080));
        assert_eq!((v[2].x, v[2].y), (1920, 0));
    }
}
