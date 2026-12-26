//! The palace of the masks: chequered marble, wine red carpets, wainscot and
//! gold, and who dances there.
use super::Look;
use crate::{
    Point,
    characters::{Pose, VIEW, add, figure, layer, link, smear, turned},
    paint::Canvas,
    palette::*,
    scenery,
};
use std::f32::consts::TAU;

pub const LOOK: Look = Look {
    tile,
    wall,
    prop,
    portal,
    ways: super::passages::PALACE,
    boss: None,
};

fn tile(c: &mut Canvas, row: usize, v: usize) {
    if row == 0 {
        marble(c, v);
    } else {
        carpet(c, v);
    }
}

/// Four slabs on each tile, light and dark, so close to each other that whoever
/// walks on them stands out.
fn marble(c: &mut Canvas, v: usize) {
    scenery::diamond(|p, u, w| {
        let is_dark = (u / 24 + w / 24) % 2 == 0;
        let (a, b) = (u % 24, w % 24);
        let tone = match (is_dark, a < 2 || b < 2, a > 21 || b > 21) {
            // The edge towards the light shines a little on the light ones.
            (false, true, _) => CHEQUER[2],
            (false, _, true) | (true, ..) => CHEQUER[0],
            _ => CHEQUER[1],
        };
        c.dot(p, tone);
    });
    // Veins, only on the light slabs: left and right corner of the tile.
    let vein: &[&str] = &["2...", ".22.", "...2"];
    match v {
        0 => c.stamp((8, 11), vein, &CHEQUER),
        1 => c.stamp((34, 10), &["..2", "22."], &CHEQUER),
        2 => c.stamp((32, 12), vein, &CHEQUER),
        _ => {}
    }
}

/// A diamond of thread on each tile, woven tone on tone.
fn carpet(c: &mut Canvas, v: usize) {
    scenery::diamond(|p, u, w| {
        let ring = (u - 24).abs().max((w - 24).abs());
        let tone = match ring {
            13..=14 => 2,
            0..=2 => 2,
            23.. => 0,
            _ => 1,
        };
        c.dot(p, CARPET[tone]);
    });
    if v == 2 {
        c.stamp((12, 9), &["..00", "00"], &CARPET);
    }
}

/// Pixels of a wall above the ground.
const HEIGHT: i32 = 38;

/// Skirting, wainscot, a gold rail, damask and a gold cornice. Pictures and
/// lights hang where the wall is straight. `joins` is that of `rock::ruin`.
fn wall(c: &mut Canvas, joins: usize, v: usize) {
    const HALF: f32 = 0.2;
    let arms: Vec<(f32, f32)> = [(1.0, 0.0), (0.0, 1.0), (-1.0, 0.0), (0.0, -1.0)]
        .into_iter()
        .enumerate()
        .filter(|(bit, _)| joins & (1 << bit) != 0)
        .map(|(_, way)| way)
        .collect();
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
    let is_open = |x: f32, y: f32| nearest(x, y).0 > HALF;
    for y in -HEIGHT - 12..12 {
        for x in -24..24 {
            for up in (0..=HEIGHT).rev() {
                let across = (x as f32 + 0.5) / 24.0;
                let down = ((y + up) as f32 + 0.5) / 12.0;
                let (gx, gy) = ((down + across) / 2.0, (down - across) / 2.0);
                if gx.abs().max(gy.abs()) > 0.5 || is_open(gx, gy) {
                    continue;
                }
                let color = if up == HEIGHT {
                    let is_rim = [(0.05, 0.0), (0.0, 0.05), (-0.05, 0.0), (0.0, -0.05)]
                        .into_iter()
                        .any(|(u, w)| is_open(gx + u, gy + w));
                    if is_rim { GOLD[1] } else { WALNUT[1] }
                } else {
                    let (far, line) = nearest(gx, gy);
                    let (right, left) = (is_open(gx + 0.05, gy), is_open(gx, gy + 0.05));
                    let is_lit = if right == left || far <= 0.0 {
                        gy - line.1 >= gx - line.0
                    } else {
                        left
                    };
                    // Pixels along the wall, from the middle of the tile. They
                    // grow to the right of the screen on both sides.
                    let spot = x + if is_lit { 5 } else { -5 };
                    let straight = joins & if is_lit { 5 } else { 10 };
                    let is_straight = straight.count_ones() == 2;
                    let color = hanging(spot, up, v).filter(|_| is_straight);
                    color.unwrap_or_else(|| panelling(spot, up, is_lit))
                };
                c.dot((x, y), color);
                break;
            }
        }
    }
}

fn panelling(spot: i32, up: i32, is_lit: bool) -> Color {
    let shade = |ramp: Ramp, tone: usize| ramp[if is_lit { tone } else { tone.max(1) - 1 }];
    match up {
        0..=1 => INK,
        2 => shade(WALNUT, 1),
        3..=13 => {
            // A raised panel every eight pixels.
            let (a, b) = (spot.rem_euclid(8), up - 3);
            match (a, b) {
                (0, _) => WALNUT[0],
                (1 | 7, _) | (_, 0 | 10) => shade(WALNUT, 1),
                (2, 1..=9) | (_, 9) => shade(WALNUT, 2),
                (6, _) | (_, 1) => WALNUT[0],
                _ => shade(WALNUT, 1),
            }
        }
        14 => shade(GOLD, 1),
        15 => shade(GOLD, 0),
        16..=32 => {
            // Small lilies, one every eight pixels, moved at each row.
            let row = (up - 16) / 8;
            let (a, b) = ((spot + row * 4).rem_euclid(8), (up - 16) % 8);
            let is_lily = matches!((a, b), (4, 1..=5) | (3 | 5, 3) | (2 | 6, 4));
            shade(DAMASK, if is_lily { 2 } else { 1 })
        }
        33 => DAMASK[0],
        34 => shade(GOLD, 0),
        35 => shade(GOLD, 1),
        36 => shade(GOLD, 2),
        _ => shade(GOLD, 1),
    }
}

/// What hangs on the wall: a portrait of somebody without a face, or a candle
/// that lights the damask around it.
fn hanging(spot: i32, up: i32, v: usize) -> Option<Color> {
    let rows: &[&str] = match v {
        1 => &[
            ".00000000000.",
            "0766666666540",
            "0600000000050",
            "0602222222040",
            "0602333332040",
            "0602388832040",
            "0602888882040",
            "0602888882040",
            "0602288822040",
            "0602284822040",
            "0602444442040",
            "0604444444040",
            "0504444444040",
            "0554444444440",
            ".00000000000.",
        ],
        2 => &[
            ".............",
            "....99999....",
            "...9997999...",
            "..999979999..",
            "..999676999..",
            "..999676999..",
            "..999969999..",
            "...9988899...",
            "....98889....",
            ".....888.....",
            "....76665....",
            ".....065.....",
            "......65.....",
            ".....665.....",
            "......5......",
        ],
        _ => return None,
    };
    let row = rows.get(usize::try_from(32 - up).ok()?)?.as_bytes();
    let key = *row.get(usize::try_from(spot + 6).ok()?)?;
    let colors = [
        INK, NIGHT[1], BLUE[0], NIGHT[0], VELVET[0], GOLD[0], GOLD[1], GOLD[2], MARBLE[2],
        DAMASK[2],
    ];
    key.is_ascii_digit()
        .then(|| colors[usize::from(key - b'0')])
}

fn prop(c: &mut Canvas, row: usize, v: usize) {
    match row {
        0 => column(c, v),
        1 => table(c, v),
        2 => mirror(c, v),
        3 => candelabrum(c, v),
        4 => armchair(c, v),
        5 => cushions(c, v),
        6 => goblets(c, v),
        7 => masks(c, v),
        _ => confetti(c, v),
    }
}

