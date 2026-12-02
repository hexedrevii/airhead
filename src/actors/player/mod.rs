use crate::common::{Colour, Drawable, Layer, Motor, Position, Velocity, Visual};
use macroquad::{color::WHITE, math::Vec2};

mod systems;
pub use systems::*;

pub struct Player;

pub fn spawn(world: &mut hecs::World) {
  world.spawn((
    Position(Vec2::ZERO),
    Velocity(Vec2::ZERO),
    Motor {
      speed: 150.0,
      acceleration: 450.0,
    },
    Colour(WHITE),
    Layer(1),
    Drawable {
      visual: Visual::Rect {
        size: Vec2::new(16.0, 16.0),
      },
    },
    Player,
  ));
}
