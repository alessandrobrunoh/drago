//! Shadow and nature.
use super::{Grip, Group, Weapon};
use crate::{characters::Pose, paint::Canvas, palette::*};

pub const GROUP: Group = Group {
    weapons: &[
        Weapon {
            icon: (
                "ShadowStaff",
                (
                    [DARK_BARK, STEEL, VIOLET],
                    [
                        "..........66....",
                        ".........65.....",
                        "........65..98..",
                        "........54.987..",
                        "........54.77.6.",
                        "........4555564.",
                        ".......36.444...",
                        "......324.......",
                        ".....321........",
                        "....321.........",
                        "...321..........",
                        "..321...........",
                        ".651............",
                        ".54.............",
                        "................",
                        "................",
                    ],
                ),
            ),
            angle: staff,
            draw: shadow,
        },
        Weapon {
            icon: (
                "AshBook",
                (
                    [VIOLET, STEEL, BONE],
                    [
                        "................",
                        "....6655555554..",
                        "...69999999874..",
                        "..688888888874..",
                        ".6633332222654..",
                        ".6322222222154..",
                        ".5322219222174..",
                        ".5322198922174..",
                        ".5321980891654..",
                        ".5322178721654..",
                        ".5322217221174..",
                        ".5322221111174..",
                        ".652211111165...",
                        ".44555555554....",
                        ".......21.......",
                        "................",
                    ],
                ),
            ),
            angle: aside,
            draw: book,
        },
        Weapon {
            icon: (
                "RavenPerch",
                (
                    [NIGHT, STEEL, VIOLET],
                    [
                        "..........333...",
                        ".........329255.",
                        ".......332222...",
                        "......3222221...",
                        ".....3228721....",
                        "....3211221.....",
                        "...21.666655554.",
                        "..21....541.....",
                        ".......321......",
                        "......321.......",
                        ".....321........",
                        "....321.........",
                        "...321..........",
                        "..651...........",
                        "..54............",
                        "................",
                    ],
                ),
            ),
            angle: staff,
            draw: perch,
        },
        Weapon {
            icon: (
                "RootStaff",
                (
                    [BARK, STEEL, LEAF],
                    [
                        ".............99.",
                        ".........3..988.",
                        "......9..32.87..",
                        "......98.32.2...",
                        "......987.32..3.",
                        "........3232232.",
                        ".........3221...",
                        ".......66521....",
                        ".....332144.....",
                        ".....21.........",
                        ".....321........",
                        "....321.........",
                        "..3321..........",
                        ".32.21..........",
                        ".2...1..........",
                        "................",
                    ],
                ),
            ),
            angle: staff,
            draw: roots,
        },
        Weapon {
            icon: (
                "Hive",
                (
                    [GOLD_LEAF, STEEL, BARK],
                    [
                        "................",
                        "......6655......",
                        ".....64..54.....",
                        "....66555554....",
                        "...3333222221...",
                        "..991111111178..",
                        "..333322222221..",
                        ".99111111111178.",
                        ".33332200022221.",
                        ".32222000022211.",
                        "..881110011177..",
                        "..333222222211..",
                        "...6655555544...",
                        ".....888777.....",
                        "................",
                        "................",
                    ],
                ),
            ),
            angle: aside,
            draw: hive,
        },
        Weapon {
            icon: (
                "MushroomStaff",
                (
                    [BONE, STEEL, PETAL],
                    [
                        ".........999....",
                        ".......993388...",
                        "......98888888..",
                        ".....933888338..",
                        ".....8888877777.",
                        ".....777232117..",
                        ".......332......",
                        "....99.65.......",
                        "...988654.......",
                        "...77321........",
                        "....321.........",
                        "...321..........",
                        "..321...........",
                        ".321............",
                        ".21.............",
                        "................",
                    ],
                ),
            ),
            angle: staff,
            draw: mushrooms,
        },
    ],
    spells: &[
        ("BlackEmber", ember),
        ("Stain", stain),
        ("EvilEye", eye),
        ("Hollow", hollow),
        ("Eclipse", eclipse),
        ("TornPage", page),
        ("Flock", flock),
        ("Sprout", sprout),
        ("Spore", spore),
        ("Glade", glade),
        ("Brambles", brambles),
        ("GreatOak", oak),
        ("Swarm", swarm),
        ("FairyRing", ring),
    ],
};