/// An upright cylinder. The point is the middle of its bottom.
fn drum(c: &mut Canvas, (x, y): Point, (rx, ry): Point, height: i32, ramp: Ramp) {
    for i in -rx..=rx {
        let part = i as f32 / (rx as f32 + 0.5);
        let drop = (ry as f32 * (1.0 - part * part).sqrt()).round() as i32;
        let tone = match part {
            p if p < -0.75 => 1,
            p if p < -0.25 => 2,
            p if p < 0.4 => 1,
            _ => 0,
        };
        c.rect((x + i, y - height), 1, height + drop + 1, ramp[tone]);
    }
    c.oval((x, y - height), rx, ry, ramp[1]);
    c.oval((x - 1, y - height), rx - 2, (ry - 1).max(0), ramp[2]);
}

fn flame(c: &mut Canvas, (x, y): Point) {
    c.stamp(
        (x - 1, y - 5),
        &[".2.", ".2.", "121", "121", ".1."],
        &[FIRE[0], FIRE[1], FIRE[2]],
    );
}

fn candle(c: &mut Canvas, (x, y): Point, height: i32) {
    c.rect((x - 1, y - height), 3, height, BONE[1]);
    c.rect((x - 1, y - height), 1, height, BONE[2]);
    flame(c, (x, y - height));
}

fn column(c: &mut Canvas, v: usize) {
    drum(c, (0, 0), (15, 7), 4, MARBLE);
    drum(c, (0, -4), (12, 5), 4, MARBLE);
    drum(c, (0, -8), (10, 4), 3, GOLD);
    let height = if v == 3 { 36 } else { 56 };
    drum(c, (0, -11), (8, 3), height, MARBLE);
    // Flutes.
    for (x, tone) in [(-6, 0), (-2, 1), (2, 0), (5, 0)] {
        for y in 0..height - 2 {
            let color = if x > 4 { WHITE_BARK[0] } else { MARBLE[tone] };
            c.dot((x, -9 - y), color);
        }
    }
    if v == 3 {
        // Broken long ago: its top lies at its foot.
        c.poly(
            &[
                (-8, -47),
                (-3, -41),
                (1, -45),
                (8, -39),
                (8, -52),
                (-8, -52),
            ],
            INK,
        );
        for x in -8..=8 {
            for y in -53..=-39 {
                let edge = -46 + [0, 2, 4, 5, 3, 1, 2, 4, 6][((x + 8) / 2) as usize];
                if y < edge {
                    c.alpha((x, y), INK, 0);
                } else if y < edge + 2 {
                    c.dot((x, y), MARBLE[2]);
                }
            }
        }
        layer(c, |_| {});
        c.oval((14, 1), 5, 3, MARBLE[0]);
        c.oval((13, 0), 4, 2, MARBLE[1]);
        c.oval((12, -1), 2, 1, MARBLE[2]);
        c.oval((-15, 3), 3, 2, MARBLE[0]);
        c.oval((-16, 2), 2, 1, MARBLE[2]);
        c.outline(INK);
        return;
    }
    drum(c, (0, -67), (10, 4), 3, GOLD);
    // Two scrolls under a square top.
    for x in [-9, 9] {
        c.oval((x, -73), 3, 3, GOLD[0]);
        c.oval((x - 1, -74), 2, 2, GOLD[1]);
        c.dot((x - 1, -74), GOLD[0]);
    }
    c.rect((-8, -76), 17, 5, GOLD[1]);
    c.rect((-8, -72), 17, 1, GOLD[0]);
    c.rect((-6, -75), 7, 2, GOLD[2]);
    drum(c, (0, -77), (13, 5), 3, MARBLE);
    if v == 1 || v == 2 {
        // A garland that nobody has taken away.
        let ramp = [LEAF, VELVET][v - 1];
        for j in 0..34 {
            let t = j as f32 / 33.0;
            let x = (-9.0 + 18.0 * t).round() as i32;
            let y = -60 + (14.0 * (std::f32::consts::PI * t).sin()).round() as i32;
            c.rect((x, y), 3, 3, ramp[0]);
            c.rect((x, y), 2, 2, ramp[1]);
            if j % 5 == 2 {
                c.rect((x, y), 2, 2, [PETAL, GOLD][v - 1][2]);
            }
        }
    }
    c.outline(INK);
}

/// Round, with a cloth down to the ground.
fn table(c: &mut Canvas, v: usize) {
    const TOP: i32 = -15;
    // The cloth hangs in folds.
    for x in -19..=19_i32 {
        let part = x as f32 / 19.5;
        let edge = (8.0 * (1.0 - part * part).sqrt()).round() as i32;
        let fold = (x + 40) % 7;
        let tone = match (fold, x) {
            (0 | 1, _) => 0,
            (3 | 4, ..=4) => 2,
            _ => 1,
        };
        let hem = edge + [0, 0, 1, 2, 2, 1, 0][fold as usize] - 1;
        c.rect((x, TOP), 1, hem - TOP, MARBLE[tone]);
        // Gold thread along the hem.
        c.rect((x, hem - 3), 1, 1, GOLD[usize::from(tone > 0)]);
    }
    c.oval((0, TOP), 19, 8, MARBLE[0]);
    c.oval((0, TOP - 1), 19, 8, MARBLE[1]);
    c.oval((-1, TOP - 1), 16, 6, MARBLE[2]);
    let plate = |c: &mut Canvas, (x, y): Point| {
        c.oval((x, y), 4, 2, GOLD[0]);
        c.oval((x, y - 1), 4, 2, GOLD[1]);
        c.oval((x, y - 1), 2, 1, BONE[2]);
    };
    match v {
        0 => {
            plate(c, (-10, TOP - 1));
            plate(c, (8, TOP + 2));
            layer(c, |c| goblet(c, (-1, TOP + 2)));
            layer(c, |c| goblet(c, (11, TOP - 3)));
            layer(c, |c| bottle(c, (1, TOP - 4)));
        }
        1 => {
            plate(c, (-11, TOP));
            plate(c, (11, TOP));
            layer(c, |c| {
                drum(c, (0, TOP), (4, 1), 2, GOLD);
                c.rect((-1, TOP - 10), 2, 8, GOLD[1]);
                c.line((-7, TOP - 9), (7, TOP - 9), GOLD[1]);
                c.line((-7, TOP - 8), (7, TOP - 8), GOLD[0]);
                for x in [-7, 0, 7] {
                    candle(c, (x, TOP - 9), 6);
                }
            });
        }
        2 => layer(c, |c| {
            // A cake that nobody has cut.
            drum(c, (0, TOP + 2), (11, 4), 1, GOLD);
            drum(c, (0, TOP + 1), (9, 3), 7, PETAL);
            drum(c, (0, TOP - 6), (6, 2), 6, WHITE_BARK);
            for (x, y) in [(-8, -3), (-4, -1), (0, 0), (4, -1), (8, -3)] {
                c.rect((x - 1, TOP + y - 3), 2, 3, WHITE_BARK[2]);
            }
            c.oval((0, TOP - 14), 2, 2, RED[1]);
            c.dot((-1, TOP - 15), RED[2]);
        }),
        _ => {
            layer(c, |c| {
                // Fruit on a silver stand.
                drum(c, (0, TOP + 1), (4, 1), 3, STEEL);
                c.oval((0, TOP - 3), 9, 3, STEEL[0]);
                c.oval((0, TOP - 4), 9, 3, STEEL[1]);
                for (x, y, ramp) in [
                    (-5, -6, RED),
                    (5, -6, LEAF),
                    (0, -5, GOLD_LEAF),
                    (-2, -9, VIOLET),
                    (3, -10, RED),
                ] {
                    c.oval((x, TOP + y), 3, 3, ramp[0]);
                    c.oval((x - 1, TOP + y - 1), 2, 2, ramp[1]);
                    c.dot((x - 1, TOP + y - 2), ramp[2]);
                }
            });
            layer(c, |c| goblet(c, (12, TOP + 1)));
        }
    }
    c.outline(INK);
}

