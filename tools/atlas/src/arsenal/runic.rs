//! Weapons that take a rune. What shows the rune is violet here: without one it
//! stays so, and the game gives the whole weapon the color of the rune it has.
use super::{Draw, Grip, Weapon};
use crate::{
    characters::Pose,
    paint::Canvas,
    palette::*,
    spells::{arc, arrow, ball, star, upright},
};
use std::f32::consts::TAU;

pub const WEAPONS: &[Weapon] = &[
    Weapon {
        icon: (
            "RunicSabre",
            (
                [STEEL, GOLD, VIOLET],
                [
                    "..............33",
                    ".............332",
                    "............3322",
                    "...........33221",
                    "..........332221",
                    ".........332221.",
                    ".........33221..",
                    "........332211..",
                    ".66....332211...",
                    ".655..332211....",
                    "...5598221......",
                    "...4987211......",
                    "..64.77566......",
                    "..64775..56.....",
                    "..5577....5.....",
                    "...54444444.....",
                ],
            ),
        ),
        angle: blade,
        draw: sabre,
    },
    Weapon {
        icon: (
            "RunicLongbow",
            (
                [WHITE_BARK, GOLD, VIOLET],
                [
                    "66...........999",
                    "6533333.....8899",
                    ".9222223332..789",
                    "..9.....2233378.",
                    "...9.....65532..",
                    "....9....58522..",
                    ".....9..3554332.",
                    "......93.....32.",
                    "......39.....32.",
                    ".....3..9....322",
                    "....3....9....32",
                    ".8.3......9...32",
                    ".983.......9..32",
                    "8877........9.32",
                    ".877.........965",
                    "...8..........66",
                ],
            ),
        ),
        angle: bow_angle,
        draw: longbow,
    },
    Weapon {
        icon: (
            "RunicRod",
            (
                [DARK_BARK, GOLD, VIOLET],
                [
                    "..........99....",
                    ".....66..9988...",
                    "....65..999888..",
                    "....65.99988887.",
                    "....55.98888877.",
                    ".....55.8888776.",
                    ".....655.877.665",
                    "......6555.6655.",
                    "......356555554.",
                    ".....3325554....",
                    "....3321........",
                    "...3321.........",
                    "..5521..........",
                    ".6554...........",
                    "6654............",
                    ".54.............",
                ],
            ),
        ),
        angle: carried,
        draw: rod,
    },
];

pub const SPELLS: &[(&str, Draw)] = &[
    // Sword.
    ("RunicStrike", strike),
    ("RunicSpin", spin),
    ("RunicOverhead", overhead),
    ("RunicDance", dance),
    ("RunicHush", hush),
    // Bow.
    ("RunicFan", fan),
    ("RunicArrow", piercing_arrow),
    ("RunicSkyArrow", sky_arrow),
    ("RunicExplosiveArrows", explosive_arrows),
    ("RunicDemonArrow", demon_arrow),
    // Staff.
    ("RunicOrb", orb),
    ("RunicCircle", circle),
    ("RunicBarrier", barrier),
    ("RunicFireArt", fire_art),
    ("RunicArtCircle", circle),
    ("RunicMeteor", meteor),
];

fn blade(p: &Pose) -> i32 {
    p.blade
}

fn carried(p: &Pose) -> i32 {
    if p.f < 14 || (33..40).contains(&p.f) {
        [-105, -112, -74, -74, -81][p.d] + p.wind
    } else {
        p.blade
    }
}

fn bow_angle(p: &Pose) -> i32 {
    if (27..33).contains(&p.f) {
        [80, 28, 0, -28, -52][p.d]
    } else {
        // Leaning, so that neither the limbs nor the string cross the face.
        [-225, -225, -62, 20, 20][p.d]
    }
}

/// Where the rune is set.
fn gem(g: &mut Grip, u: i32, metal: Ramp) {
    g.dot((u, 0), 2, metal[1]);
    g.dot((u, 0), 1, VIOLET[1]);
    g.dot((u, -1), 0, VIOLET[2]);
}

