//! Maces and spears.
use super::{Grip, Group, Weapon, steel::outward};
use crate::{Point, characters::Pose, icons::Icon, paint::Canvas, palette::*};

pub const GROUP: Group = Group {
    weapons: &[
        Weapon {
            icon: BELL,
            angle: |p| p.blade,
            draw: bell,
        },
        Weapon {
            icon: ANVIL,
            angle: |p| p.blade,
            draw: anvil,
        },
        Weapon {
            icon: BANNER,
            angle: spear_angle,
            draw: banner,
        },
        Weapon {
            icon: HARPOON,
            angle: spear_angle,
            draw: harpoon,
        },
    ],
    spells: &[
        ("Toll", toll),
        ("Forging", forging),
        ("SpearTip", spear_tip),
        ("ShaftSweep", shaft_sweep),
        ("Vault", vault),
        ("Picket", picket),
        ("Standard", standard),
        ("BigCatch", big_catch),
    ],
};

fn shaft(g: &mut Grip, end: i32, metal: Ramp) {
    g.panel(&[(-6, -1), (end, -1), (end, 1), (-6, 1)], BARK[0]);
    g.line((-6, 0), (end, 0), BARK[1]);
    g.line((2, -1), (end, -1), BARK[2]);
    g.dot((-6, 0), 2, metal[0]);
    g.line((-7, -1), (-5, -1), metal[2]);
    for u in [end - 3, end - 1] {
        g.line((u, -1), (u, 1), metal[1]);
    }
}

fn bell(g: &mut Grip, p: &Pose, m: Ramp) {
    shaft(g, 11, m);
    g.panel(
        &[
            (9, -2),
            (12, -5),
            (17, -5),
            (21, -8),
            (21, 8),
            (17, 5),
            (12, 5),
            (9, 2),
        ],
        m[0],
    );
    g.panel(
        &[(10, -2), (13, -5), (17, -5), (20, -7), (20, 2), (11, 2)],
        m[1],
    );
    g.line((12, -3), (18, -3), m[2]);
    g.line((14, -5), (14, 5), TEAL[0]);
    g.line((15, -5), (15, 3), TEAL[2]);
    g.panel(&[(20, -8), (23, -8), (23, 8), (20, 8)], m[1]);
    g.line((20, -8), (20, 2), m[2]);
    g.line((23, -6), (23, 6), INK);
    let swing = p.wind.clamp(-3, 3);
    g.line((23, 0), (25, swing), STEEL[0]);
    g.dot((26, swing), 2, TEAL[1]);
    g.line((25, swing - 1), (26, swing - 1), TEAL[2]);
}

fn anvil(g: &mut Grip, _: &Pose, m: Ramp) {
    shaft(g, 15, m);
    // Narrow waist between the shoe and the long, one-sided horn.
    g.panel(
        &[
            (13, -6),
            (16, -6),
            (18, -3),
            (20, -4),
            (21, -8),
            (26, -8),
            (26, 12),
            (21, 6),
            (19, 3),
            (16, 5),
            (16, 6),
            (13, 6),
        ],
        STEEL[0],
    );
    g.panel(&[(21, -7), (25, -7), (25, 10), (21, 4)], STEEL[1]);
    g.panel(&[(24, -8), (26, -8), (26, 12), (24, 8)], m[1]);
    g.line((26, -8), (26, 5), m[2]);
    g.line((14, -6), (14, 6), m[1]);
    g.panel(&[(17, 0), (20, -2), (23, 0), (20, 2)], FIRE[0]);
    g.line((19, 0), (21, 0), FIRE[2]);
}

fn spear_angle(p: &Pose) -> i32 {
    if p.f == 21 {
        [53, 2, -24, -49, -68][p.d]
    } else {
        p.blade
    }
}