fn goblet(c: &mut Canvas, (x, y): Point) {
    c.stamp(
        (x - 2, y - 8),
        &[
            "33333", "22221", "22221", ".221.", "..1..", "..1..", ".221.",
        ],
        &[GOLD[0], GOLD[0], GOLD[1], VELVET[1]],
    );
}

fn bottle(c: &mut Canvas, (x, y): Point) {
    c.stamp(
        (x - 2, y - 12),
        &[
            "..3..", "..3..", "..1..", "..1..", ".211.", "21110", "21110", "24440", "24440",
            "21110", ".110.",
        ],
        &[PINE[0], PINE[1], PINE[2], GOLD[1], BONE[1]],
    );
}

/// As tall as a person. What it shows is not always who stands there.
fn mirror(c: &mut Canvas, v: usize) {
    // Feet.
    for (x, way) in [(-13, -1), (13, 1)] {
        link(c, (x, -4), (x + way * 4, 1), 2, GOLD[0]);
        link(c, (x - 1, -5), (x + way * 4 - 1, 0), 1, GOLD[1]);
    }
    let pane = |c: &mut Canvas, grow: i32, color: Color| {
        c.rect((-10 - grow, -38), 21 + 2 * grow, 35 + grow, color);
        c.oval((0, -38), 10 + grow, 11 + grow, color);
    };
    pane(c, 4, GOLD[0]);
    pane(c, 3, GOLD[1]);
    // The side towards the light.
    c.rect((-13, -38), 1, 34, GOLD[2]);
    pane(c, 1, GOLD[0]);
    pane(c, 0, BLUE[0]);
    // A pale light goes through the glass.
    let inside = |x: i32, y: i32| {
        (-10..=10).contains(&x)
            && y <= -4
            && (y >= -38 || 4 * (x * x * 529 + (y + 38).pow(2) * 441) <= 441 * 529)
    };
    for y in -49..=-4 {
        for x in -10..=10 {
            if !inside(x, y) {
                continue;
            }
            let band = (x + 2 * y).rem_euclid(74);
            let color = match band {
                _ if y > -14 => NIGHT[1],
                0..=9 | 13..=15 => CRYSTAL[1],
                _ => continue,
            };
            c.dot((x, y), color);
        }
    }
    match v {
        1 => {
            // Somebody is in there.
            c.oval((0, -10), 8, 7, INK);
            c.rect((-8, -10), 17, 7, INK);
            c.oval((0, -24), 5, 6, INK);
            c.rect((-2, -19), 5, 4, INK);
            c.oval((0, -24), 4, 5, MARBLE[1]);
            c.oval((-1, -25), 3, 4, MARBLE[2]);
            c.rect((-3, -25), 2, 2, INK);
            c.rect((2, -25), 2, 2, INK);
        }
        2 => {
            for (a, b) in [
                ((2, -27), (-10, -36)),
                ((2, -27), (9, -39)),
                ((2, -27), (10, -18)),
                ((2, -27), (-3, -4)),
                ((2, -27), (-10, -20)),
                ((-4, -31), (-6, -23)),
                ((6, -33), (7, -22)),
            ] {
                c.line(a, b, CRYSTAL[2]);
            }
            c.poly(&[(-2, -10), (4, -14), (7, -4), (-4, -4)], INK);
        }
        3 => {
            // Half covered by a cloth.
            c.poly(
                &[
                    (-15, -48),
                    (2, -53),
                    (15, -44),
                    (15, -24),
                    (8, -30),
                    (2, -14),
                    (-6, -26),
                    (-15, -10),
                ],
                VELVET[0],
            );
            c.poly(
                &[
                    (-15, -48),
                    (1, -53),
                    (10, -47),
                    (3, -34),
                    (1, -16),
                    (-6, -28),
                    (-15, -12),
                ],
                VELVET[1],
            );
            c.line((-12, -47), (-11, -20), VELVET[2]);
            c.line((-4, -50), (-6, -32), VELVET[2]);
            c.line((3, -50), (2, -28), VELVET[0]);
        }
        _ => {}
    }
    if v != 3 {
        // A shell on top, between two leaves.
        for (x, y) in [(-6, -50), (6, -50)] {
            c.oval((x, y), 3, 2, GOLD[0]);
            c.oval((x - 1, y - 1), 2, 1, GOLD[1]);
        }
        c.oval((0, -52), 4, 4, GOLD[0]);
        c.oval((-1, -53), 3, 3, GOLD[1]);
        c.rect((-2, -55), 2, 2, GOLD[2]);
    }
    c.outline(INK);
}

fn candelabrum(c: &mut Canvas, v: usize) {
    for (x, y) in [(-8, 1), (8, 1), (0, 4)] {
        link(c, (0, -6), (x, y), 1, GOLD[0]);
        c.rect((x - 1, y - 1), 3, 2, GOLD[1]);
    }
    drum(c, (0, -4), (3, 1), 3, GOLD);
    c.rect((-1, -40), 3, 34, GOLD[1]);
    c.rect((-1, -40), 1, 34, GOLD[2]);
    c.rect((1, -40), 1, 34, GOLD[0]);
    for y in [-13, -24, -34] {
        c.oval((0, y), 3, 1, GOLD[0]);
        c.oval((-1, y - 1), 2, 1, GOLD[2]);
    }
    let arms: &[(i32, i32)] = match v {
        0 => &[(-12, -36), (12, -36), (-6, -39), (6, -39), (0, -42)],
        1 => &[(-10, -38), (10, -38), (0, -43)],
        2 => &[(-13, -33), (13, -33), (-7, -40), (7, -40), (0, -44)],
        _ => &[(-10, -38), (10, -36), (0, -43)],
    };
    for &(x, y) in arms {
        if x != 0 {
            // A curl from the stem.
            let low = (x * 3 / 4, y + 9);
            c.line((0, y + 8), low, GOLD[0]);
            c.line((0, y + 7), (low.0, low.1 - 1), GOLD[1]);
            c.line(low, (x, y + 1), GOLD[0]);
            c.line((low.0 - 1, low.1), (x - 1, y + 1), GOLD[1]);
        }
        c.rect((x - 2, y), 5, 2, GOLD[1]);
        c.rect((x - 2, y), 2, 1, GOLD[2]);
    }
    for (index, &(x, y)) in arms.iter().enumerate() {
        let height = [7, 5, 8, 6, 9][(index + v) % 5];
        if v == 3 && index == 1 {
            // This one is out.
            c.rect((x - 1, y - 3), 3, 3, BONE[1]);
            c.dot((x, y - 4), INK);
        } else {
            candle(c, (x, y), height);
        }
    }
    c.outline(INK);
}

