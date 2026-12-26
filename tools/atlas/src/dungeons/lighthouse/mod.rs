//! The lighthouse without light: wet stone and planks, chains, broken lenses and
//! cocoons. Everything is a little darker and calmer than in the open world, so
//! that the flames and who walks there stand out.

mod dwellers;
mod great_moth;
pub mod signs;
mod wings;

pub use dwellers::{keeper, moth, snuffer};

use super::{Boss, Look};
use crate::{Point, characters::link, paint::Canvas, palette::*, scenery::diamond};

pub const LOOK: Look = Look {
    tile,
    wall,
    prop,
    portal: |c, row, frame| [tower, daylight][row](c, frame),
    ways: super::passages::TOWER,
    boss: Some(Boss {
        actor: "GreatMoth",
        group: "GREAT_MOTH",
        paint: great_moth::frame,
    }),
};

/// Frames of a brazier, dead and lit.
pub const FLICKERS: usize = 8;

/// Value in `0..count` that depends only on the arguments.
fn roll(x: i32, y: i32, salt: i32, count: i32) -> i32 {
    let mut z = (x as u32).wrapping_mul(0x9E37_79B1)
        ^ (y as u32).wrapping_mul(0x85EB_CA77)
        ^ (salt as u32).wrapping_mul(0xC2B2_AE3D);
    z = (z ^ (z >> 15)).wrapping_mul(0x2C1B_3C6D);
    z = (z ^ (z >> 12)).wrapping_mul(0x297A_2D39);
    ((z ^ (z >> 15)) % count as u32) as i32
}

fn mixed(a: Color, b: Color) -> Color {
    std::array::from_fn(|i| ((u16::from(a[i]) + u16::from(b[i])) / 2) as u8)
}

fn add((x, y): Point, (u, v): Point) -> Point {
    (x + u, y + v)
}

/// Slabs of the wet floor for each variant: from, to, in the units of
/// [`diamond`].
const SLABS: [&[(Point, Point)]; 4] = [
    &[
        ((0, 0), (48, 28)),
        ((0, 28), (26, 48)),
        ((26, 28), (48, 48)),
    ],
    &[((0, 0), (26, 48)), ((26, 0), (48, 48))],
    &[((0, 0), (22, 24)), ((22, 0), (48, 24)), ((0, 24), (48, 48))],
    &[((0, 0), (48, 48))],
];

fn tile(c: &mut Canvas, row: usize, v: usize) {
    if row == 0 { slabs(c, v) } else { planks(c, v) }
}

fn slabs(c: &mut Canvas, v: usize) {
    let joint = mixed(WET_STONE[0], WET_STONE[1]);
    diamond(|p, u, w| {
        let (from, to) = SLABS[v]
            .iter()
            .find(|(from, to)| (from.0..to.0).contains(&u) && (from.1..to.1).contains(&w))
            .expect("the slabs cover the tile");
        let is_joint = u >= to.0 - 2 || w >= to.1 - 2;
        let is_corner = (u - from.0).min(to.0 - 3 - u) + (w - from.1).min(to.1 - 3 - w) < 3;
        let color = if is_joint {
            WET_STONE[0]
        } else if is_corner {
            joint
        } else {
            WET_STONE[1]
        };
        c.dot(p, color);
    });
    // Where the water stays, it shines.
    let shine = mixed(WET_STONE[1], WET_STONE[2]);
    let colors = [joint, shine, WET_STONE[2]];
    match v {
        0 => c.stamp((18, 6), &["..1111", "1122"], &colors),
        1 => c.stamp((24, 14), &["..111", "0000"], &colors),
        2 => c.stamp((15, 13), &["...11111", ".1122", "..00000"], &colors),
        _ => c.stamp((21, 10), &["00", ".000"], &colors),
    }
}

/// Boards that go down to the right.
fn planks(c: &mut Canvas, v: usize) {
    const WIDTH: i32 = 12;
    let salt = v as i32;
    let worn = mixed(PLANKS[0], PLANKS[1]);
    let fresh = mixed(PLANKS[1], PLANKS[2]);
    diamond(|p, u, w| {
        let board = w / WIDTH;
        let end = 6 + roll(board, salt, 11, 36);
        let color = if w % WIDTH < 2 {
            PLANKS[0]
        } else if board % 2 == salt % 2 && (end..end + 2).contains(&u) {
            PLANKS[0]
        } else {
            [PLANKS[1], PLANKS[1], fresh, worn][roll(board, salt, 12, 4) as usize]
        };
        c.dot(p, color);
    });
    let (a, b) = [
        ((19, 5), (29, 15)),
        ((28, 7), (14, 11)),
        ((16, 9), (24, 17)),
        ((24, 4), (31, 12)),
    ][v];
    // Two strokes of the grain, along the boards.
    c.line(a, add(a, (5, 2)), worn);
    c.line(b, add(b, (4, 2)), worn);
}

/// Pixels of a wall above the ground.
const WALL: i32 = 40;

