//! Palisade and buildings of the city. Coordinates start from the middle of the
//! tile in the middle.
use crate::{Point, paint::Canvas, palette::*};

/// A sharpened trunk: middle of its foot, height above it.
fn stake(c: &mut Canvas, (x, y): Point, h: i32) {
    const HALF: i32 = 5;
    let top = y - h;
    let neck = top + 9;
    // Ink around each one, to tell it from the next.
    c.rect((x - HALF - 1, neck), 2 * HALF + 3, h - 8, INK);
    c.poly(
        &[(x - HALF - 1, neck), (x, top - 2), (x + HALF + 1, neck)],
        INK,
    );
    c.rect((x - HALF, neck), 2 * HALF + 1, h - 9, BARK[0]);
    c.rect((x - HALF, neck), 8, h - 9, BARK[1]);
    c.rect((x - HALF + 1, neck), 2, h - 9, BARK[2]);
    c.rect((x - HALF + 1, y), 2 * HALF - 1, 1, BARK[0]);
    // The cut is pale wood.
    c.poly(
        &[(x - HALF, neck), (x, top), (x + HALF, neck), (x, neck + 2)],
        BARK[2],
    );
    c.poly(&[(x - HALF, neck), (x, top), (x, neck + 1)], BRONZE[2]);
    // Cracks, and two ropes that hold the stakes together.
    c.rect((x - 1, y - 12), 1, 6, BARK[0]);
    for up in [22, 19] {
        c.rect((x - HALF, y - up), 2 * HALF + 1, 2, LEATHER[0]);
        c.rect((x - HALF, y - up), 7, 1, LEATHER[2]);
    }
}

/// Stakes on one tile. The ring turns, so the piece is the same from every side
/// and as wide as the tile: it meets those next to it and across its corners.
pub fn palisade(c: &mut Canvas, _: usize, v: usize) {
    let heights = [
        [35, 38, 34, 37, 36],
        [37, 34, 38, 35, 38],
        [34, 37, 36, 38, 34],
        [38, 35, 37, 34, 37],
    ][v];
    for index in [0, 4, 1, 3, 2] {
        let x = (index as i32 - 2) * 11;
        let y = [0, 3, 5, 3, 0][index];
        stake(c, (x, y), heights[index]);
    }
    c.outline(INK);
}

/// The chest where everybody keeps their things: pale wood bound with iron, as
/// large as a tile and taller than the dragon's.
pub fn vault(c: &mut Canvas, _: usize, _: usize) {
    /// Pixels from a corner to the other, and up to the lid.
    const SIDE: i32 = 19;
    const BODY: i32 = 15;
    const LID: i32 = 8;
    let sides = [
        (Side::Left, TRAIL_MEADOW, STEEL),
        (
            Side::Right,
            [BARK[1], BRONZE[1], TRAIL_MEADOW[0]],
            [NIGHT[1], STEEL[0], ROCK[1]],
        ),
    ];
    for (side, wood, iron) in sides {
        for along in 0..SIDE {
            for up in 0..BODY + LID {
                let is_band = !(3..SIDE - 3).contains(&along);
                let color = match up {
                    // The gap under the lid, between two strips of iron.
                    BODY => INK,
                    0 | 1 => iron[0],
                    _ if up == BODY + 1 || up == BODY - 1 => iron[1],
                    _ if is_band && along % (SIDE - 1) == 0 => iron[2],
                    _ if is_band => iron[1],
                    _ if up % 5 == 0 => wood[0],
                    _ if up % 5 == 4 => wood[2],
                    _ => wood[1],
                };
                let (x, y) = match side {
                    Side::Left => (along - SIDE, (along + 1) / 2 - up),
                    Side::Right => (along, (SIDE - along) / 2 - up),
                };
                c.dot((x, y), color);
            }
        }
    }
    // The top of the lid, by half pixels from its middle towards the two sides.
    let middle = -(BODY + LID);
    for y in -SIDE..SIDE {
        for x in -SIDE..SIDE {
            let (right, left) = (2 * y + 1 + x, 2 * y - x);
            let edge = right.abs().max(left.abs());
            if edge > SIDE {
                continue;
            }
            let color = match () {
                () if edge > SIDE - 4 || right.abs() < 3 => STEEL[1],
                () if (left + SIDE) % 8 == 0 => TRAIL_MEADOW[1],
                () => TRAIL_MEADOW[2],
            };
            c.dot((x, y + middle), color);
        }
    }
    // The lock, in the middle of the side in the sun.
    c.stamp(
        (-SIDE / 2 - 4, SIDE / 4 - BODY - 3),
        &[
            ".00000.", "0222110", "0211110", "0113110", "0113110", ".01110.", "..000..",
        ],
        &[INK, GOLD[1], GOLD[2], NIGHT[0]],
    );
    c.outline(INK);
}

