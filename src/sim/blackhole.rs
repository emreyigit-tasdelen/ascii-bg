//! Karadelik genomu: her açılışta rastgele (tohumdan), tamamı shader'a uniform olarak gider.

use crate::config::BlackholeCfg;
use crate::rng::Rng;

#[derive(Debug, Clone, PartialEq)]
pub struct Genome {
    /// Gölge yarıçapı: ekran kısa kenarının oranı.
    pub shadow: f32,
    /// Dönüş yönü ±1.
    pub dir: f32,
    /// Diskin ekrandaki yassılığı: cos(eğim yüzü-dik açısı); eğim 70°–85° → 0.34–0.09.
    pub flat: f32,
    pub r_in: f32,
    pub r_out: f32,
    pub turb: f32,
    /// 0 sıcak, 1 mavi-beyaz, 2 mor.
    pub palette: u32,
    /// Jet uzunluğu (R_s); 0 = yok.
    pub jet: f32,
}

impl Genome {
    pub fn from_seed(seed: u64, cfg: &BlackholeCfg) -> Self {
        let mut r = Rng::new(seed ^ 0xB1AC_480E);
        let _ = r.next_f32();
        let shadow = 0.10; // gölge yarıçapı / monitör genişliği (çap = genişliğin 1/5)
        let _ = r.next_f32();
        let dir = -1.0; // yaklaşan (parlak) taraf sağda, videodaki gibi
        let tilt = (70.0 + 15.0 * r.next_f32()).to_radians();
        let r_in = 1.5 + 0.7 * r.next_f32();
        let r_out = 4.0 + 3.0 * r.next_f32();
        let turb = (r.next_u64() % 10_000) as f32 * 0.37;
        let pal_roll = r.next_f32();
        let jet_roll = r.next_f32();
        let jet_len = 3.0 + 5.0 * r.next_f32();
        let palette = match cfg.palette.as_str() {
            "fire" => 0,
            "blue" => 1,
            "purple" => 2,
            "random" => (pal_roll * 4.0) as u32 % 4,
            _ => 3, // gargantua (varsayılan)
        };
        let jet_on = match cfg.jet.as_str() {
            "on" => true,
            "off" => false,
            _ => jet_roll < 0.35,
        };
        Self { shadow, dir, flat: tilt.cos(), r_in, r_out, turb, palette, jet: if jet_on { jet_len } else { 0.0 } }
    }

    /// Shader uniform'ları: b = (shadow, dir, flat, turb), c = (r_in, r_out, palette, jet).
    pub fn params(&self) -> [[f32; 4]; 2] {
        [[self.shadow, self.dir, self.flat, self.turb], [self.r_in, self.r_out, self.palette as f32, self.jet]]
    }
}

/// Poisson olayları: madde akıntısı (ort. 90 sn), parlama + şok halkası (ort. 6 dk).
const STREAM_MEAN: f32 = 90.0;
const FLARE_MEAN: f32 = 360.0;
const STREAM_LIFE: f32 = 14.0;
const FLARE_LIFE: f32 = 7.0;

pub struct BlackholeScene {
    rng: Rng,
    next_stream: f32,
    next_flare: f32,
    stream_age: f32,
    flare_age: f32,
}

fn gap(rng: &mut Rng, mean: f32) -> f32 {
    -(1.0 - rng.next_f32()).max(1e-6).ln() * mean
}

impl BlackholeScene {
    pub fn new(seed: u64) -> Self {
        let mut rng = Rng::new(seed ^ 0x00E7_E475);
        let next_stream = gap(&mut rng, STREAM_MEAN).clamp(8.0, 20.0); // ilk akıntı erken görünsün
        let next_flare = gap(&mut rng, FLARE_MEAN);
        Self { rng, next_stream, next_flare, stream_age: -1.0, flare_age: -1.0 }
    }
}

impl super::Scene for BlackholeScene {
    fn step(&mut self, dt: f32, _world: &crate::world::World) {
        self.next_stream -= dt;
        self.next_flare -= dt;
        if self.stream_age >= 0.0 {
            self.stream_age += dt;
            if self.stream_age > STREAM_LIFE {
                self.stream_age = -1.0;
            }
        } else if self.next_stream <= 0.0 {
            self.stream_age = 0.0;
            self.next_stream = gap(&mut self.rng, STREAM_MEAN) + STREAM_LIFE;
        }
        if self.flare_age >= 0.0 {
            self.flare_age += dt;
            if self.flare_age > FLARE_LIFE {
                self.flare_age = -1.0;
            }
        } else if self.next_flare <= 0.0 {
            self.flare_age = 0.0;
            self.next_flare = gap(&mut self.rng, FLARE_MEAN) + FLARE_LIFE;
        }
    }

    fn name(&self) -> &'static str {
        "blackhole"
    }

    fn events(&self) -> [f32; 2] {
        [self.stream_age, self.flare_age]
    }
}

#[cfg(test)]
mod tests {
    use crate::sim::Scene;
    use crate::world::World;
    use super::*;

    #[test]
    fn deterministic_and_in_range() {
        let cfg = BlackholeCfg::default();
        assert_eq!(Genome::from_seed(7, &cfg), Genome::from_seed(7, &cfg));
        for s in 0..200u64 {
            let g = Genome::from_seed(s, &cfg);
            assert!((g.shadow - 0.10).abs() < 1e-6);
            assert!((0.08..=0.35).contains(&g.flat));
            assert!((1.5..=2.2).contains(&g.r_in) && (4.0..=7.0).contains(&g.r_out));
            assert!(g.palette < 4);
            assert!(g.jet == 0.0 || (3.0..=8.0).contains(&g.jet));
        }
    }

    #[test]
    fn config_overrides() {
        let cfg = BlackholeCfg { palette: "purple".into(), jet: "on".into(), ..BlackholeCfg::default() };
        for s in 0..20u64 {
            let g = Genome::from_seed(s, &cfg);
            assert_eq!(g.palette, 2);
            assert!(g.jet > 0.0);
        }
    }

    #[test]
    fn events_fire_and_expire() {
        let w = World { rects: vec![] };
        let mut sc = BlackholeScene::new(3);
        let (mut streams, mut flares, mut prev) = (0, 0, [-1.0f32; 2]);
        for _ in 0..(30 * 3600 * 3) {
            sc.step(1.0 / 30.0, &w);
            let e = sc.events();
            if e[0] >= 0.0 && prev[0] < 0.0 {
                streams += 1;
            }
            if e[1] >= 0.0 && prev[1] < 0.0 {
                flares += 1;
            }
            assert!(e[0] <= STREAM_LIFE + 0.1 && e[1] <= FLARE_LIFE + 0.1);
            prev = e;
        }
        // 3 saatte: akıntı ~ 3*3600/(90+14) ≈ 100, parlama ~ 3*3600/(360+7) ≈ 29 (geniş tolerans).
        assert!((60..=140).contains(&streams), "streams {streams}");
        assert!((12..=50).contains(&flares), "flares {flares}");
    }

    #[test]
    fn events_deterministic() {
        let w = World { rects: vec![] };
        let (mut a, mut b) = (BlackholeScene::new(9), BlackholeScene::new(9));
        for _ in 0..5000 {
            a.step(0.033, &w);
            b.step(0.033, &w);
            assert_eq!(a.events(), b.events());
        }
    }
}
