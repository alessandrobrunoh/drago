//! Combat flourishes. Angles on the ground are measured from +X, before projection.
use crate::{Point, paint::Canvas, palette::*};

/// In the order of `Look` in the game.
const LOOKS: [Ramp; 10] = [
    STEEL, BONE, HOLY, FIRE, FROST, VIOLET, ROCK, RED, LEAF, ARCANE,
];

fn rotate((x, y): Point, angle: f32, along: f32, across: f32) -> Point {
    let (s, c) = angle.to_radians().sin_cos();
    (
        x + (along * c - across * s).round() as i32,
        y + (along * s + across * c).round() as i32,
    )
}

fn ground(angle: f32, tiles: f32, height: i32) -> Point {
    let (dy, dx) = angle.to_radians().sin_cos();
    (
        ((dx - dy) * tiles * 24.).round() as i32,
        ((dx + dy) * tiles * 12.).round() as i32 - height,
    )
}

fn fade(c: &mut Canvas, alpha: u8) {
    for pixel in c.image.pixels_mut() {
        pixel[3] = (u16::from(pixel[3]) * u16::from(alpha) / 255) as u8;
    }
}

fn flash(c: &mut Canvas, (x, y): Point, w: i32, h: i32, color: Color) {
    let k = (h.min(w) / 3).max(1);
    c.poly(
        &[
            (x, y - h),
            (x + k, y - k),
            (x + w, y),
            (x + k, y + k),
            (x, y + h),
            (x - k, y + k),
            (x - w, y),
            (x - k, y - k),
        ],
        color,
    );
}

/// A circular brush stroke with a thin tail and a heavy cutting edge.
/// Width is measured in tiles, inward from the rim.
fn crescent(
    c: &mut Canvas,
    angle: f32,
    span: f32,
    radius: f32,
    width: f32,
    height: i32,
    color: Color,
) {
    // Sample all layers on the same angular grid so their outer edges coincide.
    let start = (angle * 2.).round() as i32;
    let steps = (span * 2.).round() as i32;
    let mut points = Vec::new();
    for i in 0..=steps {
        points.push(ground((start + i) as f32 * 0.5, radius, height));
    }
    for i in (1..steps).rev() {
        let t = i as f32 / steps as f32;
        let pressure = 6.75 * t * t * (1. - t);
        points.push(ground(
            (start + i) as f32 * 0.5,
            radius - pressure * width,
            height,
        ));
    }
    points.dedup();
    c.poly(&points, color);
}

pub fn swing(c: &mut Canvas, row: usize, index: usize) {
    let (turn, f) = (index / 6, index % 6);
    let claw = row == 1;
    let (angle, reach, [shade, mid, light]) = if claw {
        (60., 3., FIRE)
    } else {
        (90., 2.5, STEEL)
    };
    let start = turn as f32 * 22.5 - angle / 2.;
    for finger in 0..if claw { 3 } else { 1 } {
        let r = reach - finger as f32 * 0.39;
        let a = start + finger as f32 * 1.5;
        let length = angle - finger as f32 * 3.;
        let stroke = |c: &mut Canvas, t: f32, end: f32, inset: f32, width: f32, color| {
            crescent(
                c,
                a + t * length,
                (end - t) * length,
                r - inset,
                width,
                9,
                color,
            );
        };
        match f {
            0 => {
                stroke(c, 0., 0.38, 0., 0.12, mid);
                stroke(c, 0.12, 0.39, 0., 0.05, light);
            }
            1 | 2 => {
                let (t, end) = if f == 1 { (0., 0.76) } else { (0.12, 1.) };
                let w = if claw { 0.24 } else { [0., 0.6, 0.75][f] };
                stroke(c, t, end, 0., w, shade);
                stroke(c, t + 0.07, end, 0., w * 0.77, mid);
                stroke(c, t, end - 0.01, 0., w * 0.44, light);
                stroke(c, 0.48, end, 0., w * 0.63, light);
                if !claw {
                    // A thin echo follows well apart, to keep the blade clean.
                    stroke(c, t + 0.04, end - 0.2, w + 0.2, 0.08, mid);
                }
                if finger == 0 {
                    flash(
                        c,
                        ground(a + length * (end - 0.09), r - 0.05, 9),
                        5,
                        7,
                        light,
                    );
                }
            }
            3 => {
                let w = if claw { 0.14 } else { 0.33 };
                stroke(c, 0.38, 1., 0., w, mid);
                stroke(c, 0.56, 1., 0., w * 0.6, light);
                stroke(c, 0.14, 0.33, 0., 0.06, light);
                stroke(c, 0.42, 0.79, w + 0.06, 0.07, mid);
            }
            4 => {
                stroke(c, 0.73, 1., 0., 0.08, light);
                stroke(c, 0.45, 0.62, 0.08, 0.05, mid);
                stroke(c, 0.69, 0.88, 0.22, 0.03, mid);
            }
            _ => {
                stroke(c, 0.88, 1., 0., 0.03, light);
                if finger == 0 {
                    stroke(c, 0.59, 0.68, 0.09, 0.02, mid);
                }
            }
        }
    }
}