fn hilt(g: &mut Grip, start: i32, metal: Ramp) {
    g.panel(&[(start, -1), (4, -1), (4, 1), (start, 1)], VIOLET[0]);
    g.line((start, -1), (4, -1), VIOLET[1]);
    g.dot((start, 0), 1, metal[1]);
}

fn sabre(g: &mut Grip, _: &Pose, metal: Ramp) {
    hilt(g, -5, metal);
    g.panel(
        &[
            (4, -2),
            (13, -4),
            (21, -3),
            (27, 1),
            (20, 2),
            (12, 1),
            (4, 2),
        ],
        STEEL[0],
    );
    g.panel(
        &[(4, -2), (13, -4), (21, -3), (27, 1), (19, 0), (5, 0)],
        STEEL[1],
    );
    g.line((5, -2), (13, -4), STEEL[2]);
    g.line((13, -4), (21, -3), STEEL[2]);
    g.line((21, -3), (26, 0), STEEL[2]);
    // The guard comes back to the pommel and covers the fingers.
    g.line((5, -4), (5, 4), metal[1]);
    g.line((5, 4), (0, 5), metal[1]);
    g.line((0, 5), (-5, 1), metal[0]);
    g.line((5, -4), (5, -1), metal[2]);
    gem(g, 5, metal);
}

fn string(g: &mut Grip, p: &Pose, tip: (i32, i32)) {
    let drawing = (27..31).contains(&p.f);
    let nock = if drawing {
        p.hands[1]
    } else {
        g.point((tip.0, 0))
    };
    for s in [-1, 1] {
        let end = g.point((tip.0, tip.1 * s));
        g.c.line(end, nock, VIOLET[2]);
    }
    if drawing {
        let reach = 13 - (p.f as i32 - 27) * 2;
        let head = g.point((reach, 0));
        g.c.line(nock, head, BONE[2]);
        g.panel(&[(reach, 0), (reach - 4, -2), (reach - 4, 2)], VIOLET[2]);
    }
}

fn longbow(g: &mut Grip, p: &Pose, metal: Ramp) {
    for s in [-1, 1] {
        for (shift, color) in [(-1, WHITE_BARK[0]), (0, WHITE_BARK[1]), (1, WHITE_BARK[2])] {
            g.line((shift, 0), (shift - 1, 9 * s), color);
            g.line((shift - 1, 9 * s), (shift - 6, 18 * s), color);
        }
        g.dot((-6, 18 * s), 1, metal[1]);
        g.line((-2, 7 * s), (1, 7 * s), metal[1]);
    }
    string(g, p, (-7, 18));
    g.panel(&[(-1, -3), (2, -3), (2, 3), (-1, 3)], VIOLET[0]);
    gem(g, 1, metal);
}

fn shaft(g: &mut Grip, start: i32, end: i32, wood: Ramp, metal: Ramp) {
    for (v, color) in [(-1, wood[2]), (0, wood[1]), (1, wood[0])] {
        g.line((start, v), (end, v), color);
    }
    g.dot((start, 0), 2, metal[0]);
    g.dot((start, -1), 1, metal[2]);
}

fn rod(g: &mut Grip, _: &Pose, metal: Ramp) {
    shaft(g, -7, 11, DARK_BARK, metal);
    for side in [-1, 1] {
        g.panel(
            &[
                (11, 0),
                (13, side * 5),
                (19, side * 7),
                (17, side * 4),
                (15, 0),
            ],
            metal[1],
        );
        g.line((13, side * 5), (19, side * 7), metal[2]);
    }
    g.panel(&[(14, 0), (20, -5), (27, 0), (20, 5)], VIOLET[0]);
    g.panel(&[(15, 0), (20, -4), (26, 0), (20, 1)], VIOLET[1]);
    g.line((17, -2), (20, -4), VIOLET[2]);
    g.line((20, -4), (25, 0), VIOLET[2]);
    g.dot((3, 0), 1, metal[2]);
}

