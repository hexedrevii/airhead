use hecs::CommandBuffer;
use macroquad::{
  input::{KeyCode, is_key_down, is_key_pressed},
  math::Vec2,
  time::get_frame_time,
};

use crate::{
  actors::{Team, bullet, player::Player},
  common::{Damage, Motor, Position, Velocity},
};

fn get_axis(positive: KeyCode, negative: KeyCode) -> i32 {
  if is_key_down(positive) && is_key_down(negative) {
    return 0;
  }

  if is_key_down(positive) {
    return 1;
  }

  if is_key_down(negative) {
    return -1;
  }

  0
}

pub fn move_towards_vec2(current: Vec2, target: Vec2, max_delta: f32) -> Vec2 {
  let diff = target - current;
  let dist = diff.length();
  if dist <= max_delta || dist == 0.0 {
    target
  } else {
    current + diff / dist * max_delta
  }
}

pub fn movement(world: &mut hecs::World) {
  let query = world
    .query_mut::<(&mut Velocity, &Motor)>()
    .with::<&Player>();

  for (vel, motor) in query {
    let delta = get_frame_time();

    let direction = Vec2::new(
      get_axis(KeyCode::D, KeyCode::A) as f32,
      get_axis(KeyCode::S, KeyCode::W) as f32,
    )
    .normalize_or_zero();

    **vel = move_towards_vec2(**vel, direction * motor.speed, motor.acceleration * delta);
  }
}

pub fn shoot(world: &mut hecs::World) {
  let mut cmd = CommandBuffer::new();

  for (pos, dmg) in world.query_mut::<(&Position, &Damage)>().with::<&Player>() {
    if is_key_pressed(KeyCode::Enter) {
      let spawn = Vec2::new(pos.x + 12.0, pos.y + 4.0);
      cmd.spawn(bullet::bundle(
        spawn,
        Vec2::new(1.0, 0.0),
        400.0,
        **dmg,
        Team::Player,
      ));
    }
  }

  cmd.run_on(world);
}
