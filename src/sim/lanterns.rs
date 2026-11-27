//! Uçan Çin fenerleri: Poisson doğum + festival dalgası, kaldırma + yükseklikle artan rüzgar.
//! Dünya koordinatı (px, y aşağı); monitörler arası kesintisiz.

use super::aquarium::VEC4_PER_FISH;
use super::Scene;
use crate::noise::vnoise;
use crate::rng::Rng;
use crate::world::World;

pub const MAX_LANTERNS: usize = 24;
const SPAWN_RATE: f32 = 1.0 / 5.0; // fener/sn
const FESTIVAL_RATE: f32 = 1.0 / 720.0; // ort. 12 dk'da bir dalga
const DRAG: f32 = 0.5;

#[derive(Clone, Copy, Debug)]
pub struct Lantern {
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub size: f32,
    pub aspect: f32,
    pub lift: f32,
    pub sway_amp: f32,
    pub sway_hz: f32,
    pub flame_hz: f32,
    pub flame_depth: f32,
    pub life: f32,
    pub age: f32,
    pub z: f32,
    pub noise: f32,
}

/// Yatay rüzgar hızı (px/sn). `h`: 0 alt .. 1 üst; yükseldikçe kuvvetlenir.
pub fn wind(h: f32, t: f32, noise: f32) -> f32 {
    let n = vnoise(noise + h * 3.0, t * 0.05) - 0.5;
    n * 2.0 * (12.0 + 70.0 * h.clamp(0.0, 1.0))
}

pub struct LanternsScene {
    rng: Rng,
    pub l: Vec<Lantern>,
    t: f32,
    /// Festival dalgasında kalan doğum sayısı ve aralığı.
    burst_left: u32,
    burst_gap: f32,
    burst_timer: f32,
}

impl LanternsScene {
    pub fn new(seed: u64) -> Self {
        Self { rng: Rng::new(seed ^ 0x001A_27E5), l: Vec::with_capacity(MAX_LANTERNS), t: 0.0, burst_left: 0, burst_gap: 0.0, burst_timer: 0.0 }
    }

    fn spawn(&mut self, world: &World) {
        let Some(b) = world.bounds() else { return };
        if self.l.len() >= MAX_LANTERNS {
            return;
        }
        let r = &mut self.rng;
        let range = |r: &mut Rng, lo: f32, hi: f32| lo + (hi - lo) * r.next_f32();
        let size = range(r, 60.0, 180.0);
        let x = b.0 as f32 + r.next_f32() * b.2 as f32;
        let lift = range(r, 20.0, 45.0);
        self.l.push(Lantern {
            x,
            y: (b.1 + b.3) as f32 + size,
            vx: 0.0,
            vy: -lift * 0.5,
            size,
            aspect: range(r, 1.1, 1.5),
            lift,
            sway_amp: range(r, 2.0, 8.0).to_radians(),
            sway_hz: range(r, 0.2, 0.6),
            flame_hz: range(r, 3.0, 9.0),
            flame_depth: range(r, 0.1, 0.35),
            life: range(r, 90.0, 240.0),
            age: 0.0,
            z: r.next_f32(),
            noise: range(r, 0.0, 500.0),
        });
    }
}

impl Scene for LanternsScene {
    fn step(&mut self, dt: f32, world: &World) {
        let Some(b) = world.bounds() else { return };
        self.t += dt;
        if self.rng.next_f32() < 1.0 - (-SPAWN_RATE * dt).exp() {
            self.spawn(world);
        }
        if self.burst_left == 0 && self.rng.next_f32() < 1.0 - (-FESTIVAL_RATE * dt).exp() {
            self.burst_left = 15 + (self.rng.next_u64() % 26) as u32;
            self.burst_gap = 0.3 + self.rng.next_f32() * 0.4; // birkaç saniyeye yayılır
        }
        if self.burst_left > 0 {
            self.burst_timer += dt;
            while self.burst_timer >= self.burst_gap && self.burst_left > 0 {
                self.burst_timer -= self.burst_gap;
                self.burst_left -= 1;
                self.spawn(world);
            }
        }
        let (top, hgt) = (b.1 as f32, b.3 as f32);
        let t = self.t;
        for q in self.l.iter_mut() {
            let h = ((top + hgt - q.y) / hgt).clamp(0.0, 1.0);
            let w = wind(h, t, q.noise);
            // Kaldırma sürükleme ile dengelenir; rüzgar yatay hızı çeker.
            q.vy += (-q.lift - DRAG * q.vy) * dt;
            q.vx += (w - q.vx) * 0.8 * dt;
            q.x += q.vx * dt;
            q.y += q.vy * dt;
            q.age += dt;
        }
        // Ömür bitti ya da dünya üstünden çıktı → kaybolur.
        self.l.retain(|q| q.age < q.life && q.y > top - q.size * 2.0);
    }

