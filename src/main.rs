use macroquad::prelude::*;

mod bomb;
mod game;
mod map;
mod player;
mod render;

use game::{Game, TICK};

const MAX_FRAME_TIME: f32 = 0.25;

#[macroquad::main("EpiBomberman")]
async fn main() {
    rand::srand(miniquad::date::now() as u64);

    let mut game = Game::new();
    let mut unused_time = 0.0;
    let mut bomb_pressed = false;

    loop {
        unused_time += get_frame_time().min(MAX_FRAME_TIME);
        if is_key_pressed(KeyCode::Space) {
            bomb_pressed = true;
        }

        while unused_time >= TICK {
            game.update(read_direction(), bomb_pressed);
            bomb_pressed = false;
            unused_time -= TICK;
        }

        render::draw_game(&game);
        next_frame().await;
    }
}

fn read_direction() -> Vec2 {
    let mut direction = Vec2::ZERO;
    if is_key_down(KeyCode::Left) {
        direction.x -= 1.0;
    }
    if is_key_down(KeyCode::Right) {
        direction.x += 1.0;
    }
    if is_key_down(KeyCode::Up) {
        direction.y -= 1.0;
    }
    if is_key_down(KeyCode::Down) {
        direction.y += 1.0;
    }
    direction
}