/// Pixels of a wall from its corner to the other, on the screen.
const WIDTH: i32 = 60;
/// Pixels of a wall up to the eaves, and from there to the ridge.
const HEIGHT: i32 = 34;
const RISE: i32 = 38;
/// Pixels that the roof goes past the walls.
const EAVES: i32 = 6;

/// The two walls that can be seen. The left one is in the sun.
#[derive(Clone, Copy, PartialEq)]
enum Side {
    Left,
    Right,
}

impl Side {
    /// Position on the screen of a point of the wall: pixels from its left end,
    /// and up from the ground.
    fn at(self, along: i32, up: i32) -> Point {
        match self {
            Self::Left => (along - WIDTH, (along + 1) / 2 - up),
            Self::Right => (along, (WIDTH - along) / 2 - up),
        }
    }

    /// Colors of something on this wall.
    fn lit(self, [dark, mid, light]: Ramp) -> Ramp {
        match self {
            Self::Left => [dark, mid, light],
            Self::Right => [INK, dark, mid],
        }
    }

    /// Like [`Canvas::stamp`], but it lies on the wall. The place is that of the
    /// lower left corner.
    fn stamp(self, c: &mut Canvas, (along, up): Point, rows: &[&str], colors: &[Color]) {
        for (j, row) in rows.iter().rev().enumerate() {
            for (i, key) in row.bytes().enumerate() {
                if key.is_ascii_digit() {
                    let at = self.at(along + i as i32, up + j as i32);
                    c.dot(at, colors[(key - b'0') as usize]);
                }
            }
        }
    }

    fn rect(self, c: &mut Canvas, (along, up): Point, w: i32, h: i32, color: Color) {
        for i in along..along + w {
            for j in up..up + h {
                c.dot(self.at(i, j), color);
            }
        }
    }
}

/// The free shop, the shop and a house. Their fronts look at who stands there:
/// the first to the bottom right, the others to the bottom left.
pub fn building(c: &mut Canvas, kind: usize, _: usize) {
    match kind {
        0 => free_shop(c),
        1 => shop(c),
        _ => house(c),
    }
    c.outline(INK);
}

/// Height of the wall with the front, up to the roof.
fn gable(along: i32) -> i32 {
    HEIGHT + RISE - (2 * along + 1 - WIDTH).abs() * RISE / WIDTH
}

/// Timber and plaster on stones, with the gable in front.
fn walls(c: &mut Canvas, front: Side) {
    for side in [Side::Left, Side::Right] {
        let plaster = if side == Side::Left { BONE } else { PLASTER };
        let (wood, stone) = (side.lit(BARK), side.lit(ROCK));
        for along in 0..WIDTH {
            let top = if side == front {
                gable(along)
            } else {
                HEIGHT + 4
            };
            for up in 0..top {
                let is_post = !(4..WIDTH - 4).contains(&along);
                let is_king = side == front && up > HEIGHT && (along - WIDTH / 2 + 1).abs() < 3;
                let color = match up {
                    0..8 => match up % 4 {
                        3 => stone[2],
                        0 => stone[0],
                        _ if (along + up / 4 * 5) % 10 == 0 => stone[0],
                        _ => stone[1],
                    },
                    9 | HEIGHT => wood[2],
                    8 | 33 => wood[1],
                    _ if is_post => wood[if along % (WIDTH - 4) == 0 { 2 } else { 1 }],
                    _ if is_king => wood[1],
                    10 | 32 => plaster[0],
                    _ => plaster[1],
                };
                c.dot(side.at(along, up), color);
            }
        }
    }
}

