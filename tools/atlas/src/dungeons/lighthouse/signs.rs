//! Icons of the spells of the moths.
use super::mixed;
use crate::{paint::Canvas, palette::*};

fn field(c: &mut Canvas, [deep, mid, _]: Ramp) {
    c.rect((0, 0), 18, 18, deep);
    c.oval((8, 8), 6, 6, mixed(deep, mid));
}

/// It comes down from the corner, head first.
pub fn swoop(c: &mut Canvas) {
    field(c, MOTH_NIGHT);
    for (x, y, long) in [(2, 1, 4), (6, 1, 3), (1, 6, 3)] {
        c.line((x, y), (x + long, y + long), MOTH_NIGHT[2]);
    }
    c.stamp(
        (3, 3),
        &[
            "......222...",
            ".....22112..",
            "....2213112.",
            "....2211112.",
            "..2224211100",
            "2221144100..",
            "21131444....",
            "21111145....",
            "2111100.55..",
            ".21100..5...",
            "..220.......",
        ],
        &[MOTH_NIGHT[0], MOTH[1], MOTH[2], FIRE[0], GOLD[1], FIRE[2]],
    );
    c.line((13, 15), (15, 13), FIRE[2]);
    c.line((15, 15), (15, 15), FIRE[2]);
}

/// A wing that lets its dust fall.
pub fn wing_dust(c: &mut Canvas) {
    field(c, MOTH_NIGHT);
    c.stamp(
        (1, 1),
        &[
            "....2222222.",
            "..2221111122",
            ".22111331110",
            "221113443110",
            "21111344310.",
            "2111113310..",
            "21111110....",
            ".211100.....",
            "..200.......",
        ],
        &[MOTH_NIGHT[0], MOTH[1], MOTH[2], GOLD[1], FIRE[0]],
    );
    for (x, y, tone) in [
        (5, 10, 2),
        (8, 9, 1),
        (12, 8, 2),
        (10, 11, 2),
        (14, 10, 1),
        (7, 13, 1),
        (12, 13, 2),
        (9, 15, 1),
        (15, 13, 2),
        (14, 15, 1),
        (4, 14, 2),
    ] {
        c.rect((x, y), 2, if tone == 2 { 2 } else { 1 }, VIOLET[tone]);
    }
}

/// Wind in three curls.
pub fn gale(c: &mut Canvas) {
    field(c, WET_STONE);
    c.stamp(
        (1, 2),
        &[
            "........222.....",
            ".......2...2....",
            "...........2....",
            "11222222222.....",
            "................",
            "...........222..",
            "..........2...2.",
            "..............2.",
            "1112222222222222",
            ".............2..",
            "................",
            "..11222222.2....",
            ".........2......",
            "......222.......",
        ],
        &[STEEL[0], STEEL[1], STEEL[2]],
    );
    for (x, y) in [(3, 7), (12, 3), (5, 12)] {
        c.rect((x, y), 2, 1, STEEL[0]);
    }
}

/// Two wings close on a flame.
pub fn snuffing_wings(c: &mut Canvas) {
    field(c, NIGHT);
    c.stamp(
        (1, 2),
        &[
            ".222........222.",
            "211122....221112",
            "2111112..2111112",
            "2134311..1134312",
            "2134311671134312",
            "2111115665111112",
            ".21115666651112.",
            ".21105677650112.",
            "..210567765012..",
            "...20.5665.02...",
            "......5555......",
            "....00000000....",
        ],
        &[
            INK, MOTH[0], MOTH[2], GOLD[1], FIRE[0], BLUE[1], FROST[1], FROST[2],
        ],
    );
}

/// A breath of dust.
pub fn dust_puff(c: &mut Canvas) {
    field(c, DARK_BARK);
    for (x, y, r) in [(11, 9, 4), (7, 7, 3), (8, 12, 3), (13, 5, 2), (14, 13, 2)] {
        c.oval((x, y), r, r, BRONZE[0]);
        c.oval((x - 1, y - 1), r - 1, r - 1, BRONZE[1]);
        c.rect((x - r + 1, y - r + 1), r - 1, 1, BRONZE[2]);
    }
    c.stamp((1, 8), &["22.", ".22", "22."], &[INK, INK, BONE[2]]);
}
