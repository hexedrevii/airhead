use hecs::{CommandBuffer, Entity};
use macroquad::{
  color::WHITE,
  math::{Rect, Vec2},
  time::get_frame_time,
};

use crate::{
  actors::Team,
  common::{
    BasicMover, Colour, Damage, Drawable, Health, Layer, Position, Rectangle, Timer, TimerMode,
    Visual,
  },
};

pub struct Bullet;

pub fn bundle(
  pos: Vec2,
  dir: Vec2,
  speed: f32,
  damage: i32,
  team: Team,
) -> impl hecs::DynamicBundle {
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
    Damage(damage),
    team,
    Bullet,
  )
}

pub fn lifetime(world: &mut hecs::World) {
  let mut command = CommandBuffer::new();

  for (bullet, lifetime) in world.query_mut::<(Entity, &mut Timer)>().with::<&Bullet>() {
    lifetime.tick(get_frame_time());
    if lifetime.just_finished() {
      command.despawn(bullet);
    }
  }

  command.run_on(world);
}

pub fn collision(world: &mut hecs::World) {
  let mut command = CommandBuffer::new();
  let mut hits: Vec<(Entity, i32)> = Vec::new();

  let targets: Vec<(Entity, Team, Rect)> = world
    .query::<(Entity, &Team, &Position, &Rectangle, &Health)>()
    .iter()
    .map(|(e, team, pos, r, _)| (e, *team, Rect::new(pos.x, pos.y, r.width, r.height)))
    .collect();

  for (bullet, bteam, bpos, brect, bdamage) in world
    .query::<(Entity, &Team, &Position, &Rectangle, &Damage)>()
    .with::<&Bullet>()
    .iter()
  {
    let brectangle = Rect::new(bpos.x, bpos.y, brect.width, brect.height);

    for (target, tteam, trect) in &targets {
      if bteam != tteam && brectangle.overlaps(trect) {
        command.despawn(bullet);
        hits.push((*target, **bdamage));
        break;
      }
    }
  }

  let mut dead = Vec::new();
  for (target, damage) in hits {
    if let Ok(mut health) = world.get::<&mut Health>(target) {
      health.hp -= damage;
      if health.hp <= 0 {
        dead.push(target);
      }
    }
  }

  for entity in dead {
    command.despawn(entity);
  }

  command.run_on(world);
}
