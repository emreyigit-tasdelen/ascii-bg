//! Yıldız sahnesi: alan shader'da dünya koordinatından türer; CPU'da kayan yıldız/kuyruklu yıldız
//! olayları (Poisson) dünya koordinatında yürür, monitör sınırında kesintisiz.

use super::aquarium::VEC4_PER_FISH;
use super::Scene;
use crate::rng::Rng;
use crate::world::World;

const MAX_METEORS: usize = 4;
const SHOOT_RATE: f32 = 1.0 / 14.0; // olay/sn
const COMET_RATE: f32 = 1.0 / 90.0;

#[derive(Clone, Copy, Debug)]
struct Meteor {
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    age: f32,
    life: f32,
    comet: bool,
}

pub struct StarsScene {
    rng: Rng,
    meteors: Vec<Meteor>,
    /// Hata ayıklama: `ASCIIBG_STARS_RATE` olay hızı çarpanı (varsayılan 1).
    rate: f32,
}

impl StarsScene {
    pub fn new(seed: u64) -> Self {
        Self { rng: Rng::new(seed ^ 0x57A2_5CE5), meteors: Vec::with_capacity(MAX_METEORS),
            rate: std::env::var("ASCIIBG_STARS_RATE").ok().and_then(|v| v.parse().ok()).unwrap_or(1.0),
        }
    }

    fn spawn(&mut self, world: &World, comet: bool) {
        let Some(b) = world.bounds() else { return };
        if self.meteors.len() >= MAX_METEORS {
            return;
        }
        let r = &mut self.rng;
        // Üst kenardan ya da sol/sağdan başlayıp çapraz iner; başlangıç dünya üst bandında.
        let x = b.0 as f32 + r.next_f32() * b.2 as f32;
        let y = b.1 as f32 + r.next_f32() * b.3 as f32 * 0.4;
        let ang = (0.25 + 0.5 * r.next_f32()) * if r.next_f32() < 0.5 { 1.0 } else { -1.0 } + std::f32::consts::FRAC_PI_2;
        let (speed, life) = if comet { (110.0 + 60.0 * r.next_f32(), 30.0) } else { (1100.0 + 600.0 * r.next_f32(), 0.9 + 0.5 * r.next_f32()) };
        self.meteors.push(Meteor { x, y, vx: ang.cos() * speed, vy: ang.sin() * speed, age: 0.0, life, comet });
    }
}

impl Scene for StarsScene {
    fn step(&mut self, dt: f32, world: &World) {
        // Poisson: dt içinde en az bir olay olasılığı 1 - exp(-λ dt).
        if self.rng.next_f32() < 1.0 - (-SHOOT_RATE * self.rate * dt).exp() {
            self.spawn(world, false);
        }
        if self.rng.next_f32() < 1.0 - (-COMET_RATE * self.rate * dt).exp() {
            self.spawn(world, true);
        }
        for m in self.meteors.iter_mut() {
            m.x += m.vx * dt;
            m.y += m.vy * dt;
            m.age += dt;
        }
        self.meteors.retain(|m| m.age < m.life);
    }

    fn name(&self) -> &'static str {
        "stars"
    }

    /// Meteor başına VEC4_PER_FISH vec4 adımı; ilk ikisi kullanılır: (x,y,vx,vy), (yaş,ömür,tür,_).
    fn pack(&self, out: &mut [f32]) -> u32 {
        for (i, m) in self.meteors.iter().enumerate() {
            let o = i * VEC4_PER_FISH * 4;
            out[o..o + 8].copy_from_slice(&[m.x, m.y, m.vx, m.vy, m.age, m.life, m.comet as u8 as f32, 0.0]);
        }
        self.meteors.len() as u32
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn events_follow_poisson_rate_and_expire() {
        let w = World { rects: vec![(0, 0, 1920, 1080), (1920, 0, 1920, 1080)] };
        let mut s = StarsScene::new(7);
        let mut seen = 0;
        let mut prev = 0usize;
        for _ in 0..(30 * 1800) {
            s.step(1.0 / 30.0, &w);
            let n = s.meteors.len();
            if n > prev {
                seen += n - prev;
            }
            prev = n;
            assert!(n <= MAX_METEORS);
        }
        // 30 dk'da ≈ 128 kayan + 20 kuyruklu beklenir (kuyruklular uzun yaşar, üst sınır etkisi var).
        assert!((70..230).contains(&seen), "olay sayısı {seen}");
    }

    #[test]
    fn deterministic_and_world_continuous() {
        let w = World { rects: vec![(0, 0, 1920, 1080), (1920, 0, 1920, 1080)] };
        let run = || {
            let mut s = StarsScene::new(3);
            for _ in 0..3000 {
                s.step(1.0 / 30.0, &w);
            }
            s.meteors.iter().map(|m| (m.x, m.y)).collect::<Vec<_>>()
        };
        assert_eq!(run(), run());
    }
}
