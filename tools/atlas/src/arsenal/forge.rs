//! Crossbows and fire.
use super::{Grip, Group, Weapon};
use crate::{characters::Pose, paint::Canvas, palette::*};

pub const GROUP: Group = Group {
    weapons: &[
        Weapon {
            icon: (
                "Crossbow",
                (
                    [BARK, STEEL, TEAL],
                    [
                        "................",
                        ".....65.....66..",
                        "....654....665..",
                        "...65.54..654...",
                        "..65...54654....",
                        "..4....3654.....",
                        "..4...36554.....",
                        "..4..3871.54....",
                        "..4.3871...54...",
                        "..43871.....54..",
                        "..322144444465..",
                        ".3321......65...",
                        ".321......65....",
                        ".21.............",
                        "................",
                        "................",
                    ],
                ),
            ),
            angle: |p| p.blade,
            draw: crossbow,
        },
        Weapon {
            icon: (
                "Nailer",
                (
                    [BARK, STEEL, RED],
                    [
                        "................",
                        "........66..66..",
                        ".....66.54.654..",
                        "..66.54.54.54...",
                        "..54.54.546666..",
                        "..546666665554..",
                        ".6665555544444..",
                        ".65549997666554.",
                        ".44498887444444.",
                        "...32887566654..",
                        "..33217444444...",
                        "..321...........",
                        ".3321...........",
                        ".321............",
                        "..1.............",
                        "................",
                    ],
                ),
            ),
            angle: |p| p.blade,
            draw: nailer,
        },
        Weapon {
            icon: (
                "Bellows",
                (
                    [LEATHER, STEEL, FIRE],
                    [
                        "................",
                        "................",
                        ".33.............",
                        ".2323366........",
                        "...2325566......",
                        "..3213215566....",
                        ".32132132155666.",
                        ".21221221778995.",
                        ".12112111778884.",
                        "..2122121155444.",
                        "...121215554....",
                        ".232335554......",
                        ".2211144........",
                        "................",
                        "................",
                        "................",
                    ],
                ),
            ),
            angle: |p| p.blade,
            draw: bellows,
        },
        Weapon {
            icon: (
                "Brazier",
                (
                    [OBSIDIAN, STEEL, FIRE],
                    [
                        ".......88.......",
                        "......887...7...",
                        "...7.8987..78...",
                        "..78789987787...",
                        "..78899988887...",
                        "..78999999877...",
                        ".6666665555554..",
                        ".5555554444444..",
                        "..32522522521...",
                        "...325252521....",
                        "....3225211.....",
                        ".....66554......",
                        "......321.......",
                        "......321.......",
                        "......554.......",
                        "................",
                    ],
                ),
            ),
            angle: upright,
            draw: brazier,
        },
        Weapon {
            icon: (
                "LavaLantern",
                (
                    [OBSIDIAN, STEEL, FIRE],
                    [
                        "......6665......",
                        ".....65..54.....",
                        ".....54..54.....",
                        "....36666542....",
                        "...3322222111...",
                        "..665555555544..",
                        "...52.77..14....",
                        "...527887.14....",
                        "...528988714....",
                        "...529998814....",
                        "...528899814....",
                        "...527888714....",
                        "..665555555544..",
                        "....32222111....",
                        "......5544......",
                        "................",
                    ],
                ),
            ),
            angle: upright,
            draw: lantern,
        },
    ],
    spells: &[
        ("Quarrel", quarrel),
        ("BarbedQuarrel", barbed),
        ("Recoil", recoil),
        ("Snare", snare),
        ("SiegeQuarrel", siege),
        ("NailStorm", storm),
        ("ForgeGust", gust),
        ("EmberShower", shower),
        ("BrokenLantern", broken),
    ],
};

fn upright(p: &Pose) -> i32 {
    match p.f {
        0..=13 | 33..=39 => -90 + p.wind,
        68..=74 => -90 + [-8, 0, -13, 16, -18, 12, 0][p.f - 68],
        _ => p.blade,
    }
}

fn stock(g: &mut Grip, metal: Ramp) {
    g.panel(&[(-8, -2), (13, -2), (13, 2), (-4, 2), (-8, 4)], BARK[0]);
    g.line((-8, -2), (12, -2), BARK[2]);
    g.line((-7, -1), (12, -1), BARK[1]);
    g.line((-7, 0), (12, 0), BARK[1]);
    g.line((-6, -2), (-6, 3), metal[1]);
    g.dot((2, 0), 1, metal[2]);
}

fn crossbow(g: &mut Grip, p: &Pose, metal: Ramp) {
    let loose = (65..=67).contains(&p.f);
    for s in [-1, 1] {
        g.line((7, s * 12), (if loose { 10 } else { 0 }, 0), BONE[1]);
        g.panel(&[(7, s * 12), (13, s * 7), (16, 0), (12, 0)], metal[0]);
        g.line((7, s * 12), (14, s * 4), metal[1]);
        g.line((13, s * 7), (16, 0), metal[2]);
        g.dot((7, s * 12), 1, TEAL[2]);
    }
    stock(g, metal);
    g.line((3, 0), (16, 0), INK);
    if !loose {
        g.line((0, 0), (19, 0), STEEL[2]);
        g.panel(&[(16, -2), (21, 0), (16, 2)], STEEL[1]);
        g.line((16, -2), (21, 0), STEEL[2]);
    }
}

