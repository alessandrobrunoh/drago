//! Trees that nobody can cut: twice as tall as the others, on a trunk as wide as
//! a person. Coordinates start at the foot, as for the other plants.
use crate::{Point, paint::Canvas, palette::*, scenery::bunch};

pub fn giant(c: &mut Canvas, row: usize, v: usize) {
    match row {
        0 => oak(c, v),
        1 => birch(c, v),
        2 => pine(c, v),
        _ => snag(c, v),
    }
    c.outline(INK);
}

/// Middle and radius of a round piece of wood.
type Joint = (i32, i32, i32);

/// Wood that follows its joints in any direction and becomes thinner.
fn bough(c: &mut Canvas, bark: Ramp, joints: &[Joint]) {
    for (tone, color) in bark.into_iter().enumerate() {
        for pair in joints.windows(2) {
            let ((x, y, r), (u, w, s)) = (pair[0], pair[1]);
            let count = (x - u).abs().max((y - w).abs()).max(1);
            for i in 0..=count {
                let along = |from: i32, to: i32| from + (to - from) * i / count;
                let full = along(r, s);
                // What is left of the thinnest tips is only their shadow.
                if tone > 0 && full < 1 {
                    continue;
                }
                let radius = full * [4, 3, 1][tone] / 4;
                let off = full * tone as i32 / 4;
                c.oval(
                    (along(x, u) - off, along(y, w) - off / 2),
                    radius,
                    radius,
                    color,
                );
            }
        }
    }
}

/// Trunk with furrows, on roots that reach the borders of its tile. `top` is
/// where it ends, with half its width there.
fn trunk(c: &mut Canvas, bark: Ramp, half: i32, (lean, top, end): Joint) {
    for (x, y, r) in [
        (20, -5, 5),
        (-19, -6, 5),
        (13, 4, 5),
        (-11, 5, 5),
        (1, 7, 5),
    ] {
        bough(
            c,
            bark,
            &[
                (x * half / 24, -13, r + 2),
                (x * 3 / 4, y - 4, r),
                (x * 5 / 4, y, 2),
            ],
        );
    }
    let middle = |y: i32| lean * y * y / (top * top);
    let width = |y: i32| {
        let up = y as f32 / top as f32;
        // It widens towards the ground.
        let flare = (1.0 - up * 5.0).max(0.0).powi(2) * 5.0;
        (half as f32 + (end - half) as f32 * up + flare).round() as i32
    };
    for y in top..=2 {
        let (x, r) = (middle(y), width(y));
        for i in -r..=r {
            let tone = match (i + r) * 12 / (2 * r + 1) {
                0 | 1 | 3 => 2,
                2 | 4..=7 => 1,
                _ => 0,
            };
            c.dot((x + i, y), bark[tone]);
        }
    }
    // Furrows that begin and end at different heights.
    for (index, along) in [-7, -3, 1, 4, 7].into_iter().enumerate() {
        for piece in 0..-top / 18 {
            let from = -4 - piece * 18 - (index as i32 * 7) % 12;
            for y in (from - 9).max(top + 2)..from {
                let x = middle(y) + along * width(y) / 10 + i32::from((y / 4) % 2 == 0);
                c.dot((x, y), if along > 3 { INK } else { bark[0] });
            }
        }
    }
}

/// A hole where a bough has fallen.
fn hollow(c: &mut Canvas, bark: Ramp, at: Point) {
    c.stamp(
        at,
        &[
            "...333333...",
            "..33222222..",
            ".3322000022.",
            ".3200000002.",
            "332000000022",
            "320000000021",
            "320000000021",
            "320000000021",
            "320000000021",
            "320000000021",
            "220000000021",
            ".2200000021.",
            ".2220000211.",
            "..22222211..",
            "....2211....",
        ],
        &[INK, bark[0], bark[1], bark[2]],
    );
}

/// Value in `0..count` that depends only on the arguments.
fn roll(x: i32, y: i32, salt: usize, count: i32) -> i32 {
    let mixed = (x.wrapping_mul(0x27d4_eb2d) ^ y.wrapping_mul(0x1656_67b1))
        .wrapping_add((salt as i32).wrapping_mul(0x3c6e_f35f));
    let mixed = (mixed ^ (mixed >> 13)).wrapping_mul(0x4be9_8135);
    (mixed ^ (mixed >> 16)).rem_euclid(count)
}

