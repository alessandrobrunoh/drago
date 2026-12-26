//! Daggers and bows.
use super::{Grip, Group, Weapon};
use crate::{characters::Pose, paint::Canvas, palette::*};

pub const GROUP: Group = Group {
    weapons: &[
        Weapon {
            icon: (
                "Fangs",
                (
                    [BONE, STEEL, RED],
                    [
                        "..33........33..",
                        "..232......232..",
                        "..2321....1232..",
                        "..1332....2321..",
                        "...2321..1232...",
                        "...1332..2321...",
                        "....23211232....",
                        "...6653223566...",
                        "....45622654....",
                        ".....855558.....",
                        "....887..788....",
                        "...987....789...",
                        "..685......586..",
                        "..54........45..",
                        "................",
                        "................",
                    ],
                ),
            ),
            angle: |p| p.blade,
            draw: fangs,
        },
        Weapon {
            icon: (
                "Thorn",
                (
                    [TEAL, STEEL, PETAL],
                    [
                        "..............33",
                        "............3332",
                        "..........33321.",
                        ".......2.33321..",
                        ".......233321...",
                        ".......332211...",
                        ".....23322122...",
                        "...6523221..1...",
                        "....65321.......",
                        "...89655........",
                        "..897.456.......",
                        ".897....4.......",
                        "657.............",
                        "54..............",
                        "................",
                        "................",
                    ],
                ),
            ),
            angle: |p| p.blade,
            draw: thorn,
        },
        Weapon {
            icon: (
                "Shears",
                (
                    [STEEL, BRONZE, RED],
                    [
                        "..3..........3..",
                        "..33........33..",
                        "..232......232..",
                        "...232....232...",
                        "...1332..2331...",
                        "....13211231....",
                        ".....136632.....",
                        "......6554......",
                        ".....854458.....",
                        "...9887..7889...",
                        "..98.78..87.89..",
                        ".98..87..78..89.",
                        ".87..87..78..78.",
                        ".78587....78587.",
                        "..777......777..",
                        "................",
                    ],
                ),
            ),
            angle: |p| p.blade,
            draw: shears,
        },
        Weapon {
            icon: (
                "BoneBow",
                (
                    [BONE, STEEL, RED],
                    [
                        "..65............",
                        "..453332........",
                        "...1.12332......",
                        "...1....233..3..",
                        "...1.....23332..",
                        "...1......651...",
                        "...1......487...",
                        "...1.......87...",
                        "...1.......87...",
                        "...1......487...",
                        "...1......651...",
                        "...1.....23332..",
                        "...1....233..2..",
                        "...1.12332......",
                        "..453332........",
                        "..65............",
                    ],
                ),
            ),
            angle: bow_angle,
            draw: bone_bow,
        },
        Weapon {
            icon: (
                "HuntingHarp",
                (
                    [TEAL, STEEL, GOLD],
                    [
                        ".65.......333...",
                        ".4533333332232..",
                        "..722212222.21..",
                        "..7.7.7.7..32...",
                        "..7.7.7.7..65...",
                        "..7.7.7.7..54...",
                        "..7.7.7.7..32...",
                        "..7.7.7.7..232..",
                        "..7.7.7.7...32..",
                        "..7.7.7.7..332..",
                        "..7.7.7.7.3321..",
                        "..7.7.7.73321...",
                        "..7.7.733221....",
                        "..7.733221......",
                        ".653321.........",
                        ".451............",
                    ],
                ),
            ),
            angle: bow_angle,
            draw: hunting_harp,
        },
    ],
    spells: &[
        ("Prick", prick),
        ("TwinCut", twin_cut),
        ("SmokeStep", smoke_step),
        ("DustThrow", dust_throw),
        ("DoubleBite", double_bite),
        ("SideThorn", side_thorn),
        ("CleanCut", clean_cut),
        ("RibShot", rib_shot),
        ("Chord", chord),
    ],
};