fn nailer(g: &mut Grip, p: &Pose, metal: Ramp) {
    stock(g, metal);
    for i in 0..3 {
        let u = 4 + 4 * i;
        let v = if p.f == 65 + i as usize { -6 } else { -9 };
        g.line((u, v), (u, -2), STEEL[1]);
        g.line((u - 1, v), (u + 1, v), STEEL[2]);
        let rail = (i - 1) * 3;
        g.line((4, rail), (19 - i, rail), metal[1]);
        g.line((4, rail - 1), (19 - i, rail - 1), metal[2]);
        g.line((4, rail + 1), (19 - i, rail + 1), metal[0]);
    }
    g.dot((7, 0), 5, metal[0]);
    g.dot((7, -1), 4, RED[0]);
    g.dot((7, -1), 3, RED[1]);
    g.dot((6, -2), 1, metal[2]);
}

fn bellows(g: &mut Grip, p: &Pose, metal: Ramp) {
    let width = match p.f {
        62..=67 => [7, 8, 9, 3, 4, 6][p.f - 62],
        _ => 7,
    };
    g.panel(
        &[(-3, 0), (2, -width), (15, -2), (15, 2), (2, width)],
        LEATHER[0],
    );
    for s in [-1, 1] {
        for i in 0..3 {
            let u = 2 + i * 4;
            let v = s * (width - (width - 2) * i / 3);
            g.panel(&[(u, v), (u + 4, 0), (u - 2, 0)], LEATHER[1]);
            g.line((u, v), (u - 2, 0), LEATHER[2]);
        }
        g.line((-5, s * width), (2, s * width), BARK[2]);
        g.line((2, s * width), (15, s * 2), metal[1]);
        g.line((15, s * 2), (22, s), metal[2]);
    }
    g.line((15, 0), (22, 0), FIRE[1]);
    g.dot((15, 0), 2, metal[1]);
    g.dot((15, -1), 1, metal[2]);
}

fn brazier(g: &mut Grip, p: &Pose, metal: Ramp) {
    g.line((-5, 0), (10, 0), OBSIDIAN[1]);
    g.line((-5, -1), (10, -1), metal[1]);
    g.dot((-5, 0), 2, metal[0]);
    g.panel(&[(6, -3), (13, -9), (13, 9), (6, 3)], OBSIDIAN[1]);
    for v in [-6, 0, 6] {
        g.line((7, v / 2), (13, v), metal[1]);
        let tip = 24 - v.abs() / 2 + p.wind / 2;
        g.panel(
            &[(13, v - 3), (tip, v + 1), (17, v + 3), (13, v + 3)],
            FIRE[0],
        );
        g.panel(&[(13, v - 2), (tip - 2, v), (13, v + 2)], FIRE[1]);
        g.line((14, v), (17, v), FIRE[2]);
    }
    g.line((12, -9), (12, 9), metal[1]);
    g.line((13, -9), (13, 9), metal[2]);
}

fn lantern(g: &mut Grip, p: &Pose, metal: Ramp) {
    // The cage hangs below the fist; the lava lags behind the shake.
    for s in [-1, 1] {
        g.line((1, 0), (-3, s * 4), metal[2]);
        g.line((-3, s * 4), (-6, s * 4), metal[1]);
    }
    g.panel(
        &[
            (-5, -4),
            (-8, -6),
            (-19, -6),
            (-22, 0),
            (-19, 6),
            (-8, 6),
            (-5, 4),
        ],
        OBSIDIAN[1],
    );
    g.panel(
        &[(-18, -4), (-12, -4), (-9, p.wind), (-13, 4), (-18, 4)],
        FIRE[0],
    );
    g.panel(&[(-17, -3), (-11, p.wind), (-16, 3)], FIRE[1]);
    g.dot((-15, -1), 1, FIRE[2]);
    for v in [-5, 5] {
        g.line((-8, v), (-19, v), metal[1]);
    }
    for u in [-8, -19] {
        g.line((u, -7), (u, 7), metal[1]);
        g.line((u + 1, -7), (u + 1, 5), metal[2]);
    }
}

fn field(c: &mut Canvas, ramp: Ramp) {
    c.rect((1, 1), 16, 16, ramp[0]);
    c.poly(&[(1, 1), (12, 1), (1, 12)], NIGHT[1]);
    c.poly(&[(16, 7), (16, 16), (7, 16)], INK);
}

