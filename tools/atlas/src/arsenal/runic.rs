//! Weapons that take a rune. What shows the rune is violet here: without one it
//! stays so, and the game gives the whole weapon the color of the rune it has.
use super::{Grip, Group, Weapon};
use crate::{
    characters::Pose,
    paint::Canvas,
    palette::*,
    spells::{arc, arrow, ball, boot, star, upright},
};
use std::f32::consts::TAU;

pub const GROUP: Group = Group {
    weapons: &[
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
                "RunicFlamberge",
                (
                    [STEEL, GOLD, VIOLET],
                    [
                        "............3333",
                        "..........333288",
                        "..........328871",
                        "..........28871.",
                        "........3332871.",
                        ".......3328871..",
                        ".......328871...",
                        ".....3332871....",
                        ".6..3328871.....",
                        ".65.328871......",
                        "..5528871.......",
                        "...598871.......",
                        "...7877566......",
                        "..887...566.....",
                        ".687......5.....",
                        "554.............",
                    ],
                ),
            ),
            angle: blade,
            draw: flamberge,
        },
        Weapon {
            icon: (
                "RunicRecurve",
                (
                    [BARK, GOLD, VIOLET],
                    [
                        "........66......",
                        ".......655......",
                        "......95........",
                        "......9333......",
                        ".....9..3332....",
                        ".....9....332...",
                        "....9.....3321..",
                        "....9....65554..",
                        "....9....69874..",
                        "....9....55544..",
                        "....9.....3321..",
                        ".....9....332...",
                        ".....9..3322....",
                        "......9332......",
                        "......95........",
                        ".......555......",
                    ],
                ),
            ),
            angle: bow_angle,
            draw: recurve,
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
                "RunicCrook",
                (
                    [WHITE_BARK, GOLD, VIOLET],
                    [
                        ".......3333.....",
                        ".....33322333...",
                        "....3322...232..",
                        "....322..9..232.",
                        "....321.998..32.",
                        ".....11.9887.32.",
                        ".........87.332.",
                        "...........3321.",
                        ".........66321..",
                        "........6555....",
                        ".......3554.....",
                        "......3321......",
                        ".....3321.......",
                        "....3321........",
                        "..66321.........",
                        "..554...........",
                    ],
                ),
            ),
            angle: carried,
            draw: crook,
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
    ],
    spells: &[
        // Swords.
        ("RunicSlice", slice),
        ("RunicThrust", thrust),
        ("RunicFlank", flank),
        ("RunicFury", fury),
        ("RunicWave", wave),
        ("RunicOverhead", overhead),
        ("RunicDance", dance),
        ("RunicTidalPull", tidal_pull),
        // Bows.
        ("RunicArrow", piercing_arrow),
        ("RunicRunningShot", running_shot),
        ("RunicBackflip", backflip),
        ("RunicFan", fan),
        ("RunicExplosiveArrows", explosive_arrows),
        ("RunicTrap", trap),
        ("RunicDragonArrow", dragon_arrow),
        ("RunicSkyRain", sky_rain),
        // Staves.
        ("RunicOrb", orb),
        ("RunicSpark", spark),
        ("RunicLeap", leap),
        ("RunicCircle", circle),
        ("RunicBarrier", barrier),
        ("RunicHalo", halo),
        ("RunicSanctuary", sanctuary),
        ("RunicGrip", grip),
        ("RunicCataclysm", cataclysm),
    ],
};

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

