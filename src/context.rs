use crate::scenes::Scene;

// Empty for now as we do not have any globals.
pub struct GameContext {}

pub enum Transition {
  None,
  Switch(Scene),
}
