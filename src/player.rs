use macroquad::prelude::*;

use crate::game::TICK;
use crate::map::{Map, Tile};

pub const PLAYER_SIZE: f32 = 0.7;
const PLAYER_SPEED: f32 = 4.0;

pub struct Player {
    pub position: Vec2,
    pub bomb_limit: usize,
    pub bomb_range: i32,
}

impl Player {
    pub fn new(position: Vec2) -> Player {
        Player {
            position,
            bomb_limit: 1,
            bomb_range: 2,
        }
    }

    pub fn cell(&self) -> IVec2 {
        cell_at(self.position)
    }

    pub fn touches(&self, cell: IVec2) -> bool {
        corners(self.position)
            .iter()
            .any(|corner| cell_at(*corner) == cell)
    }

    pub fn update(&mut self, direction: Vec2, map: &Map, solid_bombs: &[IVec2]) {
        if direction.x != 0.0 {
            self.walk(vec2(direction.x, 0.0), map, solid_bombs);
        }
        if direction.y != 0.0 {
            self.walk(vec2(0.0, direction.y), map, solid_bombs);
        }
    }

    fn walk(&mut self, direction: Vec2, map: &Map, solid_bombs: &[IVec2]) {
        let distance = PLAYER_SPEED * TICK;
        let target = self.position + direction * distance;

        if is_free(target, map, solid_bombs) {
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

fn is_free(position: Vec2, map: &Map, solid_bombs: &[IVec2]) -> bool {
    corners(position).iter().all(|corner| {
        tile_at(*corner, map) == Tile::Floor && !solid_bombs.contains(&cell_at(*corner))
    })
}

fn corners(position: Vec2) -> [Vec2; 4] {
    let half = PLAYER_SIZE / 2.0;
    [
        position + vec2(-half, -half),
        position + vec2(half, -half),
        position + vec2(-half, half),
        position + vec2(half, half),
    ]
}

fn cell_at(position: Vec2) -> IVec2 {
    position.floor().as_ivec2()
}

fn tile_at(position: Vec2, map: &Map) -> Tile {
    let cell = cell_at(position);
    map.get(cell.x, cell.y)
}

#[cfg(test)]
mod tests {
    use super::*;

    const RIGHT: Vec2 = vec2(1.0, 0.0);
    const UP: Vec2 = vec2(0.0, -1.0);

    #[test]
    fn player_moves_less_than_a_cell_per_tick() {
        let mut player = Player::new(vec2(1.5, 1.5));
        player.update(RIGHT, &Map::new(), &[]);
        assert!(player.position.x > 1.5);
        assert!(player.position.x < 2.0);
    }

    #[test]
    fn player_is_stopped_by_a_wall() {
        let map = Map::new();
        let mut player = Player::new(vec2(1.5, 1.5));
        for _ in 0..60 {
            player.update(UP, &map, &[]);
        }
        assert!(player.position.y >= 1.0 + PLAYER_SIZE / 2.0);
    }

    #[test]
    fn player_slides_into_a_corridor() {
        let map = Map::new();
        let mut player = Player::new(vec2(1.5, 1.9));
        for _ in 0..30 {
            player.update(RIGHT, &map, &[]);
        }
        assert!(player.position.x > 2.0);
        assert!(player.position.y < 1.7);
    }
}
