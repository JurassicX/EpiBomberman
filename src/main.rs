use macroquad::prelude::*;

mod map;

#[macroquad::main("EpiBomberman")]
async fn main() {
    loop {
        clear_background(DARKGREEN);
        next_frame().await;
    }
}
