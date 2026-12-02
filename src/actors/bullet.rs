use hecs::Entity;
use macroquad::{color::WHITE, math::Vec2, time::get_frame_time};

use crate::common::{BasicMover, Colour, Drawable, Position, Timer, TimerMode, Visual};

pub struct Bullet;

pub fn bundle(pos: Vec2, dir: Vec2, speed: f32) -> impl hecs::DynamicBundle {
  (
    Position(pos),
    BasicMover {
      direction: dir,
      speed: speed,
    },
    Drawable {
      visual: Visual::Rect {
        size: Vec2::new(8.0, 8.0),
      },
    },
    Timer::new(1.0, TimerMode::Once),
    Colour(WHITE),
    Bullet,
  )
}

pub fn bullet_system(world: &mut hecs::World) {
  let mut despawn = Vec::new();

  for (bullet, lifetime) in world.query_mut::<(Entity, &mut Timer)>().with::<&Bullet>() {
    lifetime.tick(get_frame_time());
    if lifetime.just_finished() {
      despawn.push(bullet);
    }

    // TODO: Collisions
  }

  for bullet in despawn {
    if let Err(e) = world.despawn(bullet) {
      eprintln!("Could not delete bullet: {e}");
    }
  }
}