pub fn whirl(c: &mut Canvas, _: usize, f: usize) {
    let phase = f as f32 * 60.;
    // The tight foot of the funnel opens into a pair of opposed blades.
    for (a, span, r, w, h) in [
        (phase + 45., 250., 1.15, 0.28, 3),
        (phase - 40., 215., 1.85, 0.47, 11),
        (phase + 165., 145., 2.45, 0.35, 20),
        (phase + 20., 154., 3., 0.65, 33),
        (phase + 210., 125., 3., 0.42, 33),
    ] {
        crescent(c, a, span, r, w, h, STEEL[0]);
        crescent(c, a + 8., span - 8., r, w * 0.83, h, STEEL[1]);
        crescent(c, a + 24., span - 24., r, w * 0.48, h, STEEL[2]);
        crescent(c, a + 31., span * 0.45, r - w - 0.1, 0.08, h, STEEL[2]);
        flash(c, ground(a + span - 10., r - 0.06, h), 5, 7, STEEL[2]);
    }
}

fn chip(c: &mut Canvas, (x, y): Point, r: i32, [dark, mid, light]: Ramp) {
    c.poly(
        &[
            (x - r, y),
            (x, y - r),
            (x + r, y - r / 2),
            (x + r, y + r / 2),
            (x, y + r),
            (x - r, y + r / 2),
        ],
        dark,
    );
    c.poly(
        &[(x - r, y), (x, y - r), (x + r, y - r / 2), (x, y + r / 2)],
        mid,
    );
    c.line((x - r, y), (x, y - r), light);
}

pub fn shockwave(c: &mut Canvas, row: usize, f: usize) {
    let colors @ [dark, mid, light] = [ROCK, RED, FROST, HOLY][row];
    let r = [0.55, 1.52, 2.52, 3.28, 3.83, 4.][f];
    let w = [0.24, 0.46, 0.4, 0.29, 0.2, 0.09][f];
    let step = if f == 0 { 90. } else { 30. };
    for i in 0..(360. / step) as i32 {
        let a = i as f32 * step;
        let span = step * [1.32, 1.32, 1.26, 1.12, 0.9, 0.56][f];
        crescent(c, a, span, r, w, 0, dark);
        crescent(c, a, span, r, w * 0.72, 0, mid);
        crescent(c, a + span * 0.13, span * 0.82, r, w * 0.31, 0, light);
        if (1..=4).contains(&f) {
            crescent(c, a - 9., 23., r - w - 0.25, 0.07, 0, mid);
        }
        let size = [2, 4, 6, 5, 3, 2][f] + i % 2;
        let (x, y) = ground(a + 13., r - 0.09, 0);
        let lift = [0, 2, 5, 8, 7, 4][f];
        match row {
            0 => {
                chip(c, (x, y - lift), size, colors);
                chip(c, ground(a + 5., r - 0.35, lift * 2), size / 2, colors);
            }
            1 | 2 => {
                let dx = x * size / 80;
                let tip = (x + dx, y - size * 3);
                let shoulder = (x + size, y - size);
                let root = (x, y + 1);
                c.poly(&[(x - size, y - size), tip, shoulder, root], dark);
                c.poly(&[(x - size, y - size), tip, root], mid);
                c.line((x - size, y - size), tip, light);
                if row == 1 {
                    c.poly(&[root, shoulder, (x + size * 2, y - size * 2)], mid);
                } else {
                    c.poly(&[(x - size, y - size), tip, (x, y - size)], light);
                }
            }
            _ => flash(c, (x, y - lift), size, size * 2, light),
        }
    }
    if f == 5 {
        fade(c, 150);
    }
}

