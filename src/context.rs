use macroquad::math::Vec2;

use crate::scenes::Scene;

pub struct GameContext {
  pub resolution: Vec2,
}

pub enum Transition {
  None,
  Switch(Scene),
}