/// An arrowhead that points along `way`, in eighths of a turn from the right.
fn pointer(c: &mut Canvas, (x, y): (i32, i32), way: i32, size: f32, color: Color) {
    let at = |turn: f32, reach: f32| {
        let (sin, cos) = (way as f32 / 8.0 * TAU + turn).sin_cos();
        (
            x + (cos * reach).round() as i32,
            y + (sin * reach).round() as i32,
        )
    };
    c.poly(&[at(0.0, size), at(2.3, size), at(-2.3, size)], color);
}

/// Head and shoulders of somebody.
fn person(c: &mut Canvas, (x, y): (i32, i32), body: Ramp) {
    c.oval((x, y), 2, 2, body[1]);
    c.rect((x - 1, y - 2), 2, 2, body[2]);
    c.poly(
        &[
            (x - 3, y + 9),
            (x - 3, y + 5),
            (x - 1, y + 3),
            (x + 1, y + 3),
            (x + 3, y + 5),
            (x + 3, y + 9),
        ],
        body[1],
    );
    c.line((x - 3, y + 8), (x - 3, y + 5), body[2]);
    c.line((x + 3, y + 5), (x + 3, y + 9), body[0]);
}

fn strike(c: &mut Canvas) {
    // One cut, right across somebody.
    person(c, (8, 5), RED);
    for (shift, color) in [(1, FROST[0]), (0, STEEL[1]), (-1, STEEL[2])] {
        c.line((1, 14 + shift), (15, 3 + shift), color);
    }
    pointer(c, (14, 3), 7, 3.4, STEEL[2]);
    star(c, (8, 9), 3, VIOLET);
}

fn spin(c: &mut Canvas) {
    // The blade goes all the way around, and comes back to where it was.
    for (r, color) in [(7.4, FROST[0]), (6.6, STEEL[1]), (5.8, STEEL[2])] {
        arc(c, (8, 8), r, -0.1, 0.78, color);
    }
    arc(c, (8, 8), 4.8, 0.1, 0.7, STEEL[0]);
    pointer(c, (10, 2), 0, 3.6, STEEL[2]);
    c.oval((8, 8), 2, 2, VIOLET[0]);
    c.oval((8, 8), 1, 1, VIOLET[2]);
}

fn overhead(c: &mut Canvas) {
    for (r, color) in [(8.0, GOLD[0]), (7.0, GOLD[1])] {
        arc(c, (8, 9), r, 0.52, 0.72, color);
        arc(c, (8, 9), r, 0.78, 0.98, color);
    }
    // The ground breaks under the blow.
    c.poly(
        &[
            (1, 16),
            (4, 13),
            (6, 15),
            (8, 11),
            (11, 15),
            (13, 13),
            (16, 16),
        ],
        FIRE[1],
    );
    c.poly(&[(4, 16), (6, 15), (8, 13), (11, 15), (13, 16)], FIRE[2]);
    upright(c, 8, 4, 1);
}

fn dance(c: &mut Canvas) {
    // Three turns, one after the other.
    for turn in 0..3 {
        let start = turn as f32 / 3.0 - 0.2;
        arc(c, (8, 8), 7.0, start, start + 0.22, STEEL[0]);
        arc(c, (8, 8), 6.0, start, start + 0.24, STEEL[2]);
        arc(c, (8, 8), 5.2, start + 0.05, start + 0.24, STEEL[1]);
        let (sin, cos) = ((start + 0.27) * TAU).sin_cos();
        let tip = (
            (8.0 + cos * 5.8).round() as i32,
            (8.0 + sin * 5.8).round() as i32,
        );
        c.oval(tip, 1, 1, RED[1]);
        c.dot(tip, RED[2]);
    }
    star(c, (8, 8), 3, VIOLET);
}

