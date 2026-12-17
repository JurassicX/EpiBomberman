use macroquad::prelude::*;

use crate::game::TICK;
use crate::map::{Map, Tile};

pub const PLAYER_SIZE: f32 = 0.7;
const PLAYER_SPEED: f32 = 4.0;

pub struct Player {
    pub position: Vec2,
}

impl Player {
    pub fn new(position: Vec2) -> Player {
        Player { position }
    }

    pub fn update(&mut self, direction: Vec2, map: &Map) {
        if direction.x != 0.0 {
            self.walk(vec2(direction.x, 0.0), map);
        }
        if direction.y != 0.0 {
            self.walk(vec2(0.0, direction.y), map);
        }
    }

    fn walk(&mut self, direction: Vec2, map: &Map) {
        let distance = PLAYER_SPEED * TICK;
        let target = self.position + direction * distance;

        if is_free(target, map) {
            self.position = target;
        } else {
            self.slide_into_corridor(direction, distance, map);
        }
    }

    fn slide_into_corridor(&mut self, direction: Vec2, distance: f32, map: &Map) {
        let cell_center = self.position.floor() + 0.5;
        let cell_ahead = cell_center + direction;

        if tile_at(cell_ahead, map) == Tile::Floor {
            let to_center = cell_center - self.position;
            if direction.x != 0.0 {
                self.position.y += to_center.y.clamp(-distance, distance);
            } else {
                self.position.x += to_center.x.clamp(-distance, distance);
            }
        }
    }
}

fn is_free(position: Vec2, map: &Map) -> bool {
    let half = PLAYER_SIZE / 2.0;
    let corners = [
        position + vec2(-half, -half),
        position + vec2(half, -half),
        position + vec2(-half, half),
        position + vec2(half, half),
    ];
    corners
        .iter()
        .all(|corner| tile_at(*corner, map) == Tile::Floor)
}

fn tile_at(position: Vec2, map: &Map) -> Tile {
    map.get(position.x.floor() as i32, position.y.floor() as i32)
}

#[cfg(test)]
mod tests {
    use super::*;

    const RIGHT: Vec2 = vec2(1.0, 0.0);
    const UP: Vec2 = vec2(0.0, -1.0);

    #[test]
    fn player_moves_less_than_a_cell_per_tick() {
        let mut player = Player::new(vec2(1.5, 1.5));
        player.update(RIGHT, &Map::new());
        assert!(player.position.x > 1.5);
        assert!(player.position.x < 2.0);
    }

    #[test]
    fn player_is_stopped_by_a_wall() {
        let map = Map::new();
        let mut player = Player::new(vec2(1.5, 1.5));
        for _ in 0..60 {
            player.update(UP, &map);
        }
        assert!(player.position.y >= 1.0 + PLAYER_SIZE / 2.0);
    }

    #[test]
    fn player_slides_into_a_corridor() {
        let map = Map::new();
        let mut player = Player::new(vec2(1.5, 1.9));
        for _ in 0..30 {
            player.update(RIGHT, &map);
        }
        assert!(player.position.x > 2.0);
        assert!(player.position.y < 1.7);
    }
}
