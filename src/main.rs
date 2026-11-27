// Konsolsuz: yalnızca release derlemesinde (hata ayıklamada konsol açık kalır).
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod config;
mod win;

fn main() {
    if let Err(e) = win::enable_per_monitor_dpi_v2() {
        eprintln!("dpi: {e}");
    }
    let args: Vec<String> = std::env::args().collect();
    let has = |f: &str| args.iter().any(|a| a == f);

    // Tek seferlik yardımcı bayraklar (örnek kilidi gerektirmez).
    if let Some(i) = args.iter().position(|a| a == "--autostart") {
        let r = match args.get(i + 1).map(String::as_str) {
            Some("on") => win::autostart::enable(),
            Some("off") => win::autostart::disable(),
            _ => Err("kullanim: --autostart on|off".to_string()),
        };
        println!("autostart: {r:?}");
        return;
    }
    for (i, m) in win::monitors::enumerate().iter().enumerate() {
        println!(
            "monitor {i}: pos=({},{}) size={}x{} dpi={} scale={:.2} primary={}",
            m.x, m.y, m.w, m.h, m.dpi, m.scale, m.primary
        );
    }
    if has("--dump-desktop") {
        win::desktop::dump();
    }
    if has("--embed-test") {
        if !win::single_instance() {
            eprintln!("baska bir ornek zaten calisiyor");
            return;
        }
        match config::config_path() {
            Some(p) => println!("config: {:?}", config::load_or_create(&p).map(|c| (p, c))),
            None => eprintln!("APPDATA yok"),
        }
        // Spike: monitör başına farklı düz renk, 15 sn sonra temiz çıkış.
        if let Err(e) = win::wallpaper::run(Some(15)) {
            eprintln!("run: {e}");
        }
    }
}
