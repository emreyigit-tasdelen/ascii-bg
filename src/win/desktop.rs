//! Progman/WorkerW hiyerarşi tespiti ve pencere gömme (eski + 24H2+).
//! Kip, sürüm numarasına değil çalışma anındaki pencere hiyerarşisine göre seçilir.

use crate::win::monitors::MonitorInfo;
use windows::core::BOOL;
use windows::core::{w, PCWSTR};
use windows::Win32::Foundation::{HWND, LPARAM, POINT, WPARAM};
use windows::Win32::Graphics::Gdi::{CreateSolidBrush, ScreenToClient};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, EnumWindows, FindWindowExW,
    FindWindowW, GetClassNameW, GetMessageW, GetParent, KillTimer, PostQuitMessage, RegisterClassW,
    SendMessageTimeoutW, SetParent, SetTimer, SetWindowPos, TranslateMessage, MSG, SMTO_NORMAL,
    SWP_NOACTIVATE, SWP_SHOWWINDOW, WM_DESTROY, WM_TIMER, WNDCLASSW, WS_CHILD, WS_EX_NOACTIVATE,
    WS_EX_TOOLWINDOW, WS_EX_TRANSPARENT, WS_VISIBLE, HWND_BOTTOM,
};

/// Progman'a "WorkerW üret" mesajı.
const SPAWN_WORKERW: u32 = 0x052C;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    /// SHELLDLL_DefView bir top-level WorkerW altında; hedef onun arkasındaki kardeş WorkerW.
    Legacy,
    /// SHELLDLL_DefView Progman altında kalır (24H2+); hedef Progman'ın WorkerW çocuğu/Progman.
    Modern,
}

#[derive(Debug, Clone, Copy)]
pub struct Target {
    pub mode: Mode,
    /// Pencerenin ebeveyni olacak pencere.
    pub parent: HWND,
    /// Z-sırasında bunun hemen ÜSTÜNE konulur (None: ebeveynin en altı).
    pub insert_after: Option<HWND>,
}

/// Saf karar: sorgu sonuçlarından kip seçimi (birim test edilebilir).
pub fn choose_mode(defview_under_progman: bool, defview_under_toplevel_workerw: bool) -> Option<Mode> {
    if defview_under_toplevel_workerw {
        Some(Mode::Legacy)
    } else if defview_under_progman {
        Some(Mode::Modern)
    } else {
        None
    }
}

fn class_name(h: HWND) -> String {
    let mut buf = [0u16; 128];
    // SAFETY: buf yerel ve yeterli boyutta.
    let n = unsafe { GetClassNameW(h, &mut buf) } as usize;
    String::from_utf16_lossy(&buf[..n])
}

fn find_child(parent: HWND, class: PCWSTR, after: Option<HWND>) -> Option<HWND> {
    // SAFETY: tüm tutamaçlar geçerli ya da None.
    unsafe { FindWindowExW(Some(parent), after, class, PCWSTR::null()) }.ok()
}

/// Progman'a mesaj gönder, hiyerarşiyi tara. Bulamazsa None.
pub fn find_target() -> Option<Target> {
    // SAFETY: sabit sınıf adı; dönüş Result.
    let progman = unsafe { FindWindowW(w!("Progman"), PCWSTR::null()) }.ok()?;
    let mut _res = 0usize;
    // SAFETY: progman geçerli; sonuç yerel değişkene yazılır.
    unsafe {
        let _ = SendMessageTimeoutW(
            progman,
            SPAWN_WORKERW,
            WPARAM(0xD),
            LPARAM(1),
            SMTO_NORMAL,
            1000,
            Some(&mut _res),
        );
    }

    let defview_in_progman = find_child(progman, w!("SHELLDLL_DefView"), None);

    // Top-level pencerelerde DefView içeren WorkerW ara.
    struct Scan {
        workerw_with_defview: Option<HWND>,
    }
    let mut scan = Scan { workerw_with_defview: None };
    unsafe extern "system" fn cb(h: HWND, lp: LPARAM) -> BOOL {
        let scan = &mut *(lp.0 as *mut Scan);
        if class_name(h) == "WorkerW" && find_child(h, w!("SHELLDLL_DefView"), None).is_some() {
            scan.workerw_with_defview = Some(h);
            return BOOL(0);
        }
        BOOL(1)
    }
    // SAFETY: cb yalnız bu çağrı süresince yaşayan `scan`'e yazar.
    unsafe {
        let _ = EnumWindows(Some(cb), LPARAM(&mut scan as *mut Scan as isize));
    }

    match choose_mode(defview_in_progman.is_some(), scan.workerw_with_defview.is_some())? {
        Mode::Legacy => {
            // DefView'in bulunduğu WorkerW'nin ARKASINDAKİ kardeş WorkerW (top-level).
            // SAFETY: sınıf adı sabit, `after` geçerli tutamaç.
            let sibling = unsafe {
                FindWindowExW(None, scan.workerw_with_defview, w!("WorkerW"), PCWSTR::null())
            }
            .ok()?;
            Some(Target { mode: Mode::Legacy, parent: sibling, insert_after: None })
        }
        Mode::Modern => {
            // WorkerW, Progman'ın çocuğu; pencere onun hemen üstüne (DefView'in altına).
            let worker = find_child(progman, w!("WorkerW"), None);
            Some(Target { mode: Mode::Modern, parent: progman, insert_after: worker })
        }
    }
}