/// The slope of the roof that can be seen, and the end of the other one over the
/// front.
fn roof(c: &mut Canvas, front: Side, cover: Ramp, tile: fn(i32, i32) -> usize) {
    let half = WIDTH as f32 / 2.0;
    let slope = RISE as f32 / half;
    let ridge = (HEIGHT + RISE + 3) as f32;
    let flip = if front == Side::Right { 1 } else { -1 };
    let edge = half + EAVES as f32;
    for y in -110..60 {
        for x in -90..90 {
            // From the screen to the roof, in pixels of width as the walls: down
            // from the ridge, and along it towards the front.
            let across = (x * flip) as f32 + 0.5;
            let down = (y as f32 + ridge - across / 2.0) / (1.0 + slope);
            let along = across + down;
            if (0.0..edge).contains(&down) && along.abs() < edge {
                // Steps of half a pixel keep the rows even.
                let tone = tile((down * 2.0) as i32, (along + 100.0) as i32);
                c.dot((x, y), cover[tone]);
            }
        }
    }
    // The boards that close the roof in front.
    let edge = half as i32 + EAVES;
    for across in -edge..=edge {
        let up = ridge - across.abs() as f32 * slope;
        let x = (edge - across) * flip;
        let y = ((edge + across) as f32 / 2.0 - up).round() as i32;
        let boards = [cover[2], cover[1], cover[0], BARK[2], BARK[1], INK];
        for (j, color) in boards.into_iter().enumerate() {
            c.dot((x, y + j as i32 - 1), color);
        }
    }
}

/// Tone of a roof of tiles, by half pixels down from the ridge and pixels along
/// it. Each row begins half a tile later.
fn tiles(down: i32, along: i32) -> usize {
    let (row, inside) = (down / 10, down % 10);
    let column = along + row % 2 * 4;
    match () {
        () if inside > 7 || column % 8 == 0 => 0,
        () if inside < 3 && column % 8 < 5 => 2,
        () if (column / 8 * 5 + row * 3) % 11 == 0 => 2,
        () => 1,
    }
}

/// Tone of a thatched roof: a few thick layers with a ragged end.
fn straw(down: i32, along: i32) -> usize {
    let stalk = along / 2;
    let ragged = (stalk * 7 + stalk / 3 * 5) % 5;
    let shifted = down + ragged * 2;
    let (layer, inside) = (shifted / 26, shifted % 26);
    match () {
        () if inside > 21 => 0,
        () if inside < 8 => 2,
        () if (stalk + layer * 3) % 6 == 0 && inside < 15 => 2,
        () => 1,
    }
}

fn window(c: &mut Canvas, side: Side, at: Point) {
    let wood = side.lit(BARK);
    side.stamp(
        c,
        at,
        &[
            "222222222222",
            "100000000001",
            "105560055601",
            "105550055501",
            "105550055501",
            "100000000001",
            "105550055501",
            "104550045501",
            "104450044501",
            "100000000001",
            "222222222222",
            "111111111111",
        ],
        &[INK, wood[1], wood[2], INK, GOLD[0], GOLD[1], GOLD[2]],
    );
}

fn door(c: &mut Canvas, side: Side, at: Point) {
    let wood = side.lit(LEATHER);
    const PLANKS: &str = "0121101110111210";
    const IRON: &str = "0333333333333330";
    let mut rows = vec![
        "....00000000....",
        "..001110111100..",
        ".01110111011110.",
        "0121101110111210",
    ];
    rows.extend([PLANKS, IRON, PLANKS, PLANKS, PLANKS, PLANKS, PLANKS, PLANKS]);
    rows.extend(["0121101110114410", "0121101110114410"]);
    rows.extend([PLANKS, PLANKS, PLANKS, PLANKS, IRON]);
    rows.extend([PLANKS; 6]);
    side.stamp(c, at, &rows, &[INK, wood[1], wood[2], STEEL[0], GOLD[1]]);
}