fn fangs(g: &mut Grip, p: &Pose, metal: Ramp) {
    for (hand, side) in [(1, -1), (0, 1)] {
        g.at = p.hands[hand];
        g.angle = p.blade + side * if (56..62).contains(&p.f) { 5 } else { 23 };
        if p.f == 58 + hand * 2 {
            g.panel(&[(4, -2), (21, 0), (4, 2)], BONE[2]);
        }
        g.line((-4, 0), (4, 0), RED[1]);
        g.dot((-4, 0), 1, metal[1]);
        g.panel(&[(3, -2), (9, -2), (14, 3), (8, 1), (3, 2)], BONE[1]);
        g.panel(&[(3, -2), (9, -2), (14, 3), (8, 0), (3, 0)], BONE[2]);
        g.panel(&[(2, -4), (5, -2), (4, 3), (2, 4)], metal[1]);
        g.line((2, -3), (4, -2), metal[2]);
    }
}

fn thorn(g: &mut Grip, _: &Pose, metal: Ramp) {
    g.line((-5, 0), (5, 0), PETAL[1]);
    g.dot((-4, 0), 1, metal[2]);
    g.panel(&[(3, -2), (18, 0), (3, 2)], TEAL[1]);
    for side in [-1, 1] {
        g.panel(&[(7, 0), (6, 4 * side), (12, 0)], TEAL[1]);
        g.line((3, 0), (4, 4 * side), metal[1]);
    }
    g.line((4, -1), (18, 0), TEAL[2]);
    g.dot((4, 0), 1, metal[2]);
}

fn shears(g: &mut Grip, p: &Pose, metal: Ramp) {
    let gap = match p.f {
        58 | 60 => 1,
        57 | 59 => 8,
        _ => 5,
    };
    for s in [-1, 1] {
        g.dot((-2, 3 * s), 3, RED[1]);
        g.dot((-2, 3 * s), 1, INK);
        g.panel(&[(0, 4 * s), (5, -2 * s), (17, -gap * s), (6, s)], STEEL[1]);
        g.line((5, 0), (17, -gap * s), STEEL[2]);
    }
    g.dot((5, 0), 2, metal[0]);
    g.dot((5, -1), 1, metal[2]);
}

fn bow_angle(p: &Pose) -> i32 {
    if (27..33).contains(&p.f) {
        [80, 28, 0, -28, -52][p.d]
    } else {
        [-199, -213, -19, -22, -25][p.d]
    }
}

fn string(g: &mut Grip, p: &Pose, metal: Ramp, back: i32) {
    let drawing = (27..31).contains(&p.f);
    let nock = if drawing {
        p.hands[1]
    } else {
        g.point((back, 0))
    };
    for s in [-1, 1] {
        let tip = (back, 14 * s);
        let end = g.point(tip);
        g.c.line(end, nock, BONE[1]);
        g.dot(tip, 1, metal[2]);
    }
    if drawing {
        let reach = 13 - (p.f as i32 - 27) * 2;
        let tip = g.point((reach, 0));
        g.c.line(nock, tip, BONE[2]);
        g.panel(&[(reach, 0), (reach - 4, -2), (reach - 4, 2)], STEEL[2]);
    }
}

fn bone_bow(g: &mut Grip, p: &Pose, metal: Ramp) {
    g.line((0, -5), (0, 5), RED[1]);
    for s in [-1, 1] {
        g.panel(
            &[
                (-1, 4 * s),
                (-2, 9 * s),
                (-8, 14 * s),
                (-3, 13 * s),
                (2, 9 * s),
                (5, 10 * s),
                (1, 4 * s),
            ],
            BONE[1],
        );
        g.line((-7, 14 * s), (1, 8 * s), BONE[2]);
        g.line((1, 8 * s), (5, 10 * s), BONE[2]);
        g.dot((0, 5 * s), 2, metal[1]);
        g.line((-1, 5 * s), (1, 5 * s), metal[2]);
    }
    string(g, p, metal, -8);
}

fn hunting_harp(g: &mut Grip, p: &Pose, metal: Ramp) {
    for (x, y) in [(-8, 13), (-5, 11), (-2, 8)] {
        g.line((x, -13), (x, y), GOLD[1]);
    }
    g.panel(
        &[
            (-11, -14),
            (3, -16),
            (5, -12),
            (1, -8),
            (2, 6),
            (-3, 12),
            (-11, 14),
            (-2, 7),
            (-1, -11),
        ],
        TEAL[1],
    );
    g.line((-10, -14), (3, -16), TEAL[2]);
    g.line((-10, 14), (1, 6), TEAL[2]);
    g.dot((3, -13), 2, metal[2]);
    g.line((0, -5), (0, 5), metal[1]);
    string(g, p, metal, -11);
}

