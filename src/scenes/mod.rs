pub mod game;

use game::GameScene;

use crate::context::{GameContext, Transition};

pub enum Scene {
  Game(GameScene),
}

impl Scene {
  pub fn tick(&mut self, ctx: &mut GameContext) -> Transition {
    match self {
      Scene::Game(s) => s.tick(ctx),
    }
  }
}
