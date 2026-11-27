// Konsolsuz: yalnızca release derlemesinde (hata ayıklamada konsol açık kalır).
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    // İskelet: gerçek giriş noktası T0.x görevlerinde yazılacak.
    println!("ascii-bg {}", env!("CARGO_PKG_VERSION"));
}