/// Empty: whoever sat there is dancing.
fn armchair(c: &mut Canvas, v: usize) {
    if v == 3 {
        stool(c);
        return;
    }
    for (x, y) in [(-10, -1), (8, 1), (-7, 3), (11, -3)] {
        c.rect((x, y - 5), 3, 6, GOLD[0]);
        c.rect((x, y - 5), 1, 6, GOLD[1]);
    }
    // Back.
    layer(c, |c| {
        c.rect((-10, -30), 20, 20, GOLD[1]);
        c.oval((0, -30), 10, 6, GOLD[1]);
        c.rect((7, -30), 3, 20, GOLD[0]);
        c.rect((-10, -30), 1, 20, GOLD[2]);
        c.rect((-7, -29), 14, 18, VELVET[1]);
        c.oval((0, -30), 7, 4, VELVET[1]);
        c.rect((3, -30), 4, 19, VELVET[0]);
        for (x, y) in [
            (-4, -29),
            (1, -29),
            (-2, -24),
            (3, -24),
            (-4, -19),
            (1, -19),
        ] {
            c.dot((x, y), VELVET[0]);
            c.dot((x - 1, y - 1), VELVET[2]);
        }
        c.oval((0, -37), 2, 1, GOLD[2]);
    });
    // Seat.
    layer(c, |c| {
        c.oval((0, -6), 12, 5, GOLD[0]);
        c.oval((0, -8), 12, 5, VELVET[0]);
        c.oval((-1, -9), 11, 4, VELVET[1]);
        c.oval((-3, -10), 6, 2, VELVET[2]);
    });
    // Arms.
    for x in [-12, 10] {
        layer(c, |c| {
            c.rect((x, -17), 3, 12, GOLD[0]);
            c.rect((x, -17), 1, 12, GOLD[1]);
            c.oval((x + 1, -18), 3, 2, VELVET[0]);
            c.oval((x, -19), 2, 1, VELVET[2]);
        });
    }
    match v {
        1 => layer(c, |c| {
            // Somebody forgot a mask.
            c.oval((-1, -13), 4, 3, MARBLE[1]);
            c.oval((-2, -14), 3, 2, MARBLE[2]);
            c.rect((-4, -14), 2, 1, INK);
            c.rect((0, -14), 2, 1, INK);
        }),
        2 => layer(c, |c| {
            c.poly(&[(-7, -14), (1, -20), (7, -14), (-1, -8)], VIOLET[0]);
            c.poly(&[(-7, -14), (1, -20), (4, -17), (-4, -11)], VIOLET[1]);
            c.line((-6, -14), (0, -19), VIOLET[2]);
        }),
        _ => {}
    }
    c.outline(INK);
}

fn stool(c: &mut Canvas) {
    for (x, y) in [(-9, 0), (7, 1), (-2, 3)] {
        c.rect((x, y - 7), 3, 8, GOLD[0]);
        c.rect((x, y - 7), 1, 8, GOLD[1]);
    }
    drum(c, (0, -6), (12, 5), 2, GOLD);
    drum(c, (0, -8), (11, 4), 4, VELVET);
    c.rect((-1, -13), 2, 2, GOLD[2]);
    c.outline(INK);
}

/// Low heaps to walk through.
fn cushions(c: &mut Canvas, v: usize) {
    if v % 2 == 1 {
        // A curtain has come down.
        c.poly(
            &[
                (-20, 1),
                (-13, -7),
                (-4, -5),
                (3, -9),
                (13, -5),
                (20, 1),
                (11, 6),
                (2, 4),
                (-9, 7),
            ],
            VELVET[0],
        );
        c.poly(
            &[
                (-19, 0),
                (-13, -7),
                (-5, -5),
                (2, -9),
                (6, -6),
                (-1, 0),
                (-9, 4),
            ],
            VELVET[1],
        );
        for (a, b) in [
            ((-13, -6), (-15, 1)),
            ((-4, -4), (-9, 3)),
            ((3, -8), (0, 0)),
        ] {
            c.line(a, b, VELVET[2]);
        }
        c.line((8, -5), (6, 4), INK);
        c.line((-19, 2), (-9, 7), GOLD[1]);
        c.line((-9, 7), (2, 5), GOLD[1]);
        c.line((2, 5), (11, 6), GOLD[0]);
        c.line((11, 6), (20, 2), GOLD[0]);
        if v == 3 {
            layer(c, |c| {
                link(c, (6, -10), (18, -4), 1, GOLD[1]);
                c.oval((5, -10), 2, 2, GOLD[2]);
            });
        }
        c.outline(INK);
        return;
    }
    let mut cushion = |(x, y): Point, ramp: Ramp| {
        layer(c, |c| {
            c.poly(
                &[(x - 11, y), (x, y - 7), (x + 11, y - 1), (x, y + 5)],
                ramp[0],
            );
            c.poly(
                &[(x - 11, y - 2), (x, y - 8), (x + 10, y - 3), (x, y + 2)],
                ramp[1],
            );
            c.line((x - 9, y - 3), (x - 1, y - 7), ramp[2]);
            for (u, w) in [(-11, -1), (11, -2), (0, 4)] {
                c.oval((x + u, y + w), 1, 1, GOLD[1]);
            }
        });
    };
    if v == 0 {
        cushion((-7, -1), TEAL);
        cushion((9, 0), GOLD_LEAF);
        cushion((0, -6), VELVET);
    } else {
        cushion((8, -2), VIOLET);
        cushion((-6, 2), VELVET);
    }
}

fn goblets(c: &mut Canvas, v: usize) {
    // Spilled wine.
    let (x, y) = [(3, 2), (-4, 3), (0, 3), (5, 1)][v];
    c.oval((x, y), 9, 3, VELVET[0]);
    c.oval((x - 2, y - 1), 5, 1, VELVET[1]);
    c.dot((x - 4, y - 1), VELVET[2]);
    let fallen = |c: &mut Canvas, (x, y): Point, way: i32| {
        layer(c, |c| {
            c.rect((x - 3, y - 4), 6, 5, GOLD[1]);
            c.rect((x - 3, y - 4), 6, 1, GOLD[2]);
            c.rect((x - 3, y), 6, 1, GOLD[0]);
            let rim = if way > 0 { x + 3 } else { x - 4 };
            c.rect((rim, y - 4), 1, 5, VELVET[0]);
            let stem = if way > 0 { x - 6 } else { x + 3 };
            c.rect((stem, y - 2), 3, 1, GOLD[0]);
            let foot = if way > 0 { x - 7 } else { x + 6 };
            c.rect((foot, y - 4), 1, 5, GOLD[1]);
        });
    };
    match v {
        0 => {
            fallen(c, (-7, 1), 1);
            layer(c, |c| goblet(c, (9, -2)));
        }
        1 => {
            layer(c, |c| {
                // The bottle rolled there.
                c.rect((-2, -5), 11, 5, PINE[1]);
                c.rect((-2, -5), 11, 1, PINE[2]);
                c.rect((-2, -1), 11, 1, PINE[0]);
                c.rect((-7, -4), 5, 3, PINE[1]);
                c.rect((-8, -4), 1, 3, GOLD[1]);
                c.rect((2, -5), 4, 5, BONE[1]);
            });
        }
        2 => {
            fallen(c, (8, 0), -1);
            fallen(c, (-9, 0), 1);
        }
        _ => {
            fallen(c, (-8, 3), 1);
            layer(c, |c| {
                // A plate in two pieces.
                c.poly(&[(-2, -5), (6, -7), (3, -1), (-3, -1)], MARBLE[1]);
                c.line((-2, -5), (6, -7), GOLD[1]);
                c.poly(&[(9, -6), (13, -3), (8, 0), (6, -2)], MARBLE[2]);
                c.line((9, -6), (13, -3), GOLD[1]);
            });
        }
    }
    c.outline(INK);
}

