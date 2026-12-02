use hecs::{CommandBuffer, Entity};
use macroquad::{
  color::WHITE,
  math::{Rect, Vec2},
  time::get_frame_time,
};

use crate::{
  actors::Team,
  common::{BasicMover, Colour, Drawable, Layer, Position, Rectangle, Timer, TimerMode, Visual},
};

pub struct Bullet;

pub fn bundle(pos: Vec2, dir: Vec2, speed: f32, team: Team) -> impl hecs::DynamicBundle {
  (
    Position(pos),
    BasicMover {
      direction: dir,
      speed: speed,
    },
    Layer(1),
    Drawable {
      visual: Visual::Rect {
        size: Vec2::new(8.0, 8.0),
      },
    },
    Rectangle {
      width: 8.0,
      height: 8.0,
    },
    Timer::new(1.0, TimerMode::Once),
    Colour(WHITE),
    team,
    Bullet,
  )
}

pub fn lifetime(world: &mut hecs::World) {
  let mut despawn = Vec::new();

  for (bullet, lifetime) in world.query_mut::<(Entity, &mut Timer)>().with::<&Bullet>() {
    lifetime.tick(get_frame_time());
    if lifetime.just_finished() {
      despawn.push(bullet);
    }
  }

  for bullet in despawn {
    if let Err(e) = world.despawn(bullet) {
      eprintln!("Could not delete bullet: {e}");
    }
  }
}

pub fn collision(world: &mut hecs::World) {
  let mut command = CommandBuffer::new();

  for (bullet, bteam, bpos, brect) in world
    .query::<(Entity, &Team, &Position, &Rectangle)>()
    .with::<&Bullet>()
    .iter()
  {
    for (target, tteam, tpos, trect) in world
      .query::<(Entity, &Team, &Position, &Rectangle)>()
      .iter()
    {
      if bteam != tteam {
        let brectangle = Rect::new(bpos.x, bpos.y, brect.width, brect.height);
        let trectangle = Rect::new(tpos.x, tpos.y, trect.width, trect.height);

        // Collided
        if let Some(_) = brectangle.intersect(trectangle) {
          command.despawn(bullet);

          // TODO: health
          command.despawn(target);
        }
      }
    }
  }

  command.run_on(world);
}