fn hush(c: &mut Canvas) {
    // A wide cut, and a mouth that it has closed.
    c.oval((4, 13), 12, 12, FROST[0]);
    c.oval((4, 13), 11, 11, STEEL[1]);
    c.oval((3, 13), 10, 10, STEEL[2]);
    c.oval((1, 15), 10, 10, INK);
    c.oval((5, 12), 4, 3, PETAL[0]);
    c.oval((5, 12), 3, 2, PETAL[1]);
    c.line((2, 12), (8, 12), INK);
    for x in [3, 5, 7] {
        c.line((x, 10), (x, 14), BONE[2]);
    }
}

fn piercing_arrow(c: &mut Canvas) {
    // Through one, and on to the next.
    for (x, y) in [(5, 12), (10, 7)] {
        c.oval((x, y), 4, 4, TEAL[0]);
        c.oval((x, y), 3, 3, TEAL[1]);
        c.oval((x, y), 2, 2, INK);
    }
    arrow(c, (1, 16), (15, 2), VIOLET, TEAL);
}

fn fan(c: &mut Canvas) {
    // The ground that it covers, and the three arrows over it.
    c.poly(&[(8, 16), (1, 5), (8, 2), (15, 5)], TEAL[0]);
    for (x, y) in [(2, 4), (8, 1), (14, 4)] {
        c.line((8, 16), (x, y), BARK[2]);
        let way = ((x - 8) as f32, (y - 16) as f32);
        let length = way.0.hypot(way.1);
        let (u, v) = (way.0 / length, way.1 / length);
        let at = |along: f32, side: f32| {
            (
                (x as f32 - u * along - v * side).round() as i32,
                (y as f32 - v * along + u * side).round() as i32,
            )
        };
        c.poly(&[(x, y), at(5.0, 2.2), at(5.0, -2.2)], VIOLET[2]);
        c.line((x, y), at(5.0, 2.2), VIOLET[1]);
    }
    c.oval((8, 15), 2, 1, TEAL[1]);
    c.line((7, 14), (9, 14), TEAL[2]);
}

fn sky_arrow(c: &mut Canvas) {
    // One large arrow straight down, and the ground that it stuns.
    c.oval((8, 14), 8, 2, GOLD[0]);
    c.oval((8, 14), 6, 1, GOLD[2]);
    c.line((7, 1), (7, 9), BARK[1]);
    c.line((8, 1), (8, 9), BARK[2]);
    for y in [1, 3] {
        c.line((8, y + 1), (5, y), TEAL[2]);
        c.line((8, y + 1), (11, y), TEAL[1]);
    }
    c.poly(&[(4, 7), (12, 7), (8, 14)], VIOLET[1]);
    c.poly(&[(4, 7), (8, 7), (8, 14)], VIOLET[2]);
    for x in [2, 14] {
        star(c, (x, 9), 2, HOLY);
    }
}

fn explosive_arrows(c: &mut Canvas) {
    // A quiver with its points on fire.
    for (x, y) in [(5, 4), (9, 3), (13, 5)] {
        c.oval((x, y), 3, 3, FIRE[0]);
        c.oval((x, y), 2, 2, FIRE[1]);
        c.line((x, y), (x - 1, 10), BARK[2]);
        c.rect((x - 1, y - 1), 2, 2, FIRE[2]);
    }
    c.poly(&[(3, 8), (14, 9), (12, 16), (4, 16)], LEATHER[0]);
    c.poly(&[(3, 8), (10, 9), (9, 16), (4, 16)], LEATHER[1]);
    c.line((3, 8), (14, 9), GOLD[1]);
    c.line((3, 9), (14, 10), GOLD[0]);
    c.line((5, 11), (5, 15), LEATHER[2]);
    c.rect((7, 12), 2, 2, VIOLET[2]);
}

