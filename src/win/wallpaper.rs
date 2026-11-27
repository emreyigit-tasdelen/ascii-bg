//! Monitör başına gömülü pencereler: oluşturma, uzlaştırma (WM_DISPLAYCHANGE), temiz çıkış.
//! T0.3–T0.5 spike: pencereler düz renk; gerçek çizim F1'de.

use crate::config::Config;
use crate::render::Renderer;
use crate::sim::{Scene, Stepper};
use crate::bench::Bench;
use crate::quality::Quality;
use crate::win::frame::{reeval, render_frame};
use crate::win::layout::{reconcile, Rect};
use crate::win::{power, tray};
use std::sync::atomic::Ordering;
use crate::world::World;
use std::time::Instant;
use crate::win::desktop::{self, Target};
use crate::win::monitors::{self, MonitorInfo};
use std::sync::Mutex;
use windows::core::w;
use windows::Win32::Foundation::{COLORREF, HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
use windows::Win32::Graphics::Gdi::{CreateSolidBrush, DeleteObject, FillRect, ScreenToClient, HDC};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Power::POWERBROADCAST_SETTING;
use windows::Win32::UI::WindowsAndMessaging::*;


/// 0x00BBGGRR: monitör sırasına göre ayırt edilebilir renkler.
const COLORS: [u32; 4] = [0x0000_00FF, 0x0000_FF00, 0x00FF_0000, 0x0000_FFFF];

#[derive(Clone, Copy)]
pub(super) struct Win {
    /// Mantıksal dünya dikdörtgeni (sahte modda ölçeklenmemiş).
    pub(super) rect: Rect,
    pub(super) hwnd: isize,
    pub(super) scale: f32,
    /// Gerçek piksel boyutu (sahte modda ölçeklenmiş pencere).
    pub(super) px: (u32, u32),
}

pub(super) struct Sim {
    pub(super) stepper: Stepper,
    pub(super) scene: Box<dyn Scene + Send>,
    pub(super) last: Instant,
    /// Sahnenin kurulduğu config adı (değişince yeniden kurulur).
    pub(super) name: String,
}

pub(super) struct State {
    pub(super) wins: Vec<Win>,
    pub(super) descs: Vec<crate::render::WinDesc>,
    pub(super) renderer: Option<Renderer>,
    pub(super) cfg: Config,
    pub(super) seed: u64,
    pub(super) world: World,
    pub(super) sim: Option<Sim>,
    pub(super) fake: Option<Vec<MonitorInfo>>,
    pub(super) ctl: isize,
    pub(super) timer_on: bool,
    pub(super) interval_ms: u32,
    pub(super) quality: Quality,
    pub(super) bench: Option<(Bench, f64)>,
}
pub(super) static STATE: Mutex<State> = Mutex::new(State {
    wins: Vec::new(),
    descs: Vec::new(),
    renderer: None,
    cfg: Config::DEFAULT,
    seed: 0,
    world: World { rects: Vec::new() },
    sim: None,
    fake: None,
    ctl: 0,
    timer_on: false,
    interval_ms: 0,
    quality: Quality::new(),
    bench: None,
});

pub(super) const RENDER_TIMER: usize = 2;
const WTS_SESSION_LOCK: u32 = 7;
const WTS_SESSION_UNLOCK: u32 = 8;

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
        power::WM_REEVAL => {
            reeval();
            LRESULT(0)
        }
        WM_WTSSESSION_CHANGE => {
            match wp.0 as u32 {
                WTS_SESSION_LOCK => power::SESSION_LOCKED.store(true, Ordering::Relaxed),
                WTS_SESSION_UNLOCK => power::SESSION_LOCKED.store(false, Ordering::Relaxed),
                _ => {}
            }
            reeval();
            LRESULT(0)
        }
        WM_POWERBROADCAST => {
            if wp.0 as u32 == PBT_POWERSETTINGCHANGE && lp.0 != 0 {
                let ps = &*(lp.0 as *const POWERBROADCAST_SETTING);
                power::DISPLAY_OFF.store(ps.Data[0] == 0, Ordering::Relaxed);
                reeval();
            }
            LRESULT(1)
        }
        tray::WM_TRAY => {
            if (lp.0 as u32 & 0xFFFF) == WM_RBUTTONUP {
                on_tray(h);
            }
            LRESULT(0)
        }
        WM_TIMER => {
            if wp.0 == RENDER_TIMER {
                render_frame();
            } else {
                PostQuitMessage(0);
            }
            LRESULT(0)
        }
        _ => DefWindowProcW(h, msg, wp, lp),
    }
}