pub fn spark(c: &mut Canvas, row: usize, f: usize) {
    let colors @ [dark, mid, light] = LOOKS[row];
    match f {
        0 => {
            flash(c, (0, 0), 4, 5, dark);
            flash(c, (0, 0), 4, 4, mid);
            flash(c, (0, 0), 2, 3, light);
        }
        1 => c.stamp(
            (-2, -3),
            &["..1..", ".121.", "12221", ".121.", "..0.."],
            &colors,
        ),
        2 => c.stamp((-1, -1), &[".2.", "221", ".1."], &colors),
        _ => c.rect((-1, -1), 2, 1, light),
    }
}

pub fn arrow(c: &mut Canvas, _: usize, f: usize) {
    let p = |x, y| rotate((0, 0), f as f32 * 22.5, x, y);
    c.poly(
        &[
            p(-10., -2.),
            p(-6., -2.),
            p(-4., 0.),
            p(-6., 2.),
            p(-10., 2.),
            p(-8., 0.),
        ],
        RED[1],
    );
    c.line(p(-10., -2.), p(-6., -2.), RED[2]);
    c.line(p(-8., 1.), p(5., 1.), LEATHER[0]);
    c.line(p(-9., 0.), p(5., 0.), BONE[1]);
    c.line(p(3., -1.), p(3., 1.), GOLD[1]);
    c.poly(&[p(4., -3.), p(10., 0.), p(4., 3.), p(5., 0.)], STEEL[1]);
    c.line(p(4., -3.), p(10., 0.), STEEL[2]);
    c.line(p(4., 3.), p(8., 1.), STEEL[0]);
    c.outline(INK);
}

pub fn link(c: &mut Canvas, _: usize, _: usize) {
    c.stamp(
        (-5, -2),
        &[
            "..00000...",
            ".0222220..",
            "110...0111",
            ".0111110..",
            "..00000...",
        ],
        &STEEL,
    );
}

/// Three tiles across the radius, before scaling to the area of the spell.
pub fn circle(c: &mut Canvas, row: usize, f: usize) {
    let [dark, mid, light] = [FIRE, HOLY, STEEL][row];
    c.oval((0, 0), 101, 50, dark);
    fade(c, if row == 0 { 125 } else { 58 });
    for i in 0..16 {
        let a = i as f32 * 22.5;
        crescent(c, a, 22.5, 3., 0.1, 0, mid);
        crescent(c, a + f as f32 * 5.625, 7., 2.85, 0.06, 0, light);
        let (x, y) = ground(a, 2.61, 0);
        if row == 0 {
            let r = 2 + (i + f as i32) % 4;
            c.oval((x, y), r, r / 2, mid);
            c.poly(&[(x - r, y), (x + 2, y - 2 * r), (x + r, y)], light);
        } else if row == 1 {
            flash(c, (x, y), 3, 5, light);
        } else {
            c.poly(&[(x - 3, y - 2), (x + 3, y - 2), (x, y + 4)], light);
        }
    }
}