/// Flat on the ground.
fn masks(c: &mut Canvas, v: usize) {
    let white: &[&str] = &[
        "..3333333..",
        ".333333332.",
        "33333333322",
        "30003330002",
        "30003330002",
        ".333323322.",
        "..3333322..",
        "...34422...",
        "....222....",
    ];
    let colors = [INK, MARBLE[0], MARBLE[1], MARBLE[2], VELVET[1]];
    let shard = |c: &mut Canvas, (x, y): Point, ramp: Ramp| {
        layer(c, |c| {
            c.poly(
                &[(x - 3, y), (x + 1, y - 3), (x + 3, y + 1), (x - 1, y + 2)],
                ramp[1],
            );
            c.line((x - 3, y), (x + 1, y - 3), ramp[2]);
        });
    };
    match v {
        0 => {
            layer(c, |c| c.stamp((-8, -5), white, &colors));
            // The crack that goes through it.
            c.line((-1, -5), (-3, -2), INK);
            c.line((-3, -2), (0, 3), INK);
            shard(c, (9, 2), MARBLE);
            shard(c, (6, -4), MARBLE);
        }
        1 => {
            // Half gold, with its ribbon.
            c.line((5, -2), (12, 1), VELVET[1]);
            c.line((12, 1), (16, -2), VELVET[1]);
            layer(c, |c| {
                c.stamp(
                    (-7, -4),
                    &[
                        "..22.....22..",
                        ".222222222211",
                        "2200022000211",
                        "2200022000211",
                        ".22222222111.",
                        "...222.111...",
                    ],
                    &[INK, GOLD[0], GOLD[1]],
                );
            });
            c.line((-6, -3), (-3, -3), GOLD[2]);
        }
        2 => {
            // Two halves that do not match any more.
            layer(c, |c| {
                c.stamp(
                    (-13, -3),
                    &[
                        "..3333", ".33333", "333000", "333000", ".33333", "..333.", "...3..",
                    ],
                    &colors,
                );
            });
            layer(c, |c| {
                c.stamp(
                    (3, -5),
                    &[
                        "2222..", "33222.", "000222", "000222", "33222.", "4322..", ".22...",
                    ],
                    &colors,
                );
            });
            shard(c, (-1, 4), MARBLE);
        }
        _ => {
            // The long nose of a doctor.
            layer(c, |c| {
                c.poly(
                    &[
                        (-10, 0),
                        (-6, -6),
                        (0, -5),
                        (3, -1),
                        (13, 5),
                        (0, 4),
                        (-6, 4),
                    ],
                    BONE[0],
                );
                c.poly(
                    &[(-10, 0), (-6, -6), (0, -5), (3, -1), (12, 4), (-1, 2)],
                    BONE[1],
                );
                c.line((-7, -4), (-1, -5), BONE[2]);
                c.oval((-4, -1), 2, 1, INK);
            });
        }
    }
}

/// Paper and petals, thinly spread.
fn confetti(c: &mut Canvas, v: usize) {
    let ramps = [GOLD, PETAL, TEAL, MARBLE, VIOLET, RED];
    for i in 0..14_i32 {
        let turn = (i * 37 + v as i32 * 53) as f32;
        let far = 4.0 + ((i * 29 + v as i32 * 11) % 17) as f32;
        let (sin, cos) = turn.sin_cos();
        let (x, y) = ((cos * far) as i32, (sin * far * 0.5) as i32);
        let ramp = ramps[(i as usize * 5 + v) % ramps.len()];
        match i % 3 {
            0 => c.rect((x, y), 2, 1, ramp[1]),
            1 => {
                c.dot((x, y), ramp[2]);
                c.dot((x + 1, y + 1), ramp[1]);
            }
            _ => c.rect((x, y), 1, 2, ramp[1]),
        }
    }
    if v % 2 == 1 {
        // A paper streamer.
        let ramp = [GOLD, TEAL][v / 2];
        let mut last = (-14, 0);
        for i in 1..28 {
            let next = (-14 + i, ((i as f32 * 0.7).sin() * 2.4).round() as i32);
            c.line(last, next, ramp[usize::from(i % 9 < 5)]);
            last = next;
        }
    }
}

/// A great gilded mirror. In the open world lights dance in it, in the palace it
/// shows the world outside.
fn portal(c: &mut Canvas, row: usize, frame: usize) {
    // Two steps of marble.
    drum(c, (0, 0), (31, 12), 4, MARBLE);
    drum(c, (0, -4), (26, 9), 4, MARBLE);
    let pane = |c: &mut Canvas, grow: i32, color: Color| {
        c.rect((-17 - grow, -52), 35 + 2 * grow, 46, color);
        c.oval((0, -52), 17 + grow, 22 + grow, color);
    };
    pane(c, 7, INK);
    pane(c, 6, GOLD[0]);
    pane(c, 5, GOLD[1]);
    c.rect((-22, -52), 2, 46, GOLD[2]);
    pane(c, 2, GOLD[0]);
    pane(c, 1, INK);
    // Knobs and leaves on the frame.
    for (x, y) in [
        (-20, -8),
        (20, -8),
        (-20, -30),
        (20, -30),
        (-20, -52),
        (20, -52),
    ] {
        c.oval((x, y), 4, 4, INK);
        c.oval((x, y), 3, 3, GOLD[0]);
        c.oval((x - 1, y - 1), 2, 2, GOLD[1]);
        c.rect((x - 2, y - 2), 2, 1, GOLD[2]);
    }
    let inside = |x: i32, y: i32| {
        x.abs() <= 17 && (-7..=0).contains(&(y.min(-7)))
            || (x.abs() <= 17
                && y <= -7
                && (y >= -52 || 4 * (x * x * 2025 + (y + 52).pow(2) * 1225) <= 1225 * 2025))
    };
    for y in -74..=-7 {
        for x in -17..=17 {
            if inside(x, y) {
                let color = if row == 0 {
                    dancing_light(x, y, frame)
                } else {
                    outside(x, y, frame)
                };
                c.dot((x, y), color);
            }
        }
    }
    // A gleam on the glass.
    for (from, length) in [(-68, 9), (-64, 6)] {
        for i in 0..length {
            c.dot((-13 + i / 2, from - i + 9), MARBLE[2]);
        }
    }
    // A white mask watches from the top.
    layer(c, |c| {
        for (x, way) in [(-10, -1), (10, 1)] {
            c.poly(
                &[(x - way * 6, -76), (x + way * 6, -80), (x + way * 3, -73)],
                VELVET[1],
            );
            c.line((x - way * 5, -76), (x + way * 5, -80), VELVET[2]);
        }
    });
    layer(c, |c| {
        c.oval((0, -78), 6, 7, MARBLE[1]);
        c.oval((-1, -79), 5, 6, MARBLE[2]);
        c.rect((-4, -80), 3, 2, INK);
        c.rect((2, -80), 3, 2, INK);
        c.rect((-1, -75), 3, 1, VELVET[1]);
        c.rect((-5, -84), 11, 2, GOLD[1]);
        c.rect((-4, -84), 5, 1, GOLD[2]);
    });
    if row == 0 {
        // Sparks that come out of it.
        for i in 0..5 {
            let t = ((frame as f32 / 8.0) + i as f32 * 0.37).fract();
            let x = [-11, 9, -4, 14, 2][i] + (t * 6.0) as i32;
            let y = -10 - (t * 52.0) as i32;
            let color = if t < 0.5 { GOLD[2] } else { PETAL[2] };
            c.rect((x, y), 1, 2, color);
        }
    }
    c.outline(INK);
}

