//! HKCU\Software\Microsoft\Windows\CurrentVersion\Run kaydı (yalnız kullanıcı isterse).

use windows::core::{w, PCWSTR};
use windows::Win32::Foundation::ERROR_SUCCESS;
use windows::Win32::System::Registry::{
    RegCloseKey, RegDeleteValueW, RegOpenKeyExW, RegQueryValueExW, RegSetValueExW, HKEY,
    HKEY_CURRENT_USER, KEY_QUERY_VALUE, KEY_SET_VALUE, REG_SZ,
};

const RUN_KEY: PCWSTR = w!(r"Software\Microsoft\Windows\CurrentVersion\Run");
const NAME: PCWSTR = w!("ascii-bg");

fn open() -> Result<HKEY, String> {
    let mut key = HKEY::default();
    // SAFETY: sabit anahtar yolu; key yerel.
    let r = unsafe { RegOpenKeyExW(HKEY_CURRENT_USER, RUN_KEY, None, KEY_SET_VALUE, &mut key) };
    if r == ERROR_SUCCESS { Ok(key) } else { Err(format!("RegOpenKeyExW: {r:?}")) }
}

/// Geçerli exe'yi başlangıca ekler (yol tırnaklı, UTF-16).
pub fn enable() -> Result<(), String> {
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let cmd = format!("\"{}\"", exe.display());
    let wide: Vec<u16> = cmd.encode_utf16().chain(std::iter::once(0)).collect();
    let bytes: Vec<u8> = wide.iter().flat_map(|c| c.to_le_bytes()).collect();
    let key = open()?;
    // SAFETY: key geçerli; bytes REG_SZ için null sonlu UTF-16.
    let r = unsafe { RegSetValueExW(key, NAME, None, REG_SZ, Some(&bytes)) };
    unsafe {
        let _ = RegCloseKey(key);
    }
    if r == ERROR_SUCCESS { Ok(()) } else { Err(format!("RegSetValueExW: {r:?}")) }
}

/// Başlangıç kaydı var mı?
pub fn is_enabled() -> bool {
    let mut key = HKEY::default();
    // SAFETY: sabit yol; yalnız okuma.
    unsafe {
        if RegOpenKeyExW(HKEY_CURRENT_USER, RUN_KEY, None, KEY_QUERY_VALUE, &mut key) != ERROR_SUCCESS {
            return false;
        }
        let r = RegQueryValueExW(key, NAME, None, None, None, None);
        let _ = RegCloseKey(key);
        r == ERROR_SUCCESS
    }
}

/// Başlangıç kaydını siler (yoksa sorun değil).
pub fn disable() -> Result<(), String> {
    let key = open()?;
    // SAFETY: key geçerli.
    let r = unsafe { RegDeleteValueW(key, NAME) };
    unsafe {
        let _ = RegCloseKey(key);
    }
    if r == ERROR_SUCCESS || r.0 == 2 { Ok(()) } else { Err(format!("RegDeleteValueW: {r:?}")) }
}
