//! config.toml: %APPDATA%\ascii-bg\config.toml. Yollar Unicode güvenli (OsString/PathBuf).
//! TOML sayı biçimi yerel ayardan bağımsızdır (ondalık nokta).

use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

/// `[blackhole]` tablosu.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct BlackholeCfg {
    /// primary | center
    pub placement: String,
    /// stars | off
    pub others: String,
    /// random | fire | blue | purple
    pub palette: String,
    /// random | on | off
    pub jet: String,
}

impl BlackholeCfg {
    pub const DEFAULT: BlackholeCfg =
        BlackholeCfg { placement: String::new(), others: String::new(), palette: String::new(), jet: String::new() };
}

impl Default for BlackholeCfg {
    fn default() -> Self {
        Self { placement: "primary".into(), others: "stars".into(), palette: "gargantua".into(), jet: "random".into() }
    }
}

/// `[lanterns]` tablosu: isteğe bağlı manzara (varsayılan kapalı; maliyet PERF.md).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct LanternsCfg {
    pub scenery: bool,
    pub reflection: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    pub scene: String,
    pub fps_cap: u32,
    pub gpu: String,
    pub cell_w: u32,
    pub cell_h: u32,
    pub blend: bool,
    pub bloom: bool,
    pub hud: bool,
    /// OLED/AMOLED derecesi: 0 kapalı, 1 hafif, 2 orta, 3 tam siyah (sönük hücreler kapanır).
    pub oled: u32,
    /// Akvaryum: balıklar yosun yer (maliyet kapısı: PERF.md).
    pub algae_eating: bool,
    /// Akvaryum: 0 karışık, 1..=8 tek tür (kohaku, sanke, showa, ogon, japon A/B/C, beta).
    pub fish_species: u32,
    /// Akvaryum: balık sayısı çarpanı (0.2–2.0; üst sınır 24 balık).
    pub fish_density: f32,
    pub blackhole: BlackholeCfg,
    pub lanterns: LanternsCfg,
}

impl Config {
    /// Statik başlangıç değeri (String için const yok: boş metinle; `default()` gerçek değerleri verir).
    pub const DEFAULT: Config = Config {
        scene: String::new(),
        fps_cap: 30,
        gpu: String::new(),
        cell_w: 6,
        cell_h: 10,
        blend: true,
        bloom: false,
        hud: false,
        oled: 0,
        algae_eating: true,
        fish_species: 0,
        fish_density: 1.0,
        blackhole: BlackholeCfg::DEFAULT,
        lanterns: LanternsCfg { scenery: false, reflection: false },
    };
}

impl Default for Config {
    fn default() -> Self {
        Self { scene: "aquarium".into(), gpu: "auto".into(), blackhole: BlackholeCfg::default(), ..Config::DEFAULT }
    }
}

pub fn config_path() -> Option<PathBuf> {
    std::env::var_os("APPDATA").map(|a| PathBuf::from(a).join("ascii-bg").join("config.toml"))
}

/// Dosya yoksa varsayılanla oluşturur; bozuksa hata döner (üzerine yazmaz).
pub fn load_or_create(path: &Path) -> Result<Config, String> {
    if path.exists() {
        let text = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
        return toml::from_str(&text).map_err(|e| e.to_string());
    }
    let cfg = Config::default();
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    let text = toml::to_string_pretty(&cfg).map_err(|e| e.to_string())?;
    std::fs::write(path, text).map_err(|e| e.to_string())?;
    Ok(cfg)
}

/// Config'i yazar (dizin yoksa oluşturur).
pub fn save(path: &Path, cfg: &Config) -> Result<(), String> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    std::fs::write(path, toml::to_string_pretty(cfg).map_err(|e| e.to_string())?).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn create_then_read_in_unicode_dir() {
        let base = std::env::temp_dir().join("ascii-bg-test-ğşİı").join("alt klasör");
        let path = base.join("config.toml");
        let _ = std::fs::remove_dir_all(&base);
        let a = load_or_create(&path).unwrap();
        assert_eq!(a, Config::default());
        let b = load_or_create(&path).unwrap();
        assert_eq!(a, b);
        std::fs::write(&path, "fps_cap = 15\n").unwrap();
        let c = load_or_create(&path).unwrap();
        assert_eq!(c.fps_cap, 15);
        assert_eq!(c.scene, "aquarium");
        let _ = std::fs::remove_dir_all(base.parent().unwrap());
    }
}