/// Colored lights that turn, as in a ballroom, and two shadows that dance.
fn dancing_light(x: i32, y: i32, frame: usize) -> Color {
    let part = frame as f32 / 8.0;
    let (u, w) = (x as f32, (y + 38) as f32 * 0.6);
    let far = (u * u + w * w).sqrt();
    let turn = w.atan2(u) / TAU;
    // The couple turns on itself: near one another, then far.
    let spread = 5.0 + 2.0 * (part * TAU).cos().abs();
    for side in [-1.0, 1.0] {
        let center = side * spread;
        let sway = (part * TAU + side).sin();
        let head = ((u - center - sway).powi(2) + ((y + 40) as f32).powi(2)).sqrt() < 2.8;
        let down = (y + 36) as f32 / 29.0;
        // One wears a wide skirt, from the waist down.
        let half = match down {
            d if side > 0.0 => 2.6 - d,
            d if d < 0.3 => 2.6 - 3.0 * d,
            d => 1.7 + 6.5 * (d - 0.3),
        };
        let gap = u - center - sway * (1.0 - down);
        let is_neck = y == -37 && gap.abs() < 1.0;
        let is_body = (0.0..=1.0).contains(&down) && gap.abs() < half;
        // Their hands meet in the middle.
        let is_arm = (-33..=-32).contains(&y) && u * side >= 0.0 && u * side < spread;
        if head || is_neck || is_body || is_arm {
            return NIGHT[0];
        }
    }
    let wave = (turn * 3.0 + far / 16.0 - part).rem_euclid(1.0);
    match wave {
        w if far < 7.0 && w < 0.5 => GOLD[2],
        w if w < 0.16 => GOLD[2],
        w if w < 0.34 => GOLD[1],
        w if w < 0.52 => PETAL[1],
        w if w < 0.74 => VIOLET[1],
        _ => VIOLET[0],
    }
}

/// Hills, a tree and clouds that pass.
fn outside(x: i32, y: i32, frame: usize) -> Color {
    let hill = -26 + (((x + 6) as f32 / 9.0).sin() * 3.0).round() as i32;
    let near = -17 + (((x - 8) as f32 / 11.0).sin() * 3.0).round() as i32;
    if y >= near {
        return match (x * 3 + y * 5).rem_euclid(23) {
            0..=2 => GRASS_MEADOW[2],
            _ if y == near => GRASS_MEADOW[2],
            _ => GRASS_MEADOW[1],
        };
    }
    // A tree on the hill, that the wind moves.
    let sway = [0, 0, 1, 1, 1, 0, 0, 0][frame];
    let (u, w) = (x - 8 - sway, y + 36);
    if u * u + w * w <= 36 {
        return if u + w < -3 {
            LEAF[2]
        } else if u + w < 4 {
            LEAF[1]
        } else {
            LEAF[0]
        };
    }
    if (7..=9).contains(&x) && y > -36 {
        return BARK[1];
    }
    if y >= hill {
        return if y == hill {
            GRASS_MEADOW[1]
        } else {
            GRASS_MEADOW[0]
        };
    }
    // Round clouds with a flat bottom. The wind rocks them, so that the frames
    // can start again without a jump.
    let push = [0, 1, 1, 2, 2, 1, 1, 0][frame];
    for (at, line, size) in [(-8, -57, 5), (9, -49, 3), (7, -65, 4)] {
        let (u, w) = (x - at - push, y - line);
        let puff = |middle: i32, size: i32| (u - middle).pow(2) + w * w <= size * size;
        if w <= 0 && (puff(0, size) || puff(-size, size - 2) || puff(size, size - 2)) {
            return if w >= -1 { CLOUD[1] } else { CLOUD[2] };
        }
    }
    // Paler towards the hills, with rows that fade one into the other.
    let is_pale = match y {
        ..=-58 => false,
        -57..=-54 => (x + y) % 2 == 0 && y % 2 == 0,
        -53..=-50 => (x + y) % 2 == 0,
        _ => true,
    };
    if is_pale { FROST[1] } else { BLUE[2] }
}

/// Whoever is in the court. All but the Faceless are a player with a mask: only
/// what they hold tells them apart.
pub fn body(c: &mut Canvas, p: &Pose, name: &str) {
    if name == "Faceless" {
        faceless(c, p);
    } else {
        figure(c, p, 0);
        white_mask(c, p);
    }
}

/// Goes where the skin of the face is, and leaves alone hair and hands.
fn white_mask(c: &mut Canvas, p: &Pose) {
    // First and last column of the face, without the ears.
    let (from, to) = match p.d {
        0 => (3, 13),
        1 => (6, 15),
        2 => (10, 16),
        _ => return,
    };
    let (x, y) = add(p.neck, (-8, -15));
    let (old, anchor) = (c.image.clone(), c.anchor);
    let tone = |u: i32, w: i32| {
        let at = add(anchor, (x + u, y + w));
        let pixel = old.get_pixel_checked(at.0 as u32, at.1 as u32)?;
        let color = [pixel[0], pixel[1], pixel[2]];
        SKIN.iter().position(|skin| *skin == color)
    };
    let mut white = Vec::new();
    for w in 7..=14 {
        for u in from..=to {
            if let Some(tone) = tone(u, w) {
                let is_rim = w <= 8 || tone == 0;
                let color = match (is_rim, u > (from + to) / 2 + 2) {
                    (true, _) => MARBLE[0],
                    (_, true) => MARBLE[1],
                    _ => MARBLE[2],
                };
                white.push(((x + u, y + w), color));
            }
        }
    }
    for (at, color) in white {
        c.dot(at, color);
    }
    // A tear of gold, and closed lips.
    let (tear, lips) = [
        ((4, 12), (8, 13)),
        ((8, 12), (11, 13)),
        ((13, 12), (13, 13)),
    ][p.d];
    for ((u, w), width, color) in [(tear, 1, GOLD[1]), (lips, 2, VELVET[1])] {
        if tone(u, w).is_some() {
            c.rect((x + u, y + w), width, 1, color);
        }
    }
}

/// Joints of somebody half as tall again as a player.
fn stretched(p: &Pose) -> Pose {
    let up = |(x, y): Point, times: i32| (x, y * times / 100);
    Pose {
        hip: up(p.hip, 200),
        neck: up(p.neck, 168),
        // A raised sword must stay in the picture.
        hands: p.hands.map(|hand| {
            let (x, y) = up(hand, 150);
            (x, y.max(-39))
        }),
        feet: p.feet,
        ..Pose::new(p.d * VIEW + p.f)
    }
}

/// Dressed for the ball, with a tricorne. Under it there is nothing.
fn faceless(c: &mut Canvas, p: &Pose) {
    let p = &stretched(p);
    let is_back = p.d >= 3;
    if !is_back {
        cloak(c, p);
    }
    sleeve(c, p, 1);
    if p.behind {
        layer(c, |c| rapier(c, p));
        sleeve(c, p, 0);
    }
    let (x, y) = p.hip;
    for i in [1, 0] {
        let (u, w) = p.feet[i];
        let toe = if p.d == 0 || p.d == 4 {
            2 * i as i32 - 1
        } else {
            1
        };
        let side = if i == 0 { -2 } else { 2 };
        let knee = ((x + side + u) / 2, (y + w) / 2);
        // White stockings under dark breeches.
        link(
            c,
            knee,
            (u, w - 2),
            1,
            if i == 0 { MARBLE[1] } else { MARBLE[0] },
        );
        link(c, (x + side, y), knee, 2, NIGHT[1]);
        c.rect((knee.0 - 1, knee.1 + 1), 3, 1, GOLD[1]);
        c.oval((u + toe, w - 1), 3, 1, NIGHT[0]);
        c.rect((u + toe, w - 2), 2, 1, GOLD[1]);
    }
    coat(c, p);
    if !p.behind {
        sleeve(c, p, 0);
    }
    if is_back {
        cloak(c, p);
    }
    layer(c, |c| head(c, p));
    if !p.behind {
        layer(c, |c| rapier(c, p));
        layer(c, |c| glove(c, p.hands[0]));
    }
    c.outline(INK);
}

