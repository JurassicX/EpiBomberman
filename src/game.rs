use crate::map::Map;

pub const TICK: f32 = 1.0 / 60.0;

pub struct Game {
    pub map: Map,
}

impl Game {
    pub fn new() -> Game {
        Game { map: Map::new() }
    }

    pub fn update(&mut self) {}
}
