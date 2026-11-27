// Konsolsuz: yalnızca release derlemesinde (hata ayıklamada konsol açık kalır).
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod win;

fn main() {
    if let Err(e) = win::enable_per_monitor_dpi_v2() {
        eprintln!("dpi: {e}");
    }
    for (i, m) in win::monitors::enumerate().iter().enumerate() {
        println!(
            "monitor {i}: pos=({},{}) size={}x{} dpi={} scale={:.2} primary={}",
            m.x, m.y, m.w, m.h, m.dpi, m.scale, m.primary
        );
    }
    let args: Vec<String> = std::env::args().collect();
    if args.iter().any(|a| a == "--dump-desktop") {
        win::desktop::dump();
    }
    if args.iter().any(|a| a == "--embed-test") {
        let mons = win::monitors::enumerate();
        let Some(target) = win::desktop::find_target() else {
            eprintln!("masaustu hiyerarsisi bulunamadi");
            return;
        };
        for m in mons.iter().filter(|m| m.primary) {
            // 0x00BBGGRR: parlak kirmizi.
            if let Err(e) = win::desktop::embed_solid_test(&target, m, 0x0000_00FF, 10) {
                eprintln!("embed: {e}");
            }
        }
    }
}