fn staff(p: &Pose) -> i32 {
    if p.f < 14 || (33..40).contains(&p.f) {
        [-105, -112, -74, -74, -81][p.d] + p.wind
    } else {
        p.blade
    }
}

/// Wide things held by an edge lean away from the face.
fn aside(p: &Pose) -> i32 {
    if p.f < 14 || (33..40).contains(&p.f) {
        [-128, -134, -38, -56, -64][p.d] + p.wind
    } else {
        p.blade
    }
}

fn shaft(g: &mut Grip, wood: Ramp, metal: Ramp) {
    g.panel(&[(-10, -1), (20, -1), (20, 1), (-10, 1)], wood[1]);
    g.line((-9, -1), (18, -1), wood[2]);
    g.line((-9, 1), (18, 1), wood[0]);
    for u in [-10, 15, 18] {
        g.line((u, -2), (u, 2), metal[1]);
        g.line((u + 1, -2), (u + 1, 0), metal[2]);
    }
}

fn shadow(g: &mut Grip, _: &Pose, m: Ramp) {
    shaft(g, DARK_BARK, m);
    // Two uneven hooks cradle a sliver of night.
    for (s, end) in [(-1, 31), (1, 27)] {
        g.panel(&[(18, 0), (22, s * 7), (end, s * 5), (23, s * 4)], m[1]);
        g.line((22, s * 7), (end, s * 5), m[2]);
    }
    g.panel(&[(20, 0), (25, -3), (32, 0), (25, 3)], VIOLET[1]);
    g.line((24, -2), (30, -1), VIOLET[2]);
    g.line((22, 0), (27, 0), INK);
}

fn book(g: &mut Grip, p: &Pose, m: Ramp) {
    g.panel(&[(1, -7), (18, -7), (18, 7), (1, 7)], VIOLET[0]);
    g.panel(&[(3, -5), (18, -5), (18, 6), (3, 6)], BONE[1]);
    g.panel(&[(1, -7), (16, -7), (16, 5), (1, 5)], VIOLET[1]);
    g.line((1, -6), (16, -6), VIOLET[2]);
    for u in [2, 15] {
        g.line((u, -7), (u, 5), m[1]);
        g.line((u, -7), (u, -4), m[2]);
    }
    g.panel(&[(4, 0), (9, -4), (14, 0), (9, 4)], m[2]);
    g.dot((9, 0), 2, INK);
    // Shaken, it flies on the side away from the face.
    let ribbon = match (p.f, p.d) {
        (71..74, 0 | 1) => -7,
        (71..74, _) => 7,
        _ => 2,
    };
    g.panel(&[(4, 3), (-5, ribbon), (3, 0)], PETAL[1]);
}

fn perch(g: &mut Grip, _: &Pose, m: Ramp) {
    shaft(g, DARK_BARK, m);
    g.panel(&[(18, -10), (20, -10), (20, 10), (18, 10)], m[1]);
    g.line((20, -10), (20, 10), m[2]);
    g.panel(&[(18, -12), (26, -5), (28, 4), (21, 3)], NIGHT[1]);
    g.panel(&[(20, -9), (26, -3), (24, 2)], NIGHT[2]);
    g.dot((28, 4), 3, NIGHT[1]);
    g.panel(&[(29, 6), (27, 11), (26, 6)], m[1]);
    g.line((29, 4), (29, 5), VIOLET[2]);
}

fn roots(g: &mut Grip, _: &Pose, m: Ramp) {
    shaft(g, BARK, m);
    for s in [-1, 1] {
        g.panel(&[(-6, 0), (-13, s * 4), (-10, 0)], BARK[1]);
        g.panel(&[(19, 0), (23, s * 6), (29, s * 6), (24, s * 3)], BARK[1]);
        g.line((19, 0), (23, s * 5), BARK[2]);
        g.panel(
            &[(24, s * 5), (25, s * 10), (30, s * 10), (28, s * 6)],
            LEAF[1],
        );
        g.line((25, s * 6), (29, s * 9), LEAF[2]);
    }
    g.panel(&[(19, 0), (26, -2), (32, 1), (26, 2)], m[1]);
    g.line((22, 0), (29, 0), m[2]);
}

