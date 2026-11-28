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
const ID_OLED0: u32 = 120;
const OLED_LABELS: [PCWSTR; 4] = [w!("OLED: kapalı"), w!("OLED: hafif"), w!("OLED: orta"), w!("OLED: tam siyah")];
const ID_AUTO: u32 = 112;
const ID_PAL0: u32 = 160;
const PAL_NAMES: [&str; 5] = ["gargantua", "random", "fire", "blue", "purple"];
const PAL_LABELS: [PCWSTR; 5] = [w!("Karadelik: Gargantua"), w!("Karadelik: rastgele"), w!("Karadelik: ateş"), w!("Karadelik: mavi"), w!("Karadelik: mor")];
const ID_SP0: u32 = 130;
const SP_LABELS: [PCWSTR; 9] = [w!("Karışık"), w!("Kohaku"), w!("Sanke"), w!("Showa"), w!("Ogon"), w!("Japon A"), w!("Japon B"), w!("Japon C"), w!("Beta")];
const ID_DEN0: u32 = 150;
const DEN_LABELS: [PCWSTR; 4] = [w!("Balık: az"), w!("Balık: normal"), w!("Balık: çok"), w!("Balık: sürü")];
const DENS: [f32; 4] = [0.5, 1.0, 1.5, 2.0];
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
        for (i, label) in OLED_LABELS.iter().enumerate() {
            let _ = AppendMenuW(menu, flag(cfg.oled == i as u32), (ID_OLED0 + i as u32) as usize, *label);
        }
        if let Ok(sub) = CreatePopupMenu() {
            for (i, label) in PAL_LABELS.iter().enumerate() {
                let _ = AppendMenuW(sub, flag(cfg.blackhole.palette == PAL_NAMES[i]), (ID_PAL0 + i as u32) as usize, *label);
            }
            let _ = AppendMenuW(menu, MF_POPUP | MF_STRING, sub.0 as usize, w!("Karadelik rengi"));
        }
        if let Ok(sub) = CreatePopupMenu() {
            for (i, label) in SP_LABELS.iter().enumerate() {
                let _ = AppendMenuW(sub, flag(cfg.fish_species == i as u32), (ID_SP0 + i as u32) as usize, *label);
            }
            let _ = AppendMenuW(menu, MF_POPUP | MF_STRING, sub.0 as usize, w!("Balık türü"));
        }
        for (i, label) in DEN_LABELS.iter().enumerate() {
            let _ = AppendMenuW(menu, flag((cfg.fish_density - DENS[i]).abs() < 0.01), (ID_DEN0 + i as u32) as usize, *label);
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
        c if (ID_OLED0..ID_OLED0 + 4).contains(&c) => {
            cfg.oled = c - ID_OLED0;
            Action::Changed
        }
        c if (ID_SP0..ID_SP0 + 9).contains(&c) => {
            cfg.fish_species = c - ID_SP0;
            Action::Changed
        }
        c if (ID_DEN0..ID_DEN0 + 4).contains(&c) => {
            cfg.fish_density = DENS[(c - ID_DEN0) as usize];
            Action::Changed
        }
        c if (ID_PAL0..ID_PAL0 + 5).contains(&c) => {
            cfg.blackhole.palette = PAL_NAMES[(c - ID_PAL0) as usize].to_string();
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
