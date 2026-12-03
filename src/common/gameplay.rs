use derive_more::{Deref, DerefMut};

pub struct Health {
  pub total: i32,
  pub hp: i32,
}

impl Health {
  pub fn new(hp: i32) -> Self {
    Self { total: hp, hp }
  }
}

#[derive(Deref, DerefMut)]
pub struct Damage(pub i32);
