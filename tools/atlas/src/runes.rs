//! The four runes. Each has its own outline, so that nobody needs the colors to
//! tell them apart: a diamond with a flame, a square with a mountain, a circle
//! with a sun, a triangle with an eye. Around them there is nothing, so they can
//! lie on anything.
use crate::{Point, paint::Canvas, palette::*};
use image::{Rgba, RgbaImage, imageops};

pub const COUNT: usize = 4;
/// Side of a rune, and of the seal behind a weapon.
const SMALL: i32 = 18;
const LARGE: i32 = 48;

const FACES: [([Color; 4], [&str; 16]); COUNT] = [
    (
        [FIRE[1], RED[0], GOLD_LEAF[2], FIRE[1]],
        [
            ".......11.......",
            "......1221......",
            ".....122321.....",
            "....12233221....",
            "...1222332321...",
            "..122323333221..",
            ".12223333333221.",
            "1222333333332221",
            "1222333443332221",
            ".12234444443221.",
            "..122444444221..",
            "...1222442221...",
            "....12222221....",
            ".....122221.....",
            "......1221......",
            ".......11.......",
        ],
    ),
    (
        [TRAIL_FOREST[1], WALNUT[1], BONE[1], TRAIL_FOREST[2]],
        [
            ".11111111111111.",
            "1111111111111111",
            "1122222222222211",
            "1122222222222211",
            "1122222332222211",
            "1122223333222211",
            "1122223333222211",
            "1122233333323211",
            "1122333223333211",
            "1123332222333311",
            "1123333333333311",
            "1144444444444411",
            "1122222222222211",
            "1122222222222211",
            "1111111111111111",
            ".11111111111111.",
        ],
    ),
    (
        [BONE[2], OILSKIN[1], HOLY[2], GOLD[2]],
        [
            ".....111111.....",
            "...1122222211...",
            "..122222222221..",
            ".12222233222221.",
            ".12232233223221.",
            "1222232222322221",
            "1222222332222221",
            "1233223333223321",
            "1233223333223321",
            "1222222332222221",
            "1222232222322221",
            ".12232233223221.",
            ".12222233222221.",
            "..122222222221..",
            "...1122222211...",
            ".....111111.....",
        ],
    ),
    (
        [NIGHT[1], ARCANE[1], VIOLET[1], ARCANE[2]],
        [
            ".......11.......",
            "......1221......",
            ".....122221.....",
            ".....122221.....",
            "....12233221....",
            "...1234444321...",
            "...1234044321...",
            "..122340443221..",
            "..123344443321..",
            ".12223344332221.",
            ".12222233222221.",
            "1222222222222221",
            "1222222222222221",
            "1222222222222221",
            "1222222222222221",
            ".11111111111111.",
        ],
    ),
];

pub fn rune(c: &mut Canvas, index: usize) {
    let (colors, rows) = &FACES[index % COUNT];
    c.stamp(
        (1, 1),
        rows,
        &[INK, colors[0], colors[1], colors[2], colors[3]],
    );
    if index >= COUNT {
        shatter(c);
    }
    c.outline(INK);
}

/// Without its colors, split from top to bottom, with a piece missing. The
/// outline can still be recognized.
fn shatter(c: &mut Canvas) {
    dull(c);
    let whole = c.image.clone();
    let side = c.image.width() as i32;
    let at = |(x, y): Point| (x * side / SMALL, y * side / SMALL);
    let cracks: [&[Point]; 3] = [
        &[(9, 0), (7, 3), (10, 7), (8, 11), (10, 14), (8, 17)],
        &[(10, 7), (13, 5)],
        &[(8, 11), (4, 13)],
    ];
    for crack in cracks {
        for pair in crack.windows(2) {
            let (from, to) = (at(pair[0]), at(pair[1]));
            c.line(from, to, INK);
            if side > SMALL {
                c.line((from.0 + 1, from.1), (to.0 + 1, to.1), INK);
            }
        }
    }
    // The cracks stop at the edge.
    for (x, y, pixel) in whole.enumerate_pixels() {
        if pixel.0[3] == 0 {
            c.image.put_pixel(x, y, *pixel);
        }
    }
    let missing = side * 25 / SMALL;
    for y in side * 11 / SMALL..side {
        for x in side * 11 / SMALL..side {
            if x + y >= missing {
                c.image.put_pixel(x as u32, y as u32, Rgba([0; 4]));
            }
        }
    }
}

fn dull(c: &mut Canvas) {
    for pixel in c.image.pixels_mut() {
        let [r, g, b, a] = pixel.0;
        let light = (u32::from(r) * 3 + u32::from(g) * 5 + u32::from(b) * 2) / 10;
        let grey = 50 + light * 110 / 255;
        *pixel = Rgba([grey as u8, grey as u8, (grey + 10) as u8, a]);
    }
}

