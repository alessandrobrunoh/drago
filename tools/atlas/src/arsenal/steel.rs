//! Swords and axes.
use super::{Grip, Group, Weapon};
use crate::{Point, characters::Pose, paint::Canvas, palette::*};

pub const GROUP: Group = Group {
    weapons: &[
        Weapon {
            icon: (
                "CrescentBlade",
                (
                    [STEEL, GOLD, TEAL],
                    [
                        "..............33",
                        "...........33332",
                        ".........333322.",
                        "........33221...",
                        ".......3321.....",
                        "......3321......",
                        ".....33221......",
                        ".....33221......",
                        "..66.33221......",
                        "..65562221......",
                        "...6595411......",
                        "....454455......",
                        "...98...54......",
                        "..987...........",
                        ".657............",
                        ".54.............",
                    ],
                ),
            ),
            angle: blade,
            draw: crescent,
        },
        Weapon {
            icon: (
                "LavaBlade",
                (
                    [OBSIDIAN, GOLD, FIRE],
                    [
                        "..........33333.",
                        ".........3322221",
                        "........33227721",
                        ".......332789221",
                        ".......32789221.",
                        ".....332789721..",
                        "....332789921...",
                        "...332279721....",
                        ".6632278721.....",
                        "..65579211......",
                        "...659511.......",
                        "....4555........",
                        "...32..54.......",
                        "..32....4.......",
                        ".65.............",
                        ".54.............",
                    ],
                ),
            ),
            angle: blade,
            draw: lava,
        },
        Weapon {
            icon: (
                "LogAxe",
                (
                    [STEEL, GOLD, BARK],
                    [
                        ".....3333...99..",
                        ".....3322339987.",
                        "......33226587..",
                        "......3226541...",
                        "......3265411...",
                        ".....326541221..",
                        "....33254122221.",
                        "...333219.12221.",
                        "...332198..1211.",
                        "...321987.......",
                        "....1987........",
                        "....987.........",
                        "...987..........",
                        "..987...........",
                        ".657............",
                        ".54.............",
                    ],
                ),
            ),
            angle: blade,
            draw: log,
        },
        Weapon {
            icon: (
                "WheelAxe",
                (
                    [STEEL, GOLD, BARK],
                    [
                        ".......33333....",
                        ".....333222233..",
                        "....33211551123.",
                        "....32..65...22.",
                        "...331..65...121",
                        "...3266656555521",
                        "...3255544555521",
                        "...221..54...121",
                        "....22..54...21.",
                        "....12215411221.",
                        "....9812222221..",
                        "...987.11111....",
                        "..987...........",
                        ".987............",
                        ".65.............",
                        ".54.............",
                    ],
                ),
            ),
            angle: blade,
            draw: wheel,
        },
        Weapon {
            icon: (
                "StagAxe",
                (
                    [BONE, GOLD, BARK],
                    [
                        ".......3........",
                        ".......32.3.....",
                        ".....3.3.32.....",
                        "......33332.....",
                        "........332.....",
                        ".........3322.3.",
                        "........9832332.",
                        ".......987..332.",
                        "......98755...33",
                        ".....987.5556...",
                        "....987...5556..",
                        "...987....4556..",
                        "..987....44556..",
                        ".987...445566...",
                        "65.....66666....",
                        "54..............",
                    ],
                ),
            ),
            angle: blade,
            draw: stag,
        },
    ],
    spells: &[
        ("MoonTide", moon_tide),
        ("LavaFlow", lava_flow),
        ("Splinter", splinter),
        ("Notch", notch),
        ("RollingLog", rolling_log),
        ("Sap", sap),
        ("Fell", fell),
        ("Millstone", millstone),
        ("StagRush", stag_rush),
        ("Riposte", riposte),
        ("Onslaught", onslaught),
        ("CrossedGuard", crossed_guard),
        ("ThrownBlade", thrown_blade),
        ("Stump", stump),
        ("Bark", bark),
        ("LowCut", low_cut),
        ("WoodFever", wood_fever),
    ],
};