/// Inside of the tower: large courses of wet stone. See `rock::ruin` for the
/// ways in which it goes on.
fn wall(c: &mut Canvas, joins: usize, v: usize) {
    const HALF: f32 = 0.34;
    const COURSE: i32 = 8;
    let arms: Vec<(f32, f32)> = [(1.0, 0.0), (0.0, 1.0), (-1.0, 0.0), (0.0, -1.0)]
        .into_iter()
        .enumerate()
        .filter(|(bit, _)| joins & (1 << bit) != 0)
        .map(|(_, way)| way)
        .collect();
    // Distance of a point of the tile from the middle line of the wall, square
    // at the corners, and the nearest point of that line.
    let nearest = |x: f32, y: f32| {
        arms.iter()
            .map(|&(u, w)| {
                let part = (x * u + y * w).clamp(0.0, 0.5);
                (u * part, w * part)
            })
            .chain([(0.0, 0.0)])
            .map(|(u, w)| ((x - u).abs().max((y - w).abs()), (u, w)))
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .unwrap()
    };
    let is_wall = |x: f32, y: f32| nearest(x, y).0 <= HALF;
    let salt = v as i32;
    let cap = mixed(WET_WALL[0], WET_STONE[0]);
    let damp = mixed(WET_WALL[0], PINE[0]);
    for y in -WALL - 12..12 {
        for x in -24..24 {
            for up in (0..=WALL).rev() {
                let across = (x as f32 + 0.5) / 24.0;
                let down = ((y + up) as f32 + 0.5) / 12.0;
                let (gx, gy) = ((down + across) / 2.0, (down - across) / 2.0);
                if gx.abs().max(gy.abs()) > 0.5 || !is_wall(gx, gy) {
                    continue;
                }
                let color = if up == WALL {
                    // The rim takes the light, the middle is worn and dark.
                    let is_rim = |far: f32| {
                        !is_wall(gx - far, gy) || !is_wall(gx, gy - far) || !is_wall(gx, gy + far)
                    };
                    if is_rim(0.05) {
                        WET_WALL[2]
                    } else if is_rim(0.1) || !is_wall(gx + 0.05, gy) {
                        WET_WALL[1]
                    } else {
                        cap
                    }
                } else {
                    let (right, left) = (!is_wall(gx + 0.05, gy), !is_wall(gx, gy + 0.05));
                    let (_, line) = nearest(gx, gy);
                    let is_lit = if left == right {
                        gy - line.1 >= gx - line.0
                    } else {
                        left
                    };
                    let along = ((if is_lit { gx } else { gy }) * 24.0 + 12.0) as i32;
                    masonry(along, up, is_lit, salt, COURSE, damp)
                };
                c.dot((x, y), color);
                break;
            }
        }
    }
}

/// Color of a side of the wall. `along` goes from 0 to 24 on each tile.
fn masonry(along: i32, up: i32, is_lit: bool, salt: i32, tall: i32, damp: Color) -> Color {
    let course = up / tall;
    let shifted = along + course % 2 * 6;
    let [dark, mid, light] = WET_WALL;
    let shade = mixed(dark, mid);
    // Drops run down from some of the joints.
    let drip = 4 + roll(salt, 0, 21, 16);
    let is_drip = salt == 1 && (along - drip).abs() < 2 && up < 30 && up > 3;
    let is_algae = up < 3 + roll(along / 3, salt, 22, 5);
    let is_missing = salt == 3 && course == 3 && shifted / 12 == 1;
    let is_joint = up % tall == 0 || shifted % 12 == 0;
    let tone = if up == 0 {
        INK
    } else if is_algae {
        return if is_lit { mixed(damp, PINE[1]) } else { damp };
    } else if is_joint {
        dark
    } else if is_missing {
        return if up % tall == tall - 1 { INK } else { NIGHT[0] };
    } else if is_drip {
        shade
    } else if up % tall == tall - 1 {
        light
    } else if roll(shifted / 12, course, salt + 23, 4) == 0 {
        shade
    } else {
        mid
    };
    if is_lit {
        return tone;
    }
    // The other side is in the shade.
    match tone {
        t if t == light => shade,
        t if t == mid => mixed(dark, shade),
        t if t == shade => dark,
        t if t == dark => mixed(INK, dark),
        t => t,
    }
}

fn prop(c: &mut Canvas, row: usize, v: usize) {
    match row {
        0 => column(c, v),
        1 => barrels(c, v),
        2 => lens(c, v),
        3 => cocoons(c, v),
        4 => plinth(c, v),
        5 => nets(c, v),
        6 => rope(c, v),
        7 => puddle(c, v),
        _ => dust(c, v),
    }
    if row < 7 {
        c.outline(INK);
    }
}

