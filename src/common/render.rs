use crate::common::Position;
use derive_more::{Deref, DerefMut};
use macroquad::{
  color::{Color, WHITE},
  math::Vec2,
  shapes::draw_rectangle,
};

pub enum Visual {
  Rect { size: Vec2 },
}

#[derive(Deref, DerefMut)]
pub struct Colour(pub Color);

#[derive(Deref, DerefMut)]
pub struct Layer(pub i32);

pub struct Drawable {
  pub visual: Visual,
}

pub fn render(world: &mut hecs::World) {
  let mut query = world.query::<(&Position, &Drawable, Option<&Colour>, Option<&Layer>)>();
  let mut queue: Vec<_> = query.iter().collect();

  queue.sort_by_key(|(_, _, _, layer)| layer.map_or(1, |z| z.0));

  for (pos, drawable, tint, _) in queue {
    let colour = tint.map_or(WHITE, |t| t.0);

    match &drawable.visual {
      Visual::Rect { size } => {
        draw_rectangle(pos.x, pos.y, size.x, size.y, colour);
      }
    }
  }
}