pub fn orb(c: &mut Canvas, row: usize, f: usize) {
    let [dark, mid, light] = [HOLY, VIOLET, FIRE, ARCANE][row];
    c.oval((0, 0), 7, 7, mid);
    fade(c, 65);
    let r = [4, 5, 4, 4][f];
    c.oval((0, 0), r + 1, r + 1, dark);
    c.oval((0, -1), r, r, mid);
    for angle in [0., 180.] {
        let p = |t, r| rotate((0, 0), angle + f as f32 * 45. + t, r, 0.);
        c.poly(
            &[p(-54., 4.), p(-24., 6.), p(0., 7.), p(25., 6.), p(0., 5.)],
            light,
        );
    }
    if row != 1 {
        flash(c, (0, 0), r, r + 1, light);
    } else {
        c.oval((0, 0), 3, 3, INK);
        c.stamp((-2, -2), &[".11.", "11.."], &[mid, light]);
    }
}

pub fn meteor(c: &mut Canvas, _: usize, f: usize) {
    let [red, orange, yellow] = FIRE;
    for (i, x) in [-12, 11, 0].into_iter().enumerate() {
        let phase = (f + i) % 4;
        let flick = [2, 5, -2, -4][phase];
        let h = [42, 51, 46, 38][phase] + if i == 2 { 10 } else { 0 };
        let w = if i == 2 { 11 } else { 7 };
        let m = h * 2 / 3;
        c.poly(
            &[
                (x - w, -14),
                (x - w - 1, -m + 7),
                (x - 4, -m + 11),
                (x + flick, -h),
                (x + 4, -m),
                (x + w, -m - 5),
                (x + w, -20),
                (x + 4, -8),
            ],
            red,
        );
        c.poly(
            &[
                (x - w + 2, -12),
                (x - w + 1, -m + 12),
                (x - 2, -m + 16),
                (x + flick, -h + 9),
                (x + 3, -m + 7),
                (x + w - 1, -m + 4),
                (x + w - 1, -16),
                (x, -7),
            ],
            orange,
        );
        c.poly(
            &[
                (x - w + 3, -13),
                (x - 2, -m + 9),
                (x + 2, -24),
                (x + w - 3, -m + 7),
                (x + 4, -10),
            ],
            yellow,
        );
        c.poly(&[(x - 5, -h - 1), (x - 7, -h + 6), (x - 4, -h + 4)], orange);
    }
    c.oval((0, -16), 17, 15, orange);
    c.oval((0, -15), 15, 14, yellow);
    // Chunks of basalt separated by the molten seams of the core.
    c.oval((0, -16), 13, 12, red);
    c.poly(
        &[
            (-13, -16),
            (-10, -24),
            (-4, -27),
            (3, -26),
            (6, -21),
            (0, -16),
            (-5, -16),
            (-9, -12),
        ],
        CINDER[0],
    );
    c.poly(
        &[
            (-12, -17),
            (-10, -23),
            (-5, -26),
            (2, -25),
            (-3, -21),
            (-8, -21),
        ],
        CINDER[1],
    );
    c.line((-10, -23), (-5, -26), CINDER[2]);
    c.poly(
        &[(8, -23), (12, -19), (12, -13), (7, -7), (4, -12), (3, -17)],
        CINDER[0],
    );
    c.poly(
        &[(-10, -10), (-5, -14), (1, -14), (4, -6), (-5, -6)],
        CINDER[0],
    );
    c.poly(
        &[
            (-11, -9),
            (-5, -16),
            (0, -16),
            (6, -21),
            (2, -14),
            (-5, -14),
        ],
        orange,
    );
    c.line((-4, -15), (0, -15), yellow);
}

/// Roots, muted speaker and taunt.
pub fn control_sign(c: &mut Canvas, row: usize, _: usize) {
    let rows = [
        [
            "..2...2..",
            "...2.2...",
            "....2....",
            "..22222..",
            ".2..2..2.",
            "2..2.2..2",
            "2.2...2.2",
        ],
        [
            "....2....",
            "...22....",
            "22222.2.2",
            "22222..2.",
            "22222.2.2",
            "...22....",
            "....2....",
        ],
        [
            "...222...",
            "...222...",
            "...222...",
            "...222...",
            "....2....",
            ".........",
            "....2....",
        ],
    ];
    c.rect((-5, -4), 11, 9, INK);
    c.stamp((-4, -3), &rows[row], &[LEAF, VIOLET, RED][row]);
}

