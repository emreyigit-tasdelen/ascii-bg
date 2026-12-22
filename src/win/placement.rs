//! Pencere yerleşimi: monitör düzeni/Explorer değişince uzlaştırma, doğrulama ve yeniden deneme (D31).
//! Progman'ın orijini monitör eklenince kayar ve WM_DISPLAYCHANGE'ten SONRA oturabilir; bu yüzden
//! değişim beklenip (debounce) uygulanır, sonra ekran konumu ölçülerek doğrulanır.

use super::wallpaper::{State, Win, STATE};
use crate::win::desktop::{self, Target};
use crate::win::layout::{reconcile, Rect};
use crate::win::monitors::{self, MonitorInfo};
use crate::win::window::{create_window, fake_layout};
use crate::world::World;
use std::sync::atomic::{AtomicU8, Ordering};
use windows::Win32::Foundation::{HWND, POINT, RECT};
use windows::Win32::Graphics::Gdi::ScreenToClient;
use windows::Win32::UI::WindowsAndMessaging::*;

pub(super) const SETTLE_TIMER: usize = 3;
/// Olaydan sonra sırayla: uygula, sonra iki kez daha doğrula (geç oturan kabuk için).
const SETTLE_MS: [u32; 3] = [400, 1500, 4000];
/// Masaüstü bulunamazsa / pencere kurulamazsa yeniden deneme aralığı.
const RETRY_MS: u32 = 2000;
static PHASE: AtomicU8 = AtomicU8::new(0);

/// Düzen değişti: uzlaştırmayı baştan planla. Art arda olaylar zamanlayıcıyı sıfırlar (tek uygulama).
/// Kilit almaz; her bağlamdan (iç içe mesaj dahil) çağrılabilir.
pub(super) fn schedule(ctl: HWND) {
    PHASE.store(0, Ordering::Relaxed);
    arm(ctl, SETTLE_MS[0]);
}

fn arm(ctl: HWND, ms: u32) {
    // SAFETY: ctl bu süreçteki kontrol penceresi; aynı kimlik zamanlayıcıyı değiştirir.
    unsafe {
        SetTimer(Some(ctl), SETTLE_TIMER, ms, None);
    }
}

/// SETTLE_TIMER doldu.
pub(super) fn on_settle(ctl: HWND) {
    // SAFETY: ctl geçerli.
    unsafe {
        let _ = KillTimer(Some(ctl), SETTLE_TIMER);
    }
    match rebuild() {
        Ok(()) => {
            let next = PHASE.fetch_add(1, Ordering::Relaxed) as usize + 1;
            if let Some(ms) = SETTLE_MS.get(next) {
                arm(ctl, *ms);
            }
        }
        Err(e) => {
            eprintln!("rebuild: {e}");
            arm(ctl, RETRY_MS);
        }
    }
    super::frame::reeval();
}

/// Pencereyi monitör dikdörtgenine oturtur (ebeveynin ANLIK istemci orijinine göre).
pub(super) fn place(hwnd: HWND, t: &Target, r: Rect) -> Result<(), String> {
    let mut pt = POINT { x: r.0, y: r.1 };
    // SAFETY: tutamaçlar çağıran tarafından doğrulandı.
    unsafe {
        let _ = ScreenToClient(t.parent, &mut pt);
        SetWindowPos(hwnd, Some(t.insert_after.unwrap_or(HWND_BOTTOM)), pt.x, pt.y, r.2, r.3, SWP_NOACTIVATE | SWP_SHOWWINDOW)
            .map_err(|e| e.to_string())
    }
}

/// Pencere yaşıyor ve bir üst pencerenin çocuğu mu? (`parent` verilirse tam o mu)
fn attached(hwnd: HWND, parent: Option<HWND>) -> bool {
    // SAFETY: yalnız sorgu; geçersiz tutamaçta hata döner.
    unsafe {
        IsWindow(Some(hwnd)).as_bool()
            && match parent {
                Some(p) => GetParent(hwnd).is_ok_and(|x| x == p),
                None => GetParent(hwnd).is_ok_and(|x| IsWindow(Some(x)).as_bool()),
            }
    }
}

