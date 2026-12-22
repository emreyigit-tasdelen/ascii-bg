//! Kare döngüsü: duraklatma kararı, zamanlayıcı, sim adımı ve çizim çağrısı.

use super::wallpaper::{State, RENDER_TIMER, STATE};
use crate::config::Config;
use crate::render::{Renderer, WinDesc};
use crate::win::layout::Rect;
use crate::sim::blackhole::Genome;
use crate::win::{placement, power, tray};
use std::sync::atomic::Ordering;
use std::time::{Duration, Instant};
use windows::Win32::Foundation::HWND;
use windows::Win32::UI::WindowsAndMessaging::*;

/// Çizim sağlığı: pencere bekçisi ve GPU hatasından sonra artan aralıklı yeniden deneme.
pub(super) struct Watch {
    checked: Option<Instant>,
    /// Art arda kaç yoklamada pencere yerinde değildi (yoklama aralığı 1→32 sn uzar).
    misplaced: u32,
    retry_at: Option<Instant>,
    fails: u32,
    /// Hiç başarıyla çizildi mi? (çizilmediyse deneme sayısı sınırlıdır)
    drew: bool,
}

impl Watch {
    pub(super) const fn new() -> Self {
        Self { checked: None, misplaced: 0, retry_at: None, fails: 0, drew: false }
    }

    /// Hata: sonraki deneme 1, 2, 4 ... 30 sn sonra. `false`: hiç çalışmadı, vazgeç.
    fn failed(&mut self, now: Instant) -> bool {
        self.fails += 1;
        self.retry_at = Some(now + Duration::from_secs((1u64 << (self.fails - 1).min(5)).min(30)));
        self.drew || self.fails < 8
    }

    fn waiting(&self, now: Instant) -> bool {
        self.retry_at.is_some_and(|t| now < t)
    }

    fn ok(&mut self, now: Instant) {
        self.drew = true;
        // Hemen sıfırlama: bir kare çizip yeniden düşen sürücüde bekleme büyümeye devam etsin.
        if self.retry_at.is_some_and(|t| now > t + Duration::from_secs(30)) {
            self.fails = 0;
            self.retry_at = None;
        }
    }
}