/// Balloon over the animal of the player, the same for all of them: a horseshoe
/// and a mouse with its left button lit. Ready, under the mouse, and when nobody
/// can get on.
pub fn mount_sign(c: &mut Canvas, _: usize, state: usize) {
    const SHOE: [&str; 13] = [
        "....66666....",
        "..665555566..",
        ".66550505566.",
        ".6550...0554.",
        "6555.....5554",
        "6505.....5054",
        "6555.....5554",
        "6505.....5054",
        "6555.....5554",
        ".6555...5554.",
        ".6505...5054.",
        ".6555...5554.",
        ".4444...4444.",
    ];
    const MOUSE: [&str; 11] = [
        "..000..", ".77033.", "7780333", "7770333", "7770333", "0000000", "3333332", "3333332",
        "3333322", ".33322.", "..222..",
    ];
    let [field, edge] = [
        [NIGHT[1], STEEL[1]],
        [NIGHT[2], GOLD[1]],
        [NIGHT[1], ROCK[0]],
    ][state];
    // Ink, edge and field, each with its tail pointing at the animal.
    for (grow, color) in [(2, INK), (1, edge), (0, field)] {
        let (left, top, w, h) = (-13 - grow, -21 - grow, 27 + 2 * grow, 17 + 2 * grow);
        c.rect((left + 1, top), w - 2, h, color);
        c.rect((left, top + 1), w, h - 2, color);
        for step in 0..3 + grow {
            let half = 2 + grow - step;
            if half >= 0 {
                c.rect((-half, -4 + grow + step), 2 * half + 1, 1, color);
            }
        }
    }
    let [body, metal, button] = if state == 2 {
        [ROCK, ROCK, ROCK]
    } else {
        [BONE, STEEL, GOLD]
    };
    let colors = [
        INK, INK, body[0], body[1], metal[0], metal[1], metal[2], button[1], button[2],
    ];
    c.stamp((-11, -19), &SHOE, &colors);
    c.stamp((5, -18), &MOUSE, &colors);
}

pub fn stars(c: &mut Canvas, _: usize, f: usize) {
    for i in 0..3 {
        let angle = (i * 120 + f * 30) as f32;
        let (x, y) = rotate((0, 0), angle, 8., 0.);
        let y = y / 3;
        flash(c, (x, y), 3, 3, GOLD[1]);
        flash(c, (x, y), 2, 2, HOLY[2]);
    }
}

pub fn click(c: &mut Canvas, _: usize, f: usize) {
    let r = [11, 9, 7, 5, 3][f];
    for side in [-1, 1] {
        let x = r * side;
        let u = (r - 3) * side;
        c.poly(&[(x, -2), (u, 0), (x, 2)], HOLY[2]);
        c.line((-4, side * (r / 2 - 1)), (0, side * (r / 2)), HOLY[1]);
        c.line((0, side * (r / 2)), (4, side * (r / 2 - 1)), HOLY[1]);
    }
    if f >= 2 {
        flash(c, (0, 0), 3, 3, HOLY[2]);
    }
    fade(c, [220, 255, 255, 170, 75][f]);
}