fn demon_arrow(c: &mut Canvas) {
    // The point is a head with horns.
    c.stamp(
        (1, 1),
        &[
            "......55........",
            ".......554......",
            "....55..5332....",
            ".....55333332...",
            "......33333333..",
            ".....33306333333",
            "....333322333333",
            "...8332222255.5.",
            "..8783222.......",
            ".878.222444444..",
            "878..2224.4.....",
            "87....21........",
            "7.8...1.........",
            "..78............",
            ".87.............",
            "87..............",
        ],
        &[
            INK, SCALE[0], SCALE[1], SCALE[2], BONE[1], BONE[2], HOLY[2], FIRE[0], FIRE[1], FIRE[2],
        ],
    );
}

fn orb(c: &mut Canvas) {
    for (x, y, r) in [(3, 14, 1), (5, 12, 2)] {
        c.oval((x, y), r, r, VIOLET[0]);
    }
    c.line((1, 16), (6, 11), VIOLET[1]);
    ball(c, (10, 7), 6, VIOLET);
    arc(c, (10, 7), 4.0, 0.05, 0.4, PETAL[1]);
    c.rect((7, 4), 3, 2, CLOUD[2]);
    c.dot((7, 6), CLOUD[2]);
}

fn circle(c: &mut Canvas) {
    c.oval((8, 11), 8, 5, VIOLET[0]);
    c.oval((8, 11), 7, 4, VIOLET[2]);
    c.oval((8, 11), 6, 3, NIGHT[1]);
    c.poly(&[(8, 8), (12, 12), (4, 12)], VIOLET[1]);
    c.poly(&[(8, 10), (10, 11), (6, 11)], NIGHT[1]);
    for (x, top) in [(2, 5), (8, 1), (14, 5)] {
        c.line((x, top), (x, top + 5), CRYSTAL[2]);
        c.line((x + 1, top + 2), (x + 1, top + 5), CRYSTAL[1]);
    }
}

fn barrier(c: &mut Canvas) {
    // Slabs side by side, seen from a corner.
    for i in 0..4 {
        let (x, y) = (1 + 4 * i, 5 - i);
        c.poly(
            &[
                (x, y),
                (x + 1, y - 2),
                (x + 3, y),
                (x + 3, y + 10),
                (x, y + 11),
            ],
            CRYSTAL[1],
        );
        c.line((x, y), (x, y + 10), CRYSTAL[2]);
        c.line((x + 3, y), (x + 3, y + 10), CRYSTAL[0]);
        c.rect((x + 1, y + 4), 1, 3, VIOLET[2]);
        c.dot((x + 2, y + 5), VIOLET[2]);
    }
}

fn fire_art(c: &mut Canvas) {
    // Somebody held from above, with a circle after the other at their feet.
    for (r, color) in [(8, FIRE[0]), (7, FIRE[1]), (5, FIRE[0]), (4, FIRE[2])] {
        c.oval((8, 13), r, r / 2, color);
    }
    person(c, (8, 5), VIOLET);
    for (from, to) in [((1, 1), (5, 5)), ((15, 1), (11, 5))] {
        c.line(from, to, FIRE[2]);
        c.line((from.0, from.1 + 1), (to.0, to.1 + 1), FIRE[1]);
    }
}

fn meteor(c: &mut Canvas) {
    c.poly(&[(16, 1), (12, 13), (3, 6)], VIOLET[0]);
    c.poly(&[(14, 3), (11, 11), (5, 7)], VIOLET[1]);
    c.poly(&[(13, 4), (10, 10), (7, 7)], PETAL[2]);
    c.oval((6, 10), 5, 5, VIOLET[2]);
    ball(c, (6, 10), 4, ROCK);
    c.oval((7, 11), 1, 1, CINDER[0]);
    c.dot((4, 12), CINDER[0]);
    c.line((1, 16), (13, 16), GOLD[1]);
    c.line((3, 15), (10, 15), GOLD[2]);
}