/// Karadelik/ana sahne penceresi: `placement` primary → (0,0)'daki monitör, center → dünya merkezi.
fn main_window(st: &State) -> Option<isize> {
    let pick = |f: &dyn Fn(&super::wallpaper::Win) -> bool| st.wins.iter().find(|w| f(w)).map(|w| w.hwnd);
    let first = || st.wins.iter().min_by_key(|w| (w.rect.0, w.rect.1)).map(|w| w.hwnd);
    if st.cfg.blackhole.placement == "center" {
        if let Some((x, y, w, h)) = st.world.bounds() {
            let (cx, cy) = (x + w / 2, y + h / 2);
            let hit = pick(&|m| cx >= m.rect.0 && cx < m.rect.0 + m.rect.2 && cy >= m.rect.1 && cy < m.rect.1 + m.rect.3);
            return hit.or_else(first);
        }
    }
    pick(&|m| m.rect.0 == 0 && m.rect.1 == 0).or_else(first)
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
/// Kilit alınamıyorsa (iç içe ileti) atlanır: kilidi tutan iş bitince `reeval` ya da kare yeniden çalışır.
pub(super) fn reeval() {
    let Ok(mut st) = STATE.try_lock() else { return };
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
    power::watch_foreground(!run && !global);
}

pub(super) fn render_frame() {
    let Ok(mut st) = STATE.try_lock() else { return };
    if st.wins.is_empty() {
        return;
    }
    let ctl = HWND(st.ctl as *mut _);
    let now = Instant::now();
    if st.watch.checked.is_none_or(|t| now - t > Duration::from_secs(1 << st.watch.misplaced.min(5))) {
        st.watch.checked = Some(now);
        if placement::healthy(&st) {
            st.watch.misplaced = 0;
        } else {
            st.watch.misplaced += 1;
            println!("bekci: pencere yerinde degil, uzlastiriliyor");
            placement::schedule(ctl);
        }
    }
    if st.watch.waiting(now) {
        return;
    }
    if st.renderer.is_none() {
        let first = HWND(st.wins[0].hwnd as *mut _);
        let cell = (st.cfg.cell_w, st.cfg.cell_h);
        match Renderer::new(&st.cfg.gpu, first, st.seed, cell, (st.cfg.blend, st.cfg.bloom)) {
            Ok(r) => st.renderer = Some(r),
            Err(e) => {
                eprintln!("renderer: {e}");
                // Monitör/GPU geçişinde geçici olabilir: yeniden dene; hiç çalışmadıysa sonunda çık.
                if !st.watch.failed(now) {
                    // SAFETY: yalnız çıkış isteği.
                    unsafe { PostQuitMessage(1) };
                }
                return;
            }
        }
    }
    let st = &mut *st;
    if let Some(sim) = st.sim.as_mut() {
        if sim.name != st.cfg.scene {
            sim.name = st.cfg.scene.clone();
            sim.scene = crate::sim::make_scene(&sim.name, st.seed);
        }
        sim.scene.set_options(&crate::sim::SceneOpts { algae_eating: st.cfg.algae_eating, fish_species: st.cfg.fish_species, fish_density: st.cfg.fish_density });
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
            let _ = KillTimer(Some(ctl), RENDER_TIMER);
        }
        st.timer_on = false;
        power::watch_foreground(!global);
        return;
    }
    let main_hwnd = main_window(st);
    let mut descs = std::mem::take(&mut st.descs);
    descs.clear();
    // Duraklı pencereler de listede kalır: kaynakları ve son kareleri korunur, yalnız çizilmezler.
    descs.extend(st.wins.iter().zip(per.iter()).map(|(w, p)| {
        let (scale, inset) = crate::win::monitors::live_metrics(HWND(w.hwnd as *mut _)); // anlık DPI + görev çubuğu
        WinDesc { hwnd: w.hwnd, paused: *p, w: w.px.0, h: w.px.1, scale, inset, sig: true, main: Some(w.hwnd) == main_hwnd, origin: (w.rect.0, w.rect.1) }
    }));
    let hud_name = tray::SCENES.iter().copied().find(|n| *n == st.cfg.scene).unwrap_or("");
    let hud_on = st.cfg.hud;
    let oled_on = st.cfg.oled;
    let (kind, params) = if st.cfg.scene == "blackhole" {
        (1, Genome::from_seed(st.seed, &st.cfg.blackhole).params())
    } else if st.cfg.scene == "aquarium" {
        (2, [[0.0; 4]; 2])
    } else if st.cfg.scene == "stars" {
        (3, [[0.0; 4]; 2])
    } else if st.cfg.scene == "lanterns" {
        (4, [[st.cfg.lanterns.scenery as u8 as f32, st.cfg.lanterns.reflection as u8 as f32, 0.0, 0.0], [0.0; 4]])
    } else {
        (0, [[0.0; 4]; 2])
    };
    let others_on = st.cfg.blackhole.others != "off";
    let events = st.sim.as_ref().map_or([-1.0; 2], |s| s.scene.events());
    let t0 = Instant::now();
    if let Some(r) = st.renderer.as_mut() {
        r.hud = (hud_on, hud_name, 0);
        r.oled = oled_on;
        r.set_scene(kind, params, others_on, events);
        r.fish.1 = st.sim.as_ref().map_or(0, |s| s.scene.pack(&mut r.fish.0));
        r.render(&descs);
        if r.broken() {
            eprintln!("gpu: cihaz kullanilamiyor, yeniden kurulacak");
            st.renderer = None;
            if !st.watch.failed(now) {
                // SAFETY: yalnız çıkış isteği.
                unsafe { PostQuitMessage(1) };
            }
        } else {
            st.watch.ok(now);
        }
    }
    st.descs = descs;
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

#[cfg(test)]
mod watch_tests {
    use super::*;

    #[test]
    fn retry_backs_off_and_gives_up_only_if_never_drew() {
        let t = Instant::now();
        let mut w = Watch::new();
        assert!(w.failed(t));
        assert!(w.waiting(t) && !w.waiting(t + Duration::from_secs(1)));
        assert!(w.failed(t));
        assert!(w.waiting(t + Duration::from_secs(1)), "ikinci bekleme daha uzun");
        assert!((0..6).any(|_| !w.failed(t)), "hiç çizmediyse vazgeçer");
        let mut w = Watch::new();
        w.ok(t);
        assert!((0..50).all(|_| w.failed(t)), "bir kez çizdiyse vazgeçmez");
        assert!(!w.waiting(t + Duration::from_secs(30)));
        w.ok(t + Duration::from_secs(61));
        assert_eq!(w.fails, 0);
    }
}