fn blade(p: &Pose) -> i32 {
    p.blade
}

fn handle(g: &mut Grip, end: i32, wood: Ramp, metal: Ramp) {
    g.panel(&[(-6, -1), (end, -1), (end, 1), (-6, 1)], wood[0]);
    g.line((-5, -1), (end, -1), wood[2]);
    g.line((-5, 0), (end, 0), wood[1]);
    g.dot((-6, 0), 2, metal[0]);
    g.dot((-6, -1), 1, metal[2]);
    g.line((4, -1), (4, 1), metal[1]);
}

fn crescent(g: &mut Grip, _: &Pose, metal: Ramp) {
    handle(g, 6, TEAL, metal);
    g.panel(
        &[
            (5, -2),
            (13, -5),
            (21, -5),
            (28, -1),
            (31, 4),
            (23, 0),
            (17, 0),
            (11, 3),
            (6, 3),
        ],
        STEEL[0],
    );
    g.panel(
        &[
            (6, -2),
            (13, -5),
            (21, -5),
            (28, -1),
            (31, 4),
            (22, -2),
            (15, -2),
            (7, 2),
        ],
        STEEL[1],
    );
    g.line((6, -2), (14, -5), STEEL[2]);
    g.line((14, -5), (21, -5), STEEL[2]);
    g.line((21, -5), (28, -1), STEEL[2]);
    g.panel(&[(7, -6), (7, 2), (10, 6), (5, 4), (4, -3)], metal[1]);
    g.line((4, -3), (7, -6), metal[2]);
    g.dot((6, 0), 1, TEAL[2]);
}

fn lava(g: &mut Grip, _: &Pose, metal: Ramp) {
    handle(g, 7, LEATHER, metal);
    g.panel(
        &[
            (6, -4),
            (18, -4),
            (20, -2),
            (22, -5),
            (28, -5),
            (32, 1),
            (27, 5),
            (11, 5),
            (6, 3),
        ],
        OBSIDIAN[1],
    );
    g.panel(&[(7, 2), (23, 3), (32, 1), (27, 5), (11, 5)], OBSIDIAN[0]);
    g.line((7, -4), (18, -4), OBSIDIAN[2]);
    g.line((22, -5), (28, -5), OBSIDIAN[2]);
    g.panel(
        &[
            (6, 0),
            (16, -2),
            (15, 0),
            (25, -2),
            (29, 0),
            (20, 1),
            (12, 3),
            (13, 1),
        ],
        FIRE[0],
    );
    g.line((8, 1), (15, -1), FIRE[1]);
    g.line((15, 1), (25, -1), FIRE[2]);
    g.panel(&[(9, -7), (7, 0), (9, 7), (5, 5), (5, -5)], metal[1]);
    g.line((5, -5), (9, -7), metal[2]);
    g.dot((6, 0), 2, metal[0]);
    g.dot((6, 0), 1, FIRE[2]);
}

/// Side of what sticks out of a shaft: 1 as drawn, -1 mirrored. A weapon raised
/// to the left of the head turns it away from the face. From the other views
/// this happens only in a blow, and never when it is about to come down forward.
pub(super) fn outward(p: &Pose, angle: i32) -> i32 {
    let is_turned = match p.f {
        50..=52 => p.d == 0,
        14..=20 | 53..=54 => angle < -90,
        _ => p.d <= 1 && angle < -90,
    };
    if is_turned { -1 } else { 1 }
}

