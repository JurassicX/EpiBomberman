use macroquad::prelude::*;

use crate::game::TICKS_PER_SECOND;

const BOMB_FUSE: u32 = 3 * TICKS_PER_SECOND;
const FLAME_DURATION: u32 = TICKS_PER_SECOND / 2;

#[derive(Clone, Copy)]
pub struct Bomb {
    pub cell: IVec2,
    pub fuse: u32,
    pub range: i32,
}

impl Bomb {
    pub fn new(cell: IVec2, range: i32) -> Bomb {
        Bomb {
            cell,
            fuse: BOMB_FUSE,
            range,
        }
    }
}

pub struct Flame {
    pub cell: IVec2,
    pub time_left: u32,
}

impl Flame {
    pub fn new(cell: IVec2) -> Flame {
        Flame {
            cell,
            time_left: FLAME_DURATION,
        }
    }
}