    fn name(&self) -> &'static str {
        "lanterns"
    }

    fn count(&self) -> u32 {
        self.l.len() as u32
    }

    /// Fener başına VEC4_PER_FISH adımı; ilk ikisi: (x,y,boyut,oran), (sönme çarpanı, alev fazı, z, eğim).
    fn pack(&self, out: &mut [f32]) -> u32 {
        for (i, q) in self.l.iter().enumerate() {
            let o = i * VEC4_PER_FISH * 4;
            // Doğuş ve ömür sonunda yavaş sönme.
            let fade = (q.age / 4.0).min(1.0) * ((q.life - q.age) / 6.0).clamp(0.0, 1.0);
            let flame = (q.age * q.flame_hz * std::f32::consts::TAU + q.noise).sin() * 0.6
                + (q.age * q.flame_hz * 2.3 + q.noise * 1.7).sin() * 0.4;
            let tilt = q.sway_amp * (q.age * q.sway_hz * std::f32::consts::TAU + q.noise).sin();
            out[o..o + 8].copy_from_slice(&[q.x, q.y, q.size, q.aspect, fade, 1.0 + q.flame_depth * flame, q.z, tilt]);
        }
        self.l.len() as u32
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn w() -> World {
        World { rects: vec![(0, 0, 1920, 1080), (1920, 0, 1920, 1080)] }
    }

    #[test]
    fn wind_stronger_with_height() {
        let mean = |h: f32| (0..400).map(|i| wind(h, i as f32 * 0.7, 3.0).abs()).sum::<f32>() / 400.0;
        assert!(mean(0.9) > 2.0 * mean(0.05), "üst {} alt {}", mean(0.9), mean(0.05));
    }

    #[test]
    fn lanterns_rise_expire_and_cap() {
        let mut s = LanternsScene::new(5);
        let world = w();
        let mut peak = 0;
        for _ in 0..(30 * 600) {
            s.step(1.0 / 30.0, &world);
            peak = peak.max(s.l.len());
            assert!(s.l.len() <= MAX_LANTERNS);
            for q in &s.l {
                assert!(q.age < q.life + 0.1);
            }
        }
        assert!(peak > 5, "fener doğmadı: {peak}");
        // Doğum noktasından yukarı çıkmış fener var.
        assert!(s.l.iter().any(|q| q.y < 1080.0), "hiç yükselmedi");
    }

    #[test]
    fn deterministic() {
        let run = || {
            let mut s = LanternsScene::new(9);
            for _ in 0..3000 {
                s.step(1.0 / 30.0, &w());
            }
            s.l.iter().map(|q| (q.x, q.y)).collect::<Vec<_>>()
        };
        assert_eq!(run(), run());
    }

    #[test]
    fn crosses_monitors_via_wind() {
        let mut s = LanternsScene::new(2);
        let world = w();
        let mut xs = (f32::MAX, f32::MIN);
        for _ in 0..(30 * 300) {
            s.step(1.0 / 30.0, &world);
            for q in &s.l {
                xs = (xs.0.min(q.x), xs.1.max(q.x));
            }
        }
        assert!(xs.1 - xs.0 > 1500.0, "fenerler geniş dağıldı: {xs:?}");
    }
}