/// A round pillar of wet stone, with a chain around it. Some are broken.
fn column(c: &mut Canvas, v: usize) {
    let tall = [64, 40, 60, 30][v];
    let [dark, mid, light] = WET_WALL;
    c.oval((0, 0), 15, 7, WET_WALL[0]);
    c.oval((-1, -3), 14, 6, mid);
    c.oval((0, -4), 11, 5, dark);
    for x in -9_i32..=9 {
        let round = (81 - x * x) as f32;
        let foot = -4 + (round.sqrt() * 0.45) as i32;
        let top = -tall
            + if v % 2 == 1 {
                // Broken: the edge goes up and down.
                roll((x + 12) / 4, v as i32, 31, 9)
            } else {
                0
            };
        for y in top..foot {
            let block = (y + 100) / 11;
            let is_joint = (y + 100) % 11 == 0;
            let color = match x {
                _ if is_joint => mixed(dark, if x < 3 { mid } else { INK }),
                ..=-8 => mid,
                -7..=-5 => light,
                -4..=2 => mid,
                3..=6 => mixed(dark, mid),
                _ => dark,
            };
            let is_worn = roll(block, (x + 9) / 6, v as i32 + 32, 5) == 0 && !is_joint;
            c.dot((x, y), if is_worn { mixed(color, dark) } else { color });
        }
        for y in -5..foot {
            if roll(x / 2, y / 2, v as i32 + 33, 3) == 0 {
                c.dot((x, y), PINE[0]);
            }
        }
    }
    if v % 2 == 0 {
        // The capital.
        c.oval((0, -tall + 1), 13, 6, dark);
        c.oval((0, -tall - 3), 13, 6, mid);
        c.oval((-1, -tall - 4), 11, 5, light);
        c.oval((0, -tall - 4), 9, 4, mid);
    } else {
        c.oval((0, -tall + 7), 7, 3, dark);
    }
    // The chain goes around, down to the left, and one end hangs.
    let from = [-46, -22, -38, -14][v];
    layered(c, |c| {
        for i in 0..5 {
            chain_link(c, (-9 + i * 4, from + i * 3), i % 2 == 0);
        }
        for i in 0..[4, 2, 5, 1][v] {
            chain_link(c, (9, from + 16 + i * 4), i % 2 == 1);
        }
    });
}

/// Links are seen from the front and from the side, in turn.
fn chain_link(c: &mut Canvas, (x, y): Point, is_open: bool) {
    let rows: &[&str] = if is_open {
        &[".221.", "22.11", "21.10", ".110."]
    } else {
        &[".22.", ".21.", ".21.", ".10."]
    };
    c.stamp((x - 2, y - 2), rows, &[STEEL[0], GRANITE[2], STEEL[1]]);
}

fn barrel(c: &mut Canvas, (x, y): Point, tall: i32) {
    for j in 0..tall {
        let bulge = (j - tall / 2).abs();
        let half = 8 - bulge * bulge / (tall * 2);
        for i in -half..=half {
            let sag = ((half * half - i * i) as f32).sqrt() * 0.4;
            let color = match i {
                i if i == -half => BARK[1],
                ..=-4 => BARK[2],
                -3..=2 => BARK[1],
                _ => BARK[0],
            };
            // A dark line between the staves.
            let color = if i.rem_euclid(4) == 2 && i > -half {
                mixed(color, BARK[0])
            } else {
                color
            };
            let is_hoop = matches!(j, 3 | 4) || (tall - 5..tall - 3).contains(&j);
            let color = match (is_hoop, i) {
                (true, ..=-2) => STEEL[1],
                (true, _) => STEEL[0],
                _ => color,
            };
            c.dot((x + i, y - j + sag as i32 - 2), color);
        }
    }
    c.oval((x, y - tall - 1), 7, 3, BARK[2]);
    c.oval((x, y - tall - 1), 5, 2, DARK_BARK[1]);
    c.line((x - 3, y - tall - 1), (x + 3, y - tall - 1), DARK_BARK[0]);
}

/// On its side, with the open end towards the bottom left.
fn fallen_barrel(c: &mut Canvas, (x, y): Point) {
    c.poly(
        &[
            (x - 7, y - 14),
            (x + 9, y - 19),
            (x + 15, y - 11),
            (x + 13, y - 5),
            (x - 2, y + 1),
        ],
        BARK[1],
    );
    c.poly(
        &[
            (x - 6, y - 14),
            (x + 9, y - 19),
            (x + 13, y - 15),
            (x - 3, y - 9),
        ],
        BARK[2],
    );
    c.poly(
        &[(x, y - 3), (x + 15, y - 9), (x + 13, y - 5), (x - 1, y + 1)],
        BARK[0],
    );
    for (a, b) in [
        ((x + 1, y - 17), (x + 6, y - 3)),
        ((x + 8, y - 19), (x + 13, y - 6)),
    ] {
        c.line(a, b, STEEL[0]);
        c.line(add(a, (1, 0)), add(b, (1, 0)), STEEL[1]);
    }
    c.oval((x - 5, y - 7), 5, 7, BARK[2]);
    c.oval((x - 5, y - 7), 4, 6, DARK_BARK[0]);
}

fn barrels(c: &mut Canvas, v: usize) {
    match v {
        0 => {
            layered(c, |c| barrel(c, (4, -6), 20));
            layered(c, |c| barrel(c, (-7, 1), 17));
        }
        1 => barrel(c, (0, 1), 21),
        2 => {
            layered(c, |c| barrel(c, (7, -5), 19));
            layered(c, |c| fallen_barrel(c, (-4, 3)));
        }
        _ => {
            layered(c, |c| barrel(c, (-8, -4), 17));
            layered(c, |c| barrel(c, (9, -3), 18));
            layered(c, |c| barrel(c, (0, 4), 16));
        }
    }
}

/// A part with its own outline, so that it stands out from what is below.
fn layered(c: &mut Canvas, draw: impl FnOnce(&mut Canvas)) {
    let (w, h) = c.image.dimensions();
    let mut part = Canvas::new((w as i32, h as i32), c.anchor);
    draw(&mut part);
    part.outline(INK);
    image::imageops::overlay(&mut c.image, &part.image, 0, 0);
}

