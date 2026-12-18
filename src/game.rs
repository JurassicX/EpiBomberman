use macroquad::prelude::*;

use crate::bomb::{Bomb, Flame};
use crate::map::{Map, Tile};
use crate::player::Player;

pub const TICKS_PER_SECOND: u32 = 60;
pub const TICK: f32 = 1.0 / TICKS_PER_SECOND as f32;

pub struct Game {
    pub map: Map,
    pub player: Player,
    pub bombs: Vec<Bomb>,
    pub flames: Vec<Flame>,
}

impl Game {
    pub fn new() -> Game {
        Game {
            map: Map::new(),
            player: Player::new(vec2(1.5, 1.5)),
            bombs: Vec::new(),
            flames: Vec::new(),
        }
    }

    pub fn update(&mut self, direction: Vec2, bomb_pressed: bool) {
        self.move_player(direction);
        if bomb_pressed {
            self.place_bomb();
        }
        self.update_flames();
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
            self.bombs.push(Bomb::new(cell, self.player.bomb_range));
        }
    }

    fn update_bombs(&mut self) {
        for bomb in &mut self.bombs {
            bomb.fuse -= 1;
        }

        let mut exploding = Vec::new();
        for bomb in &self.bombs {
            if bomb.fuse == 0 {
                exploding.push(*bomb);
            }
        }
        self.bombs.retain(|bomb| bomb.fuse > 0);

        for bomb in exploding {
            self.explode(bomb);
        }
    }

    fn explode(&mut self, bomb: Bomb) {
        self.flames.push(Flame::new(bomb.cell));
        for direction in [IVec2::X, IVec2::NEG_X, IVec2::Y, IVec2::NEG_Y] {
            self.spread_flames(bomb, direction);
        }
    }

    fn spread_flames(&mut self, bomb: Bomb, direction: IVec2) {
        for distance in 1..=bomb.range {
            let cell = bomb.cell + direction * distance;
            let tile = self.map.get(cell.x, cell.y);
            if tile == Tile::Wall {
                break;
            }
            self.flames.push(Flame::new(cell));
            if tile == Tile::Block {
                self.map.set(cell.x, cell.y, Tile::Floor);
                break;
            }
        }
    }

    fn update_flames(&mut self) {
        for flame in &mut self.flames {
            flame.time_left -= 1;
        }
        self.flames.retain(|flame| flame.time_left > 0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const STILL: Vec2 = Vec2::ZERO;
    const LEFT: Vec2 = vec2(-1.0, 0.0);
    const RIGHT: Vec2 = vec2(1.0, 0.0);

    fn explode_first_bomb(game: &mut Game) {
        game.update(STILL, true);
        while !game.bombs.is_empty() {
            game.update(STILL, false);
        }
    }

    fn has_flame(game: &Game, x: i32, y: i32) -> bool {
        game.flames.iter().any(|flame| flame.cell == ivec2(x, y))
    }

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
    #[test]
    fn flames_stop_at_walls_and_at_the_range() {
        let mut game = Game::new();
        for x in 1..=4 {
            game.map.set(x, 1, Tile::Floor);
        }
        explode_first_bomb(&mut game);
        assert!(has_flame(&game, 1, 1));
        assert!(has_flame(&game, 1, 2));
        assert!(has_flame(&game, 3, 1));
        assert!(!has_flame(&game, 4, 1));
        assert!(!has_flame(&game, 0, 1));
    }

    #[test]
    fn flames_destroy_only_the_first_block() {
        let mut game = Game::new();
        game.player.bomb_range = 3;
        game.map.set(3, 1, Tile::Block);
        game.map.set(4, 1, Tile::Block);
        explode_first_bomb(&mut game);
        assert_eq!(game.map.get(3, 1), Tile::Floor);
        assert_eq!(game.map.get(4, 1), Tile::Block);
    }

    #[test]
    fn flames_disappear_after_half_a_second() {
        let mut game = Game::new();
        explode_first_bomb(&mut game);
        for _ in 0..29 {
            game.update(STILL, false);
        }
        assert!(!game.flames.is_empty());
        game.update(STILL, false);
        assert!(game.flames.is_empty());
    }
}