fn hive(g: &mut Grip, _: &Pose, m: Ramp) {
    for s in [-1, 1] {
        g.line((0, 0), (6, s * 5), m[2]);
        g.line((1, 0), (7, s * 5), m[1]);
    }
    for (u, w) in [(6, 5), (10, 7), (14, 8), (18, 6), (22, 4)] {
        g.panel(
            &[(u - 2, -w), (u + 1, -w), (u + 2, w), (u - 2, w)],
            GOLD_LEAF[1],
        );
        g.line((u - 2, -w), (u - 2, w), BARK[0]);
        g.line((u, -w), (u, -1), GOLD_LEAF[2]);
    }
    g.line((21, -5), (21, 5), m[1]);
    g.line((22, -5), (22, 2), m[2]);
    g.dot((12, 1), 3, BARK[0]);
    g.dot((12, 1), 2, INK);
}

fn mushrooms(g: &mut Grip, _: &Pose, m: Ramp) {
    shaft(g, BONE, m);
    for (u, v, r) in [(23, -6, 4), (28, 2, 8)] {
        g.panel(&[(18, -1), (u, v - 2), (u, v + 2), (18, 1)], BONE[1]);
        g.panel(
            &[
                (u - 2, v - r),
                (u + 3, v - r / 2),
                (u + 3, v + 2),
                (u - 2, v + r),
            ],
            PETAL[1],
        );
        g.line((u - 2, v - r), (u - 2, v + r), PETAL[0]);
        g.line((u - 1, v - r + 1), (u + 3, v - r / 2), PETAL[2]);
        g.dot((u, v), 1, BONE[2]);
    }
}

fn ember(c: &mut Canvas) {
    c.poly(
        &[(2, 13), (4, 5), (6, 8), (15, 2), (12, 9), (15, 8), (8, 15)],
        VIOLET[1],
    );
    c.oval((6, 11), 4, 4, VIOLET[2]);
    c.oval((6, 11), 3, 3, INK);
    c.line((4, 11), (8, 9), FIRE[1]);
}

fn stain(c: &mut Canvas) {
    for (x, y, r) in [(8, 11, 6), (4, 9, 3), (13, 13, 2)] {
        c.oval((x, y), r, 2, VIOLET[1]);
    }
    c.oval((8, 11), 4, 1, INK);
    c.poly(&[(9, 2), (6, 7), (8, 9), (11, 7)], VIOLET[2]);
}

fn eye(c: &mut Canvas) {
    c.poly(
        &[(1, 9), (6, 4), (11, 4), (16, 9), (10, 13), (6, 13)],
        VIOLET[1],
    );
    c.oval((8, 8), 4, 4, VIOLET[2]);
    c.oval((8, 8), 1, 4, INK);
    c.rect((6, 6), 2, 2, BONE[2]);
}

fn hollow(c: &mut Canvas) {
    // Four points driven into a hole.
    c.stamp(
        (1, 1),
        &[
            "....33333332....",
            ".....333332.....",
            "......3332......",
            ".......32.......",
            "3.....2222.....3",
            "33...220022...33",
            "333.22000022.333",
            "3333200000023333",
            "3322200000022222",
            "222.22000022.222",
            "22...220022...22",
            "2.....2222.....2",
            ".......32.......",
            "......3322......",
            ".....333222.....",
            "....33332222....",
        ],
        &[INK, VIOLET[0], VIOLET[1], VIOLET[2]],
    );
}

fn eclipse(c: &mut Canvas) {
    c.oval((8, 8), 7, 7, GOLD[1]);
    c.oval((9, 8), 6, 6, VIOLET[1]);
    c.oval((10, 7), 5, 5, INK);
    c.line((2, 6), (4, 4), GOLD[2]);
}

