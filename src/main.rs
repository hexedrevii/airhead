use macroquad::prelude::*;

use crate::{
  context::{GameContext, Transition},
  scenes::{Scene, game::GameScene},
};

mod actors;
mod common;
mod context;
mod scenes;

const VIRTUAL_WIDTH: f32 = 320.0;
const VIRTUAL_HEIGHT: f32 = 180.0;

#[macroquad::main("Air Head")]
async fn main() {
  let render = render_target(VIRTUAL_WIDTH as u32, VIRTUAL_HEIGHT as u32);
  render.texture.set_filter(FilterMode::Nearest);

  let mut virt_cam = Camera2D::from_display_rect(Rect {
    x: 0.0,
    y: 0.0,
    w: VIRTUAL_WIDTH,
    h: VIRTUAL_HEIGHT,
  });

  virt_cam.render_target = Some(render.clone());

  let mut ctx = GameContext {
    resolution: Vec2::new(VIRTUAL_WIDTH, VIRTUAL_HEIGHT),
  };

  let mut scene = Scene::Game(GameScene::new());

  loop {
    set_camera(&virt_cam);

    if let Transition::Switch(next) = scene.tick(&mut ctx) {
      scene = next;
    }

    set_default_camera();
    clear_background(BLACK);

    let scale = (screen_width() / VIRTUAL_WIDTH).min(screen_height() / VIRTUAL_HEIGHT);

    draw_texture_ex(
      &render.texture,
      (screen_width() - (VIRTUAL_WIDTH * scale)) * 0.5,
      (screen_height() - (VIRTUAL_HEIGHT * scale)) * 0.5,
      WHITE,
      DrawTextureParams {
        dest_size: Some(Vec2::new(VIRTUAL_WIDTH * scale, VIRTUAL_HEIGHT * scale)),
        flip_y: true,
        ..Default::default()
      },
    );

    let fps = get_fps();
    draw_text(format!("FPS: {fps}"), 2.0, 12.0, 20.0, GREEN);

    next_frame().await
  }
}
