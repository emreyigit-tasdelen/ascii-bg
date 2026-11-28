//! Yosun: monitör alt kenarından köklenen verlet zincirleri; akıntı gürültüsü ve yakın balık dalgasıyla salınır.

use super::fish::{Fishes, MAX_SEG};
use crate::noise::vnoise;
use crate::rng::Rng;
use crate::world::World;

pub const SEG: usize = 10;
pub const MAX_CHAINS: usize = 24;
/// Zincir başına vec4: SEG nokta çifti.
pub const VEC4_PER_CHAIN: usize = SEG / 2;
pub const PACK_LEN: usize = MAX_CHAINS * VEC4_PER_CHAIN * 4;

pub struct Algae {
    n: usize,
    x: Vec<f32>,
    y: Vec<f32>,
    px: Vec<f32>,
    py: Vec<f32>,
    seg_len: Vec<f32>,
    phase: Vec<f32>,
    /// Canlı segment sayısı (ısırılınca azalır, zamanla geri büyür).
    alive: Vec<usize>,
    regrow: Vec<f32>,
}

impl Algae {
    /// Her monitörün alt kenarında rastgele köklenmiş zincirler.
    pub fn spawn(seed: u64, world: &World) -> Self {
        let root = Rng::new(seed ^ 0xA1_6AE5);
        let per = (MAX_CHAINS / world.rects.len().max(1)).min(8);
        let n = (per * world.rects.len()).min(MAX_CHAINS);
        let mut a = Self { n, x: vec![0.0; n * SEG], y: vec![0.0; n * SEG], px: vec![0.0; n * SEG], py: vec![0.0; n * SEG], seg_len: vec![0.0; n], phase: vec![0.0; n], alive: vec![SEG; n], regrow: vec![0.0; n] };
        for c in 0..n {
            let mut r = root.split(c as u64 + 1);
            let rect = world.rects[c % world.rects.len()];
            let rx = rect.0 as f32 + 40.0 + r.next_f32() * (rect.2 as f32 - 80.0);
            let ry = (rect.1 + rect.3) as f32 - 1.0;
            a.seg_len[c] = 1.5 * (16.0 + r.next_f32() * 18.0);
            a.phase[c] = r.next_f32() * 100.0;
            for j in 0..SEG {
                let k = c * SEG + j;
                a.x[k] = rx;
                a.y[k] = ry - a.seg_len[c] * j as f32;
                a.px[k] = a.x[k];
                a.py[k] = a.y[k];
            }
        }
        a
    }

    #[cfg(test)]
    pub fn len(&self) -> usize {
        self.n
    }

    pub fn step(&mut self, dt: f32, t: f32, fish: Option<&Fishes>) {
        for c in 0..self.n {
            let o = c * SEG;
            let (rx, ry) = (self.x[o], self.y[o]);
            let sl = self.seg_len[c];
            for j in 1..SEG {
                let k = o + j;
                let f = j as f32 / SEG as f32;
                // Akıntı: yavaş gürültü, uca doğru güçlü.
                let cur = (vnoise(self.phase[c] + t * 0.25, self.y[k] * 0.004) - 0.5) * 420.0 * f;
                let mut ax = cur;
                let mut ay = 0.0;
                // Dikliğe dönüş yayı (esneklik): düğüm, köke göre düz yukarı dinlenme konumuna çekilir.
                ax += (rx - self.x[k]) * 14.0 * (1.0 - f * 0.6);
                ay += (ry - sl * j as f32 - self.y[k]) * 14.0 * (1.0 - f * 0.6);
                // Yakın balık dalgası: baş çevresinde dışa itme.
                if let Some(fs) = fish {
                    for i in 0..fs.len() {
                        let (dx, dy) = (self.x[k] - fs.sx[i * MAX_SEG], self.y[k] - fs.sy[i * MAX_SEG]);
                        let d2 = dx * dx + dy * dy;
                        let rad = fs.genomes[i].length * 0.7;
                        if d2 < rad * rad && d2 > 1.0 {
                            let d = d2.sqrt();
                            let w = (1.0 - d / rad) * fs.speed[i] * 6.0;
                            ax += dx / d * w;
                            ay += dy / d * w * 0.3;
                        }
                    }
                }
                let (vx, vy) = ((self.x[k] - self.px[k]) * 0.94, (self.y[k] - self.py[k]) * 0.94);
                self.px[k] = self.x[k];
                self.py[k] = self.y[k];
                self.x[k] += vx + ax * dt * dt;
                self.y[k] += vy + ay * dt * dt;
            }
            // Uzunluk kısıtı (köke doğru), birkaç yineleme.
            for _ in 0..3 {
                for j in 1..SEG {
                    let (a, b) = (o + j - 1, o + j);
                    let (dx, dy) = (self.x[b] - self.x[a], self.y[b] - self.y[a]);
                    let d = (dx * dx + dy * dy).sqrt().max(1e-6);
                    self.x[b] = self.x[a] + dx / d * sl;
                    self.y[b] = self.y[a] + dy / d * sl;
                }
            }
        }
    }

