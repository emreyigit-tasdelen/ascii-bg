//! Süreç durumu, kontrol penceresi (olaylar) ve mesaj döngüsü; temiz çıkış.

use crate::config::Config;
use crate::render::Renderer;
use crate::sim::{Scene, Stepper};
use crate::bench::Bench;
use crate::quality::Quality;
use crate::win::frame::{reeval, render_frame};
use crate::win::layout::Rect;
use crate::win::{placement, power, tray};
use std::sync::atomic::{AtomicU32, Ordering};
use crate::world::World;
use std::time::Instant;
use crate::win::monitors::MonitorInfo;
use std::sync::Mutex;
use windows::core::w;
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, RECT, WPARAM};
use windows::Win32::Graphics::Gdi::{FillRect, GetStockObject, BLACK_BRUSH, HBRUSH, HDC};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Power::POWERBROADCAST_SETTING;
use windows::Win32::UI::WindowsAndMessaging::*;


#[derive(Clone, Copy)]
pub(super) struct Win {
    /// Mantıksal dünya dikdörtgeni (sahte modda ölçeklenmemiş).
    pub(super) rect: Rect,
    pub(super) hwnd: isize,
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
    pub(super) watch: crate::win::frame::Watch,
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
    watch: crate::win::frame::Watch::new(),
});

pub(super) const RENDER_TIMER: usize = 2;
const QUIT_TIMER: usize = 1;
/// Explorer (yeniden) başlayınca yayınlanan "TaskbarCreated" iletisinin kimliği.
static TASKBAR_CREATED: AtomicU32 = AtomicU32::new(0);
const WTS_SESSION_LOCK: u32 = 7;
const WTS_SESSION_UNLOCK: u32 = 8;

unsafe extern "system" fn wallpaper_proc(h: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    if msg == WM_ERASEBKGND {
        let mut r = RECT::default();
        let _ = GetClientRect(h, &mut r);
        FillRect(HDC(wp.0 as *mut _), &r, HBRUSH(GetStockObject(BLACK_BRUSH).0));
        return LRESULT(1);
    }
    DefWindowProcW(h, msg, wp, lp)
}

unsafe extern "system" fn control_proc(h: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match msg {
        WM_DISPLAYCHANGE => {
            // Doğrudan uygulanmaz: bu ileti rebuild sürerken iç içe de gelebilir ve kabuk henüz oturmamıştır.
            placement::schedule(h);
            LRESULT(0)
        }
        WM_SETTINGCHANGE => {
            // Duvar kağıdı ya da çalışma alanı değişti: kabuk katmanları yeniden dizilmiş olabilir.
            if wp.0 as u32 == SPI_SETDESKWALLPAPER.0 || wp.0 as u32 == SPI_SETWORKAREA.0 {
                placement::schedule(h);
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
                WTS_SESSION_UNLOCK => {
                    power::SESSION_LOCKED.store(false, Ordering::Relaxed);
                    placement::schedule(h);
                }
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
            } else if wp.0 as u32 == PBT_APMRESUMEAUTOMATIC {
                placement::schedule(h); // uykudan dönüş: monitörler yeniden sayılmış olabilir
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
            match wp.0 {
                RENDER_TIMER => render_frame(),
                placement::SETTLE_TIMER => placement::on_settle(h),
                QUIT_TIMER => PostQuitMessage(0),
                _ => {}
            }
            LRESULT(0)
        }
        _ if msg != 0 && msg == TASKBAR_CREATED.load(Ordering::Relaxed) => {
            tray::add(h); // yeni görev çubuğunda simge yok
            placement::schedule(h);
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
        TASKBAR_CREATED.store(RegisterWindowMessageW(w!("TaskbarCreated")), Ordering::Relaxed);
        if let Ok(mut st) = STATE.lock() {
            st.ctl = ctl.0 as isize;
        }
        // Oturum açılışında masaüstü henüz hazır olmayabilir: hata çıkış değil, yeniden deneme sebebidir.
        placement::on_settle(ctl);
        power::register(ctl);
        tray::add(ctl);
        reeval();
        if let Some(s) = secs {
            SetTimer(Some(ctl), QUIT_TIMER, s * 1000, None);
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