pub fn impact(c: &mut Canvas, row: usize, f: usize) {
    let colors @ [dark, mid, light] = LOOKS[row];
    let angles: &[f32] = match row {
        0 => &[10., 48., 124., 192., 302.],
        1 => &[-20., 20., 142., 200., 232., 275.],
        2 => &[0., 45., 90., 135., 180., 225., 270., 315.],
        3 => &[15., 62., 130., 190., 210., 246., 276., 320.],
        4 => &[-30., 30., 90., 150., 210., 270.],
        5 => &[12., 84., 156., 228., 300.],
        6 => &[4., 65., 146., 183., 216., 265., 313.],
        // Arcane: six points, like the glyph of its rune.
        7 | 8 => &[18., 54., 123., 201., 252., 293., 318.],
        _ => &[0., 60., 120., 180., 240., 300.],
    };
    if f < 3 {
        let r = [4, 8, 6][f];
        c.oval((0, 0), r, r, dark);
        c.oval((-1, -1), r - 1, r - 1, mid);
    }
    for (i, &a) in angles.iter().enumerate() {
        let tip = [7., 13., 14., 14., 14.][f] - if i % 2 == 0 { 0. } else { 3. };
        let base = [0., 0., 3., 7., 10.][f];
        let shoulder = tip * [0.47, 0.5, 0.66, 0.82, 0.91][f];
        let width = [1., 3., 2., 1., 1.][f];
        let bend = if row == 5 { width * 2. } else { 0. };
        let p = |d, w| rotate((0, 0), a, d, w);
        if row == 6 || (row == 1 && f > 1) {
            chip(c, p(shoulder, 0.), [2, 4, 3, 2, 1][f], colors);
        } else if f == 4 {
            c.line(p(tip - 2., 0.), p(tip, 0.), light);
        } else {
            c.poly(
                &[
                    p(base, 0.),
                    p(shoulder, bend - width),
                    p(tip, 0.),
                    p(shoulder, bend + width),
                ],
                mid,
            );
            c.poly(
                &[
                    p(base, 0.),
                    p(shoulder, bend - width),
                    p(tip, 0.),
                    p(shoulder, bend),
                ],
                light,
            );
        }
    }
    if f < 3 {
        let r = [4, 7, 3][f];
        flash(c, (0, 0), r, r + 1, light);
        if row == 5 {
            c.oval((0, 0), r / 2, r / 2, INK);
        }
    }
}

/// Offset scallops give each puff a sunlit lip and a curled underside.
fn puff(c: &mut Canvas, (x, y): Point, r: i32, [dark, mid, light]: Ramp) {
    c.oval((x, y), r, r * 4 / 5, dark);
    c.oval((x - r / 4, y - r / 4), r * 3 / 4, r * 2 / 3, mid);
    c.oval((x + r / 3, y - r / 2), r / 2, r / 2, mid);
    c.oval((x - r / 3, y - r / 2), r / 2, r / 3, light);
    if r > 5 {
        c.oval((x + r / 5, y - r * 4 / 5), r / 4, r / 5, light);
        c.oval((x + r / 2, y + r / 4), r / 3, r / 3, dark);
        c.oval((x - r * 3 / 4, y + r / 4), r / 2, r / 2, mid);
        c.oval((x - r * 4 / 5, y + r / 6), r / 3, r / 4, light);
        c.oval((x, y + r / 2), r / 2, r / 2, mid);
        c.oval((x + r / 6, y + r * 2 / 3), r / 3, r / 3, dark);
    }
}