/// Simge menüsü: seçimi uygula, config'i yaz.
fn on_tray(ctl: HWND) {
    let Ok(mut cfg) = STATE.lock().map(|s| s.cfg.clone()) else { return };
    match tray::show_menu(ctl, &mut cfg) {
        tray::Action::None => {}
        tray::Action::Quit => unsafe { PostQuitMessage(0) },
        tray::Action::Changed => {
            if let Some(p) = crate::config::config_path() {
                let _ = crate::config::save(&p, &cfg);
            }
            if let Ok(mut st) = STATE.lock() {
                st.cfg = cfg; // sahne nesnesi değişimi F2+ sahneleriyle bağlanır
            }
        }
    }
}

/// Sahte modda gerçek ekrana sığacak ölçek ve ofset: (f, ox, oy, bx, by).
fn fake_layout(fake: &[MonitorInfo]) -> (f32, i32, i32, i32, i32) {
    let real = monitors::enumerate();
    let pm = real.iter().find(|m| m.primary).cloned().unwrap_or(MonitorInfo {
        x: 0, y: 0, w: 1920, h: 1080, dpi: 96, scale: 1.0, primary: true,
    });
    let w = World::from_monitors(fake);
    let (bx, by, bw, bh) = w.bounds().unwrap_or((0, 0, 1920, 1080));
    let f = (0.9 * pm.w as f32 / bw as f32).min(0.9 * pm.h as f32 / bh as f32).min(1.0);
    (f, pm.x + 30, pm.y + 30, bx, by)
}

unsafe fn create_window(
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

/// Monitör listesini yeniden okuyup pencere setini günceller. Sim durumuna dokunmaz.
pub fn rebuild() -> Result<(), String> {
    let mut st = STATE.lock().map_err(|e| e.to_string())?;
    let mons = match &st.fake {
        Some(f) => f.clone(),
        None => monitors::enumerate(),
    };
    let fake_layout_v = st.fake.as_ref().map(|f| fake_layout(f));
    let target = if st.fake.is_some() {
        None
    } else {
        Some(desktop::find_target().ok_or("masaustu hiyerarsisi bulunamadi")?)
    };
    let new: Vec<Rect> = mons.iter().map(rect_of).collect();
    let old: Vec<Rect> = st.wins.iter().map(|w| w.rect).collect();
    let plan = reconcile(&old, &new);
    let mut next: Vec<Option<Win>> = vec![None; new.len()];
    // SAFETY: tutamaçlar bu modülde yaratılır; yok edilenler listeden çıkar.
    unsafe {
        for &(oi, ni) in &plan.keep {
            next[ni] = Some(st.wins[oi]);
        }
        for &oi in &plan.destroy {
            let _ = DestroyWindow(HWND(st.wins[oi].hwnd as *mut _));
        }
        for &ni in &plan.create {
            let (h, px) = create_window(target.as_ref(), &mons[ni], COLORS[ni % COLORS.len()], fake_layout_v)?;
            next[ni] = Some(Win { rect: new[ni], hwnd: h.0 as isize, scale: mons[ni].scale, px });
        }
    }
    st.wins = next.into_iter().flatten().collect();
    st.world = World::from_monitors(&mons);
    println!("pencereler: {} (monitor {}, kip {:?})", st.wins.len(), new.len(), target.map(|t| t.mode));
    Ok(())
}

fn destroy_all() {
    if let Ok(mut st) = STATE.lock() {
        st.renderer = None; // yüzeyler pencerelerden önce düşer
        for w in st.wins.drain(..) {
            // SAFETY: tutamaç bu modülde yaratıldı.
            unsafe {
                let _ = DestroyWindow(HWND(w.hwnd as *mut _));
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
pub fn run(
    secs: Option<u32>,
    cfg: Config,
    seed: u64,
    fake: Option<Vec<MonitorInfo>>,
    bench: Option<usize>,
) -> Result<(), String> {
    let mut cfg = cfg;
    if bench.is_some() {
        cfg.fps_cap = 1000; // zamanlayıcı en sık: kare hızını Fifo/vsync belirler
    }
    if let Ok(mut st) = STATE.lock() {
        st.bench = bench.map(|n| (Bench::new(n), Bench::cpu_now()));
        st.sim = Some(Sim {
            stepper: Stepper::new(30),
            scene: crate::sim::make_scene(&cfg.scene, seed),
            last: Instant::now(),
            name: cfg.scene.clone(),
        });
        st.cfg = cfg.clone();
        st.seed = seed;
        st.fake = fake;
    }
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
        if let Ok(mut st) = STATE.lock() {
            st.ctl = ctl.0 as isize;
        }
        power::register(ctl);
        tray::add(ctl);
        reeval();
        if let Some(s) = secs {
            SetTimer(Some(ctl), 1, s * 1000, None);
        }
        let mut msg = MSG::default();
        while GetMessageW(&mut msg, None, 0, 0).as_bool() {
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
        power::unregister();
        tray::remove(ctl);
        let _ = DestroyWindow(ctl);
    }
    destroy_all();
    restore_wallpaper();
    Ok(())
}
