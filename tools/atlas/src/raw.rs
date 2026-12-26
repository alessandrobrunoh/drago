//! What is gathered from the ground, one look for each tier: light, dark, then
//! black with embers. The trees and rocks of `scenery` are the first tier.
use crate::{
    Point,
    paint::Canvas,
    palette::*,
    scenery::{birch, boulder, oak},
};

/// Two trees and two rocks of the higher tiers, three rocks with a vein, and
/// what is left of a rock.
pub fn raw(c: &mut Canvas, row: usize, v: usize) {
    match row {
        0 => oak(c, v, DARK_BARK, DEEP_LEAF),
        1 => birch(c, v, GREY_BARK, RUST_LEAF),
        2 => granite(c, v),
        3 => {
            obsidian(c, v);
            cracks(c, v);
        }
        4 => {
            boulder(c, v, ROCK);
            vein(c, ON_BOULDERS[v], BRONZE);
        }
        5 => {
            granite(c, v);
            vein(c, ON_BOULDERS[v], STEEL);
        }
        6 => {
            obsidian(c, v);
            vein(c, ON_SPLINTERS[v], FIRE);
        }
        _ => rubble(c, v),
    }
    c.outline(INK);
}

/// Dark rock with pale grains.
fn granite(c: &mut Canvas, v: usize) {
    boulder(c, v, GRANITE);
    let grains: &[Point] = match v {
        0 => &[(-13, -4), (-7, 0), (-3, -9), (6, -5), (-10, -9)],
        1 => &[(-14, 1), (-9, -4), (2, -12), (0, -5), (9, -9)],
        2 => &[(-14, -8), (-9, -1), (-7, -15), (2, -4), (11, -6)],
        _ => &[(-5, -4), (0, -12), (5, -5), (-3, 0), (10, -11)],
    };
    for &(x, y) in grains {
        c.rect((x, y), 2, 1, GRANITE[2]);
        c.rect((x + 1, y + 1), 2, 1, GRANITE[0]);
    }
}

/// Black glass: flat faces that end in points and shine along their edges.
fn obsidian(c: &mut Canvas, v: usize) {
    // Foot, tip and half-width of each splinter, from the back to the front.
    let splinters: &[(i32, i32, i32, i32, i32)] = match v {
        0 => &[
            (6, 1, 11, -21, 8),
            (-4, 3, -5, -28, 10),
            (-12, 6, -16, -11, 6),
            (7, 7, 9, -9, 7),
        ],
        1 => &[
            (-6, 2, -11, -23, 9),
            (5, 3, 7, -30, 9),
            (12, 7, 16, -10, 6),
            (-5, 8, -4, -8, 8),
        ],
        2 => &[
            (-8, 1, -13, -20, 8),
            (8, 2, 13, -25, 8),
            (0, 5, -1, -29, 10),
            (-11, 8, -14, -5, 6),
        ],
        _ => &[
            (0, 1, 3, -30, 9),
            (-9, 5, -13, -21, 8),
            (9, 6, 13, -16, 8),
            (0, 9, 0, -7, 7),
        ],
    };
    for &(x, y, u, t, r) in splinters {
        c.poly(
            &[
                (x - r, y - 3),
                (u - r / 2, t + 6),
                (u, t),
                (u + r / 2 + 1, t + 8),
                (x + r, y - 3),
                (x, y),
            ],
            OBSIDIAN[0],
        );
        c.poly(
            &[
                (x - r, y - 3),
                (u - r / 2, t + 6),
                (u, t),
                (u + 1, t + 9),
                (x + 1, y - 1),
            ],
            OBSIDIAN[1],
        );
        // The edges catch the light, as on glass.
        c.line((u - r / 2, t + 6), (u, t), OBSIDIAN[2]);
        c.line((u - r / 2, t + 7), (u, t + 1), OBSIDIAN[2]);
        c.line((u, t), (u + 1, t + 8), OBSIDIAN[2]);
        c.line((x - r + 1, y - 5), (u - r / 2, t + 9), OBSIDIAN[2]);
    }
}

/// Thin lines of fire at the foot of the black rock.
fn cracks(c: &mut Canvas, v: usize) {
    let lines: &[[Point; 3]] = match v {
        0 => &[[(-6, 1), (-3, -5), (-5, -10)], [(6, 4), (9, 0), (8, -3)]],
        1 => &[[(3, 0), (6, -6), (4, -12)], [(-7, 5), (-5, 1), (-7, -2)]],
        2 => &[
            [(-2, 2), (1, -4), (-1, -10)],
            [(8, -2), (11, -7), (10, -11)],
        ],
        _ => &[
            [(-11, 1), (-8, -4), (-10, -9)],
            [(8, 3), (11, -2), (10, -6)],
        ],
    };
    for [a, b, end] in lines {
        c.line(*a, *b, FIRE[0]);
        c.line(*b, *end, FIRE[0]);
        c.rect((b.0, b.1 - 1), 1, 3, FIRE[1]);
    }
}

