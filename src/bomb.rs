use macroquad::prelude::*;

use crate::game::TICKS_PER_SECOND;

const BOMB_FUSE: u32 = 3 * TICKS_PER_SECOND;

pub struct Bomb {
    pub cell: IVec2,
    pub fuse: u32,
}

impl Bomb {
    pub fn new(cell: IVec2) -> Bomb {
        Bomb {
            cell,
            fuse: BOMB_FUSE,
        }
    }
}
