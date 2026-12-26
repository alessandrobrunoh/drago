//! Faces of the high ground and ruined walls. The game cuts the faces into
//! columns one pixel wide and lets them follow any curve, so each picture is a
//! strip whose two ends join.
use crate::{Point, paint::Canvas, palette::*};

/// Width of the strips.
pub const STRIP: i32 = 192;
/// Pixels from a floor to the next one, as in the game.
const FLOOR: i32 = 24;

/// Value in `0..count` that depends only on the arguments.
fn roll(x: i32, y: i32, salt: i32, count: i32) -> i32 {
    let mut z = (x as u32).wrapping_mul(0x9E37_79B1)
        ^ (y as u32).wrapping_mul(0x85EB_CA77)
        ^ (salt as u32).wrapping_mul(0xC2B2_AE3D);
    z = (z ^ (z >> 15)).wrapping_mul(0x2C1B_3C6D);
    z = (z ^ (z >> 12)).wrapping_mul(0x297A_2D39);
    ((z ^ (z >> 15)) % count as u32) as i32
}

/// Wave from 0 to 1 that repeats at the end of the strip.
fn wave(x: i32, times: i32, salt: i32) -> f32 {
    let turn = (x * times) as f32 / STRIP as f32 + salt as f32 * 0.37;
    (turn * std::f32::consts::TAU).sin() * 0.5 + 0.5
}

fn mixed(a: Color, b: Color) -> Color {
    std::array::from_fn(|i| ((u16::from(a[i]) + u16::from(b[i])) / 2) as u8)
}

/// Five colors from the darkest crack to the edges in the sun.
fn tones([dark, mid, light]: Ramp) -> [Color; 5] {
    [mixed(INK, dark), dark, mixed(dark, mid), mid, light]
}

/// Tone of natural rock: irregular stones of about the given size, lit from the
/// top left, with cracks among them.
fn stone(x: i32, y: i32, (w, h): Point, salt: i32) -> usize {
    let columns = STRIP / w;
    let mut found: Vec<(f32, Point, i32)> = Vec::new();
    let row = y.div_euclid(h);
    for j in row - 1..=row + 1 {
        let shift = j.rem_euclid(2) * w / 2;
        let column = (x - shift).div_euclid(w);
        for i in column - 1..=column + 1 {
            let key = i.rem_euclid(columns);
            let middle = (
                i * w + shift + w / 2 + roll(key, j, salt, w * 2 / 3) - w / 3,
                j * h + h / 2 + roll(key, j, salt + 1, h * 2 / 3) - h / 3,
            );
            let far = Vec::from([
                (x - middle.0) as f32 / w as f32,
                (y - middle.1) as f32 / h as f32,
            ]);
            found.push((
                far.iter().map(|part| part * part).sum::<f32>().sqrt(),
                middle,
                roll(key, j, salt + 2, 3),
            ));
        }
    }
    found.sort_by(|a, b| a.0.total_cmp(&b.0));
    let (near, middle, kind) = found[0];
    if found[1].0 - near < 0.11 {
        return 1;
    }
    let slope = (x - middle.0) as f32 / w as f32 + (y - middle.1) as f32 / h as f32 * 1.3;
    let tone = if slope < -0.32 {
        4
    } else if slope < 0.22 {
        3
    } else {
        2
    };
    if kind == 0 { (tone - 1).max(2) } else { tone }
}

