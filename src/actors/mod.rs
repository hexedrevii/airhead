pub mod bullet;
pub mod player;

#[derive(PartialEq, Eq, Clone, Copy)]
pub enum Team {
  Player,
  Enemy,
}