fn log(g: &mut Grip, p: &Pose, metal: Ramp) {
    let side = outward(p, g.angle);
    let at = |(u, v): Point| (u, v * side);
    handle(g, 26, BARK, metal);
    g.panel(
        &[
            (17, -5),
            (25, -5),
            (24, 2),
            (29, 9),
            (24, 12),
            (15, 12),
            (11, 8),
            (18, 5),
        ]
        .map(at),
        STEEL[0],
    );
    g.panel(
        &[(18, 2), (23, 2), (29, 9), (22, 11), (11, 8), (18, 5)].map(at),
        STEEL[1],
    );
    g.panel(
        &[(11, 8), (22, 10), (29, 9), (24, 12), (15, 12)].map(at),
        STEEL[2],
    );
    g.line(at((17, -5)), at((25, -5)), STEEL[2]);
    g.panel(&[(18, -3), (24, -3), (24, 2), (18, 4)].map(at), metal[1]);
    g.line(at((18, -3)), at((24, -3)), metal[2]);
    g.dot((21, 0), 1, metal[0]);
}

fn wheel(g: &mut Grip, _: &Pose, metal: Ramp) {
    handle(g, 12, BARK, metal);
    // Leave daylight between the spokes.
    for i in 0..16 {
        let rim = |step: i32, radius: f32| {
            let (s, c) = (step as f32 * std::f32::consts::TAU / 16.0).sin_cos();
            (
                21 + (radius * c).round() as i32,
                (radius * s).round() as i32,
            )
        };
        let a = rim(i, 10.0);
        let b = rim(i + 1, 10.0);
        g.panel(&[a, b, rim(i + 1, 8.0), rim(i, 8.0)], STEEL[1]);
        g.line(a, b, if i < 8 { STEEL[0] } else { STEEL[2] });
        if i % 4 == 0 {
            g.line((21, 0), rim(i, 8.0), metal[1]);
        }
    }
    g.dot((21, 0), 2, metal[1]);
    g.dot((21, 0), 1, metal[2]);
}

fn stag(g: &mut Grip, p: &Pose, metal: Ramp) {
    let side = outward(p, g.angle);
    let at = |(u, v): Point| (u, v * side);
    handle(g, 21, BARK, metal);
    g.panel(
        &[
            (13, 0),
            (19, 0),
            (22, 8),
            (17, 12),
            (7, 11),
            (13, 8),
            (15, 5),
        ]
        .map(at),
        metal[0],
    );
    g.panel(
        &[(17, 1), (22, 8), (17, 11), (7, 11), (16, 7)].map(at),
        metal[1],
    );
    g.line(at((7, 11)), at((17, 11)), metal[2]);
    g.line(at((17, 11)), at((22, 8)), metal[2]);
    // The antlers open past the tip, clear of the head of who holds them.
    for sign in [-1, 1] {
        g.panel(
            &[
                (20, 0),
                (24, 5 * sign),
                (27, 7 * sign),
                (32, 7 * sign),
                (28, 5 * sign),
                (23, 0),
            ],
            BONE[1],
        );
        g.line((22, sign), (27, 6 * sign), BONE[2]);
        g.line((27, 6 * sign), (32, 7 * sign), BONE[2]);
        g.line((25, 5 * sign), (26, 10 * sign), BONE[2]);
        g.line((26, 4 * sign), (30, 3 * sign), BONE[2]);
    }
    g.dot((21, 0), 2, metal[1]);
    g.dot((21, 0), 1, metal[2]);
}

fn moon_tide(c: &mut Canvas) {
    for (x, y, r, color) in [
        (2, 14, 6, BLUE[2]),
        (3, 15, 10, STEEL[1]),
        (2, 16, 14, STEEL[2]),
    ] {
        c.poly(
            &[
                (x, y - r),
                (x + r / 2, y - r + 1),
                (x + r - 1, y - r / 2),
                (x + r, y),
                (x + r - 3, y - r / 2),
                (x + r / 2, y - r + 3),
            ],
            color,
        );
    }
}

fn lava_flow(c: &mut Canvas) {
    c.poly(
        &[
            (1, 16),
            (5, 10),
            (4, 7),
            (10, 1),
            (16, 1),
            (13, 6),
            (16, 9),
            (11, 16),
        ],
        OBSIDIAN[2],
    );
    c.poly(
        &[
            (2, 16),
            (8, 10),
            (6, 7),
            (12, 1),
            (15, 1),
            (11, 7),
            (14, 10),
            (9, 16),
        ],
        FIRE[0],
    );
    c.poly(
        &[
            (4, 16),
            (10, 10),
            (8, 7),
            (14, 1),
            (10, 7),
            (12, 10),
            (7, 16),
        ],
        FIRE[2],
    );
    c.line((6, 16), (11, 10), FIRE[1]);
}