    /// Yeme: acıkan balık en yakın canlı uca gider, ısırır (segment azalır); zincirler yeniden büyür.
    pub fn eat(&mut self, fish: &mut Fishes, dt: f32) {
        for c in 0..self.n {
            if self.alive[c] < SEG {
                self.regrow[c] += dt;
                if self.regrow[c] > 10.0 {
                    self.regrow[c] = 0.0;
                    self.alive[c] += 1;
                }
            }
        }
        for i in 0..fish.len() {
            fish.hunger[i] = (fish.hunger[i] + dt / 40.0).min(1.0);
            if fish.hunger[i] < 0.6 {
                fish.target[i] = None;
                continue;
            }
            let (hx, hy) = (fish.sx[i * MAX_SEG], fish.sy[i * MAX_SEG]);
            let mut best: Option<(usize, f32)> = None;
            for c in 0..self.n {
                if self.alive[c] <= 4 {
                    continue;
                }
                let k = c * SEG + self.alive[c] - 1;
                let d2 = (self.x[k] - hx).powi(2) + (self.y[k] - hy).powi(2);
                if best.is_none_or(|b| d2 < b.1) {
                    best = Some((c, d2));
                }
            }
            let Some((c, d2)) = best else {
                fish.target[i] = None;
                continue;
            };
            let k = c * SEG + self.alive[c] - 1;
            fish.target[i] = Some((self.x[k], self.y[k]));
            if d2 < 70.0 * 70.0 {
                self.alive[c] -= 2;
                self.regrow[c] = 0.0;
                fish.hunger[i] = 0.0;
                fish.target[i] = None;
            }
        }
    }

    /// Düzen: zincir başına SEG (x,y) çifti. Yazılan zincir sayısını döner.
    pub fn pack(&self, out: &mut [f32]) -> u32 {
        for c in 0..self.n {
            for j in 0..SEG {
                // Isırılmış uç: kalan noktalar son canlı noktada toplanır (zincir kısalır).
                let jj = j.min(self.alive[c] - 1);
                out[c * SEG * 2 + j * 2] = self.x[c * SEG + jj];
                out[c * SEG * 2 + j * 2 + 1] = self.y[c * SEG + jj];
            }
        }
        self.n as u32
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rooted_and_length_preserved() {
        let w = World { rects: vec![(0, 0, 1920, 1080), (1920, 0, 1920, 1080)] };
        let mut a = Algae::spawn(1, &w);
        let roots: Vec<(f32, f32)> = (0..a.len()).map(|c| (a.x[c * SEG], a.y[c * SEG])).collect();
        for k in 0..600 {
            a.step(1.0 / 30.0, k as f32 / 30.0, None);
        }
        for (c, root) in roots.iter().enumerate() {
            assert_eq!((a.x[c * SEG], a.y[c * SEG]), *root, "kök sabit");
            for j in 1..SEG {
                let (p, q) = (c * SEG + j - 1, c * SEG + j);
                let d = ((a.x[q] - a.x[p]).powi(2) + (a.y[q] - a.y[p]).powi(2)).sqrt();
                assert!((d - a.seg_len[c]).abs() < 0.05 * a.seg_len[c]);
            }
            assert!(a.y[c * SEG + SEG - 1] < root.1, "uç köke göre yukarıda");
        }
    }

    #[test]
    fn sways_with_current() {
        let w = World { rects: vec![(0, 0, 1920, 1080)] };
        let mut a = Algae::spawn(2, &w);
        let x0 = a.x[SEG - 1];
        let mut moved = false;
        for k in 0..300 {
            a.step(1.0 / 30.0, k as f32 / 30.0, None);
            moved |= (a.x[SEG - 1] - x0).abs() > 3.0;
        }
        assert!(moved, "uç salınmadı");
    }
}

#[cfg(test)]
mod eat_tests {
    use super::*;

    #[test]
    fn hungry_fish_bites_then_regrows() {
        let w = World { rects: vec![(0, 0, 1920, 1080)] };
        let mut a = Algae::spawn(3, &w);
        let mut f = Fishes::spawn(3, 1, (0.0, 0.0, 10.0, 10.0));
        f.hunger[0] = 1.0;
        // Balığı bir yosun ucuna yerleştir.
        let k = SEG - 1;
        f.sx[0] = a.x[k];
        f.sy[0] = a.y[k];
        a.eat(&mut f, 1.0 / 30.0);
        assert_eq!(a.alive[0], SEG - 2, "ısırık segmenti azaltmalı");
        assert!(f.hunger[0] < 0.1);
        for _ in 0..(21 * 30) {
            a.eat(&mut f, 1.0 / 30.0);
        }
        assert_eq!(a.alive[0], SEG, "yeniden büyümeli");
    }
}