fn quarrel(c: &mut Canvas) {
    field(c, TEAL);
    c.poly(&[(2, 13), (11, 4), (13, 6), (4, 15)], BARK[1]);
    c.line((2, 13), (11, 4), BARK[2]);
    c.poly(&[(7, 5), (15, 2), (12, 10)], STEEL[1]);
    c.poly(&[(7, 5), (15, 2), (10, 7)], STEEL[2]);
    c.line((2, 10), (6, 6), TEAL[2]);
    c.line((7, 15), (11, 11), TEAL[2]);
}

fn barbed(c: &mut Canvas) {
    field(c, MEMBRANE);
    c.poly(&[(2, 13), (12, 3), (14, 5), (4, 15)], STEEL[1]);
    for i in [0, 5] {
        c.poly(
            &[(4 + i, 8 - i), (10 + i, 2.max(8 - i)), (4 + i, 13 - i)],
            RED[2],
        );
        c.poly(&[(4 + i, 13 - i), (10 + i, 7 - i), (9 + i, 14 - i)], RED[1]);
        c.line((4 + i, 8 - i), (10 + i, 7 - i), STEEL[2]);
    }
}

fn recoil(c: &mut Canvas) {
    field(c, GRANITE);
    for x in [2, 8] {
        c.poly(&[(x, 2), (x + 7, 8), (x, 15), (x + 3, 8)], STEEL[1]);
        c.line((x, 2), (x + 7, 8), STEEL[2]);
    }
    c.line((1, 8), (5, 8), FIRE[2]);
    c.line((1, 9), (4, 9), FIRE[1]);
}

fn snare(c: &mut Canvas) {
    field(c, BARK);
    c.oval((8, 9), 7, 6, STEEL[1]);
    c.oval((8, 9), 5, 4, INK);
    for x in [4, 8, 12] {
        c.poly(&[(x - 2, 4), (x + 1, 4), (x, 8)], STEEL[2]);
        c.poly(&[(x - 1, 13), (x + 2, 13), (x, 10)], STEEL[1]);
    }
    c.rect((1, 8), 3, 3, GOLD[1]);
    c.rect((13, 8), 3, 3, GOLD[1]);
}

fn siege(c: &mut Canvas) {
    field(c, GRANITE);
    c.rect((1, 7), 12, 4, BARK[1]);
    c.line((1, 7), (12, 7), BARK[2]);
    for x in [3, 6] {
        c.rect((x, 5), 2, 8, GOLD[1]);
        c.rect((x, 5), 2, 2, GOLD[2]);
    }
    c.poly(&[(9, 2), (16, 8), (9, 15)], STEEL[1]);
    c.poly(&[(9, 2), (16, 8), (9, 8)], STEEL[2]);
}

fn storm(c: &mut Canvas) {
    field(c, BLUE);
    for (x, y) in [(2, 6), (3, 12), (9, 14)] {
        c.line((x, y), (x + 5, y - 5), STEEL[2]);
        c.line((x + 1, y + 1), (x + 5, y - 4), STEEL[1]);
        c.line((x - 1, y - 1), (x + 2, y + 2), RED[2]);
        c.line((x, y - 1), (x + 2, y + 1), STEEL[2]);
    }
}

fn gust(c: &mut Canvas) {
    field(c, MEMBRANE);
    c.poly(
        &[
            (1, 7),
            (15, 2),
            (11, 7),
            (16, 8),
            (11, 10),
            (15, 15),
            (1, 10),
        ],
        FIRE[0],
    );
    c.poly(
        &[(1, 8), (12, 4), (8, 8), (13, 8), (8, 9), (12, 13), (1, 9)],
        FIRE[1],
    );
    c.poly(&[(1, 7), (10, 8), (1, 10)], FIRE[2]);
    c.rect((1, 6), 3, 6, STEEL[1]);
    c.line((1, 6), (3, 6), STEEL[2]);
}

fn shower(c: &mut Canvas) {
    field(c, OBSIDIAN);
    for (x, y) in [(3, 10), (8, 14), (13, 9)] {
        c.poly(&[(x - 2, y), (x + 3, y - 8), (x + 2, y)], FIRE[0]);
        c.oval((x, y), 2, 2, FIRE[1]);
        c.line((x - 1, y), (x + 1, y - 3), FIRE[2]);
    }
}

fn broken(c: &mut Canvas) {
    field(c, OBSIDIAN);
    c.oval((8, 4), 3, 3, GOLD[1]);
    c.oval((8, 4), 2, 2, INK);
    c.rect((3, 4), 11, 2, GOLD[2]);
    c.rect((3, 13), 11, 2, GOLD[1]);
    for x in [4, 12] {
        c.line((x, 5), (x, 13), GOLD[1]);
    }
    c.poly(
        &[
            (1, 7),
            (7, 8),
            (10, 4),
            (9, 9),
            (16, 7),
            (10, 11),
            (7, 16),
            (7, 11),
        ],
        FIRE[1],
    );
    c.line((10, 4), (7, 9), FIRE[2]);
    c.line((7, 9), (10, 9), FIRE[2]);
    c.line((10, 9), (7, 14), FIRE[2]);
}