pub fn explosion(c: &mut Canvas, _: usize, f: usize) {
    let [red, orange, yellow] = FIRE;
    if f == 0 {
        flash(c, (0, -15), 37, 16, orange);
        flash(c, (0, -15), 27, 32, yellow);
        flash(c, (0, -15), 23, 14, HOLY[2]);
        return;
    }
    if f < 6 {
        let radius = [0., 0.9, 1.52, 1.91, 2., 2.][f];
        for i in 0..8 {
            let a = i as f32 * 45.;
            let length = [0., 62., 60., 50., 35., 18.][f];
            crescent(c, a, length, radius, 0.23, 0, orange);
            crescent(c, a, length, radius, 0.1, 0, yellow);
        }
    }
    let size = [0, 18, 28, 32, 28, 21, 15, 7][f];
    let top = [0, 24, 37, 48, 55, 62, 68, 73][f];
    if f < 5 {
        for (x, y) in [
            (-63, -34),
            (-42, -64),
            (-12, -92),
            (34, -85),
            (61, -51),
            (53, 6),
            (-49, 8),
        ] {
            let tip = (x * size / 32, y * size / 32);
            c.poly(&[(-7, -12), tip, (9, -27)], orange);
            c.poly(&[(0, -18), tip, (6, -26)], yellow);
        }
    }
    // The smoke lifts clear of the ground, leaving a hollow behind the last embers.
    let drift = (f as i32 - 3).max(0);
    for (x, y, r) in [
        (-22, 2, 20),
        (16, -3, 24),
        (-6, -19, 18),
        (-33, 23, 15),
        (35, 22, 17),
        (0, 21, 25),
    ] {
        let center = (x * f.min(3) as i32 / 3, y - top + drift * y / 5);
        let colors = match f {
            1 => [orange, yellow, HOLY[2]],
            2 | 3 => FIRE,
            4 if y > 10 => FIRE,
            4 | 5 => [CINDER[0], CINDER[1], red],
            _ => CINDER,
        };
        puff(c, center, (r * size / 32).max(3), colors);
    }
    if f < 5 {
        let r = [0, 16, 19, 11, 6][f];
        flash(c, (0, -top + 13), r * 2, r * 2, yellow);
        flash(c, (0, -top + 13), r + 4, r + 9, HOLY[2]);
    }
    if f > 4 {
        fade(c, [230, 168, 77][f - 5]);
    }
    for (x, y) in [
        (-51, -28),
        (-35, -60),
        (21, -74),
        (49, -47),
        (39, -6),
        (-24, 4),
    ] {
        let x = x * (f as i32 + 3) / 8;
        let y = y - 4 * (f as i32 - 3);
        flash(
            c,
            (x, y),
            2,
            if f < 6 { 4 } else { 2 },
            if f < 5 { yellow } else { orange },
        );
    }
}

pub fn flame(c: &mut Canvas, _: usize, f: usize) {
    if f >= 5 {
        let k = f as i32 - 5;
        puff(c, (-2 + k, 2 - k * 4), 5 - k, CINDER);
        puff(c, (4 - k, 5 - k * 4), 3 - k, CINDER);
        fade(c, [200, 140, 68][f - 5]);
        if f == 5 {
            flash(c, (-2, 6), 3, 4, FIRE[1]);
        }
        return;
    }
    let [red, orange, yellow] = FIRE;
    let (x, y) = [(-1, 1), (3, -6), (-2, -11), (2, -9), (-3, -7)][f];
    let r = [4, 6, 8, 7, 6][f];
    c.oval((0, 5), r, r * 2 / 3, red);
    c.poly(
        &[
            (-r, 5),
            (-r - 1, y / 2),
            (-4, 1),
            (-2, y + 5),
            (x, y),
            (4, 0),
            (r, y / 2 - 1),
            (r, 5),
        ],
        red,
    );
    c.oval((0, 5), r - 1, r / 2, orange);
    c.poly(
        &[
            (-r + 1, 5),
            (-r + 1, y / 2 + 4),
            (-2, 3),
            (x, y + 3),
            (3, 3),
            (r - 1, 0),
            (r - 1, 5),
        ],
        orange,
    );
    c.oval((0, 6), r / 2, r / 3, yellow);
    c.poly(
        &[(-r / 2, 6), (x / 2, y / 2 + 2), (1, 5), (3, 2), (r / 2, 6)],
        yellow,
    );
    if f > 0 {
        c.rect((-x * 2 - 1, y), 2, 3, orange);
    }
}

pub fn dust(c: &mut Canvas, _: usize, f: usize) {
    let x = 2 - f as i32;
    let y = -1 - f as i32;
    let r = [2, 3, 4, 3, 2][f];
    puff(c, (x, y), r, BONE);
    if f > 0 {
        puff(c, (x - 4, y + 1), r - 1, BONE);
    }
    if f > 1 {
        puff(c, (x + 5, y + 2), 2, BONE);
    }
    fade(c, [215, 195, 152, 105, 58][f]);
}