/// One of the great lenses of the lamp: rings of glass in a bronze frame, with a
/// piece missing.
fn lens(c: &mut Canvas, v: usize) {
    let side = if v % 2 == 0 { 1 } else { -1 };
    let (rx, ry) = [(17, 24), (15, 22), (17, 24), (13, 19)][v];
    let y = -ry - 7;
    // Foot of the frame.
    c.poly(&[(-12, 1), (-7, -8), (7, -8), (12, 1), (0, 4)], BRONZE[0]);
    c.poly(&[(-11, 0), (-6, -8), (1, -8), (0, 3)], BRONZE[1]);
    c.line((-11, 0), (-7, -7), BRONZE[2]);
    c.oval((0, y), rx, ry, BRONZE[0]);
    c.oval((-1, y), rx - 1, ry - 1, BRONZE[1]);
    c.oval((0, y), rx - 3, ry - 3, LENS[0]);
    // Rings of glass: each one is lit on its upper left.
    for (inset, bright) in [(4, 1), (7, 0), (8, 1), (11, 0), (12, 1)] {
        let (a, b) = (rx - inset, ry - inset);
        if a < 2 {
            break;
        }
        let color = if bright == 1 { LENS[1] } else { LENS[0] };
        c.oval((0, y), a, b, color);
        if bright == 1 {
            for t in 0..14 {
                let turn = (170.0 + t as f32 * 6.0_f32).to_radians();
                let at = (
                    (turn.cos() * (a as f32 - 0.5)).round() as i32,
                    y + (turn.sin() * (b as f32 - 0.5)).round() as i32,
                );
                c.dot(at, LENS[2]);
            }
        }
    }
    c.oval((-1, y - 1), 2, 3, LENS[2]);
    // The hole, and the cracks that leave from it.
    let hole: &[Point] = &[
        (side * 3, y + 2),
        (side * 9, y - 6),
        (side * 15, y - 3),
        (side * 13, y + 8),
        (side * 8, y + 7),
        (side * 6, y + 13),
        (side * 4, y + 8),
    ];
    c.poly(hole, NIGHT[0]);
    for pair in hole.windows(2) {
        c.line(pair[0], pair[1], LENS[2]);
    }
    c.line((side * 3, y + 2), (-side * 5, y - 2), INK);
    c.line((-side * 5, y - 2), (-side * 8, y - 8), INK);
    c.line((side * 4, y - 1), (side * 5, y - 12), INK);
    // Rivets of the frame.
    for (x, h) in [(-rx, 0), (rx, 0), (0, -ry), (0, ry)] {
        c.oval((x, y + h), 1, 1, BRONZE[2]);
    }
    // What fell.
    c.stamp((side * 13 - 2, 1), &[".21", "2110", ".00"], &LENS);
    c.stamp((-side * 14 - 1, 3), &["21", "10"], &LENS);
}

fn cocoon(c: &mut Canvas, (x, y): Point, rx: i32, tall: i32, is_open: bool) {
    let [dark, mid, light] = MOTH;
    // Silk that holds it to the ground: a skirt with an uneven hem.
    let hem = |k: i32| y + 3 - k.abs() / 5 + [2, 0, 3, 1][k.rem_euclid(4) as usize];
    for k in -(rx + 5)..=rx + 5 {
        let top = y - tall / 3 + (k * k) * tall / 3 / ((rx + 5) * (rx + 5));
        let color = match k {
            _ if k % 3 == 0 => dark,
            _ if k < -rx / 3 => light,
            _ => mid,
        };
        c.line((x + k, top), (x + k, hem(k)), color);
    }
    for j in 0..tall {
        let t = j as f32 / tall as f32;
        // Wider below the middle, closed at both ends.
        let half = (rx as f32
            * (std::f32::consts::PI * t.powf(0.72))
                .sin()
                .max(0.0)
                .powf(0.7)) as i32;
        for i in -half..=half {
            let part = i as f32 / rx as f32;
            // The silk goes around it.
            let twist = (j + (part * 5.0).round() as i32 + 40) % 7;
            let color = match twist {
                0 => dark,
                1 if part < 0.4 => light,
                _ if part < -0.45 => light,
                _ if part > 0.5 => mixed(dark, mid),
                _ => mid,
            };
            c.dot((x + i, y - j), color);
        }
    }
    if is_open {
        let middle = y - tall / 2;
        c.poly(
            &[
                (x - 1, middle - tall / 4),
                (x + rx / 2, middle - tall / 8),
                (x + rx / 3, middle + tall / 5),
                (x - rx / 3, middle + tall / 6),
                (x - rx / 2, middle - 2),
            ],
            NIGHT[0],
        );
        c.line((x - 1, middle - tall / 4), (x - rx / 2, middle - 2), light);
    }
}

fn cocoons(c: &mut Canvas, v: usize) {
    match v {
        0 => {
            layered(c, |c| cocoon(c, (9, -4), 7, 26, false));
            layered(c, |c| cocoon(c, (-3, 2), 12, 50, false));
        }
        1 => layered(c, |c| cocoon(c, (0, 2), 13, 46, true)),
        2 => {
            layered(c, |c| cocoon(c, (-9, -5), 9, 38, false));
            layered(c, |c| cocoon(c, (6, 1), 10, 42, false));
        }
        _ => {
            layered(c, |c| cocoon(c, (3, -2), 12, 54, false));
            layered(c, |c| cocoon(c, (-9, 3), 7, 22, true));
        }
    }
}