/// Face of the high ground, from its edge to the stones at its foot. Rows: the
/// four zones, the island, and the masonry under a tower.
pub fn face(c: &mut Canvas, row: usize, _: usize) {
    if row == 5 {
        return bastion(c);
    }
    let (rock, turf, hang) = [
        (ROCK, GRASS_MEADOW, 4.0),
        (ROCK, GRASS_FOREST, 5.0),
        (ROCK, GROUND_ROCKS, 1.0),
        (CINDER, GROUND_ASH, 1.0),
        (ROCK, GRASS_SKY, 4.0),
    ][row];
    let tones = tones(rock);
    let salt = row as i32 * 10;
    for x in 0..STRIP {
        // Stones lie at the foot, half buried.
        let half = debris(x, salt);
        let foot = FLOOR + (half + 1) / 2;
        let top = FLOOR - half - 1;
        for y in 0..foot {
            let tone = if half > 0 && y >= top {
                match y - top {
                    0 => 0,
                    1 | 2 => 4,
                    _ if y + 2 < foot => 3,
                    _ => 2,
                }
            } else {
                // The rock is darker near the ground.
                stone(x, y + 3, (16, 10), salt).saturating_sub(usize::from(y > 17))
            };
            let tone = if y == foot - 1 { 0 } else { tone };
            c.dot((x, y), tones[tone]);
        }
        // Turf hangs over the edge in tufts of different length.
        let tuft = wave(x, 7, salt) + wave(x, 17, salt + 1);
        let blade = roll(x / 2, 0, salt + 3, 3);
        let length = 2 + (tuft * hang / 2.0) as i32 + blade * i32::from(hang > 1.0);
        for y in 0..length {
            c.dot((x, y), turf[if y == 0 { 2 } else { 1 }]);
        }
        c.dot((x, length), turf[0]);
    }
}

/// Pixels of a stone at the foot of a face that stick out of it.
fn debris(x: i32, salt: i32) -> i32 {
    const EVERY: i32 = 16;
    let cell = x / EVERY;
    if roll(cell, 1, salt + 4, 3) == 0 {
        return 0;
    }
    let half = 3 + roll(cell, 2, salt + 4, 4);
    let middle = cell * EVERY + EVERY / 2;
    let far = (x - middle).abs();
    if far >= half {
        return 0;
    }
    let part = far as f32 / half as f32;
    ((1.0 - part * part).sqrt() * half as f32 * 0.7).round() as i32
}

/// Squared stones in regular rows, under a rim of larger ones.
fn bastion(c: &mut Canvas) {
    let tones = tones(ROCK);
    for x in 0..STRIP {
        for y in 0..FLOOR + 1 {
            let (row, down, tall) = if y < 5 {
                (0, y, 5)
            } else {
                (1 + (y - 5) / 5, (y - 5) % 5, 5)
            };
            let width = if row == 0 { 24 } else { 16 };
            let along = x + row * 7;
            let brick = along.rem_euclid(STRIP) / width;
            let inside = along.rem_euclid(width);
            let tone = if y == FLOOR {
                0
            } else if inside == width - 1 || down == tall - 1 {
                1
            } else if down == 0 {
                4
            } else if roll(brick, row, 91, 4) == 0 {
                2
            } else {
                3
            };
            let is_moss = row == 4 && roll(x / 3, y / 2, 92, 4) == 0;
            let is_high = row == 0 && down < 2;
            c.dot(
                (x, y),
                match () {
                    () if is_moss && tone > 1 => LEAF[1],
                    () if is_high => mixed(ROCK[2], BONE[2]),
                    () => tones[tone],
                },
            );
        }
    }
}

/// Rock that hangs under the edge of the island, in teeth of different length.
pub fn hang(c: &mut Canvas, _: usize, _: usize) {
    let tones = tones(ROCK);
    for x in 0..STRIP {
        let teeth = wave(x, 5, 1) * 10.0 + wave(x, 13, 2) * 8.0 + wave(x, 29, 3) * 5.0;
        let length = 20 + teeth as i32;
        for y in 0..length {
            // Darker and darker towards the tips.
            let shade = y * 3 / length;
            let tone = stone(x, y, (12, 16), 70).saturating_sub(shade as usize);
            c.dot((x, y), tones[tone]);
        }
        c.dot((x, length), INK);
        let turf = 3 + (wave(x, 11, 4) * 3.0) as i32 + roll(x / 2, 0, 73, 2);
        for y in 0..turf {
            c.dot((x, y), GRASS_SKY[if y == 0 { 2 } else { 1 }]);
        }
        c.dot((x, turf), GRASS_SKY[0]);
    }
}

/// Shade on the ground at the foot of a face, one pixel wide.
pub fn foot_shadow(c: &mut Canvas, _: usize, _: usize) {
    for y in 0..9 {
        c.alpha((0, y), INK, (96 - y * 10) as u8);
    }
}