fn flamberge(g: &mut Grip, _: &Pose, metal: Ramp) {
    hilt(g, -8, metal);
    // The edges wave together, so the blade keeps its width.
    let edge = |side: i32| {
        [
            (5, 3),
            (9, 2),
            (12, 4),
            (16, 2),
            (19, 4),
            (23, 2),
            (26, 3),
            (32, 0),
        ]
        .map(|(u, v)| (u, v * side))
    };
    let mut both: Vec<_> = edge(-1).to_vec();
    both.extend(edge(1).into_iter().rev());
    g.panel(&both, STEEL[0]);
    let mut lit: Vec<_> = edge(-1).to_vec();
    lit.push((5, 0));
    g.panel(&lit, STEEL[1]);
    for pair in edge(-1).windows(2) {
        g.line(pair[0], pair[1], STEEL[2]);
    }
    g.line((8, 0), (27, 0), VIOLET[1]);
    g.panel(&[(3, -7), (6, -5), (6, 5), (3, 7)], metal[1]);
    g.line((3, -7), (6, -4), metal[2]);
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

fn recurve(g: &mut Grip, p: &Pose, metal: Ramp) {
    for s in [-1, 1] {
        g.panel(
            &[
                (-1, 2 * s),
                (0, 7 * s),
                (-5, 11 * s),
                (-6, 13 * s),
                (-1, 15 * s),
                (-3, 12 * s),
                (3, 8 * s),
                (2, 2 * s),
            ],
            BARK[1],
        );
        g.line((2, 3 * s), (3, 8 * s), BARK[2]);
        g.line((3, 8 * s), (-3, 12 * s), BARK[2]);
        // The ends turn forward.
        g.line((-5, 13 * s), (-1, 15 * s), metal[1]);
        g.dot((0, 5 * s), 1, metal[1]);
    }
    string(g, p, (-6, 12));
    g.panel(&[(-1, -3), (2, -3), (2, 3), (-1, 3)], metal[0]);
    gem(g, 1, metal);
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

fn crook(g: &mut Grip, _: &Pose, metal: Ramp) {
    shaft(g, -12, 17, WHITE_BARK, metal);
    // The hook opens towards the ground, with the rune hanging inside.
    let hook = [
        (17, 0),
        (22, 1),
        (27, -2),
        (28, -7),
        (25, -11),
        (20, -11),
        (18, -8),
    ];
    for pair in hook.windows(2) {
        for (du, color) in [(0, WHITE_BARK[0]), (-1, WHITE_BARK[1]), (1, WHITE_BARK[2])] {
            g.line(
                (pair[0].0 + du, pair[0].1),
                (pair[1].0 + du, pair[1].1),
                color,
            );
        }
    }
    g.panel(&[(20, -6), (23, -8), (26, -5), (23, -3)], VIOLET[1]);
    g.line((21, -6), (24, -7), VIOLET[2]);
    for u in [13, 16] {
        g.line((u, -2), (u, 2), metal[1]);
        g.line((u + 1, -2), (u + 1, 0), metal[2]);
    }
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

fn slice(c: &mut Canvas) {
    // The whole arc in front of who strikes.
    c.oval((4, 13), 12, 12, FROST[0]);
    c.oval((4, 13), 11, 11, STEEL[1]);
    c.oval((3, 13), 10, 10, STEEL[2]);
    c.oval((1, 15), 10, 10, INK);
    c.line((1, 16), (6, 11), LEATHER[1]);
    c.line((2, 16), (6, 12), LEATHER[0]);
    c.line((4, 9), (9, 13), GOLD[1]);
    c.line((4, 10), (8, 14), GOLD[0]);
    c.rect((6, 11), 2, 2, VIOLET[2]);
}

fn thrust(c: &mut Canvas) {
    for (x, y, end) in [(1, 3, 8), (3, 5, 6), (3, 12, 6), (1, 14, 8)] {
        c.line((x, y), (end, y), TEAL[2]);
        c.line((x + 1, y + 1), (end - 1, y + 1), TEAL[0]);
    }
    c.poly(&[(7, 6), (12, 6), (16, 9), (12, 11), (7, 11)], STEEL[0]);
    c.poly(&[(7, 6), (12, 6), (16, 9), (7, 9)], STEEL[2]);
    c.rect((7, 9), 7, 1, STEEL[1]);
    c.rect((1, 8), 5, 2, LEATHER[1]);
    c.line((1, 8), (5, 8), LEATHER[2]);
    c.rect((5, 4), 2, 10, GOLD[1]);
    c.line((5, 4), (5, 12), GOLD[2]);
    c.rect((5, 8), 2, 2, VIOLET[1]);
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

fn flank(c: &mut Canvas) {
    // Past somebody, from one side to the other.
    person(c, (9, 4), RED);
    for (dy, color) in [(0, FROST[0]), (-1, STEEL[1]), (-2, STEEL[2])] {
        c.line((1, 15 + dy), (6, 14 + dy), color);
        c.line((6, 14 + dy), (13, 9 + dy), color);
    }
    pointer(c, (13, 8), 7, 3.6, STEEL[2]);
    c.line((1, 10), (4, 9), TEAL[2]);
    c.line((1, 7), (3, 6), TEAL[1]);
}

fn fury(c: &mut Canvas) {
    // A raised fist in a red burst.
    for i in 0..12 {
        let (sin, cos) = (i as f32 / 12.0 * TAU).sin_cos();
        let reach = if i % 2 == 0 { 8.0 } else { 6.0 };
        let end = (
            (8.5 + cos * reach).round() as i32,
            (7.5 + sin * reach).round() as i32,
        );
        c.line((8, 7), end, if i % 2 == 0 { RED[1] } else { FIRE[1] });
    }
    c.oval((8, 7), 5, 5, RED[0]);
    c.rect((4, 4), 9, 7, SKIN[1]);
    c.rect((4, 4), 9, 1, SKIN[2]);
    for x in [6, 8, 10] {
        c.line((x, 5), (x, 7), SKIN[0]);
    }
    c.rect((4, 8), 6, 2, SKIN[2]);
    c.rect((4, 10), 7, 1, SKIN[0]);
    c.rect((5, 11), 7, 5, STEEL[1]);
    c.rect((5, 11), 7, 1, STEEL[2]);
    c.rect((11, 12), 1, 4, STEEL[0]);
    c.rect((7, 13), 2, 2, VIOLET[2]);
}

fn wave(c: &mut Canvas) {
    // Blades of air, each larger than the one behind.
    for (x, r, ramp) in [(-2, 6, BLUE), (1, 8, FROST), (4, 11, FROST)] {
        c.oval((x, 8), r + 1, r, ramp[0]);
        c.oval((x, 8), r, r - 1, ramp[1]);
        c.oval((x - 1, 8), r - 1, r - 1, ramp[2]);
        c.oval((x - 3, 8), r - 1, r, INK);
    }
    c.line((1, 4), (3, 4), TEAL[1]);
    c.line((1, 12), (3, 12), TEAL[1]);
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
    // Three leaps, one after the other.
    for (turn, ramp) in [(0, STEEL), (1, STEEL), (2, STEEL)] {
        let start = turn as f32 / 3.0 - 0.2;
        arc(c, (8, 8), 7.0, start, start + 0.22, ramp[0]);
        arc(c, (8, 8), 6.0, start, start + 0.24, ramp[2]);
        arc(c, (8, 8), 5.2, start + 0.05, start + 0.24, ramp[1]);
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

fn tidal_pull(c: &mut Canvas) {
    // A whirl that swallows what is around.
    c.oval((8, 9), 8, 7, BLUE[0]);
    for i in 0..150 {
        let part = i as f32 / 150.0;
        let (sin, cos) = (part * TAU * 2.2 + 0.4).sin_cos();
        let reach = 8.0 * (1.0 - part);
        let at = (
            (8.0 + cos * reach).round() as i32,
            (9.0 + sin * reach * 0.85).round() as i32,
        );
        c.dot(at, if i % 50 < 22 { FROST[2] } else { FROST[1] });
    }
    c.oval((8, 9), 2, 1, INK);
    for (at, way) in [((2, 2), 1), ((15, 2), 3)] {
        pointer(c, at, way, 2.4, GOLD[2]);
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

fn running_shot(c: &mut Canvas) {
    boot(c, (6, 16), LEATHER, TEAL);
    for (y, start) in [(9, 1), (12, 2), (15, 1)] {
        c.line((start, y), (4, y), TEAL[2]);
    }
    c.rect((1, 1), 16, 4, INK);
    arrow(c, (1, 3), (16, 3), VIOLET, TEAL);
}

fn backflip(c: &mut Canvas) {
    // Back over the place just left, where the blow remains.
    for (r, color) in [(6.0, TEAL[2]), (5.2, TEAL[1]), (4.4, TEAL[0])] {
        arc(c, (8, 9), r, 0.5, 0.98, color);
    }
    pointer(c, (2, 11), 2, 3.4, TEAL[2]);
    star(c, (13, 13), 3, FIRE);
    c.line((10, 16), (16, 16), FIRE[0]);
    c.line((1, 16), (5, 16), ROCK[1]);
}

fn fan(c: &mut Canvas) {
    for (x, y) in [(1, 7), (4, 3), (8, 1), (12, 3), (15, 7)] {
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
        c.poly(&[(x, y), at(4.0, 1.6), at(4.0, -1.6)], VIOLET[2]);
        c.line((x, y), at(4.0, 1.6), VIOLET[1]);
    }
    c.oval((8, 15), 2, 1, TEAL[1]);
    c.line((7, 14), (9, 14), TEAL[2]);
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

fn trap(c: &mut Canvas) {
    c.oval((8, 11), 8, 5, STEEL[0]);
    c.oval((8, 10), 8, 5, STEEL[1]);
    c.oval((8, 10), 6, 3, INK);
    // Teeth on both jaws, and the plate that lets them go.
    for x in [3, 6, 9, 12] {
        c.poly(&[(x, 13), (x + 2, 13), (x + 1, 9)], STEEL[2]);
        c.poly(&[(x, 6), (x + 2, 6), (x + 1, 3)], STEEL[2]);
    }
    c.oval((8, 10), 2, 1, VIOLET[1]);
    c.line((7, 9), (9, 9), VIOLET[2]);
    c.line((14, 14), (16, 16), GOLD[1]);
}

fn dragon_arrow(c: &mut Canvas) {
    // The point is the head of a dragon.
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

fn sky_rain(c: &mut Canvas) {
    c.oval((8, 14), 7, 2, VIOLET[0]);
    c.oval((8, 14), 5, 1, VIOLET[1]);
    for (x, tip) in [(3, 11), (7, 14), (11, 10), (15, 13)] {
        c.line((x, tip - 9), (x, tip), BARK[2]);
        c.poly(&[(x, tip), (x - 1, tip - 3), (x + 1, tip - 3)], VIOLET[2]);
        c.line((x - 1, tip - 9), (x - 1, tip - 7), TEAL[2]);
        c.line((x + 1, tip - 9), (x + 1, tip - 7), TEAL[1]);
    }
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

fn spark(c: &mut Canvas) {
    for (dx, color) in [(1, CRYSTAL[0]), (0, CRYSTAL[1])] {
        c.poly(
            &[
                (9 + dx, 1),
                (3 + dx, 9),
                (7 + dx, 9),
                (5 + dx, 16),
                (13 + dx, 6),
                (9 + dx, 6),
                (12 + dx, 1),
            ],
            color,
        );
    }
    c.line((10, 1), (5, 8), CRYSTAL[2]);
    c.line((8, 9), (7, 13), CRYSTAL[2]);
    star(c, (14, 12), 2, VIOLET);
    star(c, (3, 4), 1, VIOLET);
}

fn leap(c: &mut Canvas) {
    // Gone from one side, whole again on the other.
    for (x, y) in [(2, 6), (4, 4), (1, 10), (4, 9), (2, 13), (5, 12), (6, 7)] {
        c.rect((x, y), 1, 2, VIOLET[1]);
    }
    for y in [5, 9, 13] {
        c.line((5, y), (7, y), VIOLET[0]);
    }
    c.oval((12, 14), 4, 2, VIOLET[1]);
    c.oval((12, 14), 3, 1, VIOLET[2]);
    person(c, (12, 5), VIOLET);
    c.rect((11, 4), 1, 1, CLOUD[2]);
    star(c, (15, 2), 1, CLOUD);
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

fn halo(c: &mut Canvas) {
    // The light goes around who carries it, behind and in front.
    c.oval((8, 11), 8, 5, HOLY[0]);
    c.oval((8, 11), 7, 4, HOLY[1]);
    c.oval((8, 11), 6, 3, INK);
    person(c, (8, 4), VIOLET);
    for (r, color) in [(5, HOLY[0]), (4, HOLY[1])] {
        for i in 4..=20 {
            let (sin, cos) = (i as f32 / 48.0 * TAU).sin_cos();
            let at = (
                (8.0 + cos * (r + 3) as f32).round() as i32,
                (11.0 + sin * r as f32).round() as i32,
            );
            c.dot(at, color);
        }
    }
    for (x, y) in [(2, 4), (14, 4)] {
        star(c, (x, y), 1, HOLY);
    }
}

fn sanctuary(c: &mut Canvas) {
    // A ring on the ground, and someone who stands firm in it.
    c.oval((8, 12), 8, 4, TEAL[0]);
    c.oval((8, 12), 7, 3, TEAL[1]);
    c.oval((8, 12), 6, 2, INK);
    person(c, (8, 5), LEAF);
    for (x, y) in [(2, 8), (14, 8), (8, 2)] {
        star(c, (x, y), 2, TEAL);
    }
}

fn grip(c: &mut Canvas) {
    // Claws out of the ground close on somebody.
    for side in [-1, 1] {
        let at = |x: i32, y: i32| (8 + side * x, y);
        for (reach, top, color) in [(8, 5, VIOLET[0]), (7, 5, VIOLET[1])] {
            c.poly(
                &[
                    at(reach - 4, 16),
                    at(reach, 11),
                    at(reach, top),
                    at(2, 1),
                    at(reach - 3, top + 2),
                    at(reach - 3, 10),
                    at(1, 16),
                ],
                color,
            );
        }
        c.line(at(7, 10), at(7, 5), VIOLET[2]);
        c.line(at(6, 4), at(3, 2), VIOLET[2]);
    }
    star(c, (8, 9), 4, HOLY);
}

fn cataclysm(c: &mut Canvas) {
    // A strip of ground torn open, with what comes out of it.
    c.poly(&[(1, 12), (12, 4), (16, 8), (6, 16)], ROCK[0]);
    c.poly(&[(1, 12), (12, 4), (14, 6), (4, 14)], ROCK[1]);
    c.poly(&[(3, 13), (7, 10), (13, 6), (8, 12)], VIOLET[1]);
    c.line((4, 13), (8, 10), PETAL[2]);
    c.line((8, 10), (12, 7), PETAL[2]);
    for (x, base, height) in [(4, 12, 7), (8, 9, 8), (12, 7, 6)] {
        c.poly(
            &[(x - 2, base), (x, base - height), (x + 1, base)],
            VIOLET[1],
        );
        c.line((x - 1, base - 1), (x, base - height), VIOLET[2]);
    }
    for at in [(1, 5), (14, 12), (11, 15)] {
        c.rect(at, 2, 2, ROCK[2]);
    }
}