/// Holds a brazier, which has pictures of its own: see [`brazier`].
fn plinth(c: &mut Canvas, v: usize) {
    let [dark, mid, light] = WET_WALL;
    let ring = |c: &mut Canvas, y: i32, rx: i32, ry: i32, tall: i32| {
        for up in 0..tall {
            c.oval((0, y - up), rx, ry, dark);
            c.oval((-2, y - up), rx - 3, ry, mid);
            c.oval((2, y - up - 1), rx - 3, ry - 1, mixed(dark, mid));
            c.oval((-3, y - up - 1), rx - 5, ry - 1, mid);
        }
        c.oval((0, y - tall), rx, ry, light);
        c.oval((1, y - tall), rx - 1, ry - 1, mid);
    };
    ring(c, 0, 19, 9, 4);
    ring(c, -5, 14, 7, 6);
    // A step is worn, another cracked.
    let at = [(-13, -3), (8, 1), (-6, 3), (12, -2)][v];
    c.stamp(at, &["0.", "00", ".0"], &WET_WALL);
}

/// A brazier over its plinth: row 0 dead, row 1 lit.
pub fn brazier(c: &mut Canvas, row: usize, frame: usize) {
    let is_lit = row == 1;
    let t = frame as f32 / FLICKERS as f32 * std::f32::consts::TAU;
    const RIM: i32 = -30;
    // Three legs of iron, and the bowl.
    for (foot, top) in [((-10, -11), -7), ((10, -11), 7), ((0, -7), 0)] {
        link(c, foot, (top, RIM + 9), 1, STEEL[0]);
        c.line(add(foot, (-1, 0)), (top - 1, RIM + 9), GRANITE[2]);
    }
    for j in 0..11 {
        let half = [14, 14, 14, 13, 13, 12, 11, 10, 8, 6, 3][j as usize];
        for i in -half..=half {
            let color = match i {
                i if i < -half / 2 => STEEL[0],
                i if i < 3 => GRANITE[1],
                _ => GRANITE[0],
            };
            c.dot((i, RIM + j), color);
        }
    }
    c.line((-12, RIM + 3), (-7, RIM + 8), GRANITE[2]);
    c.oval((0, RIM), 15, 5, GRANITE[2]);
    c.oval((1, RIM), 14, 4, GRANITE[1]);
    c.oval((0, RIM), 12, 3, INK);
    for x in [-15, 15] {
        c.oval((x, RIM + 2), 2, 2, BRONZE[1]);
        c.dot((x - 1, RIM + 1), BRONZE[2]);
    }
    // Coals.
    for (i, &(x, y)) in [(-8, 0), (-4, -1), (1, 0), (5, -1), (9, 0), (-2, 1), (4, 1)]
        .iter()
        .enumerate()
    {
        let ramp = if is_lit { FIRE } else { CINDER };
        c.oval((x, RIM + y - 1), 2, 1, ramp[0]);
        let glows = (frame + i * 3) % FLICKERS < 5;
        c.dot((x - 1, RIM + y - 2), ramp[if glows { 1 } else { 0 }]);
    }
    if !is_lit {
        c.outline(INK);
        // A last ember, which breathes, and a thread of smoke.
        let ember = [0, 0, 1, 2, 2, 1, 0, 0][frame];
        c.stamp((1, RIM - 2), &["11", "10"], &[SCALE[0], FIRE[ember]]);
        for step in 0..3 {
            let up = (frame as i32 + step * 8) % 24;
            let sway = ((up as f32 / 24.0 * 2.0 + step as f32 * 0.3) * std::f32::consts::TAU).sin();
            let at = (2 + (sway * 3.0) as i32, RIM - 6 - up);
            c.rect(at, if up < 14 { 2 } else { 1 }, 2, NIGHT[2]);
        }
        return;
    }
    // Tongues of fire: the wide ones behind, then the hot heart.
    for (size, color) in [
        (1.0_f32, FIRE[0]),
        (0.78, FIRE[1]),
        (0.5, FIRE[2]),
        (0.26, HOLY[2]),
    ] {
        for (i, &(x, tall, wide)) in [(0.0, 30.0, 9.0), (-7.0, 20.0, 6.0), (7.0, 22.0, 6.0)]
            .iter()
            .enumerate()
        {
            let beat = (t + i as f32 * 2.1).sin();
            let tall = tall * size * (1.0 + beat * 0.16);
            let lean = (t + i as f32 * 1.7).cos() * 3.0;
            for j in 0..tall as i32 {
                let part = j as f32 / tall;
                // Round below, a tip that bends above.
                let half =
                    wide * size.sqrt() * (1.0 - part).powf(0.75) * (0.55 + part.min(0.3) * 1.5);
                let wave = (part * 5.0 - t * 2.0 + i as f32).sin() * part * 2.0;
                let middle = x * (0.6 + 0.4 * size) + lean * part * part + wave;
                let y = RIM + 1 - j;
                for k in (middle - half).round() as i32..=(middle + half).round() as i32 {
                    c.dot((k, y), color);
                }
            }
        }
    }
    // Sparks that leave the flame.
    for step in 0..3 {
        let up = (frame as i32 * 3 + step * 8) % 24;
        let sway = ((up + step * 5) as f32 * 0.5).sin() * 4.0;
        let at = (step * 7 - 7 + sway as i32, RIM - 20 - up);
        c.rect(at, if up < 10 { 2 } else { 1 }, 1, FIRE[2]);
    }
    // The rim is in front of the fire.
    for x in -14_i32..=14 {
        let y = RIM + (((225 - x * x) as f32).sqrt() / 15.0 * 5.0) as i32;
        c.dot((x, y), if x < 4 { GOLD[1] } else { BRONZE[1] });
        c.dot((x, y + 1), GRANITE[1]);
    }
}

