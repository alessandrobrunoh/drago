//! Pictures of the dungeons, one module for each. Every dungeon has the same
//! kinds of pictures, listed in [`Look`], and maybe a boss of its own.

pub mod dead_dragon;
mod lighthouse;
pub mod masquerade;

use crate::{Painter, characters::Pose, paint::Canvas, palette::*, scenery};

/// What a dungeon is made of. The last number is always the variant or the
/// frame; the one before it says which picture.
pub struct Look {
    /// 0 the usual floor, `.` in the maps, 1 the other one, `,`. A diamond of
    /// 48×24 from the top left corner: see [`scenery::diamond`].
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

pub fn bosses() -> impl Iterator<Item = &'static Boss> {
    LOOKS.iter().filter_map(|look| look.boss.as_ref())
}

pub fn is_boss(group: &str) -> bool {
    bosses().any(|boss| boss.group == group)
}

/// Who has the same movements as a player: see `characters::BODIES`.
pub fn body(c: &mut Canvas, p: &Pose, name: &str) {
    masquerade::body(c, p, name);
}

/// A quiet floor of one material, with a few marks.
fn plain(c: &mut Canvas, ramp: Ramp, v: usize) {
    scenery::diamond(|p, _, _| c.dot(p, ramp[1]));
    let (a, b) = [
        ((13, 9), (28, 14)),
        ((22, 6), (9, 13)),
        ((30, 8), (17, 15)),
        ((18, 12), (31, 10)),
    ][v];
    c.stamp(a, &["..00", "00", ".00"], &ramp);
    if v % 2 == 0 {
        c.stamp(b, &["..2222", "222"], &ramp);
    }
}

/// A round hole of light that turns, between two stones.
fn gate(c: &mut Canvas, frame: usize, stone: Ramp, [dark, mid, light]: Ramp) {
    for x in [-22, 16] {
        c.rect((x, -52), 7, 54, stone[1]);
        c.rect((x, -52), 2, 54, stone[2]);
        c.rect((x + 5, -52), 2, 54, stone[0]);
    }
    c.rect((-24, -58), 49, 8, stone[1]);
    c.rect((-24, -58), 49, 2, stone[2]);
    c.oval((0, -24), 15, 24, dark);
    c.oval((0, -24), 11, 19, mid);
    c.oval((0, -24), 6, 12, dark);
    for arm in 0..3 {
        let turn = (frame as f32 / 24.0 + arm as f32 / 3.0) * std::f32::consts::TAU;
        let at = |r: f32| {
            let (y, x) = (turn + r / 12.0).sin_cos();
            ((x * r).round() as i32, -24 + (y * r * 1.6).round() as i32)
        };
        for step in 2..6 {
            c.line(at(step as f32 * 2.0), at(step as f32 * 2.0 + 2.0), light);
        }
    }
    c.outline(INK);
}
