use macroquad::prelude::*;

use crate::map::Map;
use crate::player::Player;

pub const TICK: f32 = 1.0 / 60.0;

pub struct Game {
    pub map: Map,
    pub player: Player,
}

impl Game {
    pub fn new() -> Game {
        Game {
            map: Map::new(),
            player: Player::new(vec2(1.5, 1.5)),
        }
    }

    pub fn update(&mut self, direction: Vec2) {
        self.player.update(direction, &self.map);
    }
}