/// A heap of nets with its floats.
fn nets(c: &mut Canvas, v: usize) {
    let (rx, tall) = [(18, 13), (15, 10), (19, 11), (13, 14)][v];
    let [hole, cord, light] = [
        [BARK[0], PLASTER[0], PLASTER[1]],
        [PINE[0], mixed(PINE[0], PINE[1]), PINE[1]],
    ][v % 2];
    let salt = v as i32;
    for x in -rx..=rx {
        let round = (1.0 - (x * x) as f32 / (rx * rx) as f32).sqrt();
        let top = -(round * tall as f32) as i32 + roll((x + 30) / 5, salt, 41, 4);
        let foot = (round * 7.0) as i32;
        for y in top..=foot {
            // The mesh follows the folds of the heap.
            let fold = y + ((x + salt * 7) as f32 * 0.4).sin().round() as i32;
            let is_cord = (x + 2 * fold).rem_euclid(12) < 3 || (x - 2 * fold).rem_euclid(12) < 3;
            let color = match is_cord {
                false => hole,
                true if x + y * 2 < -6 => light,
                true => cord,
            };
            c.dot((x, y), color);
        }
    }
    for i in 0..3 {
        let at = (roll(i, salt, 42, 26) - 13, roll(i, salt, 43, 8) - 5);
        c.oval(at, 3, 2, RED[0]);
        c.oval(
            add(at, (-1, -1)),
            2,
            1,
            if i % 2 == 0 { RED[1] } else { BONE[1] },
        );
    }
}

/// A coil of rope, or the end of a chain.
fn rope(c: &mut Canvas, v: usize) {
    if v % 2 == 1 {
        // The chain lies in a heap, link by link.
        for (i, &(x, y)) in [
            (-14, 3),
            (-10, 1),
            (-6, 3),
            (-3, 0),
            (0, -3),
            (4, -4),
            (8, -2),
            (9, 2),
            (5, 4),
            (1, 3),
            (-2, 5),
            (3, 0),
            (12, 5),
            (16, 4),
        ]
        .iter()
        .enumerate()
        {
            let at = if v == 1 { (x, y) } else { (-x, y) };
            layered(c, |c| {
                if i % 2 == 0 {
                    c.oval(at, 4, 3, GRANITE[2]);
                    c.oval(add(at, (1, 1)), 3, 2, STEEL[0]);
                    c.oval(at, 2, 1, INK);
                    c.line(add(at, (-3, -1)), add(at, (-1, -3)), STEEL[1]);
                } else {
                    c.line(add(at, (-3, 1)), add(at, (3, -1)), STEEL[0]);
                    c.line(add(at, (-3, 0)), add(at, (3, -2)), STEEL[1]);
                }
            });
        }
        return;
    }
    let turns = if v == 0 { 4 } else { 3 };
    for i in 0..turns {
        let y = -i * 3;
        c.oval((0, y), 13 - i, 6, BARK[0]);
        c.oval((-1, y - 1), 12 - i, 5, BRONZE[1]);
        for k in 0..8 {
            let x = -11 + k * 3;
            c.line((x, y + 3), (x + 1, y + 1), BRONZE[0]);
        }
        c.oval((0, y - 2), 9 - i, 3, BARK[0]);
    }
    c.oval((0, -(turns - 1) * 3 - 2), 6, 2, INK);
    // The loose end.
    for (a, b) in [((11, 2), (17, 5)), ((17, 5), (21, 3))] {
        link(c, a, b, 1, BRONZE[1]);
        c.line(add(a, (0, 1)), add(b, (0, 1)), BRONZE[0]);
    }
}

/// Black water, with the light on one side.
fn puddle(c: &mut Canvas, v: usize) {
    let blots: &[(Point, i32, i32)] = [
        &[((-4, 0), 17, 7), ((9, 3), 10, 5)] as &[_],
        &[((0, 0), 14, 6)],
        &[((-8, -2), 10, 4), ((5, 2), 15, 6)],
        &[((3, -2), 13, 5), ((-6, 3), 12, 5)],
    ][v];
    for &(at, rx, ry) in blots {
        c.oval(at, rx, ry, WET_STONE[0]);
    }
    for &((x, y), rx, ry) in blots {
        c.oval(
            (x + 1, y + 1),
            rx - 2,
            ry - 2,
            mixed(NIGHT[0], WET_STONE[0]),
        );
    }
    let ((x, y), ..) = blots[0];
    c.stamp(
        (x - 7, y - 2),
        &["...22222", ".222", "", "........111"],
        &[INK, WET_WALL[0], WET_WALL[1]],
    );
}