/// Ekrandaki gerçek konum beklenenle aynı ve duvar kağıdı katmanı (WorkerW) üstümüzde değil mi?
fn in_place(hwnd: HWND, r: Rect) -> bool {
    let mut w = RECT::default();
    // SAFETY: yalnız sorgu.
    unsafe {
        if GetWindowRect(hwnd, &mut w).is_err() || (w.left, w.top, w.right - w.left, w.bottom - w.top) != r {
            return false;
        }
        let mut h = hwnd;
        for _ in 0..32 {
            match GetWindow(h, GW_HWNDPREV) {
                Ok(p) if desktop::class_name(p) == "WorkerW" => return false,
                Ok(p) => h = p,
                Err(_) => break,
            }
        }
    }
    true
}

/// Bütün pencereler yerinde mi? (bekçi: çizim döngüsü saniyede bir sorar)
pub(super) fn healthy(st: &State) -> bool {
    st.fake.is_some() || (!st.wins.is_empty() && st.wins.iter().all(|w| {
        let h = HWND(w.hwnd as *mut _);
        attached(h, None) && in_place(h, w.rect)
    }))
}

fn drop_window(st: &mut State, w: Win) {
    if let Some(r) = st.renderer.as_mut() {
        r.forget(w.hwnd); // yüzey pencereden önce düşer
    }
    // SAFETY: tutamaç bu modülde yaratıldı; zaten yok edilmişse hata yok sayılır.
    unsafe {
        let _ = DestroyWindow(HWND(w.hwnd as *mut _));
    }
}

/// Pencereleri güncel monitörlerle uzlaştırır. Yinelenebilir: her şey yerindeyse hiçbir şeye dokunmaz.
fn rebuild() -> Result<(), String> {
    // İç içe çağrıda (bu iş parçacığı kilidi tutarken) bekleme: kilitlenir. Yeniden denenir.
    let mut guard = STATE.try_lock().map_err(|_| "mesgul".to_string())?;
    let st = &mut *guard;
    let mons: Vec<MonitorInfo> = st.fake.clone().unwrap_or_else(monitors::enumerate);
    if mons.is_empty() {
        return Err("monitor yok".into()); // geçiş anı: eldekini koru
    }
    let fake = st.fake.as_ref().map(|f| fake_layout(f));
    let target = match st.fake {
        Some(_) => None,
        None => Some(desktop::find_target().ok_or("masaustu hiyerarsisi bulunamadi")?),
    };
    // Explorer yeniden başladıysa eski pencereler ölmüştür ya da başka ebeveyndedir.
    if let Some(t) = &target {
        let (alive, dead): (Vec<Win>, Vec<Win>) =
            st.wins.drain(..).partition(|w| attached(HWND(w.hwnd as *mut _), Some(t.parent)));
        st.wins = alive;
        dead.into_iter().for_each(|w| drop_window(st, w));
    }
    let new: Vec<Rect> = mons.iter().map(|m| (m.x, m.y, m.w, m.h)).collect();
    let old: Vec<Rect> = st.wins.iter().map(|w| w.rect).collect();
    let plan = reconcile(&old, &new);
    let mut next: Vec<Option<Win>> = vec![None; new.len()];
    let mut err = None;
    let mut moved = 0;
    for &(oi, ni) in &plan.keep {
        let w = st.wins[oi];
        // Korunan pencere de taşınmalı: ebeveynin orijini değişmiş olabilir.
        if let Some(t) = &target {
            let h = HWND(w.hwnd as *mut _);
            if !in_place(h, w.rect) {
                moved += 1;
                err = place(h, t, w.rect).err().or(err);
            }
        }
        next[ni] = Some(w);
    }
    for &oi in &plan.destroy {
        let w = st.wins[oi];
        drop_window(st, w);
    }
    for &ni in &plan.create {
        // SAFETY: sınıf kayıtlı, hedef az önce doğrulandı.
        match unsafe { create_window(target.as_ref(), &mons[ni], fake) } {
            Ok((h, px)) => next[ni] = Some(Win { rect: new[ni], hwnd: h.0 as isize, px }),
            Err(e) => err = Some(e),
        }
    }
    st.wins = next.into_iter().flatten().collect();
    st.world = World::from_monitors(&mons);
    if moved + plan.create.len() + plan.destroy.len() > 0 {
        println!("pencereler: {} (yeni {}, silinen {}, tasinan {moved}, kip {:?})", st.wins.len(), plan.create.len(), plan.destroy.len(), target.map(|t| t.mode));
    }
    err.map_or(Ok(()), Err)
}