fn prick(c: &mut Canvas) {
    c.oval((12, 5), 4, 4, RED[0]);
    c.oval((12, 5), 2, 2, RED[2]);
    c.poly(&[(1, 13), (14, 3), (5, 16)], STEEL[1]);
    c.line((1, 13), (14, 3), STEEL[2]);
}

fn twin_cut(c: &mut Canvas) {
    for x in [1, 6] {
        c.poly(&[(x, 16), (x + 2, 7), (x + 10, 1), (x + 5, 9)], TEAL[1]);
        c.line((x + 2, 7), (x + 10, 1), STEEL[2]);
        c.line((x, 16), (x + 2, 7), TEAL[2]);
    }
}

fn smoke_step(c: &mut Canvas) {
    for (x, y, r) in [(4, 12, 3), (8, 10, 4), (10, 6, 3)] {
        c.oval((x, y), r, r, NIGHT[2]);
        c.oval((x - 1, y - 1), r - 1, r - 1, STEEL[1]);
    }
    c.poly(
        &[(2, 15), (12, 5), (9, 4), (16, 1), (15, 9), (13, 7)],
        VIOLET[2],
    );
}

fn dust_throw(c: &mut Canvas) {
    c.poly(&[(1, 7), (7, 2), (12, 3), (16, 7), (9, 11)], BONE[2]);
    c.oval((9, 6), 3, 3, TEAL[0]);
    c.rect((8, 4), 2, 4, INK);
    for (x, y) in [(2, 14), (5, 12), (9, 10), (13, 7), (4, 7), (12, 13)] {
        c.rect((x, y), 3, 2, GOLD[1]);
        c.line((x, y), (x + 1, y), GOLD[2]);
    }
}

fn double_bite(c: &mut Canvas) {
    c.poly(&[(1, 2), (16, 2), (14, 6), (3, 6)], RED[1]);
    for x in [3, 10] {
        c.poly(&[(x, 5), (x + 4, 5), (x + 1, 15)], BONE[1]);
        c.line((x, 5), (x + 1, 15), BONE[2]);
    }
    c.rect((8, 10), 2, 6, TEAL[2]);
    c.rect((6, 12), 6, 2, TEAL[2]);
}

fn side_thorn(c: &mut Canvas) {
    c.oval((11, 9), 5, 7, RED[0]);
    c.oval((12, 9), 4, 5, RED[1]);
    c.poly(
        &[(1, 6), (6, 7), (4, 3), (15, 9), (4, 13), (6, 10), (1, 11)],
        TEAL[1],
    );
    c.line((4, 3), (15, 9), TEAL[2]);
    c.line((1, 8), (15, 9), STEEL[2]);
}

fn clean_cut(c: &mut Canvas) {
    for x in [3, 8, 13] {
        c.rect((x, 2), 2, 13, GOLD[1]);
        c.rect((x, 2), 1, 13, GOLD[2]);
    }
    c.poly(&[(1, 9), (16, 3), (16, 9), (1, 15)], INK);
    c.poly(&[(1, 10), (16, 5), (5, 12), (1, 12)], STEEL[2]);
}

fn rib_shot(c: &mut Canvas) {
    for (x, y) in [(2, 8), (5, 4), (9, 2), (12, 4), (15, 8)] {
        c.line((8, 15), (x, y), BONE[1]);
        c.poly(&[(x, y - 1), (x - 1, y + 2), (x + 1, y + 2)], BONE[2]);
    }
    c.rect((6, 13), 5, 3, RED[1]);
}

fn chord(c: &mut Canvas) {
    for x in [1, 6, 11] {
        c.poly(
            &[(x, 1), (x + 5, 7), (x + 5, 10), (x, 16), (x + 2, 9)],
            TEAL[1],
        );
        c.line((x, 1), (x + 5, 7), GOLD[2]);
        c.line((x + 5, 10), (x, 16), TEAL[2]);
    }
}
