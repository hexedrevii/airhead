use crate::common::{Colour, Drawable, Layer, Position, Velocity, Visual};
use macroquad::{color::WHITE, math::Vec2};

mod systems;
pub use systems::*;

pub fn spawn(world: &mut hecs::World) {
  world.spawn((
    Position(Vec2::ZERO),
    Velocity(Vec2::ZERO),
    Colour(WHITE),
    Layer(1),
    Drawable {
      visual: Visual::Rect {
        size: Vec2::new(16.0, 16.0),
      },
    },
  ));
}