fn banner(g: &mut Grip, p: &Pose, m: Ramp) {
    let side = outward(p, g.angle);
    let at = |(u, v): Point| (u, v * side);
    let hem = 12 + p.wind / 2;
    g.panel(
        &[
            (15, 1),
            (22, 1),
            (21, 7),
            (23, hem),
            (17, hem - 3),
            (12, hem + 1),
            (15, 6),
        ]
        .map(at),
        RED[0],
    );
    g.panel(
        &[
            (16, 1),
            (22, 1),
            (20, 6),
            (22, hem - 2),
            (17, hem - 4),
            (14, hem - 1),
            (16, 5),
        ]
        .map(at),
        RED[1],
    );
    g.line(at((16, 2)), at((15, 8)), RED[2]);
    g.line(at((17, 4)), at((19, 7)), m[2]);
    g.line(at((19, 7)), at((21, 4)), m[2]);
    shaft(g, 23, m);
    g.panel(&[(22, 0), (25, -4), (32, 0), (25, 4)], m[0]);
    g.panel(&[(22, 0), (25, -4), (32, 0)], m[2]);
    g.line((24, 0), (30, 0), m[1]);
}

fn harpoon(g: &mut Grip, p: &Pose, m: Ramp) {
    shaft(g, 21, m);
    // A slack loop of line, on the side away from the face.
    let side = outward(p, g.angle);
    let at = |(u, v): Point| (u, v * side);
    let sag = 6 + p.wind / 2;
    g.line(at((5, 1)), at((8, sag)), TEAL[1]);
    g.line(at((8, sag)), at((13, sag)), TEAL[2]);
    g.line(at((13, sag)), at((18, 1)), TEAL[1]);
    g.panel(
        &[
            (19, -1),
            (23, -2),
            (20, -7),
            (28, -3),
            (32, 0),
            (25, 3),
            (18, 5),
            (22, 1),
            (19, 1),
        ],
        m[0],
    );
    g.panel(&[(21, -6), (28, -3), (32, 0), (25, 0)], m[1]);
    g.line((21, -6), (28, -3), m[2]);
    g.line((21, 3), (30, 0), m[1]);
    g.line((18, -2), (18, 2), TEAL[2]);
}

const BELL: Icon = (
    "WarBell",
    (
        [BARK, GOLD, TEAL],
        [
            "................",
            ".......6........",
            "......566..99...",
            ".......566.987..",
            "......8556687...",
            "......585566....",
            "......6585566...",
            ".....655585456..",
            ".....5555474455.",
            ".....555444744..",
            "....32444.......",
            "...321..........",
            "..321...........",
            ".321............",
            "651.............",
            "54..............",
        ],
    ),
);

const ANVIL: Icon = (
    "Anvil",
    (
        [STEEL, GOLD, FIRE],
        [
            "................",
            ".66666666666666.",
            ".65555555555555.",
            ".4333333332222..",
            ".422222222211...",
            "....2219811.....",
            ".....11971......",
            "....1222211.....",
            "...655555554....",
            "...444444444....",
            "......321.......",
            ".....321........",
            "....321.........",
            "...321..........",
            "..651...........",
            "..54............",
        ],
    ),
);

const BANNER: Icon = (
    "BannerSpear",
    (
        [BARK, STEEL, RED],
        [
            "...............6",
            "............6665",
            "..........666655",
            "..........66554.",
            "..........5544..",
            ".........654....",
            "........6579988.",
            ".......327888887",
            "......3217896687",
            ".....321.799887.",
            "....321..788887.",
            "...321...787.887",
            "..321...87....77",
            ".321............",
            "651.............",
            "54..............",
        ],
    ),
);

const HARPOON: Icon = (
    "Harpoon",
    (
        [BARK, STEEL, TEAL],
        [
            "..............66",
            ".......666666654",
            "........55566554",
            ".........466554.",
            ".........655554.",
            "........654.54..",
            ".......984..54..",
            "......398...4...",
            ".....321.8......",
            "....321..8......",
            "...321...8......",
            "..3219..87......",
            ".321.9887.......",
            "651...77........",
            "54..............",
            "................",
        ],
    ),
);

fn toll(c: &mut Canvas) {
    for (r, color) in [(7, TEAL[1]), (5, TEAL[2]), (3, GOLD[1])] {
        c.oval((8, 10), r, r - 1, color);
        c.oval((8, 10), r - 1, r - 2, INK);
    }
    c.poly(&[(7, 2), (9, 2), (10, 7), (12, 9), (4, 9), (6, 7)], GOLD[1]);
    c.line((7, 3), (6, 7), GOLD[2]);
    c.rect((7, 10), 3, 2, GOLD[2]);
}