/// What the moths leave: dust, and scraps of wings.
fn dust(c: &mut Canvas, v: usize) {
    let salt = v as i32;
    let pale = mixed(MOTH[0], WET_STONE[2]);
    for i in 0..7 {
        let at = (roll(i, salt, 51, 34) - 17, roll(i, salt, 52, 14) - 7);
        let rows: &[&str] = [
            &["..000", "00000", ".00"] as &[_],
            &["000", ".000"],
            &[".00", "000"],
        ][i as usize % 3];
        c.stamp(at, rows, &[mixed(MOTH[0], WET_STONE[1])]);
    }
    let scraps: &[Point] = [
        &[(-9, -3), (6, 2)] as &[_],
        &[(2, -4)],
        &[(-4, 2), (9, -4)],
        &[(-11, 1)],
    ][v];
    for (i, &at) in scraps.iter().enumerate() {
        let rows: &[&str] = if (i + v) % 2 == 0 {
            &["..222.", ".22112", "221341", ".1111."]
        } else {
            &[".22...", "21122.", "143112", ".1111."]
        };
        c.stamp(at, rows, &[INK, pale, MOTH[1], GOLD[0], MOTH_NIGHT[0]]);
    }
}

/// The portal of the open world: a small lighthouse whose lamp is out, with moths
/// around it and a door full of night.
fn tower(c: &mut Canvas, frame: usize) {
    let t = frame as f32 / 8.0 * std::f32::consts::TAU;
    // Rocks at its foot.
    c.oval((0, 1), 31, 12, ROCK[0]);
    c.oval((-2, -1), 28, 10, ROCK[1]);
    for (x, y, r) in [(-25, 0, 6), (24, 2, 7), (-17, 7, 5), (17, 8, 4)] {
        c.oval((x, y), r, r * 2 / 3, ROCK[0]);
        c.oval((x - 1, y - 2), r - 1, r * 2 / 3 - 1, ROCK[1]);
        c.line((x - r + 2, y - 3), (x, y - r * 2 / 3 - 1), ROCK[2]);
    }
    // The shaft narrows, with a faded red band.
    const FOOT: i32 = 0;
    const TOP: i32 = -62;
    for y in TOP..=FOOT + 6 {
        let part = (y - FOOT) as f32 / (TOP - FOOT) as f32;
        let half = 22.0 - 8.0 * part.clamp(0.0, 1.0).powf(0.8);
        for x in -(half as i32)..=half as i32 {
            let round = (1.0 - (x as f32 / half).powi(2)).sqrt() * 6.0;
            if y as f32 > round {
                continue;
            }
            let edge = y - round as i32;
            let is_red = (-50..-34).contains(&edge) || (-19..-4).contains(&edge);
            let ramp = if is_red {
                [MEMBRANE[0], SCALE[0], SCALE[1]]
            } else {
                PLASTER
            };
            let side = x as f32 / half;
            let color = if side < -0.62 {
                ramp[1]
            } else if side < -0.3 {
                ramp[2]
            } else if side < 0.35 {
                ramp[1]
            } else if side < 0.72 {
                ramp[0]
            } else {
                mixed(ramp[0], NIGHT[1])
            };
            // The plaster has fallen here and there.
            let is_bare = roll((x + 40) / 5, (edge + 90) / 4, 61, 9) == 0;
            let color = if is_bare {
                mixed(color, ROCK[0])
            } else {
                color
            };
            c.dot((x, y), color);
        }
    }
    // The gallery, with its rail.
    c.oval((0, TOP + 1), 20, 7, GRANITE[0]);
    c.oval((0, TOP - 1), 20, 7, GRANITE[1]);
    c.oval((-1, TOP - 2), 18, 6, GRANITE[2]);
    c.oval((0, TOP - 2), 16, 5, GRANITE[1]);
    // The room of the lamp: dark glass, one pane broken.
    c.rect((-10, TOP - 19), 21, 17, GRANITE[0]);
    c.oval((0, TOP - 3), 10, 3, GRANITE[0]);
    for (x, w, color) in [(-9, 5, LENS[0]), (-3, 7, NIGHT[1]), (5, 5, NIGHT[0])] {
        c.rect((x, TOP - 18), w, 15, color);
    }
    c.line((-8, TOP - 8), (-5, TOP - 15), LENS[1]);
    c.line((-7, TOP - 6), (-6, TOP - 10), LENS[1]);
    c.poly(&[(-2, TOP - 5), (1, TOP - 12), (3, TOP - 6)], INK);
    // It tries to light up, once in a while.
    let lamp = [0, 0, 0, 1, 2, 1, 0, 0][frame];
    c.oval((0, TOP - 10), 2, 3, [GOLD[0], FIRE[1], HOLY[1]][lamp]);
    if lamp == 2 {
        c.oval((0, TOP - 10), 1, 2, HOLY[2]);
    }
    c.line((-10, TOP - 1), (-17, TOP + 1), GRANITE[2]);
    for x in [-17, -11, 11, 17] {
        c.rect((x, TOP - 6), 1, 7, GRANITE[0]);
    }
    c.line((-18, TOP - 6), (-10, TOP - 4), GRANITE[2]);
    c.line((10, TOP - 4), (18, TOP - 6), GRANITE[1]);
    // The roof.
    c.poly(
        &[
            (-14, TOP - 18),
            (0, TOP - 33),
            (14, TOP - 18),
            (0, TOP - 14),
        ],
        TEAL[0],
    );
    c.poly(
        &[(-14, TOP - 18), (0, TOP - 33), (-2, TOP - 15)],
        mixed(TEAL[0], TEAL[1]),
    );
    c.line((-13, TOP - 19), (-1, TOP - 32), TEAL[1]);
    c.rect((0, TOP - 37), 1, 5, STEEL[1]);
    // The door.
    let arch = |c: &mut Canvas, grow: i32, color: Color| {
        c.rect((-8 - grow, -14 - grow), 17 + 2 * grow, 20 + grow, color);
        c.oval((0, -14), 8 + grow, 9 + grow, color);
    };
    arch(c, 3, ROCK[0]);
    arch(c, 2, ROCK[2]);
    arch(c, 0, INK);
    c.outline(INK);
    for ring in 0..3 {
        // Rings of night that sink into the door.
        let part = (ring as f32 + frame as f32 / 8.0) / 3.0;
        let (rx, ry) = ((8.0 * (1.0 - part)) as i32, (15.0 * (1.0 - part)) as i32);
        let color = [VIOLET[0], NIGHT[1], NIGHT[0]][ring as usize % 3];
        c.oval((0, -8), rx, ry, color);
    }
    for i in 0..3 {
        let turn = t + i as f32 * 2.1;
        let at = ((turn.cos() * 5.0) as i32, -8 + (turn.sin() * 9.0) as i32);
        c.rect(at, 2, 1, VIOLET[2]);
    }
    // Moths around the lamp.
    for i in 0..3 {
        let turn = t + i as f32 / 3.0 * std::f32::consts::TAU;
        let far = 22.0 + 3.0 * (turn * 2.0).sin();
        let at = (
            (turn.cos() * far) as i32,
            TOP - 9 + (turn.sin() * 9.0) as i32 - i * 2,
        );
        let is_up = (frame + i as usize) % 2 == 0;
        // Behind the lamp they cannot be seen.
        if turn.sin() < -0.3 && at.0.abs() < 12 {
            continue;
        }
        layered(c, |c| {
            let rows: &[&str] = if is_up {
                &["2...2", "12.21", ".101."]
            } else {
                &["..0..", "22122", "1...1"]
            };
            c.stamp((at.0 - 2, at.1 - 1), rows, &MOTH);
        });
    }
}

