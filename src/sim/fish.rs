//! Balık genomu ve omurga zinciri (lider-takipçi). SoA; tamponlar açılışta ayrılır.

use crate::rng::Rng;

pub const MAX_SEG: usize = 14;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Personality {
    Glider,
    Darter,
    Roamer,
}

#[derive(Clone, Debug)]
pub struct FishGenome {
    pub species: u8,
    pub length: f32,
    pub profile: [f32; 6],
    pub segments: usize,
    pub tail_len: f32,
    pub tail_fan_deg: f32,
    pub fin_scale: f32,
    pub pattern_scale: f32,
    pub pattern_colors: u8,
    pub beat_hz: f32,
    pub personality: Personality,
    pub noise_offset: [f32; 2],
}

fn range(r: &mut Rng, lo: f32, hi: f32) -> f32 {
    lo + (hi - lo) * r.next_f32()
}

impl FishGenome {
    /// Aralıklar: docs/scenes/aquarium.md. Yalnız verilen akıştan türer.
    pub fn random(r: &mut Rng) -> Self {
        Self::random_sp(r, None)
    }

    /// `forced`: tek tür (0-7); akış tüketimi karışıkla aynı kalır.
    pub fn random_sp(r: &mut Rng, forced: Option<u8>) -> Self {
        let species = (r.next_u64() % 8) as u8; // 0-3 koi, 4-6 japon, 7 beta
        let species = forced.map_or(species, |s| s.min(7));
        let base = [0.35, 0.8, 1.0, 0.9, 0.55, 0.25];
        let mut profile = base;
        for p in profile.iter_mut() {
            *p *= range(r, 0.75, 1.25);
        }
        let pick = r.next_f32();
        let personality = if pick < 0.45 {
            Personality::Glider
        } else if pick < 0.75 {
            Personality::Darter
        } else {
            Personality::Roamer
        };
        Self {
            species,
            length: range(r, 208.0, 546.0), // x1.3
            profile,
            segments: 10 + (r.next_u64() % 5) as usize,
            tail_len: range(r, 0.25, 0.6),
            tail_fan_deg: range(r, 20.0, 70.0),
            fin_scale: range(r, 0.7, 1.3),
            pattern_scale: range(r, 2.0, 6.0),
            pattern_colors: 2 + (r.next_u64() % 3) as u8,
            beat_hz: range(r, 0.8, 2.2),
            personality,
            noise_offset: [range(r, 0.0, 1000.0), range(r, 0.0, 1000.0)],
        }
    }
}

/// Balık topluluğu, SoA. Omurga noktaları düz tamponda: `i * MAX_SEG + j`, j=0 baş.
pub struct Fishes {
    pub genomes: Vec<FishGenome>,
    pub sx: Vec<f32>,
    pub sy: Vec<f32>,
    pub heading: Vec<f32>,
    pub speed: Vec<f32>,
    pub depth: Vec<f32>,
    /// Açlık 0..1; yosun yeme açıkken dolar. Hedef: yosun ucu (dünya px).
    pub hunger: Vec<f32>,
    pub target: Vec<Option<(f32, f32)>>,
}

impl Fishes {
    /// `n` balık; her biri kendi alt akışından, `area` içinde rastgele yerleşir.
    pub fn spawn(seed: u64, n: usize, area: (f32, f32, f32, f32)) -> Self {
        Self::spawn_sp(seed, n, area, None)
    }

    /// `forced`: hepsi aynı tür (None = karışık).
    pub fn spawn_sp(seed: u64, n: usize, area: (f32, f32, f32, f32), forced: Option<u8>) -> Self {
        let root = Rng::new(seed);
        let mut f = Self {
            genomes: Vec::with_capacity(n),
            sx: vec![0.0; n * MAX_SEG],
            sy: vec![0.0; n * MAX_SEG],
            heading: vec![0.0; n],
            speed: vec![0.0; n],
            depth: vec![0.0; n],
            hunger: vec![0.0; n],
            target: vec![None; n],
        };
        for i in 0..n {
            let mut r = root.split(i as u64 + 1);
            let g = FishGenome::random_sp(&mut r, forced);
            let hx = range(&mut r, area.0, area.2);
            let hy = range(&mut r, area.1, area.3);
            let h = range(&mut r, 0.0, std::f32::consts::TAU);
            f.heading[i] = h;
            f.depth[i] = r.next_f32();
            f.hunger[i] = r.next_f32() * 0.5;
            let seg = g.length / g.segments as f32;
            for j in 0..g.segments {
                f.sx[i * MAX_SEG + j] = hx - h.cos() * seg * j as f32;
                f.sy[i * MAX_SEG + j] = hy - h.sin() * seg * j as f32;
            }
            f.genomes.push(g);
        }
        f
    }

    pub fn len(&self) -> usize {
        self.genomes.len()
    }

    pub fn seg_len(&self, i: usize) -> f32 {
        self.genomes[i].length / self.genomes[i].segments as f32
    }

    /// Başı `speed*dt` ilerletir; her takipçi segment, öncekine sabit uzaklıkta kalır.
    pub fn step(&mut self, dt: f32) {
        for i in 0..self.len() {
            let o = i * MAX_SEG;
            let (c, s) = (self.heading[i].cos(), self.heading[i].sin());
            self.sx[o] += c * self.speed[i] * dt;
            self.sy[o] += s * self.speed[i] * dt;
            let seg = self.seg_len(i);
            for j in 1..self.genomes[i].segments {
                let (dx, dy) = (self.sx[o + j] - self.sx[o + j - 1], self.sy[o + j] - self.sy[o + j - 1]);
                let d = (dx * dx + dy * dy).sqrt().max(1e-6);
                self.sx[o + j] = self.sx[o + j - 1] + dx / d * seg;
                self.sy[o + j] = self.sy[o + j - 1] + dy / d * seg;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn genome_in_ranges() {
        let mut r = Rng::new(9);
        for _ in 0..200 {
            let g = FishGenome::random(&mut r);
            assert!((208.0..=546.0).contains(&g.length));
            assert!((10..=14).contains(&g.segments));
            assert!((0.8..=2.2).contains(&g.beat_hz));
            assert!((2..=4).contains(&g.pattern_colors));
        }
    }

    #[test]
    fn segment_length_preserved() {
        let mut f = Fishes::spawn(3, 6, (0.0, 0.0, 1920.0, 1080.0));
        for i in 0..f.len() {
            f.speed[i] = 120.0;
        }
        for k in 0..300 {
            for i in 0..f.len() {
                f.heading[i] += 0.05 * ((k as f32) * 0.1).sin(); // dönüşler
            }
            f.step(1.0 / 30.0);
        }
        for i in 0..f.len() {
            let seg = f.seg_len(i);
            for j in 1..f.genomes[i].segments {
                let o = i * MAX_SEG + j;
                let d = ((f.sx[o] - f.sx[o - 1]).powi(2) + (f.sy[o] - f.sy[o - 1]).powi(2)).sqrt();
                assert!((d - seg).abs() < 1e-2 * seg, "fish {i} seg {j}: {d} vs {seg}");
            }
        }
    }

    #[test]
    fn same_seed_same_fish() {
        let a = Fishes::spawn(42, 5, (0.0, 0.0, 800.0, 600.0));
        let b = Fishes::spawn(42, 5, (0.0, 0.0, 800.0, 600.0));
        assert_eq!(a.sx, b.sx);
        assert_eq!(a.genomes[3].length, b.genomes[3].length);
        let c = Fishes::spawn(43, 5, (0.0, 0.0, 800.0, 600.0));
        assert_ne!(a.sx, c.sx);
    }
}
