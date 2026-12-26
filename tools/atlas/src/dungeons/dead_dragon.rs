//! Inside the dead dragon.
use super::{Look, gate, plain};
use crate::{palette::*, rock, scenery};

pub const LOOK: Look = Look {
    tile: |c, row, v| plain(c, [ARENA, TRAIL_ASH][row], v),
    wall: rock::ruin,
    prop: |c, row, v| scenery::prop(c, [6, 4, 5, 3, 7, 8, 9, 14, 13][row], v),
    portal: |c, row, frame| gate(c, frame, ROCK, [MEMBRANE, FIRE][row]),
    boss: None,
};