fn splinter(c: &mut Canvas) {
    for (x, y) in [(3, 2), (11, 1), (16, 7)] {
        c.poly(&[(3, 15), (x - 2, y + 3), (x, y), (x, y + 4)], BARK[2]);
        c.line((3, 15), (x, y), BONE[2]);
    }
    c.poly(&[(2, 16), (10, 11), (15, 13), (8, 16)], RED[1]);
    c.line((4, 15), (10, 11), RED[2]);
}

fn notch(c: &mut Canvas) {
    c.poly(
        &[(2, 3), (8, 1), (15, 3), (14, 12), (8, 16), (3, 12)],
        STEEL[0],
    );
    c.poly(&[(2, 3), (8, 1), (8, 14), (3, 11)], STEEL[1]);
    c.line((2, 3), (8, 1), STEEL[2]);
    c.poly(&[(16, 3), (16, 9), (5, 10)], INK);
    c.line((5, 10), (14, 4), RED[2]);
    c.line((5, 11), (14, 9), RED[1]);
}

fn rolling_log(c: &mut Canvas) {
    c.oval((12, 5), 4, 4, BARK[1]);
    c.poly(&[(2, 8), (10, 1), (16, 7), (8, 15)], BARK[1]);
    c.line((3, 8), (11, 2), BARK[2]);
    c.line((7, 10), (15, 4), BARK[0]);
    c.oval((6, 11), 5, 5, BARK[0]);
    c.oval((6, 11), 4, 4, BONE[1]);
    c.oval((6, 11), 2, 2, BARK[2]);
    c.line((5, 10), (6, 11), BONE[2]);
    c.line((12, 15), (16, 11), STEEL[2]);
}

fn sap(c: &mut Canvas) {
    c.poly(&[(9, 1), (14, 10), (3, 10)], LEAF[1]);
    c.oval((8, 11), 6, 5, LEAF[0]);
    c.oval((8, 10), 5, 4, LEAF[1]);
    c.line((3, 9), (8, 2), LEAF[2]);
    c.rect((7, 6), 3, 8, BONE[2]);
    c.rect((5, 9), 7, 2, BONE[2]);
}

fn fell(c: &mut Canvas) {
    c.rect((1, 13), 16, 3, BARK[1]);
    c.rect((1, 13), 16, 1, BARK[2]);
    c.rect((7, 1), 3, 6, BARK[2]);
    c.poly(&[(3, 4), (14, 4), (12, 10), (8, 15), (5, 10)], STEEL[0]);
    c.poly(&[(3, 4), (8, 4), (8, 15), (5, 10)], STEEL[2]);
    c.line((2, 9), (5, 12), GOLD[2]);
    c.line((12, 12), (16, 8), GOLD[2]);
}

fn millstone(c: &mut Canvas) {
    c.oval((8, 10), 7, 5, ROCK[0]);
    c.oval((8, 8), 7, 5, ROCK[2]);
    c.oval((8, 8), 5, 3, ROCK[1]);
    c.oval((8, 8), 2, 1, INK);
    c.poly(&[(1, 6), (4, 1), (12, 1), (6, 3)], GOLD[2]);
    c.poly(&[(16, 9), (14, 15), (6, 16), (12, 13)], GOLD[1]);
}