fn page(c: &mut Canvas) {
    c.poly(&[(2, 3), (9, 2), (6, 7), (8, 9), (3, 14)], BONE[2]);
    c.poly(
        &[(12, 3), (15, 4), (14, 15), (6, 14), (11, 9), (9, 7)],
        BONE[1],
    );
    c.line((4, 5), (6, 5), VIOLET[0]);
    c.line((10, 12), (13, 12), VIOLET[0]);
    c.line((5, 13), (9, 9), VIOLET[2]);
}

fn flock(c: &mut Canvas) {
    // One raven in front, two behind it.
    c.stamp(
        (1, 1),
        &[
            "2.....2.........",
            "32...22..2.....2",
            ".322222..32...22",
            "...22.....322222",
            "............22..",
            "................",
            "33............33",
            "333....44....333",
            "2333..3443..3332",
            ".23333322333332.",
            "..222333333222..",
            "....22233222....",
            "......2332......",
            ".....223322.....",
            "....22.22.22....",
        ],
        &[INK, VIOLET[0], VIOLET[1], VIOLET[2], GOLD[2]],
    );
}

fn sprout(c: &mut Canvas) {
    c.rect((8, 8), 2, 7, LEAF[1]);
    c.poly(&[(8, 10), (9, 5), (15, 2), (14, 8)], LEAF[2]);
    c.poly(&[(9, 12), (3, 10), (2, 5), (7, 7)], LEAF[1]);
    c.line((3, 6), (8, 11), LEAF[2]);
    c.oval((8, 14), 4, 1, GOLD[1]);
}

fn spore(c: &mut Canvas) {
    for (x, y, r) in [(4, 4, 2), (4, 12, 3), (11, 7, 5)] {
        c.oval((x, y), r, r, LEAF[1]);
        c.oval((x - 1, y - 1), r - 1, r - 1, LEAF[2]);
        c.rect((x - 1, y - 1), 2, 2, GOLD[2]);
    }
}

fn glade(c: &mut Canvas) {
    c.oval((8, 11), 7, 4, LEAF[1]);
    c.oval((8, 10), 5, 2, LEAF[2]);
    for (x, h) in [(5, 5), (8, 2), (11, 4)] {
        c.line((x, h), (x, 10), GOLD[2]);
    }
}

fn brambles(c: &mut Canvas) {
    for x in [3, 8, 13] {
        c.poly(
            &[(x - 2, 15), (x, 9), (x - 1, 2), (x + 2, 8), (x, 15)],
            LEAF[1],
        );
        c.line((x, 9), (x + 3, 5), LEAF[2]);
        c.line((x, 12), (x - 2, 9), GOLD[2]);
    }
}

fn oak(c: &mut Canvas) {
    c.poly(
        &[(2, 15), (7, 11), (6, 5), (11, 5), (10, 11), (15, 15)],
        BARK[2],
    );
    c.line((9, 8), (9, 14), BARK[0]);
    for (x, y) in [(5, 7), (12, 7), (8, 4)] {
        c.oval((x, y), 4, 3, LEAF[1]);
        c.oval((x - 1, y - 1), 2, 1, LEAF[2]);
    }
}

fn swarm(c: &mut Canvas) {
    for (x, y) in [(5, 6), (12, 5), (9, 13)] {
        c.oval((x - 1, y - 2), 2, 2, BONE[2]);
        c.oval((x, y), 3, 2, GOLD[1]);
        c.line((x, y - 2), (x, y + 2), INK);
        c.line((x + 2, y - 1), (x + 2, y + 1), BARK[0]);
    }
}

fn ring(c: &mut Canvas) {
    // Five caps around open ground, joined by a line of grass.
    c.oval((8, 9), 7, 5, LEAF[1]);
    c.oval((8, 9), 6, 4, INK);
    for (x, y) in [(7, 1), (1, 5), (13, 5), (3, 11), (11, 11)] {
        c.stamp(
            (x, y),
            &[".32.", "3222", ".54.", ".54."],
            &[INK, PETAL[0], PETAL[1], PETAL[2], BONE[1], BONE[2]],
        );
    }
}
