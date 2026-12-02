use crate::{
  actors::{Team, bullet},
  common::{Colour, Drawable, Layer, Position, Rectangle, Visual, step_mover, step_velocity},
};
use macroquad::prelude::*;

use crate::{
  actors::player,
  common::render,
  context::{GameContext, Transition},
};

pub struct GameScene {
  pub world: hecs::World,
}

impl GameScene {
  pub fn new() -> Self {
    let mut world = hecs::World::new();

    player::spawn(&mut world);

    // Test enemy
    world.spawn((
      Position(Vec2::new(200.0, 100.0)),
      Colour(RED),
      Drawable {
        visual: Visual::Rect {
          size: Vec2::new(16.0, 16.0),
        },
      },
      Rectangle {
        width: 16.0,
        height: 16.0,
      },
      Layer(2),
      Team::Enemy,
    ));

    Self { world }
  }

  pub fn tick(&mut self, _ctx: &mut GameContext) -> Transition {
    // Update
    player::movement(&mut self.world);
    player::shoot(&mut self.world);

    bullet::lifetime(&mut self.world);
    bullet::collision(&mut self.world);

    step_velocity(&mut self.world);
    step_mover(&mut self.world);

    // Draw
    clear_background(BLACK);

    render(&mut self.world);

    Transition::None
  }
}
