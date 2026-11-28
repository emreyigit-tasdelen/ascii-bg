//! Sabit adımlı sim döngüsü (varsayılan 30 Hz), çizimden bağımsız.

pub mod algae;
pub mod aquarium;
pub mod blackhole;
#[allow(dead_code)] // T3.2+ sahne kullanır
pub mod fish;
pub mod lanterns;
pub mod stars;
#[allow(dead_code)] // T3.x sahne kullanır
pub mod steering;

use crate::world::World;

/// Sahne arayüzü: CPU'da yalnız ajan durumunu üretir; çizim shader'dadır.
#[allow(dead_code)] // name/count: F3+ sahneleri HUD için doldurur
pub trait Scene {
    fn step(&mut self, dt: f32, world: &World);
    /// HUD için: sahne adı ve görünür öğe sayısı (harf/balık/yıldız...).
    fn name(&self) -> &'static str {
        "null"
    }
    fn count(&self) -> u32 {
        0
    }
    /// Shader olay yaşları: [madde akıntısı, parlama]; negatif = etkin değil.
    fn events(&self) -> [f32; 2] {
        [-1.0, -1.0]
    }
    /// Çalışma zamanı seçenekleri (config'ten).
    fn set_options(&mut self, _o: &SceneOpts) {}
    /// GPU paketi (balık verisi); yazılan öğe sayısını döner.
    fn pack(&self, _out: &mut [f32]) -> u32 {
        0
    }
}

/// Sahne adından sahne nesnesi.
pub fn make_scene(name: &str, seed: u64) -> Box<dyn Scene + Send> {
    match name {
        "lanterns" => Box::new(lanterns::LanternsScene::new(seed)),
        "stars" => Box::new(stars::StarsScene::new(seed)),
        "aquarium" => Box::new(aquarium::AquariumScene::new(seed)),
        "blackhole" => Box::new(blackhole::BlackholeScene::new(seed)),
        _ => Box::new(NullScene),
    }
}

/// Boş sahne (F1): shader sahnesi yalnız zamana bağlı.
pub struct NullScene;

impl Scene for NullScene {
    fn step(&mut self, _dt: f32, _world: &World) {}
}

/// Zaman birikimi → sabit adım sayısı. Çok uzun duraklamadan sonra adım patlamasını sınırlar.
pub struct Stepper {
    acc: f32,
    dt: f32,
}

impl Stepper {
    pub fn new(hz: u32) -> Self {
        Self { acc: 0.0, dt: 1.0 / hz.max(1) as f32 }
    }

    pub fn dt(&self) -> f32 {
        self.dt
    }

    /// `elapsed` saniye geçti: kaç sabit adım çalıştırılmalı (en çok 8).
    pub fn advance(&mut self, elapsed: f32) -> u32 {
        self.acc += elapsed.max(0.0);
        let n = (self.acc / self.dt) as u32;
        self.acc -= n as f32 * self.dt;
        if n > 8 {
            self.acc = 0.0;
            return 8;
        }
        n
    }
}

/// Çalışma zamanı sahne seçenekleri (config'ten).
pub struct SceneOpts {
    pub algae_eating: bool,
    /// 0 karışık, 1..=8 tek tür.
    pub fish_species: u32,
    pub fish_density: f32,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accumulates_fixed_steps() {
        let mut s = Stepper::new(30);
        assert_eq!(s.advance(0.010), 0);
        assert_eq!(s.advance(0.030), 1); // toplam 0.040 → 1 adım, 0.0067 artık
        assert_eq!(s.advance(0.066), 2);
    }

    #[test]
    fn long_pause_is_capped() {
        let mut s = Stepper::new(30);
        assert_eq!(s.advance(60.0), 8);
        assert_eq!(s.advance(0.0), 0);
    }
}

