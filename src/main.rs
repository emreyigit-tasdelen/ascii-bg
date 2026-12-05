// Konsolsuz: yalnızca release derlemesinde (hata ayıklamada konsol açık kalır).
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod bench;
mod config;
#[allow(dead_code)] // T1.6: CPU eşleniği, sahneler F2+'da kullanır
mod noise;
mod quality;
mod render;
#[allow(dead_code)] // varlık akışları F3+'da
mod rng;
mod sim;
#[allow(dead_code)] // sorgular F3+'da (sahneler) kullanır
mod world;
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
    let bench = args
        .iter()
        .position(|a| a == "--bench")
        .and_then(|i| args.get(i + 1))
        .and_then(|s| s.parse::<usize>().ok());
    {
        if !win::single_instance() {
            eprintln!("baska bir ornek zaten calisiyor");
            return;
        }
        // Ilk calistirma (config yok): Windows ile baslat acilir (D30); kullanici tepsiden kapatabilir.
        if config::config_path().is_some_and(|p| !p.exists()) {
            let _ = win::autostart::enable();
        }
        let mut cfg = match config::config_path().map(|p| config::load_or_create(&p)) {
            Some(Ok(c)) => c,
            Some(Err(e)) => {
                eprintln!("config: {e}");
                config::Config::default()
            }
            None => config::Config::default(),
        };
        if let Some(s) = args.iter().position(|a| a == "--scene").and_then(|i| args.get(i + 1)) {
            cfg.scene = s.clone(); // yalnız bu çalıştırma için (config'e yazılmaz)
        }
        if has("--scenery") {
            cfg.lanterns.scenery = true; // yalnız bu çalıştırma için
            cfg.lanterns.reflection = true;
        }
        let seed = args
            .iter()
            .position(|a| a == "--seed")
            .and_then(|i| args.get(i + 1))
            .and_then(|s| s.parse::<u64>().ok())
            .unwrap_or_else(|| rng::Rng::from_os().next_u64());
        // Bayraksız (normal) çalıştırma süresizdir; yalnız test kipleri varsayılan süreyle biter.
        let test_mode = has("--embed-test") || bench.is_some();
        let secs = args
            .iter()
            .position(|a| a == "--secs")
            .and_then(|i| args.get(i + 1))
            .and_then(|s| s.parse::<u32>().ok())
            .or(if bench.is_some() { Some(300) } else if test_mode { Some(15) } else { None });
        let fake = match args.iter().position(|a| a == "--fake-monitors").and_then(|i| args.get(i + 1)) {
            Some(s) => match world::parse_fake_monitors(s) {
                Ok(v) => Some(v),
                Err(e) => {
                    eprintln!("fake-monitors: {e}");
                    return;
                }
            },
            None => None,
        };
        println!("seed: {seed}");
        if let Err(e) = win::wallpaper::run(secs, cfg, seed, fake, bench) {
            eprintln!("run: {e}");
        }
    }
}
