use macroquad::prelude::*;

use crate::bomb::Bomb;
use crate::map::Map;
use crate::player::Player;

pub const TICKS_PER_SECOND: u32 = 60;
pub const TICK: f32 = 1.0 / TICKS_PER_SECOND as f32;

pub struct Game {
    pub map: Map,
    pub player: Player,
    pub bombs: Vec<Bomb>,
}

impl Game {
    pub fn new() -> Game {
        Game {
            map: Map::new(),
            player: Player::new(vec2(1.5, 1.5)),
            bombs: Vec::new(),
        }
    }

    pub fn update(&mut self, direction: Vec2, bomb_pressed: bool) {
        self.move_player(direction);
        if bomb_pressed {
            self.place_bomb();
        }
        self.update_bombs();
    }

    fn move_player(&mut self, direction: Vec2) {
        let mut solid_bombs = Vec::new();
        for bomb in &self.bombs {
            if !self.player.touches(bomb.cell) {
                solid_bombs.push(bomb.cell);
            }
        }
        self.player.update(direction, &self.map, &solid_bombs);
    }

    fn place_bomb(&mut self) {
        let cell = self.player.cell();
        let cell_has_bomb = self.bombs.iter().any(|bomb| bomb.cell == cell);
        if self.bombs.len() < self.player.bomb_limit && !cell_has_bomb {
            self.bombs.push(Bomb::new(cell));
        }
    }

    fn update_bombs(&mut self) {
        for bomb in &mut self.bombs {
            bomb.fuse -= 1;
        }
        self.bombs.retain(|bomb| bomb.fuse > 0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const STILL: Vec2 = Vec2::ZERO;
    const LEFT: Vec2 = vec2(-1.0, 0.0);
    const RIGHT: Vec2 = vec2(1.0, 0.0);

    #[test]
    fn bomb_is_gone_after_three_seconds() {
        let mut game = Game::new();
        game.update(STILL, true);
        for _ in 0..178 {
            game.update(STILL, false);
        }
        assert_eq!(game.bombs.len(), 1);
        game.update(STILL, false);
        assert_eq!(game.bombs.len(), 0);
    }

    #[test]
    fn player_cannot_exceed_the_bomb_limit() {
        let mut game = Game::new();
        game.update(STILL, true);
        game.player.position = vec2(2.5, 1.5);
        game.update(STILL, true);
        assert_eq!(game.bombs.len(), 1);
    }

    #[test]
    fn two_bombs_cannot_share_a_cell() {
        let mut game = Game::new();
        game.player.bomb_limit = 2;
        game.update(STILL, true);
        game.update(STILL, true);
        assert_eq!(game.bombs.len(), 1);
    }

    #[test]
    fn player_can_leave_a_bomb_but_not_come_back() {
        let mut game = Game::new();
        game.update(STILL, true);
        for _ in 0..15 {
            game.update(RIGHT, false);
        }
        assert!(!game.player.touches(ivec2(1, 1)));
        for _ in 0..30 {
            game.update(LEFT, false);
        }
        assert!(!game.player.touches(ivec2(1, 1)));
    }
}