fn glove(c: &mut Canvas, (x, y): Point) {
    c.stamp(
        (x - 1, y - 2),
        &[".22", "221", "211", ".1."],
        &[MARBLE[0], MARBLE[1], MARBLE[2]],
    );
}

fn sleeve(c: &mut Canvas, p: &Pose, i: usize) {
    let side = if i == 0 { -1 } else { 1 };
    let from = add(p.neck, (side * [5, 4, 0, -4, -5][p.d], 3));
    let hand = p.hands[i];
    link(c, from, hand, 2, DAMASK[0]);
    link(c, add(from, (-1, -1)), add(hand, (-1, -1)), 1, DAMASK[2]);
    // A wide cuff with lace.
    let cuff = ((from.0 + 3 * hand.0) / 4, (from.1 + 3 * hand.1) / 4);
    c.oval(cuff, 3, 2, GOLD[0]);
    c.oval(add(cuff, (0, -1)), 2, 1, GOLD[1]);
    c.oval(
        ((cuff.0 + hand.0) / 2, (cuff.1 + hand.1) / 2 + 1),
        2,
        1,
        MARBLE[2],
    );
    glove(c, hand);
}

/// Open on the sides, with two long tails.
fn coat(c: &mut Canvas, p: &Pose) {
    let (x, y) = p.hip;
    let (u, w) = p.neck;
    let sway = p.wind.clamp(-3, 4) + if p.running() { 2 } else { 0 };
    let trail = [0, 1, 1, 1, 0][p.d] * sway;
    for (side, ramp) in [(1, DAMASK[0]), (-1, DAMASK[1])] {
        c.poly(
            &[
                (x, y - 3),
                (x + side * 5, y - 3),
                (x + side * 8 - trail, y + 7),
                (x + side * 4 - trail, y + 6),
            ],
            ramp,
        );
        c.line(
            (x + side * 8 - trail, y + 7),
            (x + side * 4 - trail, y + 6),
            GOLD[1],
        );
    }
    c.poly(
        &[
            (u - 5, w + 1),
            (u + 5, w + 1),
            (x + 4, y - 4),
            (x + 5, y),
            (x - 5, y),
            (x - 4, y - 4),
        ],
        DAMASK[0],
    );
    c.poly(
        &[
            (u - 5, w + 1),
            (u + 2, w + 1),
            (x + 1, y - 4),
            (x + 1, y - 1),
            (x - 5, y - 1),
            (x - 4, y - 4),
        ],
        DAMASK[1],
    );
    c.line((u - 4, w + 2), (x - 4, y - 3), DAMASK[2]);
    if p.d >= 3 {
        return;
    }
    // Waistcoat, buttons and lace at the throat.
    let turn = [0, 2, 4][p.d];
    c.poly(
        &[
            (u + turn - 2, w + 1),
            (u + turn + 2, w + 1),
            (x + turn + 2, y - 1),
            (x + turn - 2, y - 1),
        ],
        VELVET[0],
    );
    c.line((u + turn - 2, w + 2), (x + turn - 2, y - 1), GOLD[1]);
    for j in 0..3 {
        c.dot((x + turn / 2 + turn / 2, y - 2 - 3 * j), GOLD[2]);
    }
    c.oval((u + turn, w + 2), 3, 2, MARBLE[0]);
    c.oval((u + turn - 1, w + 1), 2, 1, MARBLE[2]);
    c.rect((u + turn - 1, w + 3), 3, 3, MARBLE[1]);
    c.rect((u + turn - 1, w + 3), 1, 3, MARBLE[2]);
}

/// Black outside and red inside, down to the heels.
fn cloak(c: &mut Canvas, p: &Pose) {
    let (x, y) = p.neck;
    let forward = [0, 8, 10, 8, 0][p.d];
    let pull = if p.running() { 11 } else { 3 };
    let trail = forward * pull / 10 + p.wind * forward / 10;
    let rise = if p.running() { 5 + p.wind.abs() } else { 0 };
    let flare = if p.d == 2 { 6 } else { 9 } + p.wind.abs() / 2;
    let hem = -5 - rise;
    let shape = |left: i32, right: i32, lift: i32| {
        vec![
            (x - 5, y + 1),
            (x + 5, y + 1),
            (x + right - trail, hem - 2 - lift),
            (x + right / 2 - trail, hem - lift),
            (x - trail, hem - 2 - lift),
            (x - left / 2 - trail, hem - lift),
            (x - left - trail, hem - 2 - lift),
        ]
    };
    if p.d < 3 {
        // The lining shows on both sides of the legs.
        c.poly(&shape(flare + 1, flare + 1, 0), NIGHT[1]);
        c.poly(&shape(flare - 1, flare - 1, 1), VELVET[0]);
        c.poly(&shape(flare - 2, 0, 2), VELVET[1]);
        c.line((x - 5, y + 2), (x - flare - trail, hem - 3), NIGHT[2]);
    } else {
        c.poly(&shape(flare, flare, 0), GOLD[0]);
        c.poly(&shape(flare, flare, 1), NIGHT[1]);
        c.poly(&shape(flare, 0, 1), NIGHT[2]);
        for (from, to) in [(-2, -flare / 2), (1, 1), (3, flare * 2 / 3)] {
            c.line((x + from, y + 6), (x + to - trail, hem - 4), NIGHT[0]);
        }
    }
    // A high collar.
    c.poly(
        &[
            (x - 6, y - 2),
            (x + 6, y - 2),
            (x + 5, y + 3),
            (x - 5, y + 3),
        ],
        NIGHT[1],
    );
    c.line((x - 6, y - 2), (x - 5, y + 2), NIGHT[2]);
}

fn head(c: &mut Canvas, p: &Pose) {
    let (x, y) = p.neck;
    let turn = [0, 1, 2, 1, 0][p.d];
    if p.d < 3 {
        // Smooth as an egg: neither eyes nor mouth.
        c.oval((x + turn, y - 6), 5, 6, MARBLE[0]);
        c.oval((x + turn - 1, y - 6), 4, 6, MARBLE[1]);
        c.oval((x + turn - 1, y - 7), 3, 5, MARBLE[2]);
    } else {
        c.oval((x + turn, y - 6), 5, 6, NIGHT[1]);
        c.oval((x + turn - 1, y - 7), 3, 5, NIGHT[2]);
    }
    if p.d > 0 {
        // Hair tied with a ribbon.
        let tail = (x - [0, 5, 6, 3, 0][p.d], y - 3);
        link(c, tail, add(tail, (-p.wind.clamp(-2, 3), 6)), 1, NIGHT[1]);
        c.rect(add(tail, (-1, -1)), 3, 2, VELVET[1]);
        if p.d == 2 {
            c.poly(
                &[(x - 3, y - 12), (x, y - 12), (x - 1, y - 2), (x - 4, y - 3)],
                NIGHT[1],
            );
        }
    }
    // Three corners: the middle one goes where it looks.
    let top = y - 12;
    let flutter = p.wind.clamp(-2, 3);
    layer(c, |c| {
        let plume = (x + [6, 1, -3, -5, -6][p.d], top - 3);
        let tip = add(plume, ([5, -7, -8, 6, 5][p.d] - flutter, -7));
        link(c, plume, tip, 2, VELVET[0]);
        link(c, add(plume, (-1, -1)), add(tip, (-1, -1)), 1, VELVET[2]);
    });
    layer(c, |c| {
        c.oval((x + turn / 2, top - 3), 5, 4, NIGHT[1]);
        c.oval((x + turn / 2 - 1, top - 4), 3, 3, NIGHT[2]);
        let (left, right, dip) = match p.d {
            0 | 4 => (-11, 11, 0),
            1 => (-10, 11, 2),
            2 => (-8, 12, 4),
            _ => (-11, 10, -2),
        };
        let brim = [
            (x + left, top - 4),
            (x + left / 2, top - 1),
            (x + dip, top - 2),
            (x + right / 2, top - 1),
            (x + right, top - 4),
            (x + right / 2, top + 2),
            (x + dip, top + 3),
            (x + left / 2, top + 2),
        ];
        c.poly(&brim, NIGHT[1]);
        for pair in brim[..5].windows(2) {
            c.line(pair[0], pair[1], GOLD[1]);
        }
        c.line(brim[0], brim[1], GOLD[2]);
    });
}

