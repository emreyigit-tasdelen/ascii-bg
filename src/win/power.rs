//! Duraklatma kuralları (olay güdümlü): tam ekran/maksimize, kilit ekranı, ekran kapalı, pil tasarrufu.
//! Olaylar kontrol penceresine WM_REEVAL gönderir; duraklatılmışken zamanlayıcı yoklaması yoktur.

use crate::win::layout::Rect;
use std::sync::atomic::{AtomicBool, AtomicIsize, AtomicU32, Ordering};
use windows::core::BOOL;
use windows::Win32::Foundation::{HANDLE, HWND, LPARAM, RECT, WPARAM};
use windows::Win32::System::Power::{
    GetSystemPowerStatus, RegisterPowerSettingNotification, SYSTEM_POWER_STATUS,
};
use windows::Win32::System::RemoteDesktop::{WTSRegisterSessionNotification, NOTIFY_FOR_THIS_SESSION};
use windows::Win32::UI::Accessibility::{SetWinEventHook, UnhookWinEvent, HWINEVENTHOOK};
use windows::Win32::UI::WindowsAndMessaging::{
    GetClassNameW, GetForegroundWindow, GetWindowRect, GetWindowThreadProcessId, IsIconic, IsWindowVisible, IsZoomed,
    PostMessageW, DEVICE_NOTIFY_WINDOW_HANDLE, EVENT_OBJECT_LOCATIONCHANGE, EVENT_SYSTEM_FOREGROUND,
    EVENT_SYSTEM_MINIMIZEEND, WINEVENT_OUTOFCONTEXT, WM_APP,
};

/// Kontrol penceresine: duraklatma durumunu yeniden değerlendir.
pub const WM_REEVAL: u32 = WM_APP + 1;

static CTL: AtomicIsize = AtomicIsize::new(0);
static HOOK: AtomicIsize = AtomicIsize::new(0);
/// Duraklatma sırasında öndeki sürecin konum olayları (kanca, süreç kimliği).
static LOC_HOOK: AtomicIsize = AtomicIsize::new(0);
static LOC_PID: AtomicU32 = AtomicU32::new(0);
pub static SESSION_LOCKED: AtomicBool = AtomicBool::new(false);
pub static DISPLAY_OFF: AtomicBool = AtomicBool::new(false);

/// `a`, `b`'yi 1 px toleransla tamamen örter mi?
pub fn covers(a: Rect, b: Rect) -> bool {
    a.0 <= b.0 + 1 && a.1 <= b.1 + 1 && a.0 + a.2 >= b.0 + b.2 - 1 && a.1 + a.3 >= b.1 + b.3 - 1
}

fn center_in(a: Rect, b: Rect) -> bool {
    let (cx, cy) = (a.0 + a.2 / 2, a.1 + a.3 / 2);
    cx >= b.0 && cx < b.0 + b.2 && cy >= b.1 && cy < b.1 + b.3
}

fn is_ours_or_shell(class: &str) -> bool {
    matches!(
        class,
        "Progman" | "WorkerW" | "Shell_TrayWnd" | "Shell_SecondaryTrayWnd" | "AsciiBgWallpaper" | "AsciiBgControl"
    )
}

/// Monitör başına: öndeki pencere tam ekran/maksimize mi? (`rects` ile aynı sırada)
pub fn fullscreen_flags(rects: &[Rect]) -> Vec<bool> {
    let mut flags = vec![false; rects.len()];
    // SAFETY: yalnız okuma sorguları; tutamaç geçerlilik kontrolü yapılır.
    unsafe {
        let fg = GetForegroundWindow();
        if fg.0.is_null() || !IsWindowVisible(fg).as_bool() || IsIconic(fg).as_bool() {
            return flags;
        }
        let mut buf = [0u16; 64];
        let n = GetClassNameW(fg, &mut buf) as usize;
        if is_ours_or_shell(&String::from_utf16_lossy(&buf[..n])) {
            return flags;
        }
        let mut r = RECT::default();
        if GetWindowRect(fg, &mut r).is_err() {
            return flags;
        }
        let wr: Rect = (r.left, r.top, r.right - r.left, r.bottom - r.top);
        let zoomed = IsZoomed(fg).as_bool();
        for (i, m) in rects.iter().enumerate() {
            flags[i] = center_in(wr, *m) && (covers(wr, *m) || zoomed);
        }
    }
    flags
}