/// A blade that comes back around a small shield.
fn riposte(c: &mut Canvas) {
    c.poly(
        &[(1, 9), (5, 8), (9, 9), (8, 14), (5, 16), (2, 14)],
        GOLD[0],
    );
    c.poly(&[(2, 10), (5, 9), (5, 15), (3, 13)], GOLD[2]);
    c.poly(&[(5, 9), (8, 10), (7, 13), (5, 15)], GOLD[1]);
    for (x, y, color) in [(0, 0, STEEL[1]), (0, 1, STEEL[0]), (0, -1, STEEL[2])] {
        c.line((3 + x, 4 + y), (8 + x, 2 + y), color);
        c.line((8 + x, 2 + y), (13 + x, 4 + y), color);
        c.line((13 + x, 4 + y), (15 + x, 9 + y), color);
    }
    c.poly(&[(11, 9), (16, 9), (13, 15)], STEEL[1]);
    c.line((11, 9), (13, 15), STEEL[2]);
}

/// A sword at the end of its run, with the wound in front of it.
fn onslaught(c: &mut Canvas) {
    c.line((1, 5), (6, 5), TEAL[1]);
    c.line((2, 12), (7, 12), TEAL[1]);
    c.line((1, 9), (3, 9), TEAL[2]);
    c.poly(&[(5, 7), (12, 7), (15, 9), (12, 11), (5, 11)], STEEL[1]);
    c.line((5, 7), (12, 7), STEEL[2]);
    c.line((5, 8), (13, 8), STEEL[2]);
    c.line((5, 11), (12, 11), STEEL[0]);
    c.rect((4, 5), 2, 9, GOLD[1]);
    c.line((4, 5), (4, 13), GOLD[2]);
    c.poly(&[(16, 1), (13, 6), (12, 3)], RED[1]);
    c.poly(&[(16, 16), (13, 12), (11, 15)], RED[1]);
    c.line((16, 1), (13, 5), RED[2]);
}

fn crossed_guard(c: &mut Canvas) {
    for side in [-1, 1] {
        // From the hilt, low, to the point, high on the other side.
        let at = |x: i32| if side < 0 { x } else { 17 - x };
        c.poly(
            &[(at(4), 10), (at(13), 1), (at(15), 2), (at(6), 12)],
            STEEL[1],
        );
        c.line((at(4), 10), (at(13), 1), STEEL[2]);
        c.line((at(6), 12), (at(15), 3), STEEL[0]);
        c.line((at(2), 9), (at(7), 14), GOLD[1]);
        c.line((at(3), 13), (at(1), 15), LEATHER[2]);
        c.line((at(4), 13), (at(2), 15), LEATHER[1]);
    }
    c.poly(
        &[(8, 4), (9, 4), (12, 7), (9, 11), (8, 11), (5, 7)],
        GOLD[2],
    );
    c.poly(&[(8, 6), (9, 6), (10, 7), (9, 9), (8, 9), (7, 7)], GOLD[0]);
}

/// A sword in the middle of its turns.
fn thrown_blade(c: &mut Canvas) {
    for (from, to, color) in [
        ((1, 7), (4, 2), TEAL[2]),
        ((4, 2), (8, 1), TEAL[1]),
        ((16, 10), (13, 15), TEAL[2]),
        ((13, 15), (9, 16), TEAL[1]),
    ] {
        c.line(from, to, color);
        c.line((from.0, from.1 + 1), (to.0, to.1 + 1), color);
    }
    c.poly(&[(7, 9), (13, 3), (15, 2), (14, 4), (8, 10)], STEEL[1]);
    c.line((7, 9), (14, 2), STEEL[2]);
    c.line((8, 11), (15, 4), STEEL[0]);
    c.line((5, 8), (9, 12), GOLD[2]);
    c.line((5, 9), (8, 12), GOLD[1]);
    c.line((6, 11), (3, 14), LEATHER[2]);
    c.dot((2, 15), GOLD[1]);
}

/// A cut trunk seen from above, inside the round of the blade.
fn stump(c: &mut Canvas) {
    c.oval((8, 8), 7, 7, STEEL[2]);
    c.oval((8, 9), 7, 6, INK);
    c.rect((4, 9), 9, 5, BARK[1]);
    c.oval((8, 14), 4, 2, BARK[0]);
    c.line((5, 10), (5, 14), BARK[2]);
    c.line((9, 11), (9, 15), BARK[0]);
    c.oval((8, 9), 5, 3, BONE[1]);
    c.oval((8, 9), 3, 2, BARK[2]);
    c.oval((8, 9), 2, 1, BONE[2]);
    c.dot((8, 9), BARK[1]);
    c.poly(&[(12, 1), (16, 4), (13, 6)], STEEL[1]);
}