/// A blade cut from a mirror.
fn rapier(c: &mut Canvas, p: &Pose) {
    if p.f == 17 {
        smear(c, p, p.hands[0], p.blade, 26, CRYSTAL);
    }
    let at = turned(p.hands[0], p.blade);
    if p.f == 24 {
        c.poly(&[at(4, -6), at(30, 0), at(4, 6)], CRYSTAL[2]);
    }
    c.poly(
        &[at(3, -2), at(20, -1), at(26, 0), at(20, 2), at(3, 2)],
        CRYSTAL[1],
    );
    c.poly(&[at(3, -2), at(20, -1), at(26, 0), at(3, 0)], CRYSTAL[2]);
    c.line(at(5, 1), at(18, 1), CRYSTAL[0]);
    // Hilt and guard.
    c.line(at(-3, 0), at(2, 0), GOLD[0]);
    link(c, at(3, -3), at(3, 3), 1, GOLD[0]);
    c.line(at(3, -3), at(3, 3), GOLD[2]);
    c.dot(at(-3, 0), GOLD[1]);
}

/// Over the head of who is about to be robbed: a face takes shape in the glass.
pub fn hand_mirror(c: &mut Canvas, _: usize, frame: usize) {
    let y = [0, 0, -1, -1, -1, -1, 0, 0][frame] - 8;
    // Handle.
    c.rect((-2, y + 13), 5, 14, GOLD[1]);
    c.rect((-2, y + 13), 2, 14, GOLD[2]);
    c.rect((2, y + 13), 1, 14, GOLD[0]);
    c.oval((0, y + 17), 4, 1, GOLD[0]);
    c.oval((0, y + 27), 3, 2, GOLD[0]);
    c.oval((-1, y + 26), 2, 1, GOLD[2]);
    c.oval((0, y), 14, 15, GOLD[0]);
    c.oval((0, y - 1), 13, 14, GOLD[1]);
    c.oval((-1, y - 2), 11, 12, GOLD[2]);
    c.oval((0, y), 11, 12, GOLD[0]);
    c.oval((0, y), 10, 11, BLUE[0]);
    c.oval((-1, y - 1), 8, 9, BLUE[1]);
    // The mask comes from the bottom of the glass, brighter at every frame.
    let rise = 7 - frame as i32;
    let ramp = [MARBLE[0], MARBLE[1], MARBLE[2]];
    let shade = |tone: usize| ramp[if frame < 3 { tone.max(1) - 1 } else { tone }];
    for v in -7..=7_i32 {
        for u in -6..=6_i32 {
            if 4 * (u * u * 225 + v * v * 169) > 169 * 225 || v + rise.max(0) > 9 {
                continue;
            }
            let tone = if u > 2 { 1 } else { 2 };
            c.dot((u, y + v + rise.max(0)), shade(tone));
        }
    }
    let line = y - 1 + rise.max(0);
    c.rect((-4, line), 3, 2, INK);
    c.rect((2, line), 3, 2, INK);
    if frame > 3 {
        c.rect((-1, line + 5), 3, 1, VELVET[1]);
    }
    // A gleam runs over it.
    for i in 0..9 {
        let at = (-14 + frame as i32 * 4 + i / 2, y + 7 - i * 2);
        if at.0 * at.0 * 4 + (at.1 - y).pow(2) * 3 < 330 {
            c.rect(at, 2, 2, MARBLE[2]);
        }
    }
    c.outline(INK);
}

/// Splinters that turn: of glass, of gold, and a small white mask.
pub fn shard(c: &mut Canvas, row: usize, frame: usize) {
    let angle = frame as i32 * 45 + row as i32 * 20;
    let thin = [1.0, 0.8, 0.4, 0.8, 1.0, 0.8, 0.4, 0.8][frame];
    let at = |u: f32, v: f32| turned((0, 0), angle)((u * thin) as i32, v as i32);
    if row == 2 {
        c.oval((0, 0), (5.0 * thin) as i32, 6, MARBLE[1]);
        c.oval((-1, -1), (4.0 * thin) as i32, 5, MARBLE[2]);
        if thin > 0.5 {
            c.rect((-3, -1), 2, 2, INK);
            c.rect((1, -1), 2, 2, INK);
        }
        c.outline(INK);
        return;
    }
    let ramp = [CRYSTAL, GOLD][row];
    c.poly(&[at(-4.0, -5.0), at(4.0, -2.0), at(1.0, 5.0)], ramp[1]);
    c.poly(&[at(-4.0, -5.0), at(4.0, -2.0), at(0.0, 0.0)], ramp[2]);
    c.line(at(4.0, -2.0), at(1.0, 5.0), ramp[0]);
}

/// A mirror that breaks around somebody.
pub fn shatter(c: &mut Canvas, _: usize, frame: usize) {
    let part = frame as f32 / 7.0;
    let far = 6.0 + 36.0 * (1.0 - (1.0 - part).powi(2));
    if frame < 2 {
        c.oval(
            (0, 0),
            12 + 6 * frame as i32,
            14 + 7 * frame as i32,
            MARBLE[2],
        );
        c.oval(
            (0, 0),
            6 + 9 * frame as i32,
            8 + 10 * frame as i32,
            CRYSTAL[2],
        );
    }
    for i in 0..18 {
        let turn = i as f32 * 0.349 + (i % 3) as f32 * 0.09;
        let reach = far * [1.0, 0.72, 0.88, 0.55][i % 4];
        let size = [6.0, 4.0, 5.0][i % 3] * (1.0 - part * 0.75);
        if size < 1.6 {
            c.rect(
                ((turn.cos() * reach) as i32, (turn.sin() * reach) as i32),
                1,
                1,
                CRYSTAL[2],
            );
            continue;
        }
        // They fall a little at the end.
        let middle = (turn.cos() * reach, turn.sin() * reach + 9.0 * part * part);
        let spin = turn + part * 4.0 + i as f32;
        let corner = |angle: f32, long: f32| {
            (
                (middle.0 + (spin + angle).cos() * size * long).round() as i32,
                (middle.1 + (spin + angle).sin() * size * long).round() as i32,
            )
        };
        let (a, b, d) = (corner(0.0, 1.5), corner(2.2, 0.8), corner(3.9, 0.9));
        let ramp = if i % 5 == 0 { GOLD } else { CRYSTAL };
        c.poly(&[a, b, d], ramp[1]);
        c.line(a, b, ramp[2]);
        c.line(d, a, ramp[2]);
    }
}
