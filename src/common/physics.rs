use derive_more::{Deref, DerefMut};
use macroquad::{math::Vec2, time::get_frame_time};

#[derive(DerefMut, Deref)]
pub struct Position(pub Vec2);

#[derive(DerefMut, Deref)]
pub struct Velocity(pub Vec2);

pub struct Rectangle {
  pub width: f32,
  pub height: f32,
}

pub struct BasicMover {
  pub direction: Vec2,
  pub speed: f32,
}

pub struct Motor {
  pub speed: f32,
  pub acceleration: f32,
}

pub fn step_velocity(world: &mut hecs::World) {
  let query = world.query_mut::<(&mut Position, &Velocity)>();
  let delta = get_frame_time();

  for (pos, vel) in query {
    pos.x += vel.x * delta;
    pos.y += vel.y * delta;
  }
}

pub fn step_mover(world: &mut hecs::World) {
  let query = world.query_mut::<(&mut Position, &BasicMover)>();
  let delta = get_frame_time();

  for (pos, mover) in query {
    pos.x += mover.direction.x * mover.speed * delta;
    pos.y += mover.direction.y * mover.speed * delta;
  }
}
