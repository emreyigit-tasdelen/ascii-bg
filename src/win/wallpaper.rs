//! Monitör başına gömülü pencereler: oluşturma, uzlaştırma (WM_DISPLAYCHANGE), temiz çıkış.
//! T0.3–T0.5 spike: pencereler düz renk; gerçek çizim F1'de.

use crate::config::Config;
use crate::render::{Renderer, WinDesc};
use crate::sim::{NullScene, Scene, Stepper};
use crate::bench::Bench;
use crate::quality::Quality;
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

pub type Rect = (i32, i32, i32, i32);

/// 0x00BBGGRR: monitör sırasına göre ayırt edilebilir renkler.
const COLORS: [u32; 4] = [0x0000_00FF, 0x0000_FF00, 0x00FF_0000, 0x0000_FFFF];

#[derive(Clone, Copy)]
struct Win {
    /// Mantıksal dünya dikdörtgeni (sahte modda ölçeklenmemiş).
    rect: Rect,
    hwnd: isize,
    scale: f32,
    /// Gerçek piksel boyutu (sahte modda ölçeklenmiş pencere).
    px: (u32, u32),
}

struct Sim {
    stepper: Stepper,
    scene: Box<dyn Scene + Send>,
    last: Instant,
}

struct State {
    wins: Vec<Win>,
    renderer: Option<Renderer>,
    cfg: Config,
    seed: u64,
    world: World,
    sim: Option<Sim>,
    fake: Option<Vec<MonitorInfo>>,
    ctl: isize,
    timer_on: bool,
    interval_ms: u32,
    quality: Quality,
    bench: Option<(Bench, f64)>,
}
static STATE: Mutex<State> = Mutex::new(State {
    wins: Vec::new(),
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

const RENDER_TIMER: usize = 2;
const WTS_SESSION_LOCK: u32 = 7;
const WTS_SESSION_UNLOCK: u32 = 8;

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

/// Pencere başına duraklatma bayrakları ve genel duraklatma (kilit/ekran kapalı).
fn pause_flags(st: &State) -> (Vec<bool>, bool) {
    let global = power::SESSION_LOCKED.load(Ordering::Relaxed) || power::DISPLAY_OFF.load(Ordering::Relaxed);
    let per = if st.fake.is_some() {
        vec![false; st.wins.len()]
    } else {
        let rects: Vec<Rect> = st.wins.iter().map(|w| w.rect).collect();
        power::fullscreen_flags(&rects)
    };
    (per, global)
}

fn frame_interval(cfg: &Config, tier: u8) -> u32 {
    let cap = if power::battery_saver() || tier >= 3 { (cfg.fps_cap / 2).max(5) } else { cfg.fps_cap };
    (1000 / cap.max(1)).max(1)
}

/// Olay sonrası: çizim zamanlayıcısını gerektiği gibi kur/durdur (duraklatılmışken olay bekler).
fn reeval() {
    let Ok(mut st) = STATE.lock() else { return };
    if st.ctl == 0 {
        return;
    }
    let ctl = HWND(st.ctl as *mut _);
    let (per, global) = pause_flags(&st);
    let run = !global && per.iter().any(|p| !p);
    let want_ms = frame_interval(&st.cfg, st.quality.tier);
    // SAFETY: ctl bu modülde yaratıldı.
    unsafe {
        if run && (!st.timer_on || st.interval_ms != want_ms) {
            SetTimer(Some(ctl), RENDER_TIMER, want_ms, None);
            st.timer_on = true;
            st.interval_ms = want_ms;
            if let Some(sim) = st.sim.as_mut() {
                sim.last = Instant::now(); // duraklamadan sonra adım patlaması olmasın
            }
        } else if !run && st.timer_on {
            let _ = KillTimer(Some(ctl), RENDER_TIMER);
            st.timer_on = false;
        }
    }
}

fn render_frame() {
    let Ok(mut st) = STATE.lock() else { return };
    if st.wins.is_empty() {
        return;
    }
    if st.renderer.is_none() {
        let first = HWND(st.wins[0].hwnd as *mut _);
        let cell = (st.cfg.cell_w, st.cfg.cell_h);
        match Renderer::new(&st.cfg.gpu, first, st.seed, cell, (st.cfg.blend, st.cfg.bloom)) {
            Ok(r) => st.renderer = Some(r),
            Err(e) => {
                eprintln!("renderer: {e}");
                // Kalıcı hata: tekrar denemeyi bırak, temiz çık.
                // SAFETY: yalnız çıkış isteği.
                unsafe { PostQuitMessage(1) };
                return;
            }
        }
    }
    let st = &mut *st;
    if let Some(sim) = st.sim.as_mut() {
        let now = Instant::now();
        let n = sim.stepper.advance((now - sim.last).as_secs_f32());
        sim.last = now;
        for _ in 0..n {
            sim.scene.step(sim.stepper.dt(), &st.world);
        }
    }
    let (per, global) = pause_flags(st);
    if global || per.iter().all(|p| *p) {
        // Hepsi duraklı: zamanlayıcıyı durdur, olay (WM_REEVAL) bekle.
        // SAFETY: ctl bu modülde yaratıldı.
        unsafe {
            let _ = KillTimer(Some(HWND(st.ctl as *mut _)), RENDER_TIMER);
        }
        st.timer_on = false;
        return;
    }
    // İmza: sağ-alttaki monitörde (en büyük sağ kenar, sonra en büyük alt kenar).
    let sig_hwnd = st
        .wins
        .iter()
        .max_by_key(|w| (w.rect.0 + w.rect.2, w.rect.1 + w.rect.3))
        .map(|w| w.hwnd);
    let sig_on = st.cfg.signature;
    let descs: Vec<WinDesc> = st
        .wins
        .iter()
        .zip(per.iter())
        .filter(|(_, p)| !**p)
        .map(|(w, _)| WinDesc { hwnd: w.hwnd, w: w.px.0, h: w.px.1, scale: w.scale, sig: sig_on && Some(w.hwnd) == sig_hwnd })
        .collect();
    let hud = st.sim.as_ref().map(|s| (s.scene.name(), s.scene.count()));
    let hud_on = st.cfg.hud;
    let t0 = Instant::now();
    if let Some(r) = st.renderer.as_mut() {
        let (n, c) = hud.unwrap_or(("", 0));
        r.hud = (hud_on, n, c);
        r.render(&descs);
    }
    let ms = t0.elapsed().as_secs_f32() * 1000.0;
    if let Some((b, cpu0)) = st.bench.as_mut() {
        if b.push(ms) {
            println!("{}", b.report(*cpu0));
            // SAFETY: yalnız çıkış isteği.
            unsafe { PostQuitMessage(0) };
        }
    } else if st.quality.observe(ms, 1000.0 / st.cfg.fps_cap.max(1) as f32 * 0.6) {
        let tier = st.quality.tier;
        let fx = (st.cfg.blend && tier < 2, st.cfg.bloom && tier < 1);
        if let Some(r) = st.renderer.as_mut() {
            r.set_fx(fx);
        }
        let ms = frame_interval(&st.cfg, tier);
        st.interval_ms = ms;
        // SAFETY: ctl bu modülde yaratıldı.
        unsafe {
            SetTimer(Some(HWND(st.ctl as *mut _)), RENDER_TIMER, ms, None);
        }
        println!("kalite kademesi: {tier}");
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
        st.sim = Some(Sim { stepper: Stepper::new(30), scene: Box::new(NullScene), last: Instant::now() });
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