/// The same outline, large, to put behind a weapon: one for each rune, then the
/// one for a weapon that has no rune yet, then the broken ones.
fn seal(c: &mut Canvas, index: usize) {
    let kind = index % (COUNT + 1);
    let (fill, inner, edge, line, thin) = [
        (CARPET[0], VELVET[0], FIRE[1], GOLD_LEAF[2], FIRE[1]),
        (
            WALNUT[0],
            WALNUT[1],
            TRAIL_FOREST[1],
            BONE[1],
            TRAIL_FOREST[0],
        ),
        (OILSKIN[0], TRAIL_FOREST[0], BONE[2], HOLY[1], OILSKIN[1]),
        (DAMASK[0], VIOLET[0], ARCANE[1], VIOLET[2], ARCANE[1]),
        (GRANITE[0], NIGHT[0], ROCK[1], ROCK[0], ROCK[0]),
    ][kind];
    let layers = [
        (23, edge),
        (21, fill),
        (20, line),
        (19, inner),
        (13, thin),
        (12, inner),
    ];
    for (reach, color) in layers {
        match kind {
            0 => c.poly(
                &[
                    (24, 24 - reach),
                    (24 + reach, 24),
                    (24, 24 + reach),
                    (24 - reach, 24),
                ],
                color,
            ),
            // The one without a rune is nearly a circle, unlike the runes.
            1 | 4 => {
                let r = reach - 3;
                let cut = if kind == 1 { 3.min(reach / 4) } else { r / 2 };
                c.poly(
                    &[
                        (24 - r + cut, 24 - r),
                        (24 + r - cut, 24 - r),
                        (24 + r, 24 - r + cut),
                        (24 + r, 24 + r - cut),
                        (24 + r - cut, 24 + r),
                        (24 - r + cut, 24 + r),
                        (24 - r, 24 + r - cut),
                        (24 - r, 24 - r + cut),
                    ],
                    color,
                );
            }
            3 => c.poly(
                &[
                    (24, 26 - reach),
                    (24 + reach, 22 + reach),
                    (24 - reach, 22 + reach),
                ],
                color,
            ),
            _ => c.oval((24, 24), reach - 1, reach - 1, color),
        }
    }
    if kind < COUNT {
        if kind == 3 {
            // A stud on each corner of the triangle.
            for (x, y) in [(0, -16), (17, 15), (-17, 15)] {
                c.rect((23 + x, 23 + y), 3, 3, line);
            }
        } else {
            for (x, y) in [(0, -1), (1, 0), (0, 1), (-1, 0)] {
                let far = if kind == 0 { 21 } else { 20 };
                c.rect((23 + x * far, 23 + y * far), 3, 3, line);
            }
        }
    }
    if index > COUNT {
        shatter(c);
    }
}

/// A block of the stone barrier: many of them, side by side, make a wall.
const BLOCK: Point = (20, 30);
fn block(c: &mut Canvas) {
    let (left, right, top) = (CINDER[1], TRAIL_ROCKS[0], PAVING[2]);
    // Narrower above, and no two corners alike, or it would look like a crate.
    c.poly(&[(3, 6), (10, 9), (10, 28), (1, 24), (2, 14)], left);
    c.poly(&[(10, 9), (16, 5), (18, 15), (18, 24), (10, 28)], right);
    c.poly(&[(9, 1), (16, 5), (10, 9), (3, 6)], top);
    c.line((3, 6), (10, 9), BONE[1]);
    c.line((10, 9), (16, 5), BONE[1]);
    c.line((9, 1), (12, 3), BONE[2]);
    let cracks: [&[Point]; 3] = [
        &[(13, 8), (12, 13), (15, 16), (13, 21)],
        &[(5, 10), (7, 15), (4, 19)],
        &[(10, 20), (7, 23)],
    ];
    for crack in cracks {
        for pair in crack.windows(2) {
            c.line(pair[0], pair[1], CINDER[0]);
        }
    }
    c.rect((12, 23), 4, 1, TRAIL_ROCKS[1]);
    c.rect((16, 11), 1, 3, TRAIL_ROCKS[1]);
    c.outline(INK);
}

/// Open jaws, flat on the ground.
const TRAP: Point = (34, 20);
fn trap(c: &mut Canvas) {
    c.oval((17, 10), 14, 7, STEEL[0]);
    c.oval((17, 9), 14, 7, STEEL[1]);
    c.oval((17, 10), 11, 5, NIGHT[1]);
    for (x, y) in [(8, 7), (12, 5), (17, 4), (22, 5), (26, 7)] {
        c.line((x, y), (x, y + 2), STEEL[2]);
    }
    for (x, y) in [(8, 13), (12, 15), (17, 16), (22, 15), (26, 13)] {
        c.line((x, y), (x, y - 2), STEEL[2]);
    }
    c.rect((2, 9), 3, 3, BRONZE[1]);
    c.rect((29, 9), 3, 3, BRONZE[1]);
    c.outline(INK);
}

/// The runes and the broken ones, then the seals, then the broken seals, and at
/// the end what stays on the ground. A row of seals holds one more than there
/// are runes, so that the frames already in the game do not move.
pub fn sheet() -> RgbaImage {
    let width = 1 + (COUNT as u32 + 1) * (LARGE as u32 + 1);
    let mut sheet = RgbaImage::new(
        width,
        SMALL as u32 + 2 * LARGE as u32 + 4 + BLOCK.1 as u32 + 1,
    );
    let mut put = |size: Point, at: Point, draw: &dyn Fn(&mut Canvas)| {
        let mut c = Canvas::new(size, (0, 0));
        draw(&mut c);
        imageops::replace(&mut sheet, &c.image, at.0.into(), at.1.into());
    };
    for index in 0..COUNT * 2 {
        let at = (1 + index as i32 * (SMALL + 1), 1);
        put((SMALL, SMALL), at, &|c| rune(c, index));
    }
    let per_row = (COUNT + 1) as i32;
    for index in 0..COUNT * 2 + 1 {
        let (row, column) = (index as i32 / per_row, index as i32 % per_row);
        let at = (1 + column * (LARGE + 1), SMALL + 2 + row * (LARGE + 1));
        put((LARGE, LARGE), at, &|c| seal(c, index));
    }
    let row = SMALL + 2 * LARGE + 4;
    put(BLOCK, (1, row), &block);
    put(TRAP, (BLOCK.0 + 2, row), &trap);
    sheet
}