/// A shield of bark, with a leaf that still grows on it.
fn bark(c: &mut Canvas) {
    c.poly(
        &[(2, 2), (8, 1), (15, 2), (14, 11), (8, 16), (3, 11)],
        BARK[0],
    );
    for (x, low, color) in [(3, 12, BRONZE[2]), (7, 15, BARK[2]), (11, 13, BRONZE[1])] {
        c.rect((x, 3), 3, low - 3, color);
        c.line((x + 2, 9), (x + 2, 11), BARK[1]);
    }
    c.line((2, 2), (8, 1), BONE[1]);
    c.line((8, 1), (15, 2), BONE[1]);
    c.poly(&[(5, 9), (8, 4), (12, 4), (11, 8), (7, 10)], LEAF[1]);
    c.line((8, 4), (12, 4), LEAF[2]);
    c.line((5, 10), (11, 5), LEAF[2]);
}

/// A cut along the ground, and the roots that hold the feet.
fn low_cut(c: &mut Canvas) {
    c.poly(
        &[
            (1, 7),
            (6, 11),
            (12, 11),
            (16, 6),
            (14, 13),
            (8, 15),
            (3, 13),
        ],
        STEEL[1],
    );
    c.line((3, 13), (8, 15), STEEL[2]);
    c.line((8, 15), (14, 13), STEEL[2]);
    c.line((14, 13), (16, 6), STEEL[2]);
    c.poly(&[(6, 1), (10, 1), (10, 6), (13, 8), (6, 8)], LEATHER[1]);
    c.line((6, 1), (6, 7), LEATHER[2]);
    c.line((6, 8), (13, 8), LEATHER[0]);
    for (from, to) in [((3, 10), (6, 4)), ((6, 4), (11, 5)), ((14, 10), (11, 3))] {
        c.line(from, to, LEAF[1]);
        c.line((from.0, from.1 - 1), (to.0, to.1 - 1), LEAF[2]);
    }
}

/// A leaf that burns from the inside.
fn wood_fever(c: &mut Canvas) {
    c.poly(
        &[
            (8, 1),
            (13, 5),
            (14, 10),
            (10, 14),
            (6, 14),
            (2, 10),
            (3, 5),
        ],
        RED[1],
    );
    c.poly(&[(8, 1), (3, 5), (2, 10), (6, 14), (8, 14)], RED[2]);
    c.poly(&[(8, 5), (11, 9), (9, 13), (7, 13), (5, 9)], FIRE[2]);
    c.line((8, 4), (8, 16), LEAF[1]);
    for y in [7, 10] {
        c.line((8, y + 1), (4, y - 2), LEAF[1]);
        c.line((8, y + 1), (12, y - 2), LEAF[1]);
    }
    c.line((9, 15), (9, 16), LEAF[2]);
    c.dot((2, 3), FIRE[2]);
    c.dot((14, 2), FIRE[2]);
    c.dot((15, 6), FIRE[1]);
}

fn stag_rush(c: &mut Canvas) {
    for side in [-1, 1] {
        let x = 8 + side * 5;
        c.line((8, 11), (x, 6), BONE[1]);
        c.line((8, 10), (x, 5), BONE[2]);
        c.line((x, 6), (x + side, 1), BONE[2]);
        c.line((x, 6), (x + side * 2, 4), BONE[1]);
        c.line((x - side * 2, 7), (x - side * 2, 3), BONE[2]);
    }
    c.poly(&[(4, 9), (12, 9), (8, 16)], GOLD[1]);
    c.line((4, 9), (8, 15), GOLD[2]);
    c.line((8, 12), (10, 10), BARK[0]);
}