/// Fills some ovals with bunches as large as those of the smaller trees. Each
/// oval has its middle and its two radii.
fn crown(c: &mut Canvas, leaves: Ramp, ovals: &[(i32, i32, i32, i32)], salt: usize) {
    for &(x, y, w, h) in ovals {
        // The middle is full; only bunches reach the border.
        c.oval((x, y), w - 9, h - 6, leaves[0]);
    }
    let middle = ovals.iter().map(|oval| oval.0).sum::<i32>() / ovals.len() as i32;
    let top = ovals.iter().map(|oval| oval.1 - oval.3).min().unwrap_or(0);
    // From the top to the bottom: the lower ones cover the others.
    for row in 0..20 {
        for column in -6..=6 {
            let x = middle + column * 20 + row % 2 * 10 + roll(column, row, salt, 7) - 3;
            let y = top + 6 + row * 12 + roll(row, column, salt + 1, 6) - 3;
            let is_inside = ovals.iter().any(|&(u, v, w, h)| {
                let (far, down) = ((x - u) as f32 / w as f32, (y - v) as f32 / h as f32);
                far * far + down * down < 1.0
            });
            if !is_inside {
                continue;
            }
            let size = if roll(column, row, salt + 2, 4) == 0 {
                1
            } else {
                2
            };
            // The light comes from the upper left of the whole crown.
            let is_shaded = x - middle + (y - top) / 4 > 46;
            bunch(c, leaves, (x, y), size, is_shaded);
        }
    }
}

fn oak(c: &mut Canvas, v: usize) {
    let lean = [4, -5, 1, 6][v];
    // Where the two boughs end, among the leaves.
    let ends = [
        [(-34, -124), (34, -130)],
        [(-36, -130), (32, -122)],
        [(-36, -122), (40, -130)],
        [(-30, -132), (38, -126)],
    ][v];
    for (x, y) in ends {
        let low = if y < -126 { -82 } else { -64 };
        bough(
            c,
            BARK,
            &[(lean / 2, low, 8), (x * 2 / 3, low - 20, 7), (x, y, 4)],
        );
    }
    trunk(c, BARK, 16, (lean, -136, 9));
    hollow(c, BARK, (lean / 6 - 7, -48));
    let ovals: &[_] = match v {
        0 => &[(0, -166, 40, 30), (-34, -138, 34, 28), (38, -136, 32, 26)],
        1 => &[(-14, -168, 38, 28), (30, -140, 40, 28), (-42, -134, 26, 22)],
        2 => &[
            (16, -168, 38, 28),
            (-32, -142, 38, 30),
            (44, -132, 26, 20),
            (10, -138, 24, 18),
        ],
        _ => &[
            (4, -172, 32, 26),
            (-32, -146, 34, 28),
            (40, -144, 30, 28),
            (8, -142, 22, 18),
        ],
    };
    crown(c, LEAF, ovals, v * 3);
}

fn birch(c: &mut Canvas, v: usize) {
    let lean: i32 = [-6, 6, 4, -4][v];
    let side = lean.signum();
    for joints in [
        [
            (lean / 3, -62, 6),
            (side * 18, -88, 5),
            (side * 25, -126, 3),
        ],
        [
            (lean / 2, -82, 6),
            (-side * 17, -106, 4),
            (-side * 22, -130, 3),
        ],
    ] {
        bough(c, WHITE_BARK, &joints);
    }
    trunk(c, WHITE_BARK, 13, (lean, -160, 6));
    // The black scars of the bark, across the light side.
    for (x, y, w) in [
        (-12, -20, 8),
        (0, -29, 9),
        (-11, -41, 6),
        (-3, -52, 9),
        (-10, -61, 7),
        (0, -72, 7),
        (-9, -84, 6),
        (-2, -96, 7),
    ] {
        let x = x + lean * y * y / (160 * 160);
        c.rect((x, y), w, 2, WHITE_BARK[0]);
        c.rect((x + 1, y), w - 4, 1, INK);
    }
    let ovals: &[_] = match v {
        0 => &[(4, -186, 20, 16), (-4, -160, 32, 20), (4, -130, 44, 20)],
        1 => &[(0, -186, 18, 16), (8, -160, 30, 20), (-4, -132, 46, 18)],
        2 => &[(-4, -184, 22, 18), (6, -158, 34, 18), (-2, -130, 42, 20)],
        _ => &[(6, -188, 18, 14), (-4, -164, 32, 18), (4, -134, 46, 20)],
    };
    let leaves = if v < 2 { GOLD_LEAF } else { LEAF };
    crown(c, leaves, ovals, v * 3 + 1);
}

