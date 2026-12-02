use crate::common::step;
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

    Self { world }
  }

  pub fn tick(&mut self, _ctx: &mut GameContext) -> Transition {
    // Update

    player::movement(&mut self.world);

    step(&mut self.world);

    // Draw
    clear_background(BLACK);

    render(&mut self.world);

    Transition::None
  }
}
