use macroquad::prelude::*;

use crate::game::Game;
use crate::map::{MAP_HEIGHT, MAP_WIDTH, Tile};
use crate::player::PLAYER_SIZE;

pub fn draw_game(game: &Game) {
    let map_width = MAP_WIDTH as f32;
    let map_height = MAP_HEIGHT as f32;
    let tile_size = (screen_width() / map_width).min(screen_height() / map_height);
    let left = (screen_width() - tile_size * map_width) / 2.0;
    let top = (screen_height() - tile_size * map_height) / 2.0;

    clear_background(BLACK);

    for y in 0..MAP_HEIGHT {
        for x in 0..MAP_WIDTH {
            let color = match game.map.get(x, y) {
                Tile::Floor => DARKGREEN,
                Tile::Wall => DARKGRAY,
                Tile::Block => BROWN,
            };
            let tile_x = left + x as f32 * tile_size;
            let tile_y = top + y as f32 * tile_size;
            draw_rectangle(tile_x, tile_y, tile_size, tile_size, color);
        }
    }

    for flame in &game.flames {
        let flame_x = left + flame.cell.x as f32 * tile_size;
        let flame_y = top + flame.cell.y as f32 * tile_size;
        draw_rectangle(flame_x, flame_y, tile_size, tile_size, ORANGE);
    }

    for bomb in &game.bombs {
        let bomb_x = left + (bomb.cell.x as f32 + 0.5) * tile_size;
        let bomb_y = top + (bomb.cell.y as f32 + 0.5) * tile_size;
        draw_circle(bomb_x, bomb_y, tile_size * 0.4, BLACK);
    }

    let player_size = PLAYER_SIZE * tile_size;
    let player_x = left + game.player.position.x * tile_size - player_size / 2.0;
    let player_y = top + game.player.position.y * tile_size - player_size / 2.0;
    draw_rectangle(player_x, player_y, player_size, player_size, WHITE);
}