pub fn pillar(c: &mut Canvas, _: usize, f: usize) {
    let [orange, gold, white] = HOLY;
    let y = [-73, -32, 0, 0, 0, 0][f];
    let r = [3, 6, 12, 10, 6, 2][f];
    let top = [-103, -103, -103, -91, -57, -22][f];
    c.rect((-r, top), 2 * r + 1, y - top, gold);
    c.oval((0, y), r, r / 2, orange);
    fade(c, [105, 128, 172, 137, 88, 46][f]);
    for (x, w) in [(-r, 1), (-r / 2, 2), (r - 1, 2), (0, r / 2)] {
        c.rect((x - w / 2, top), w, y - top, white);
    }
    if f >= 2 {
        for i in 0..4 {
            crescent(c, 90. * i as f32, 96., 0.44, 0.11, 0, gold);
        }
        flash(c, (-9, -16 - (f as i32 - 2) * 7), 3, 6, white);
        flash(c, (10, -38 - (f as i32 - 2) * 9), 4, 7, white);
    }
    let height = if f == 2 { 23 } else { 10 };
    flash(c, (0, y + 4 - height), r + 3, height, white);
    if f >= 3 {
        fade(c, [205, 135, 58][f - 3]);
    }
}

/// A block of ice around whoever stands at the anchor, see-through so that the
/// character is still there to be seen. A glint goes down its face.
pub fn ice_block(c: &mut Canvas, _: usize, f: usize) {
    let [dark, mid, light] = FROST;
    let (top, side, base) = (-40, 14, 0);
    let (back, front) = (top - 7, top + 7);
    c.poly(&[(0, back), (side, top), (0, front), (-side, top)], light);
    c.poly(
        &[(-side, top), (0, front), (0, base + 7), (-side, base)],
        mid,
    );
    c.poly(
        &[(0, front), (side, top), (side, base), (0, base + 7)],
        dark,
    );
    fade(c, 115);
    for (from, to) in [
        ((0, back), (side, top)),
        ((0, back), (-side, top)),
        ((-side, top), (0, front)),
        ((0, front), (side, top)),
        ((-side, top), (-side, base)),
        ((side, top), (side, base)),
        ((0, front), (0, base + 7)),
        ((-side, base), (0, base + 7)),
        ((0, base + 7), (side, base)),
    ] {
        c.line(from, to, light);
    }
    let y = -30 + 8 * f as i32;
    c.line((-11, y), (-7, y - 5), light);
    c.line((-10, y + 3), (-8, y + 1), light);
    flash(c, (8, -26 + 6 * ((f as i32 + 2) % 4)), 2, 3, light);
}

pub fn aura(c: &mut Canvas, row: usize, f: usize) {
    let colors @ [dark, mid, light] = [HOLY, ROCK, RED, FROST, VIOLET][row];
    c.oval((0, 0), 18, 9, mid);
    fade(c, [50, 68, 82, 92, 82, 68][f]);
    for i in 0..3 {
        let angle = (i * 120 + f * 20) as f32;
        crescent(c, angle, 111., 0.54, 0.10, 0, dark);
        crescent(c, angle + 10., 94., 0.54, 0.07, 0, mid);
        crescent(c, angle + 43., 47., 0.54, 0.03, 0, light);
        let (x, y) = ground(angle + 90., 0.44, 0);
        match row {
            1 => chip(c, (x, y), 3, colors),
            2 => c.poly(
                &[
                    (x - 3, y + 1),
                    (x + 2, y - 4),
                    (x + 1, y),
                    (x + 3, y),
                    (x - 2, y + 3),
                ],
                light,
            ),
            4 => {
                c.oval((x, y), 3, 3, mid);
                c.oval((x, y), 2, 2, dark);
            }
            _ => flash(c, (x, y), 3, 4, light),
        }
    }
}