/// Hata ayıklama: Progman çocuk hiyerarşisini ve top-level WorkerW'leri yazdırır.
pub fn dump() {
    // SAFETY: yukarıdakilerle aynı.
    let progman = unsafe { FindWindowW(w!("Progman"), PCWSTR::null()) };
    println!("progman: {:?}", progman);
    if let Ok(p) = progman {
        let mut after = None;
        while let Some(c) = find_child(p, PCWSTR::null(), after) {
            println!("  child of Progman: {} {:?}", class_name(c), c);
            after = Some(c);
        }
    }
    unsafe extern "system" fn cb(h: HWND, _lp: LPARAM) -> BOOL {
        if class_name(h) == "WorkerW" {
            let dv = find_child(h, w!("SHELLDLL_DefView"), None).is_some();
            println!("top-level WorkerW {:?} has_DefView={}", h, dv);
        }
        BOOL(1)
    }
    unsafe {
        let _ = EnumWindows(Some(cb), LPARAM(0));
    }
    println!("target: {:?}", find_target());
}

unsafe extern "system" fn wndproc(h: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> windows::Win32::Foundation::LRESULT {
    match msg {
        WM_TIMER => {
            let _ = KillTimer(Some(h), 1);
            let _ = DestroyWindow(h);
            windows::Win32::Foundation::LRESULT(0)
        }
        WM_DESTROY => {
            PostQuitMessage(0);
            windows::Win32::Foundation::LRESULT(0)
        }
        _ => DefWindowProcW(h, msg, wp, lp),
    }
}

/// Düz renkli (0x00BBGGRR) tek pencereyi `m` monitörünün üstüne gömer, `secs` sn sonra kapanır.
/// T0.2 spike: temiz çıkış/duvar kağıdı geri yükleme T0.4'te.
pub fn embed_solid_test(target: &Target, m: &MonitorInfo, color: u32, secs: u32) -> Result<(), String> {
    // SAFETY: tüm tutamaçlar bu fonksiyonda yaratılır/yok edilir; mesaj döngüsü yerel.
    unsafe {
        let hinst = GetModuleHandleW(None).map_err(|e| e.to_string())?;
        let class = w!("AsciiBgSpike");
        let wc = WNDCLASSW {
            lpfnWndProc: Some(wndproc),
            hInstance: hinst.into(),
            lpszClassName: class,
            hbrBackground: CreateSolidBrush(windows::Win32::Foundation::COLORREF(color)),
            ..Default::default()
        };
        RegisterClassW(&wc);
        // Progman istemci koordinatına çevir (sanal masaüstü orijini ≠ 0 olabilir).
        let mut pt = POINT { x: m.x, y: m.y };
        let _ = ScreenToClient(target.parent, &mut pt);
        let hwnd = CreateWindowExW(
            WS_EX_TRANSPARENT | WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW,
            class,
            w!("ascii-bg"),
            WS_CHILD | WS_VISIBLE,
            pt.x,
            pt.y,
            m.w,
            m.h,
            Some(target.parent),
            None,
            Some(hinst.into()),
            None,
        )
        .map_err(|e| e.to_string())?;
        let _ = SetParent(hwnd, Some(target.parent));
        let after = target.insert_after.unwrap_or(HWND_BOTTOM);
        SetWindowPos(hwnd, Some(after), pt.x, pt.y, m.w, m.h, SWP_NOACTIVATE | SWP_SHOWWINDOW)
            .map_err(|e| e.to_string())?;
        println!("embedded mode={:?} hwnd={:?} parent={:?}", target.mode, hwnd, GetParent(hwnd));
        SetTimer(Some(hwnd), 1, secs * 1000, None);
        let mut msg = MSG::default();
        while GetMessageW(&mut msg, None, 0, 0).as_bool() {
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mode_selection() {
        assert_eq!(choose_mode(false, true), Some(Mode::Legacy));
        assert_eq!(choose_mode(true, false), Some(Mode::Modern));
        assert_eq!(choose_mode(false, false), None);
        // Her ikisi de varsa gerçek DefView'in yeri belirleyici: top-level WorkerW önceliklidir.
        assert_eq!(choose_mode(true, true), Some(Mode::Legacy));
    }
}
