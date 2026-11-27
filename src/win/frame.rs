//! Kare döngüsü: duraklatma kararı, zamanlayıcı, sim adımı ve çizim çağrısı.

use super::wallpaper::{State, RENDER_TIMER, STATE};
use crate::config::Config;
use crate::render::{Renderer, WinDesc};
use crate::win::layout::Rect;
use crate::sim::blackhole::Genome;
use crate::win::{power, tray};
use std::sync::atomic::Ordering;
use std::time::Instant;
use windows::Win32::Foundation::HWND;
use windows::Win32::UI::WindowsAndMessaging::*;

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
pub(super) fn reeval() {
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

pub(super) fn render_frame() {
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
        if sim.name != st.cfg.scene {
            sim.name = st.cfg.scene.clone();
            sim.scene = crate::sim::make_scene(&sim.name, st.seed);
        }
        sim.scene.set_options(st.cfg.algae_eating);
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
    let main_hwnd = main_window(st);
    let sig_on = st.cfg.signature;
    let mut descs = std::mem::take(&mut st.descs);
    descs.clear();
    descs.extend(st.wins.iter().zip(per.iter()).filter(|(_, p)| !**p).map(|(w, _)| WinDesc { hwnd: w.hwnd, w: w.px.0, h: w.px.1, scale: w.scale, sig: sig_on && Some(w.hwnd) == sig_hwnd, main: Some(w.hwnd) == main_hwnd, origin: (w.rect.0, w.rect.1) }));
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