/// Pil tasarrufu açık mı?
pub fn battery_saver() -> bool {
    let mut s = SYSTEM_POWER_STATUS::default();
    // SAFETY: s yerel.
    unsafe { GetSystemPowerStatus(&mut s).is_ok() && s.SystemStatusFlag == 1 }
}

unsafe extern "system" fn hook_proc(_h: HWINEVENTHOOK, _e: u32, _hw: HWND, _o: i32, _c: i32, _t: u32, _ms: u32) {
    let ctl = CTL.load(Ordering::Relaxed);
    if ctl != 0 {
        let _ = PostMessageW(Some(HWND(ctl as *mut _)), WM_REEVAL, WPARAM(0), LPARAM(0));
    }
}

unsafe extern "system" fn loc_proc(h: HWINEVENTHOOK, e: u32, hw: HWND, obj: i32, c: i32, t: u32, ms: u32) {
    // Yalnız öndeki pencerenin kendisi (OBJID_WINDOW = 0); imleç ve alt öğeler elenir.
    if obj == 0 && hw == GetForegroundWindow() {
        hook_proc(h, e, hw, obj, c, t, ms);
    }
}

/// Her şey duraklıyken öndeki pencerenin küçülmesini izler: "geri yükle" düğmesi ön plan olayı
/// üretmez, izlenmezse duvar kağıdı donuk kalır. Çizim sürerken kapalıdır (gerek yok).
pub fn watch_foreground(on: bool) {
    // SAFETY: kanca bu iş parçacığında kurulur ve kaldırılır.
    unsafe {
        let mut pid = 0u32;
        if on {
            GetWindowThreadProcessId(GetForegroundWindow(), Some(&mut pid));
        }
        if LOC_PID.swap(pid, Ordering::Relaxed) == pid {
            return;
        }
        let old = LOC_HOOK.swap(0, Ordering::Relaxed);
        if old != 0 {
            let _ = UnhookWinEvent(HWINEVENTHOOK(old as *mut _));
        }
        if pid != 0 {
            let h = SetWinEventHook(EVENT_OBJECT_LOCATIONCHANGE, EVENT_OBJECT_LOCATIONCHANGE, None, Some(loc_proc), pid, 0, WINEVENT_OUTOFCONTEXT);
            LOC_HOOK.store(h.0 as isize, Ordering::Relaxed);
        }
    }
}

/// Olay kaynaklarını kontrol penceresine bağlar.
pub fn register(ctl: HWND) {
    CTL.store(ctl.0 as isize, Ordering::Relaxed);
    // SAFETY: ctl geçerli üst düzey pencere; kanca süreç ömrü boyunca (unregister ile kaldırılır).
    unsafe {
        let _ = WTSRegisterSessionNotification(ctl, NOTIFY_FOR_THIS_SESSION);
        let _ = RegisterPowerSettingNotification(
            HANDLE(ctl.0),
            &windows::core::GUID::from_u128(0x6fe69556_704a_47a0_8f24_c28d936fda47), // GUID_CONSOLE_DISPLAY_STATE
            DEVICE_NOTIFY_WINDOW_HANDLE,
        );
        let h = SetWinEventHook(EVENT_SYSTEM_FOREGROUND, EVENT_SYSTEM_MINIMIZEEND, None, Some(hook_proc), 0, 0, WINEVENT_OUTOFCONTEXT);
        HOOK.store(h.0 as isize, Ordering::Relaxed);
    }
}

pub fn unregister() {
    watch_foreground(false);
    let h = HOOK.swap(0, Ordering::Relaxed);
    if h != 0 {
        // SAFETY: kanca register'da yaratıldı.
        let _: BOOL = unsafe { UnhookWinEvent(HWINEVENTHOOK(h as *mut _)) };
    }
    CTL.store(0, Ordering::Relaxed);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn covers_with_tolerance() {
        let m = (0, 0, 1920, 1080);
        assert!(covers((0, 0, 1920, 1080), m));
        assert!(covers((-8, -8, 1936, 1096), m)); // maksimize pencere taşması
        assert!(!covers((100, 100, 800, 600), m));
    }

    #[test]
    fn center_picks_monitor() {
        let w: Rect = (1930, 10, 1900, 1060);
        assert!(!center_in(w, (0, 0, 1920, 1080)) || center_in(w, (1920, 0, 1920, 1080)));
        assert!(center_in(w, (1920, 0, 1920, 1080)));
    }
}