fn pine(c: &mut Canvas, v: usize) {
    // From the ground up: where each skirt ends, its half-width and height.
    let skirts: &[(i32, i32, i32)] = match v {
        0 => &[
            (-38, 54, 44),
            (-62, 47, 42),
            (-86, 40, 40),
            (-109, 33, 38),
            (-131, 26, 34),
            (-152, 19, 32),
            (-172, 12, 30),
        ],
        1 => &[
            (-46, 50, 44),
            (-72, 42, 42),
            (-97, 34, 40),
            (-121, 26, 38),
            (-144, 18, 34),
            (-164, 11, 30),
        ],
        2 => &[
            (-36, 58, 46),
            (-60, 51, 44),
            (-84, 45, 42),
            (-107, 37, 40),
            (-130, 29, 38),
            (-153, 21, 34),
            (-175, 13, 32),
        ],
        _ => &[
            (-42, 46, 42),
            (-66, 41, 40),
            (-89, 35, 38),
            (-111, 28, 36),
            (-132, 22, 34),
            (-152, 15, 32),
            (-170, 10, 28),
        ],
    };
    trunk(c, BARK, 14, (0, -96, 9));
    for (index, &(y, r, h)) in skirts.iter().enumerate() {
        let x = [0, 2, -2, 1][(index + v) % 4];
        skirt(c, (x, y), r, h, index + v);
    }
}

/// Branches of a pine: a cone with a jagged edge, darker below.
fn skirt(c: &mut Canvas, (x, y): Point, r: i32, h: i32, salt: usize) {
    let teeth = (r / 5).max(3);
    // The border bulges towards who looks: the middle hangs the lowest.
    let hang = |part: f32| ((1.0 - part * part).max(0.0).sqrt() * r as f32 / 4.0) as i32;
    let cone = |x: i32, rise: i32, half: i32| {
        let mut points = vec![(x, y - h)];
        for i in 0..=teeth * 2 {
            let part = i as f32 / teeth as f32 - 1.0;
            let tip = if i % 2 == 0 {
                1 + roll(i, h, salt, 4)
            } else {
                -3
            };
            points.push((
                x - (part * half as f32).round() as i32,
                y - rise + hang(part) + tip,
            ));
        }
        points
    };
    c.poly(&cone(x, 0, r), PINE[0]);
    c.poly(&cone(x - 1, 5, r - 2), PINE[1]);
    // The sunny side, and tufts that catch the light in front.
    c.poly(
        &[
            (x, y - h),
            (x + 1, y - h * 2 / 3),
            (x - r / 5, y - h / 3),
            (x - r / 4, y - h / 2),
            (x - r / 2, y - h / 5),
            (x - r / 2, y - h / 3),
            (x - r * 5 / 6, y - 4),
            (x - r / 2, y - h / 2),
        ],
        PINE[2],
    );
    let tuft = &[
        "....222.", "..22221.", ".222111.", "2211110.", "1111000.", "1000....",
    ];
    for i in 0..r / 9 {
        let part = (i * 2 + 1) as f32 / (r / 9) as f32 - 1.0;
        let at = (
            x + (part * r as f32 * 0.72) as i32 - 4,
            y - 11 + hang(part) - roll(i, r, salt, 5),
        );
        let is_lit = part < 0.45;
        c.stamp(
            at,
            tuft,
            if is_lit {
                &PINE
            } else {
                &[PINE[0], PINE[0], PINE[1]]
            },
        );
    }
}

fn snag(c: &mut Canvas, v: usize) {
    let lean = [6, -7, 4, -5][v];
    let flip = if v.is_multiple_of(2) { 1 } else { -1 };
    // The last one goes on where the trunk ends.
    let boughs: &[&[Joint]] = if v < 2 {
        &[
            &[(42, -124, 4), (60, -142, 2), (62, -160, 0)],
            &[
                (0, -68, 8),
                (30, -98, 7),
                (44, -128, 5),
                (38, -158, 3),
                (46, -178, 0),
            ],
            &[(-34, -134, 4), (-56, -146, 3), (-64, -166, 0)],
            &[(0, -88, 8), (-26, -116, 6), (-40, -150, 4), (-34, -182, 0)],
            &[(7, -152, 4), (22, -172, 2), (24, -192, 0)],
            &[(0, -112, 9), (4, -150, 6), (-4, -182, 3), (2, -204, 0)],
        ]
    } else {
        &[
            &[(-44, -96, 3), (-62, -104, 2), (-70, -122, 0)],
            &[(0, -54, 8), (-30, -78, 6), (-50, -104, 4), (-48, -132, 0)],
            &[(32, -146, 4), (24, -170, 2), (30, -190, 0)],
            &[(0, -86, 9), (26, -122, 7), (34, -154, 4), (52, -176, 0)],
            &[(-18, -162, 3), (-36, -176, 2), (-40, -194, 0)],
            &[(0, -112, 9), (-10, -144, 6), (-22, -170, 4), (-14, -198, 0)],
        ]
    };
    for joints in boughs {
        let joints: Vec<Joint> = joints
            .iter()
            .map(|&(x, y, r)| (x * flip + lean, y, r))
            .collect();
        bough(c, CINDER, &joints);
    }
    trunk(c, CINDER, 16, (lean, -116, 9));
    hollow(c, CINDER, (lean / 6 - 7, -46));
}