/// Back edge of the high ground, whose face cannot be seen, one pixel wide: a
/// dark line, then ground in full light.
pub fn ridge(c: &mut Canvas, _: usize, _: usize) {
    c.alpha((0, 0), INK, 190);
    for y in 1..3 {
        c.alpha((0, y), BONE[2], 80);
    }
}

/// Pixels of a ruined wall above the ground, where it is whole.
const RUIN: i32 = 27;

/// Piece of a wall on one tile. The row tells which neighbors it joins: 1 on
/// the bottom right, 2 bottom left, 4 top left, 8 top right.
pub fn ruin(c: &mut Canvas, joins: usize, v: usize) {
    const HALF: f32 = 0.27;
    let arms: Vec<(f32, f32)> = [(1.0, 0.0), (0.0, 1.0), (-1.0, 0.0), (0.0, -1.0)]
        .into_iter()
        .enumerate()
        .filter(|(bit, _)| joins & (1 << bit) != 0)
        .map(|(_, way)| way)
        .collect();
    // From the middle of the tile: the nearest point of the middle line of the
    // wall, and the distance from it.
    let nearest = |x: f32, y: f32| {
        let on_arm = |&(u, w): &(f32, f32)| {
            let part = (x * u + y * w).clamp(0.0, 0.5);
            (u * part, w * part)
        };
        arms.iter()
            .map(on_arm)
            .chain([(0.0, 0.0)])
            .map(|(u, w)| (((x - u).powi(2) + (y - w).powi(2)).sqrt(), (u, w)))
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .unwrap()
    };
    // Whole where two pieces meet, crumbled elsewhere.
    let top = |(u, w): (f32, f32)| {
        let part = u.abs().max(w.abs()) * 2.0;
        let step = (part * 3.0) as i32;
        let way = (u > 0.0) as i32 + 2 * (w > 0.0) as i32 + 4 * (w < 0.0) as i32;
        let lost = if part > 0.9 {
            0
        } else if arms.len() < 2 && step == 0 {
            // The end of the wall has fallen.
            10 + roll(v as i32, 0, 95, 5)
        } else {
            roll(step + way * 5, v as i32, 96, 4) * 3
        };
        RUIN - lost
    };
    let tones = tones(ROCK);
    for y in -RUIN - 12..12 {
        for x in -24..24 {
            for up in (0..=RUIN).rev() {
                let across = (x as f32 + 0.5) / 24.0;
                let down = ((y + up) as f32 + 0.5) / 12.0;
                let (gx, gy) = ((down + across) / 2.0, (down - across) / 2.0);
                if gx.abs().max(gy.abs()) > 0.5 {
                    continue;
                }
                let (far, line) = nearest(gx, gy);
                let height = top(line);
                if far > HALF || up > height {
                    continue;
                }
                let color = if up == height {
                    if far > HALF - 0.05 {
                        ROCK[2]
                    } else {
                        mixed(ROCK[2], BONE[1])
                    }
                } else {
                    // Which way the side looks: bottom left is in the sun.
                    let is_open = |x: f32, y: f32| {
                        let (far, line) = nearest(x, y);
                        far > HALF || up > top(line)
                    };
                    let (right, left) = (is_open(gx + 0.05, gy), is_open(gx, gy + 0.05));
                    let is_lit = if left == right {
                        gy - line.1 >= gx - line.0
                    } else {
                        left
                    };
                    let along = if is_lit { gx } else { gy };
                    let course = up / 6;
                    let spot = ((along + 0.5) * 24.0) as i32 + course * 5 + v as i32 * 3;
                    let tone = if up == 0 || up % 6 == 0 || spot % 9 == 0 {
                        1
                    } else if up % 6 == 5 {
                        4
                    } else {
                        3
                    };
                    let is_moss = up < 5 && roll(spot / 2, up / 2, 97, 3) == 0;
                    match (is_moss, is_lit) {
                        (true, true) => LEAF[1],
                        (true, false) => LEAF[0],
                        (false, true) => tones[tone],
                        (false, false) => tones[tone - 1],
                    }
                };
                c.dot((x, y), color);
                break;
            }
        }
    }
}
