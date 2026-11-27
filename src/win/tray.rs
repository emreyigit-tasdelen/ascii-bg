//! Bildirim alanı simgesi: sahne seç, HUD, imza, otomatik başlangıç, çıkış. Shell_NotifyIconW (W API).

use crate::config::Config;
use crate::win::autostart;
use windows::core::{w, PCWSTR};
use windows::Win32::Foundation::{HWND, POINT};
use windows::Win32::UI::Shell::{Shell_NotifyIconW, NIF_ICON, NIF_MESSAGE, NIF_TIP, NIM_ADD, NIM_DELETE, NOTIFYICONDATAW};
use windows::Win32::UI::WindowsAndMessaging::*;

/// Kontrol penceresine gelen simge iletisi.
pub const WM_TRAY: u32 = WM_APP + 2;
const UID: u32 = 1;

const ID_SCENE0: u32 = 100;
const ID_HUD: u32 = 110;
const ID_SIG: u32 = 111;
const ID_OLED0: u32 = 120;
const OLED_LABELS: [PCWSTR; 4] = [w!("OLED: kapalı"), w!("OLED: hafif"), w!("OLED: orta"), w!("OLED: tam siyah")];
const ID_AUTO: u32 = 112;
const ID_QUIT: u32 = 199;

pub const SCENES: [&str; 4] = ["aquarium", "blackhole", "stars", "lanterns"];
const SCENE_LABELS: [PCWSTR; 4] = [w!("Akvaryum"), w!("Kara delik"), w!("Yıldızlar"), w!("Çin fenerleri")];

/// Menü seçiminin sonucu.
pub enum Action {
    None,
    /// Config değişti (kaydedilmeli).
    Changed,
    Quit,
}

fn nid(ctl: HWND) -> NOTIFYICONDATAW {
    NOTIFYICONDATAW { cbSize: std::mem::size_of::<NOTIFYICONDATAW>() as u32, hWnd: ctl, uID: UID, ..Default::default() }
}

pub fn add(ctl: HWND) {
    let mut d = nid(ctl);
    d.uFlags = NIF_MESSAGE | NIF_ICON | NIF_TIP;
    d.uCallbackMessage = WM_TRAY;
    // SAFETY: stok simge; yük paylaşımlı, serbest bırakma gerekmez.
    d.hIcon = unsafe { LoadIconW(None, IDI_APPLICATION) }.unwrap_or_default();
    for (i, c) in "ascii-bg".encode_utf16().enumerate() {
        d.szTip[i] = c;
    }
    // SAFETY: d tam doldurulmuş.
    unsafe {
        let _ = Shell_NotifyIconW(NIM_ADD, &d);
    }
}

pub fn remove(ctl: HWND) {
    // SAFETY: aynı hWnd/uID ile eklenmişti.
    unsafe {
        let _ = Shell_NotifyIconW(NIM_DELETE, &nid(ctl));
    }
}

fn flag(on: bool) -> MENU_ITEM_FLAGS {
    if on { MF_STRING | MF_CHECKED } else { MF_STRING }
}

/// Sağ tık menüsünü gösterir; seçimi `cfg`'ye uygular.
pub fn show_menu(ctl: HWND, cfg: &mut Config) -> Action {
    // SAFETY: menü yerelde yaratılıp yıkılır; ctl geçerli.
    let cmd = unsafe {
        let Ok(menu) = CreatePopupMenu() else { return Action::None };
        for (i, label) in SCENE_LABELS.iter().enumerate() {
            let _ = AppendMenuW(menu, flag(cfg.scene == SCENES[i]), (ID_SCENE0 + i as u32) as usize, *label);
        }
        let _ = AppendMenuW(menu, MF_SEPARATOR, 0, PCWSTR::null());
        let _ = AppendMenuW(menu, flag(cfg.hud), ID_HUD as usize, w!("HUD"));
        let _ = AppendMenuW(menu, flag(cfg.signature), ID_SIG as usize, w!("İmza"));
        for (i, label) in OLED_LABELS.iter().enumerate() {
            let _ = AppendMenuW(menu, flag(cfg.oled == i as u32), (ID_OLED0 + i as u32) as usize, *label);
        }
        let _ = AppendMenuW(menu, flag(autostart::is_enabled()), ID_AUTO as usize, w!("Windows ile başlat"));
        let _ = AppendMenuW(menu, MF_SEPARATOR, 0, PCWSTR::null());
        let _ = AppendMenuW(menu, MF_STRING, ID_QUIT as usize, w!("Çıkış"));
        let mut p = POINT::default();
        let _ = GetCursorPos(&mut p);
        let _ = SetForegroundWindow(ctl); // menünün dışarı tıklanınca kapanması için
        let r = TrackPopupMenu(menu, TPM_RETURNCMD | TPM_RIGHTBUTTON, p.x, p.y, None, ctl, None);
        let _ = DestroyMenu(menu);
        r.0 as u32
    };
    match cmd {
        ID_QUIT => Action::Quit,
        ID_HUD => {
            cfg.hud = !cfg.hud;
            Action::Changed
        }
        ID_SIG => {
            cfg.signature = !cfg.signature;
            Action::Changed
        }
        c if (ID_OLED0..ID_OLED0 + 4).contains(&c) => {
            cfg.oled = c - ID_OLED0;
            Action::Changed
        }
        ID_AUTO => {
            let _ = if autostart::is_enabled() { autostart::disable() } else { autostart::enable() };
            Action::None
        }
        c if (ID_SCENE0..ID_SCENE0 + 4).contains(&c) => {
            cfg.scene = SCENES[(c - ID_SCENE0) as usize].to_string();
            Action::Changed
        }
        _ => Action::None,
    }
}
