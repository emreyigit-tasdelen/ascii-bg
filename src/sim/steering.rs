//! Balık yönlendirmesi: gürültüyle gezinme, balıktan kaçınma, dünya sınırı, kişilik hız profili.

use super::fish::{Fishes, Personality, MAX_SEG};
use crate::noise::vnoise;
use crate::world::World;

const TURN_RATE: f32 = 1.6; // rad/s en fazla
const WALL_MARGIN: f32 = 1.0; // gövde boyu kadar mesafede sınır kuvveti

fn wrap_pi(a: f32) -> f32 {
    let t = std::f32::consts::TAU;
    a - t * ((a + std::f32::consts::PI) / t).floor()
}

/// Kişiliğe göre hedef hız (px/s) ve darter için zamanlı patlama.
fn target_speed(p: Personality, len: f32, t: f32, n: f32) -> f32 {
    match p {
        Personality::Glider => len * 0.18,
        Personality::Roamer => len * (0.35 + 0.2 * n),
        Personality::Darter => {
            // nadir patlama sonra sönüm: ~6 sn'lik döngü, ilk saniyede hızlı
            let ph = (t * 0.17 + n * 6.0).fract();
            len * (0.12 + 1.6 * (-ph * 9.0).exp())
        }
    }
}

/// Bir adım: yön ve hız güncellenir, ardından `Fishes::step` omurgayı sürer.
pub fn step(f: &mut Fishes, world: &World, t: f32, dt: f32) {
    let n = f.len();
    for i in 0..n {
        let o = i * MAX_SEG;
        let (hx, hy) = (f.sx[o], f.sy[o]);
        let g = &f.genomes[i];
        let len = g.length;
        let (ox, oy) = (g.noise_offset[0], g.noise_offset[1]);
        // Gezinme: yavaş değişen gürültüden istenen yön.
        let nv = vnoise(ox + t * 0.07, oy);
        let mut dx = (f.heading[i] + (nv - 0.5) * 3.0).cos();
        let mut dy = (f.heading[i] + (nv - 0.5) * 3.0).sin();
        // Acıkan balık hedefe (yosun ucu) yönelir.
        if let Some((tx, ty)) = f.target[i] {
            let (ax, ay) = (tx - hx, ty - hy);
            let d = (ax * ax + ay * ay).sqrt().max(1e-3);
            dx += ax / d * 2.5;
            dy += ay / d * 2.5;
        }
        // Kaçınma: yarıçap ≈ 1 gövde boyu.
        for j in 0..n {
            if j == i {
                continue;
            }
            let (ax, ay) = (hx - f.sx[j * MAX_SEG], hy - f.sy[j * MAX_SEG]);
            let d = (ax * ax + ay * ay).sqrt().max(1e-3);
            if d < len {
                let w = (1.0 - d / len) * 2.5;
                dx += ax / d * w;
                dy += ay / d * w;
            }
        }
        // Dünya sınırı: dışarıya yaklaşınca/çıkınca içeri normal. Bir gövde boyu ötesine bakılır.
        let (lx, ly) = (hx + f.heading[i].cos() * len * WALL_MARGIN, hy + f.heading[i].sin() * len * WALL_MARGIN);
        for (px, py, w) in [(hx, hy, 4.0), (lx, ly, 2.0)] {
            if let Some((nx, ny)) = world.inward_normal(px, py) {
                dx += nx * w;
                dy += ny * w;
            }
        }
        let want = dy.atan2(dx);
        let turn = wrap_pi(want - f.heading[i]).clamp(-TURN_RATE * dt, TURN_RATE * dt);
        f.heading[i] = wrap_pi(f.heading[i] + turn);
        let ts = target_speed(f.genomes[i].personality, len, t, nv);
        f.speed[i] += (ts - f.speed[i]) * (1.0 - (-2.0 * dt).exp());
        // Derinlik yavaş sürüklenir.
        f.depth[i] = (f.depth[i] + (vnoise(oy, t * 0.03 + ox) - 0.5) * 0.04 * dt).clamp(0.0, 1.0);
    }
    f.step(dt);
    // Sert güvence: baş dünya dışına düşerse en yakın içeri noktaya taşınır.
    for i in 0..n {
        let o = i * MAX_SEG;
        if let Some((x, y)) = world.nearest_inside(f.sx[o], f.sy[o]) {
            f.sx[o] = x;
            f.sy[o] = y;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn two_monitors() -> World {
        World { rects: vec![(0, 0, 1920, 1080), (1920, 0, 1920, 1080)] }
    }

    #[test]
    fn stay_inside_and_cross_adjacent() {
        let w = two_monitors();
        let mut f = Fishes::spawn(11, 8, (100.0, 100.0, 1800.0, 1000.0));
        let mut crossed = false;
        for k in 0..30 * 240 {
            step(&mut f, &w, k as f32 / 30.0, 1.0 / 30.0);
            for i in 0..f.len() {
                let (x, y) = (f.sx[i * MAX_SEG], f.sy[i * MAX_SEG]);
                assert!(w.contains(x, y), "balik {i} dunya disinda: {x},{y}");
                crossed |= x >= 1920.0;
            }
        }
        assert!(crossed, "hicbir balik bitisik monitore gecmedi");
    }

    #[test]
    fn avoid_each_other() {
        // Üst üste doğan iki balık birbirinden ayrılır.
        let w = World { rects: vec![(0, 0, 3000, 2000)] };
        let mut f = Fishes::spawn(5, 2, (1500.0, 1000.0, 1500.1, 1000.1));
        for k in 0..30 * 30 {
            step(&mut f, &w, k as f32 / 30.0, 1.0 / 30.0);
        }
        let d = ((f.sx[0] - f.sx[MAX_SEG]).powi(2) + (f.sy[0] - f.sy[MAX_SEG]).powi(2)).sqrt();
        assert!(d > 40.0, "balıklar ayrılmadı: {d}");
    }

    #[test]
    fn deterministic() {
        let w = two_monitors();
        let run = || {
            let mut f = Fishes::spawn(2, 4, (100.0, 100.0, 900.0, 900.0));
            for k in 0..300 {
                step(&mut f, &w, k as f32 / 30.0, 1.0 / 30.0);
            }
            f.sx
        };
        assert_eq!(run(), run());
    }
}
