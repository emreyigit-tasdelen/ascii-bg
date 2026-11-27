//! Yıldız sahnesi: konum/parlaklık shader'da dünya koordinatından türer; CPU'da yalnız tohum ve sayaç.

use super::Scene;
use crate::world::World;

pub struct StarsScene;

impl Scene for StarsScene {
    fn step(&mut self, _dt: f32, _world: &World) {}

    fn name(&self) -> &'static str {
        "stars"
    }
}