/// Points in the middle of a vein, from the left to the right.
type Band = [Point; 5];

const ON_BOULDERS: [Band; 4] = [
    [(-17, -6), (-10, -4), (-4, -6), (3, -9), (13, -12)],
    [(-17, 1), (-10, -1), (-4, -5), (4, -10), (13, -18)],
    [(-18, -15), (-11, -10), (-5, -6), (2, -3), (13, -8)],
    [(-13, -1), (-7, -3), (-2, -8), (4, -13), (12, -19)],
];
const ON_SPLINTERS: [Band; 4] = [
    [(-16, 0), (-9, -3), (-3, -7), (3, -9), (12, -13)],
    [(-14, -11), (-9, -7), (-3, -5), (4, -8), (15, -3)],
    [(-15, -11), (-9, -9), (-4, -7), (2, -5), (13, -11)],
    [(-15, -10), (-10, -7), (-5, -5), (2, -9), (13, -4)],
];
/// Pixels of a vein above and below each of its points: wide twice.
const HALVES: [i32; 5] = [0, 3, 1, 4, 0];

/// A seam of ore that crosses the rock from side to side, with facets that shine
/// and two loose lumps.
fn vein(c: &mut Canvas, band: Band, ore: Ramp) {
    for (more, color) in [(2, INK), (1, ore[0]), (0, ore[1])] {
        let points = band.iter().zip(HALVES);
        let above = points.clone().map(|(&(x, y), half)| (x, y - half - more));
        let below = points.rev().map(|(&(x, y), half)| (x, y + half + more));
        c.poly(&above.chain(below).collect::<Vec<_>>(), color);
    }
    for (x, y) in [band[1], band[3]] {
        c.stamp((x - 3, y - 3), &["...2", "..22", ".221", "221", ".1"], &ore);
        c.line((x + 1, y), (x + 3, y + 2), ore[0]);
    }
    for (x, y) in [
        (band[1].0 - 1, band[1].1 + 7),
        (band[3].0 + 2, band[3].1 + 8),
    ] {
        c.stamp(
            (x, y),
            &[".000.", "03320", "03210", ".010."],
            &[INK, ore[0], ore[1], ore[2]],
        );
    }
}

/// A low heap of broken stones.
fn rubble(c: &mut Canvas, v: usize) {
    // Middle of the foot, half-width and height.
    let stones: &[(i32, i32, i32, i32)] = match v {
        0 => &[
            (4, -2, 7, 9),
            (-6, 0, 7, 8),
            (12, 2, 5, 6),
            (3, 5, 6, 7),
            (-12, 5, 4, 4),
        ],
        1 => &[
            (-4, -2, 8, 9),
            (7, 0, 6, 7),
            (-12, 3, 5, 6),
            (0, 5, 7, 6),
            (12, 5, 4, 4),
        ],
        2 => &[
            (0, -3, 7, 10),
            (-9, 1, 6, 7),
            (9, 1, 6, 6),
            (-2, 5, 6, 6),
            (6, 7, 4, 4),
        ],
        _ => &[
            (6, -2, 8, 8),
            (-5, -1, 6, 9),
            (-13, 4, 4, 5),
            (-2, 5, 7, 7),
            (10, 5, 5, 6),
        ],
    };
    for &(x, y, r, h) in stones {
        let t = y - h;
        c.poly(
            &[
                (x - r, y - 1),
                (x - r + 1, t + 3),
                (x - 1, t),
                (x + r - 1, t + 2),
                (x + r, y - 2),
                (x + 1, y + 1),
            ],
            INK,
        );
        c.poly(
            &[
                (x - r + 1, y - 1),
                (x - r + 2, t + 3),
                (x - 1, t + 1),
                (x + r - 2, t + 3),
                (x + r - 1, y - 2),
                (x + 1, y),
            ],
            ROCK[0],
        );
        c.poly(
            &[
                (x - r + 1, y - 1),
                (x - r + 2, t + 3),
                (x - 1, t + 1),
                (x + 1, t + 4),
                (x, y),
            ],
            ROCK[1],
        );
        c.poly(
            &[
                (x - r + 2, t + 3),
                (x - 1, t + 1),
                (x + r - 2, t + 3),
                (x + 1, t + 4),
            ],
            ROCK[2],
        );
    }
}
