//! Pictures of the dungeons, one module for each. Every dungeon has the same
//! kinds of pictures, listed in [`Look`], and maybe a boss of its own.

pub mod dead_dragon;
pub mod lighthouse;
pub mod masquerade;
pub mod passages;

use crate::{Painter, characters::Pose, paint::Canvas};

/// What a dungeon is made of. The last number is always the variant or the
/// frame; the one before it says which picture.
pub struct Look {
    /// 0 the usual floor, `.` in the maps, 1 the other one, `,`. A diamond of
    /// 48×24 from the top left corner: see [`crate::scenery::diamond`].
    tile: Painter,
    /// A piece of wall for each way to join the next ones, as `rock::ruin`: 1 on
    /// the bottom right, 2 bottom left, 4 top left, 8 top right.
    wall: Painter,
    /// The nine pieces of furniture, from `1` to `9` in the maps. The last two
    /// lie flat on the ground, and people walk over them.
    prop: Painter,
    /// 0 the portal in the open world, 1 the way back. Both of eight frames that
    /// go round.
    portal: Painter,
    /// What the ways between its floors are made of.
    ways: passages::Style,
    boss: Option<Boss>,
}

/// A boss as big as the dragon, with the same frames in the same five
/// directions: see `dragon.png` in `art/prompts.md`. One that is always the same
/// from every side draws the same frame five times, at no cost.
pub struct Boss {
    /// Name of its `ActorKind`.
    pub actor: &'static str,
    /// Name of its group of frames.
    pub group: &'static str,
    pub paint: Painter,
}

/// In the order of `DungeonId`.
const LOOKS: [Look; 3] = [dead_dragon::LOOK, lighthouse::LOOK, masquerade::LOOK];

pub const COUNT: usize = LOOKS.len();
/// Pieces of furniture of each dungeon.
pub const PROPS: usize = 9;
/// Ways in which a wall joins the next ones.
pub const JOINS: usize = 16;

pub fn tile(c: &mut Canvas, row: usize, v: usize) {
    (LOOKS[row / 2].tile)(c, row % 2, v);
}

pub fn wall(c: &mut Canvas, row: usize, v: usize) {
    (LOOKS[row / JOINS].wall)(c, row % JOINS, v);
}

pub fn prop(c: &mut Canvas, row: usize, v: usize) {
    (LOOKS[row / PROPS].prop)(c, row % PROPS, v);
}

pub fn portal(c: &mut Canvas, row: usize, frame: usize) {
    (LOOKS[row / 2].portal)(c, row % 2, frame);
}

/// For each dungeon its ways, each one closed and then open.
pub fn passage(c: &mut Canvas, row: usize, frame: usize) {
    let look = &LOOKS[row / passages::ROWS];
    passages::paint(c, &look.ways, row % passages::ROWS, frame);
}

pub fn bosses() -> impl Iterator<Item = &'static Boss> {
    LOOKS.iter().filter_map(|look| look.boss.as_ref())
}

pub fn is_boss(group: &str) -> bool {
    bosses().any(|boss| boss.group == group)
}

/// Who has the same movements as a player: see `characters::BODIES`.
pub fn body(c: &mut Canvas, p: &Pose, name: &str) {
    match name {
        "Moth" => lighthouse::moth(c, p),
        "Keeper" => lighthouse::keeper(c, p),
        "Snuffer" => lighthouse::snuffer(c, p),
        _ => masquerade::body(c, p, name),
    }
}