fn forging(c: &mut Canvas) {
    for x in [2, 5, 11, 14] {
        c.line((8, 9), (x, if x == 5 || x == 11 { 2 } else { 5 }), FIRE[1]);
    }
    c.poly(
        &[(2, 9), (15, 9), (10, 12), (12, 15), (4, 15), (6, 12)],
        STEEL[1],
    );
    c.rect((2, 9), 14, 2, STEEL[2]);
    c.poly(&[(8, 4), (10, 8), (8, 11), (6, 8)], FIRE[2]);
}

fn spear_tip(c: &mut Canvas) {
    c.line((1, 11), (8, 4), TEAL[1]);
    c.line((6, 16), (13, 9), TEAL[2]);
    c.poly(&[(1, 15), (8, 7), (15, 2), (10, 10), (3, 16)], STEEL[1]);
    c.poly(&[(4, 7), (16, 1), (8, 9)], STEEL[2]);
    c.poly(&[(8, 9), (16, 1), (10, 13)], STEEL[0]);
}

fn shaft_sweep(c: &mut Canvas) {
    for (y, color) in [(8, TEAL[1]), (6, TEAL[2])] {
        c.oval((8, y), 7, 4, color);
        c.oval((8, y - 1), 7, 4, INK);
    }
    c.poly(&[(2, 14), (13, 5), (15, 7), (4, 16)], BARK[2]);
    c.line((4, 16), (15, 7), BARK[1]);
    c.line((11, 6), (14, 9), GOLD[2]);
}

fn vault(c: &mut Canvas) {
    c.poly(&[(1, 14), (4, 6), (9, 2), (14, 3), (8, 5), (5, 9)], TEAL[1]);
    c.line((4, 6), (9, 2), TEAL[2]);
    c.poly(&[(10, 1), (16, 3), (13, 8)], TEAL[2]);
    c.line((7, 6), (11, 15), GOLD[1]);
    c.line((8, 6), (12, 15), GOLD[2]);
    c.rect((8, 15), 8, 2, STEEL[1]);
}

fn picket(c: &mut Canvas) {
    for (x, y) in [(3, 6), (8, 2), (13, 5)] {
        c.poly(
            &[
                (x, y),
                (x + 2, y + 4),
                (x + 1, 14),
                (x - 1, 14),
                (x - 2, y + 4),
            ],
            STEEL[1],
        );
        c.line((x, y), (x - 1, y + 5), STEEL[2]);
        c.rect((x - 1, 10), 3, 2, BARK[2]);
    }
    c.rect((1, 13), 15, 2, ROCK[1]);
    c.line((2, 13), (11, 13), ROCK[2]);
}

fn standard(c: &mut Canvas) {
    c.oval((8, 14), 7, 2, RED[1]);
    c.oval((8, 14), 5, 1, INK);
    c.rect((5, 2), 2, 13, GOLD[1]);
    c.line((5, 1), (5, 13), GOLD[2]);
    c.poly(
        &[(7, 3), (10, 2), (16, 4), (13, 6), (16, 10), (10, 8), (7, 9)],
        RED[1],
    );
    c.line((7, 3), (10, 2), RED[2]);
    c.line((8, 5), (10, 7), GOLD[2]);
    c.line((10, 7), (12, 4), GOLD[2]);
}

fn big_catch(c: &mut Canvas) {
    c.oval((6, 11), 5, 4, TEAL[1]);
    c.oval((6, 11), 3, 3, INK);
    c.line((2, 14), (12, 4), TEAL[2]);
    c.poly(&[(5, 3), (16, 1), (13, 12), (11, 6)], STEEL[1]);
    c.line((5, 3), (16, 1), STEEL[2]);
    c.line((11, 6), (16, 1), STEEL[2]);
    c.poly(&[(1, 16), (2, 10), (7, 15)], GOLD[2]);
}
