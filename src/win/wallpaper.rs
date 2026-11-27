//! Monitör başına gömülü pencereler: oluşturma, uzlaştırma (WM_DISPLAYCHANGE), temiz çıkış.
//! T0.3–T0.5 spike: pencereler düz renk; gerçek çizim F1'de.

use crate::win::desktop::{self, Target};
use crate::win::monitors::{self, MonitorInfo};
use std::sync::Mutex;
use windows::core::w;
use windows::Win32::Foundation::{COLORREF, HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
use windows::Win32::Graphics::Gdi::{CreateSolidBrush, DeleteObject, FillRect, ScreenToClient, HDC};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::WindowsAndMessaging::*;

pub type Rect = (i32, i32, i32, i32);

/// 0x00BBGGRR: monitör sırasına göre ayırt edilebilir renkler.
const COLORS: [u32; 4] = [0x0000_00FF, 0x0000_FF00, 0x00FF_0000, 0x0000_FFFF];

struct State {
    wins: Vec<(Rect, isize)>,
}
static STATE: Mutex<State> = Mutex::new(State { wins: Vec::new() });

#[derive(Debug, PartialEq)]
pub struct Plan {
    /// Korunan: (eski indeks, yeni indeks).
    pub keep: Vec<(usize, usize)>,
    pub create: Vec<usize>,
    pub destroy: Vec<usize>,
}

/// Saf uzlaştırma: aynı dikdörtgen korunur, yeni olan oluşturulur, giden yok edilir.
pub fn reconcile(old: &[Rect], new: &[Rect]) -> Plan {
    let mut keep = Vec::new();
    let mut used = vec![false; old.len()];
    let mut create = Vec::new();
    for (ni, r) in new.iter().enumerate() {
        match old.iter().enumerate().find(|(oi, o)| !used[*oi] && *o == r) {
            Some((oi, _)) => {
                used[oi] = true;
                keep.push((oi, ni));
            }
            None => create.push(ni),
        }
    }
    let destroy = (0..old.len()).filter(|i| !used[*i]).collect();
    Plan { keep, create, destroy }
}

fn rect_of(m: &MonitorInfo) -> Rect {
    (m.x, m.y, m.w, m.h)
}

unsafe extern "system" fn wallpaper_proc(h: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    if msg == WM_ERASEBKGND {
        let color = GetWindowLongPtrW(h, GWLP_USERDATA) as u32;
        let mut r = RECT::default();
        let _ = GetClientRect(h, &mut r);
        let brush = CreateSolidBrush(COLORREF(color));
        FillRect(HDC(wp.0 as *mut _), &r, brush);
        let _ = DeleteObject(brush.into());
        return LRESULT(1);
    }
    DefWindowProcW(h, msg, wp, lp)
}

unsafe extern "system" fn control_proc(h: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match msg {
        WM_DISPLAYCHANGE => {
            if let Err(e) = rebuild() {
                eprintln!("rebuild: {e}");
            }
            LRESULT(0)
        }
        WM_TIMER => {
            PostQuitMessage(0);
            LRESULT(0)
        }
        _ => DefWindowProcW(h, msg, wp, lp),
    }
}

unsafe fn create_window(target: &Target, m: &MonitorInfo, color: u32) -> Result<HWND, String> {
    let hinst = GetModuleHandleW(None).map_err(|e| e.to_string())?;
    // Progman istemci koordinatına çevir (sanal masaüstü orijini ≠ 0 olabilir).
    let mut pt = POINT { x: m.x, y: m.y };
    let _ = ScreenToClient(target.parent, &mut pt);
    let hwnd = CreateWindowExW(
        WS_EX_TRANSPARENT | WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW,
        w!("AsciiBgWallpaper"),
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
    SetWindowLongPtrW(hwnd, GWLP_USERDATA, color as isize);
    let after = target.insert_after.unwrap_or(HWND_BOTTOM);
    SetWindowPos(hwnd, Some(after), pt.x, pt.y, m.w, m.h, SWP_NOACTIVATE | SWP_SHOWWINDOW)
        .map_err(|e| e.to_string())?;
    Ok(hwnd)
}

/// Monitör listesini yeniden okuyup pencere setini günceller. Sim durumuna dokunmaz.
pub fn rebuild() -> Result<(), String> {
    let mons = monitors::enumerate();
    let target = desktop::find_target().ok_or("masaustu hiyerarsisi bulunamadi")?;
    let new: Vec<Rect> = mons.iter().map(rect_of).collect();
    let mut st = STATE.lock().map_err(|e| e.to_string())?;
    let old: Vec<Rect> = st.wins.iter().map(|(r, _)| *r).collect();
    let plan = reconcile(&old, &new);
    let mut next: Vec<Option<(Rect, isize)>> = vec![None; new.len()];
    // SAFETY: tutamaçlar bu modülde yaratılır; yok edilenler listeden çıkar.
    unsafe {
        for &(oi, ni) in &plan.keep {
            next[ni] = Some(st.wins[oi]);
        }
        for &oi in &plan.destroy {
            let _ = DestroyWindow(HWND(st.wins[oi].1 as *mut _));
        }
        for &ni in &plan.create {
            let h = create_window(&target, &mons[ni], COLORS[ni % COLORS.len()])?;
            next[ni] = Some((new[ni], h.0 as isize));
        }
    }
    st.wins = next.into_iter().flatten().collect();
    println!("pencereler: {} (monitor {}, kip {:?})", st.wins.len(), new.len(), target.mode);
    Ok(())
}

fn destroy_all() {
    if let Ok(mut st) = STATE.lock() {
        for (_, h) in st.wins.drain(..) {
            // SAFETY: tutamaç bu modülde yaratıldı.
            unsafe {
                let _ = DestroyWindow(HWND(h as *mut _));
            }
        }
    }
}

/// Orijinal duvar kağıdını yeniden çizdirir (Progman'ın çocuğu kalktıktan sonra).
fn restore_wallpaper() {
    // SAFETY: pvParam=NULL, uiParam=0: mevcut duvar kağıdını yeniden yükle.
    unsafe {
        let _ = SystemParametersInfoW(SPI_SETDESKWALLPAPER, 0, None, SPIF_SENDCHANGE);
    }
}

/// Pencereleri kurar, mesaj döngüsünü çalıştırır, çıkışta temizler. `secs`: otomatik çıkış (test).
pub fn run(secs: Option<u32>) -> Result<(), String> {
    // SAFETY: yerel pencere sınıfları ve mesaj döngüsü.
    unsafe {
        let hinst = GetModuleHandleW(None).map_err(|e| e.to_string())?;
        let wc = WNDCLASSW {
            lpfnWndProc: Some(wallpaper_proc),
            hInstance: hinst.into(),
            lpszClassName: w!("AsciiBgWallpaper"),
            ..Default::default()
        };
        RegisterClassW(&wc);
        let cc = WNDCLASSW {
            lpfnWndProc: Some(control_proc),
            hInstance: hinst.into(),
            lpszClassName: w!("AsciiBgControl"),
            ..Default::default()
        };
        RegisterClassW(&cc);
        // Gizli üst düzey pencere: WM_DISPLAYCHANGE yayını yalnız üst düzey pencerelere gelir.
        let ctl = CreateWindowExW(
            WS_EX_TOOLWINDOW,
            w!("AsciiBgControl"),
            w!("ascii-bg-control"),
            WS_POPUP,
            0,
            0,
            0,
            0,
            None,
            None,
            Some(hinst.into()),
            None,
        )
        .map_err(|e| e.to_string())?;
        rebuild()?;
        if let Some(s) = secs {
            SetTimer(Some(ctl), 1, s * 1000, None);
        }
        let mut msg = MSG::default();
        while GetMessageW(&mut msg, None, 0, 0).as_bool() {
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
        let _ = DestroyWindow(ctl);
    }
    destroy_all();
    restore_wallpaper();
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reconcile_keep_create_destroy() {
        let a = (0, 0, 1920, 1080);
        let b = (1920, 0, 1920, 1080);
        let c = (3840, 0, 1280, 1024);
        assert_eq!(
            reconcile(&[a, b], &[a, b]),
            Plan { keep: vec![(0, 0), (1, 1)], create: vec![], destroy: vec![] }
        );
        assert_eq!(reconcile(&[a, b], &[a]), Plan { keep: vec![(0, 0)], create: vec![], destroy: vec![1] });
        assert_eq!(reconcile(&[a], &[a, c]), Plan { keep: vec![(0, 0)], create: vec![1], destroy: vec![] });
        assert_eq!(reconcile(&[b], &[a]), Plan { keep: vec![], create: vec![0], destroy: vec![0] });
    }
}
