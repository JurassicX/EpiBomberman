use macroquad::rand::gen_range;

pub const MAP_WIDTH: i32 = 15;
pub const MAP_HEIGHT: i32 = 13;
const BLOCK_CHANCE: f32 = 0.7;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Tile {
    Floor,
    Wall,
    Block,
}

pub struct Map {
    tiles: Vec<Tile>,
}

impl Map {
    pub fn new() -> Map {
        let mut tiles = Vec::new();
        for y in 0..MAP_HEIGHT {
            for x in 0..MAP_WIDTH {
                tiles.push(generate_tile(x, y));
            }
        }
        Map { tiles }
    }

    pub fn get(&self, x: i32, y: i32) -> Tile {
        if x < 0 || y < 0 || x >= MAP_WIDTH || y >= MAP_HEIGHT {
            return Tile::Wall;
        }
        let index = y * MAP_WIDTH + x;
        self.tiles[index as usize]
    }

    pub fn set(&mut self, x: i32, y: i32, tile: Tile) {
        let index = y * MAP_WIDTH + x;
        self.tiles[index as usize] = tile;
    }
}

fn generate_tile(x: i32, y: i32) -> Tile {
    if is_border(x, y) || is_pillar(x, y) {
        Tile::Wall
    } else if is_spawn(x, y) {
        Tile::Floor
    } else if gen_range(0.0, 1.0) < BLOCK_CHANCE {
        Tile::Block
    } else {
        Tile::Floor
    }
}

fn is_border(x: i32, y: i32) -> bool {
    x == 0 || y == 0 || x == MAP_WIDTH - 1 || y == MAP_HEIGHT - 1
}

fn is_pillar(x: i32, y: i32) -> bool {
    x % 2 == 0 && y % 2 == 0
}

fn is_spawn(x: i32, y: i32) -> bool {
    let distance_x = (x - 1).min(MAP_WIDTH - 2 - x);
    let distance_y = (y - 1).min(MAP_HEIGHT - 2 - y);
    distance_x + distance_y <= 1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn border_and_pillars_are_walls() {
        let map = Map::new();
        assert_eq!(map.get(0, 5), Tile::Wall);
        assert_eq!(map.get(MAP_WIDTH - 1, 5), Tile::Wall);
        assert_eq!(map.get(2, 2), Tile::Wall);
    }

    #[test]
    fn outside_the_map_is_a_wall() {
        let map = Map::new();
        assert_eq!(map.get(-1, 5), Tile::Wall);
        assert_eq!(map.get(MAP_WIDTH, 5), Tile::Wall);
    }

    #[test]
    fn spawn_corners_are_free() {
        let map = Map::new();
        let right = MAP_WIDTH - 2;
        let bottom = MAP_HEIGHT - 2;
        let spawn_cells = [
            (1, 1),
            (2, 1),
            (1, 2),
            (right, 1),
            (right - 1, 1),
            (right, 2),
            (1, bottom),
            (2, bottom),
            (1, bottom - 1),
            (right, bottom),
            (right - 1, bottom),
            (right, bottom - 1),
        ];
        for (x, y) in spawn_cells {
            assert_eq!(map.get(x, y), Tile::Floor);
        }
    }
}
