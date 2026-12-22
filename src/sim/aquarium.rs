//! Akvaryum sahnesi: balıklar (fish.rs) + yönlendirme (steering.rs). GPU'ya paketler.

use super::algae::{self, Algae};
use super::fish::{Fishes, MAX_SEG};
use super::{steering, Scene};
use crate::world::World;

pub const MAX_FISH: usize = 24;
/// Balık başına vec4: 7 (omurga çiftleri) + 2 (meta, vuruş/kuyruk/yüzgeç).
pub const VEC4_PER_FISH: usize = 9;
/// Paket uzunluğu (f32): MAX_FISH balık.
pub const FISH_LEN: usize = MAX_FISH * VEC4_PER_FISH * 4;
/// Toplam paket: balıklar sonra yosunlar.
pub const PACK_LEN: usize = FISH_LEN + algae::PACK_LEN;

pub struct AquariumScene {
    seed: u64,
    fishes: Option<Fishes>,
    algae: Option<Algae>,
    eating: bool,
    species: Option<u8>,
    density: f32,
    /// Canlıların doğduğu düzen; monitör eklenip çıkarılınca yeniden doğarlar.
    rects: Vec<crate::world::Rect>,
    t: f32,
    /// Kuyruk vuruş fazı (rad), balık başına; hıza bağlı frekansla birikir.
    phase: [f32; MAX_FISH],
}

impl AquariumScene {
    pub fn new(seed: u64) -> Self {
        Self { seed, fishes: None, algae: None, species: None, density: 1.0, rects: Vec::new(), eating: true, t: 0.0, phase: [0.0; MAX_FISH] }
    }
}

impl Scene for AquariumScene {
    fn set_options(&mut self, o: &super::SceneOpts) {
        self.eating = o.algae_eating;
        let sp = o.fish_species.checked_sub(1).map(|s| s as u8);
        let den = o.fish_density.clamp(0.2, 2.0);
        if sp != self.species || (den - self.density).abs() > 1e-3 {
            self.species = sp;
            self.density = den;
            self.fishes = None; // yeniden doğur (yosun korunur)
        }
    }

    fn step(&mut self, dt: f32, world: &World) {
        if self.rects != world.rects {
            self.rects.clone_from(&world.rects);
            self.fishes = None;
            self.algae = None; // kökler eski monitör tabanındaydı
        }
        if self.fishes.is_none() {
            let Some(b) = world.bounds() else { return };
            let n = (((6 + world.rects.len() * 4) as f32 * self.density).round() as usize).clamp(1, MAX_FISH);
            let area = (b.0 as f32 + 100.0, b.1 as f32 + 100.0, (b.0 + b.2) as f32 - 100.0, (b.1 + b.3) as f32 - 100.0);
            self.fishes = Some(Fishes::spawn_sp(self.seed, n, area, self.species));
            if self.algae.is_none() {
                self.algae = Some(Algae::spawn(self.seed, world));
            }
        }
        self.t += dt;
        if let Some(a) = self.algae.as_mut() {
            a.step(dt, self.t, self.fishes.as_ref());
            if let (true, Some(f)) = (self.eating, self.fishes.as_mut()) {
                a.eat(f, dt);
            }
        }
        if let Some(f) = self.fishes.as_mut() {
            steering::step(f, world, self.t, dt);
            for i in 0..f.len() {
                let g = &f.genomes[i];
                self.phase[i] = (self.phase[i] + g.beat_hz * (0.7 + f.speed[i] / g.length) * dt * std::f32::consts::TAU) % std::f32::consts::TAU;
            }
        }
    }

    fn name(&self) -> &'static str {
        "aquarium"
    }

    fn count(&self) -> u32 {
        self.fishes.as_ref().map_or(0, |f| f.len() as u32)
    }

    /// Düzen: balık başına [x0,y0,x1,y1] ×7, sonra [derinlik, uzunluk, segment, tür], [vuruş fazı, kuyruk oranı, yelpaze rad, yüzgeç ölçeği].
    fn pack(&self, out: &mut [f32]) -> u32 {
        let Some(f) = self.fishes.as_ref() else { return 0 };
        for i in 0..f.len() {
            let o = i * VEC4_PER_FISH * 4;
            let p = &mut out[o..o + VEC4_PER_FISH * 4];
            for j in 0..MAX_SEG {
                let k = i * MAX_SEG + j;
                // Kullanılmayan segmentler kuyruk ucunda sabit kalır.
                let kk = if j < f.genomes[i].segments { k } else { i * MAX_SEG + f.genomes[i].segments - 1 };
                p[j * 2] = f.sx[kk];
                p[j * 2 + 1] = f.sy[kk];
            }
            let g = &f.genomes[i];
            p[28..32].copy_from_slice(&[f.depth[i], g.length, g.segments as f32, g.species as f32]);
                        p[32..36].copy_from_slice(&[self.phase[i], g.tail_len, g.tail_fan_deg.to_radians(), g.fin_scale]);
        }
        // Yosunlar balık bölümünün ardına; sayılar tek değerde: balık | yosun << 8.
        let na = self.algae.as_ref().map_or(0, |a| a.pack(&mut out[FISH_LEN..]));
        f.len() as u32 | na << 8
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn packs_after_first_step() {
        let w = World { rects: vec![(0, 0, 1920, 1080)] };
        let mut s = AquariumScene::new(1);
        let mut buf = vec![0.0; PACK_LEN];
        assert_eq!(s.pack(&mut buf), 0);
        s.step(1.0 / 30.0, &w);
        let n = s.pack(&mut buf);
        assert_eq!(n & 255, 10);
        assert!(n >> 8 > 0, "yosun paketlendi");
        assert!(buf[29] >= 208.0 && buf[29] <= 546.0, "uzunluk meta'da");
        assert!(buf[0] >= 0.0 && buf[0] <= 1920.0);
    }

    #[test]
    fn respawns_when_monitors_change() {
        let one = World { rects: vec![(0, 0, 1920, 1080)] };
        let two = World { rects: vec![(-1920, 0, 1920, 1080), (0, 0, 1920, 1080)] };
        let mut s = AquariumScene::new(1);
        let mut buf = vec![0.0; PACK_LEN];
        s.step(1.0 / 30.0, &one);
        let a = s.pack(&mut buf);
        s.step(1.0 / 30.0, &two);
        let b = s.pack(&mut buf);
        assert!((b & 255) > (a & 255) && (b >> 8) > (a >> 8), "yeni monitör dolmalı");
        assert!(buf[FISH_LEN..].iter().any(|v| *v < -50.0), "sol monitörde yosun kökü olmalı");
        s.step(1.0 / 30.0, &one);
        assert_eq!(s.pack(&mut buf) & 255, a & 255);
    }
}
