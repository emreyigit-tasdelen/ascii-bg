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
        let shadow = 0.10 + 0.10 * r.next_f32();
        let dir = if r.next_f32() < 0.5 { -1.0 } else { 1.0 };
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
            _ => (pal_roll * 3.0) as u32 % 3,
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deterministic_and_in_range() {
        let cfg = BlackholeCfg::default();
        assert_eq!(Genome::from_seed(7, &cfg), Genome::from_seed(7, &cfg));
        for s in 0..200u64 {
            let g = Genome::from_seed(s, &cfg);
            assert!((0.10..=0.20).contains(&g.shadow));
            assert!((0.08..=0.35).contains(&g.flat));
            assert!((1.5..=2.2).contains(&g.r_in) && (4.0..=7.0).contains(&g.r_out));
            assert!(g.palette < 3);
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
}
