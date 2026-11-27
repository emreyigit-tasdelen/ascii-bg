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
}