/// Round board over the front, with the trade of who works there.
fn sign(c: &mut Canvas, front: Side, rows: &[&str], colors: &[Color]) {
    let (x, y) = front.at(WIDTH / 2, HEIGHT + 14);
    c.oval((x, y), 13, 13, INK);
    c.oval((x, y), 12, 12, GOLD[0]);
    c.oval((x, y - 1), 11, 11, GOLD[1]);
    c.oval((x, y), 10, 10, BONE[2]);
    let (w, h) = (rows[0].len() as i32, rows.len() as i32);
    c.stamp((x - w / 2, y - h / 2), rows, colors);
}

/// Everything here is a gift: it is on the sign, and on the counter.
fn free_shop(c: &mut Canvas) {
    let front = Side::Right;
    walls(c, front);
    window(c, Side::Left, (10, 14));
    window(c, Side::Left, (38, 14));
    counter(c, front, 12, 36);
    roof(c, front, BLUE, tiles);
    awning(c, front, (8, 25), 44, [BLUE, BONE]);
    sign(
        c,
        front,
        &[
            "..000...000..",
            ".03330.03330.",
            ".03003030030.",
            "..000333000..",
            "0000000000000",
            "0221133311110",
            "0211133311110",
            "0000000000000",
            ".01113331110.",
            ".01113331110.",
            ".01113331110.",
            ".00000000000.",
        ],
        &[INK, RED[1], RED[2], GOLD[1]],
    );
}

/// A counter open to everybody, with things to take.
fn counter(c: &mut Canvas, side: Side, along: i32, w: i32) {
    side.rect(c, (along, 10), w, 20, INK);
    side.rect(c, (along + 1, 10), w - 2, 18, NIGHT[1]);
    side.rect(c, (along - 2, 8), w + 4, 4, BARK[1]);
    side.rect(c, (along - 2, 11), w + 4, 1, BARK[2]);
    side.rect(c, (along - 2, 7), w + 4, 1, INK);
    let sword = &[".1.", ".1.", ".1.", ".1.", ".1.", "222", ".3."];
    side.stamp(
        c,
        (along + 4, 12),
        sword,
        &[INK, STEEL[2], GOLD[1], LEATHER[2]],
    );
    let flask = &["..33..", "..11..", ".1321.", "132221", "122221", ".1111."];
    for (at, ramp) in [(11, RED), (27, TEAL)] {
        side.stamp(
            c,
            (along + at, 12),
            flask,
            &[INK, ramp[0], ramp[1], ramp[2]],
        );
    }
    side.stamp(
        c,
        (along + 19, 12),
        &[".222.", "21112", "21112", "22222", "11111"],
        &[INK, GOLD[0], GOLD[1]],
    );
}

/// Striped cloth over the front. The place is that of its lower left corner.
fn awning(c: &mut Canvas, side: Side, (along, up): Point, w: i32, stripes: [Ramp; 2]) {
    for i in 0..w {
        let stripe = stripes[(i / 6 % 2) as usize];
        // Each stripe ends in a round flap.
        let flap = i32::from((1..5).contains(&(i % 6)));
        for j in -flap..9 {
            // It comes forward as it goes down.
            let out = (9 - j) * 2 / 3;
            let (x, y) = side.at(along + i, up + j);
            let x = x + if side == Side::Left { -out } else { out };
            let tone = match j {
                ..1 => 0,
                1..6 => 1,
                _ => 2,
            };
            c.rect((x, y + out / 2), 1, 2, stripe[tone]);
        }
    }
}