/// The way back: a door in the wall with the day behind it.
fn daylight(c: &mut Canvas, frame: usize) {
    let arch = |c: &mut Canvas, grow: i32, color: Color| {
        c.rect(
            (-15 - grow, -34 - grow / 2),
            31 + 2 * grow,
            36 + grow / 2,
            color,
        );
        c.oval((0, -34), 15 + grow, 15 + grow, color);
    };
    arch(c, 8, WET_WALL[0]);
    arch(c, 7, WET_WALL[1]);
    // The stones of the arch, each one lit on its side.
    for i in 0..9 {
        let turn = (180.0 + i as f32 * 22.5_f32).to_radians();
        let at = |r: f32| {
            (
                (turn.cos() * r).round() as i32,
                -34 + (turn.sin() * r).round() as i32,
            )
        };
        c.line(at(16.0), at(22.0), WET_WALL[0]);
    }
    for y in [-26, -17, -8] {
        c.rect((-22, y), 7, 1, WET_WALL[0]);
        c.rect((16, y), 7, 1, WET_WALL[0]);
        c.rect((-22, y + 1), 6, 1, WET_WALL[2]);
    }
    c.rect((-23, 1), 46, 4, WET_WALL[0]);
    c.rect((-22, 0), 44, 3, WET_WALL[2]);
    arch(c, 1, BRONZE[0]);
    c.outline(INK);
    // Sky, clouds that pass, and the sea.
    for y in -49_i32..2 {
        for x in -15_i32..=15 {
            let dy = (y + 34).min(0);
            if x * x + dy * dy > 15 * 15 + 8 {
                continue;
            }
            let color = match y {
                ..=-36 => ICE_FUR[1],
                -35..=-22 => mixed(ICE_FUR[1], CLOUD[2]),
                -21..=-15 => HOLY[2],
                -14 => HOLY[1],
                -13..=-8 => mixed(TEAL[1], CLOUD[1]),
                _ => mixed(TEAL[1], HOLY[2]),
            };
            c.dot((x, y), color);
        }
    }
    let mut spot = |(x, y): Point, w: i32, color: Color| {
        for i in x..x + w {
            let dy = (y + 34).min(0);
            if (-15..=15).contains(&i) && i * i + dy * dy <= 15 * 15 {
                c.dot((i, y), color);
            }
        }
    };
    let drift = frame as i32;
    for (x, y, w) in [(-14, -40, 9), (-12, -39, 13), (1, -31, 10), (-1, -30, 14)] {
        // They go around in as many steps as there are frames.
        let slide = (drift * 4 + x + 15).rem_euclid(32) - 15;
        spot((slide, y), w, CLOUD[2]);
        spot((slide - 32, y), w, CLOUD[2]);
    }
    for (i, y) in (-12..1).step_by(3).enumerate() {
        let x =
            (roll(i as i32, 0, 71, 24) + drift * 3 * (i as i32 % 2 * 2 - 1)).rem_euclid(24) - 12;
        spot((x, y), 4 + i as i32, CLOUD[2]);
    }
    // The light falls on the threshold.
    let glow = [2, 2, 3, 4, 4, 3, 2, 2][frame];
    for y in 2..6 {
        let half = 15 + (y - 2) * glow / 3;
        for x in -half..=half {
            if (x + y) % 2 == 0 || y < 4 {
                c.dot((x, y), if y < 4 { HOLY[2] } else { HOLY[1] });
            }
        }
    }
}
