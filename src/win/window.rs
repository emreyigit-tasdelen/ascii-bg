//! Pencere oluşturma: gömülü çocuk pencere veya pencereli sahte monitör.

use crate::win::desktop::Target;
use crate::win::monitors::{self, MonitorInfo};
use crate::world::World;
use windows::core::w;
use windows::Win32::Foundation::{HWND, POINT, RECT};
use windows::Win32::Graphics::Gdi::ScreenToClient;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::WindowsAndMessaging::*;

/// Sahte modda gerçek ekrana sığacak ölçek ve ofset: (f, ox, oy, bx, by).
pub(super) fn fake_layout(fake: &[MonitorInfo]) -> (f32, i32, i32, i32, i32) {
    let real = monitors::enumerate();
    let pm = real.iter().find(|m| m.primary).cloned().unwrap_or(MonitorInfo {
        x: 0, y: 0, w: 1920, h: 1080, dpi: 96, scale: 1.0, primary: true,
    });
    let w = World::from_monitors(fake);
    let (bx, by, bw, bh) = w.bounds().unwrap_or((0, 0, 1920, 1080));
    let f = (0.9 * pm.w as f32 / bw as f32).min(0.9 * pm.h as f32 / bh as f32).min(1.0);
    (f, pm.x + 30, pm.y + 30, bx, by)
}

pub(super) unsafe fn create_window(
    target: Option<&Target>,
    m: &MonitorInfo,
    color: u32,
    fake: Option<(f32, i32, i32, i32, i32)>,
) -> Result<(HWND, (u32, u32)), String> {
    let hinst = GetModuleHandleW(None).map_err(|e| e.to_string())?;
    let (hwnd, px) = if let (None, Some((f, ox, oy, bx, by))) = (target, fake) {
        // Pencereli sahte monitör: normal üst düzey pencere, ekrana sığacak şekilde ölçekli.
        let (x, y) = (ox + ((m.x - bx) as f32 * f) as i32, oy + ((m.y - by) as f32 * f) as i32);
        let (w, h) = (((m.w as f32 * f) as i32).max(32), ((m.h as f32 * f) as i32).max(32));
        let hwnd = CreateWindowExW(
            WS_EX_NOACTIVATE,
            w!("AsciiBgWallpaper"),
            w!("ascii-bg (fake monitor)"),
            WS_POPUP | WS_VISIBLE | WS_CAPTION,
            x,
            y,
            w,
            h,
            None,
            None,
            Some(hinst.into()),
            None,
        )
        .map_err(|e| e.to_string())?;
        let mut r = RECT::default();
        let _ = GetClientRect(hwnd, &mut r);
        (hwnd, ((r.right - r.left) as u32, (r.bottom - r.top) as u32))
    } else {
        let t = target.ok_or("hedef yok")?;
        // Progman istemci koordinatına çevir (sanal masaüstü orijini ≠ 0 olabilir).
        let mut pt = POINT { x: m.x, y: m.y };
        let _ = ScreenToClient(t.parent, &mut pt);
        let hwnd = CreateWindowExW(
            WS_EX_TRANSPARENT | WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW,
            w!("AsciiBgWallpaper"),
            w!("ascii-bg"),
            WS_CHILD | WS_VISIBLE,
            pt.x,
            pt.y,
            m.w,
            m.h,
            Some(t.parent),
            None,
            Some(hinst.into()),
            None,
        )
        .map_err(|e| e.to_string())?;
        let after = t.insert_after.unwrap_or(HWND_BOTTOM);
        SetWindowPos(hwnd, Some(after), pt.x, pt.y, m.w, m.h, SWP_NOACTIVATE | SWP_SHOWWINDOW)
            .map_err(|e| e.to_string())?;
        (hwnd, (m.w as u32, m.h as u32))
    };
    SetWindowLongPtrW(hwnd, GWLP_USERDATA, color as isize);
    Ok((hwnd, px))
}

