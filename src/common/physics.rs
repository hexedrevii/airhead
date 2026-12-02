use derive_more::{Deref, DerefMut};
use macroquad::{math::Vec2, time::get_frame_time};

#[derive(DerefMut, Deref)]
pub struct Position(pub Vec2);

#[derive(DerefMut, Deref)]
pub struct Velocity(pub Vec2);

pub struct Motor {
  pub speed: f32,
  pub acceleration: f32,
}

pub fn step(world: &mut hecs::World) {
  let query = world.query_mut::<(&mut Position, &Velocity)>();

  for (pos, vel) in query {
    let delta = get_frame_time();

    pos.x += vel.x * delta;
    pos.y += vel.y * delta;
  }
}
