use crate::{
  actors::{Team, bullet},
  common::{
    Colour, Damage, Drawable, Health, Layer, Position, Rectangle, Visual, step_mover, step_velocity,
  },
};
use macroquad::prelude::*;

use crate::{
  actors::player,
  common::render,
  context::{GameContext, Transition},
};

pub struct GameScene {
  pub world: hecs::World,
  pub player: hecs::Entity,
}

impl GameScene {
  pub fn new() -> Self {
    let mut world = hecs::World::new();
    let player = player::spawn(&mut world);

    // Test enemy
    world.spawn((
      Position(Vec2::new(200.0, 20.0)),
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
      Damage(1),
      Health::new(2),
      Layer(2),
      Team::Enemy,
    ));

    world.spawn(bullet::bundle(
      Vec2::new(200.0, 20.0),
      Vec2::new(-1.0, 0.0),
      200.0,
      1,
      Team::Enemy,
    ));

    Self { world, player }
  }

  pub fn tick(&mut self, ctx: &mut GameContext) -> Transition {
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

    // Health for player
    // TODO: use sprite
    if let Ok(hp) = self.world.query_one::<&Health>(self.player).get() {
      let size = 8.0;

      let y = ctx.resolution.y - size - 3.0;
      let x = 3.0;
      for i in 0..hp.total {
        let mut colour = RED;
        if i >= hp.hp {
          colour = GRAY;
        }

        draw_rectangle(x + size * (i as f32), y, size, size, colour);
      }
    }

    Transition::None
  }
}
