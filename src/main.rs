use macroquad::prelude::*;

mod game;
mod map;
mod render;

use game::{Game, TICK};

const MAX_FRAME_TIME: f32 = 0.25;

#[macroquad::main("EpiBomberman")]
async fn main() {
    rand::srand(miniquad::date::now() as u64);

    let mut game = Game::new();
    let mut unused_time = 0.0;

    loop {
        unused_time += get_frame_time().min(MAX_FRAME_TIME);
        while unused_time >= TICK {
            game.update();
            unused_time -= TICK;
        }

        render::draw_game(&game);
        next_frame().await;
    }
}