/// Materials go in and tools come out: a forge, logs and ore.
fn shop(c: &mut Canvas) {
    let front = Side::Left;
    walls(c, front);
    forge(c, front, (7, 0));
    door(c, front, (39, 0));
    window(c, Side::Right, (38, 15));
    roof(c, front, RED, tiles);
    chimney(c, (17, -52), 30, true);
    logs(c, (11, 24));
    sign(
        c,
        front,
        &[
            "...00000.....",
            "..0322210....",
            "..0222110....",
            "...00400.....",
            ".....0400000.",
            "000000000000.",
            "03333322210..",
            ".0022222210..",
            "...0022100...",
            "....02210....",
            "..000222100..",
            "..0222222110.",
            "..0000000000.",
        ],
        &[INK, STEEL[0], STEEL[1], STEEL[2], LEATHER[1]],
    );
}

/// Arch of stone with the fire inside.
fn forge(c: &mut Canvas, side: Side, at: Point) {
    side.stamp(
        c,
        at,
        &[
            ".......33322222.......",
            "....333122122133322...",
            "...31221111111122132..",
            "..3221100000000112212.",
            ".33111000000000001122.",
            ".32100000000000000121.",
            "3310000000000000000122",
            "3210000000000000000112",
            "3210000000400000000121",
            "1110000004400000000111",
            "3210000044540004000121",
            "3310004045540044000122",
            "3210004455554045400121",
            "3210044555654455400121",
            "1110045566655565440111",
            "3210045666665666540121",
            "3310455666666666554122",
            "3210111111111111111121",
            "3213333333333333332121",
            "1112222122222212222111",
            "3212222122222212222121",
            "3311111111111111111122",
            "3212221222222122222121",
            "3212221222222122222121",
        ],
        &[INK, ROCK[0], ROCK[1], ROCK[2], FIRE[0], FIRE[1], FIRE[2]],
    );
}

/// Square chimney: its lowest corner, and height.
fn chimney(c: &mut Canvas, (x, y): Point, h: i32, is_lit: bool) {
    const HALF: i32 = 8;
    for i in 0..HALF {
        for up in 0..h {
            let rise = (i + 1) / 2 + up;
            let is_rim = up >= h - 5;
            let tone = |light: usize| match () {
                () if up == h - 6 => 0,
                () if is_rim => light,
                () if up % 5 == 0 || (i + up / 5 * 3) % 7 == 0 => 0,
                () => light - 1,
            };
            c.dot((x - i, y - rise), ROCK[tone(2)]);
            c.dot((x + 1 + i, y - rise), ROCK[tone(1).min(1)]);
        }
    }
    let top = y - h - HALF / 2;
    c.oval((x, top + 1), HALF - 1, 3, ROCK[2]);
    c.oval((x, top + 1), HALF - 3, 2, INK);
    if is_lit {
        c.oval((x, top + 2), HALF - 5, 1, FIRE[1]);
    }
}

/// Logs against the right wall, seen from their ends.
fn logs(c: &mut Canvas, (x, y): Point) {
    for (i, up) in [(0, 0), (1, 0), (2, 0), (0, 1), (1, 1), (0, 2)] {
        let at = (x + i * 8 + up * 4, y - i * 4 - up * 9);
        c.oval(at, 5, 5, INK);
        c.oval(at, 4, 4, BARK[1]);
        c.oval(at, 3, 3, BRONZE[2]);
        c.oval(at, 1, 1, BARK[2]);
        c.rect((at.0 - 3, at.1 - 3), 2, 1, BARK[2]);
    }
}

fn house(c: &mut Canvas) {
    let front = Side::Left;
    walls(c, front);
    door(c, front, (22, 0));
    window(c, Side::Right, (10, 14));
    window(c, Side::Right, (38, 14));
    // A small round window under the roof.
    let (x, y) = front.at(WIDTH / 2, HEIGHT + 13);
    c.oval((x, y), 5, 5, BARK[2]);
    c.oval((x, y), 4, 4, INK);
    c.oval((x, y), 3, 3, GOLD[1]);
    c.rect((x - 3, y), 7, 1, INK);
    c.rect((x, y - 3), 1, 7, INK);
    roof(c, front, GOLD_LEAF, straw);
    chimney(c, (22, -50), 24, false);
}
