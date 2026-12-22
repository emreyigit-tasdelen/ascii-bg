//! Progman/WorkerW hiyerarşi tespiti ve pencere gömme (eski + 24H2+).
//! Kip, sürüm numarasına değil çalışma anındaki pencere hiyerarşisine göre seçilir.

use windows::core::BOOL;
use windows::core::{w, PCWSTR};
use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
use windows::Win32::UI::WindowsAndMessaging::{
    EnumWindows, FindWindowExW, FindWindowW, GetClassNameW, SendMessageTimeoutW, SMTO_NORMAL,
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
    /// Z-sırasında bunun hemen ALTINA konulur (None: ebeveynin en altı).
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

pub(super) fn class_name(h: HWND) -> String {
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
            // SetWindowPos "insert after" = verilen pencerenin hemen ALTINA koyar. Z-sırası (üstten):
            // DefView (ikonlar) > bizim pencere > WorkerW (duvar kağıdı). Bu yüzden DefView'den sonra.
            let defview = find_child(progman, w!("SHELLDLL_DefView"), None);
            Some(Target { mode: Mode::Modern, parent: progman, insert_after: defview })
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
