use crate::{
  actors::Team,
  common::{Colour, Damage, Drawable, Health, Layer, Motor, Position, Rectangle, Velocity, Visual},
};
use macroquad::{color::WHITE, math::Vec2};

mod systems;
pub use systems::*;

pub struct Player;

pub fn spawn(world: &mut hecs::World) -> hecs::Entity {
  world.spawn((
    Position(Vec2::ZERO),
    Velocity(Vec2::ZERO),
    Motor {
      speed: 150.0,
      acceleration: 450.0,
    },
    Colour(WHITE),
    Layer(2),
    Drawable {
      visual: Visual::Rect {
        size: Vec2::new(16.0, 16.0),
      },
    },
    Rectangle {
      width: 16.0,
      height: 16.0,
    },
    Damage(1),
    Health::new(3),
    Team::Player,
    Player,
  ))
}
