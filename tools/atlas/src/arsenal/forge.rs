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
            angle: carried,
            draw: crossbow,
        },
        Weapon {
            icon: (
                "Nailer",
                (
                    [BARK, STEEL, RED],
                    [
                        "................",
                        ".666.666.666....",
                        "..5...5...5.....",
                        "..5...5...5.....",
                        ".333333333336566",
                        "33222222222265..",
                        "3222299922226566",
                        "32119888921165..",
                        "3211988881116566",
                        "32.47888774.....",
                        "21..477774......",
                        "21...4444.......",
                        "1...............",
                        "................",
                        "................",
                        "................",
                    ],
                ),
            ),
            angle: carried,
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
            angle: folded,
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
            angle: leaning,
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
            angle: hanging,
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
        ("DoubleLatch", latch),
        ("FlareBolt", flare),
        ("Pavise", pavise),
        ("HotOil", oil),
        ("Spark", spark),
        ("EmberMantle", mantle),
        ("FlareUp", flare_up),
        ("FireLeap", leap),
    ],
};

/// Carried low, with the wide end away from the face.
fn carried(p: &Pose) -> i32 {
    match (p.d, p.f) {
        (0 | 1, 0..=13 | 33..=39) => -150 + p.wind * 2,
        // Lower when the running arm swings back, close to the face.
        (2, 6..=13) => (p.blade + 35).max(-20),
        (2, 0..=5 | 33..=39) => -20 + p.wind * 2,
        _ => p.blade,
    }
}

/// Bellows are narrow at the tip, so they can stand more upright.
fn folded(p: &Pose) -> i32 {
    match (p.d, p.f) {
        (0 | 1, 0..=13 | 33..=39) => -124 + p.wind * 2,
        _ => p.blade,
    }
}

const SHAKE: [i32; 7] = [-8, 0, -13, 16, -18, 12, 0];

/// The bowl leans out, away from the face.
fn leaning(p: &Pose) -> i32 {
    let lean = [-115, -117, -56, -66, -68][p.d];
    match p.f {
        6..=13 if p.d == 2 => p.blade.max(lean),
        0..=13 | 21 | 33..=39 => lean + p.wind,
        68..=74 => lean + SHAKE[p.f - 68] / 2,
        _ => p.blade,
    }
}

/// Upside down, since the lantern hangs from the fist.
fn hanging(p: &Pose) -> i32 {
    // Turns that carry it forward, or out from the body.
    let ahead = [0, -25, -40, -40, -10][p.d];
    let out = [12, 12, -12, -16, -16][p.d];
    -90 + match p.f {
        21..=26 => ahead * [0, -1, -2, 4, 3, 1][p.f - 21] / 4,
        68..=74 => out + SHAKE[p.f - 68],
        42..=48 => 0,
        _ => p.wind,
    }
}

fn stock(g: &mut Grip, p: &Pose, metal: Ramp) {
    // Aimed at who looks, the butt is foreshortened and leaves the face free.
    let butt = if p.d == 0 && (62..68).contains(&p.f) {
        -4
    } else {
        -8
    };
    g.panel(
        &[(butt, -2), (13, -2), (13, 2), (butt + 4, 2), (butt, 4)],
        BARK[0],
    );
    g.line((butt, -2), (12, -2), BARK[2]);
    g.line((butt + 1, -1), (12, -1), BARK[1]);
    g.line((butt + 1, 0), (12, 0), BARK[1]);
    g.line((butt + 2, -2), (butt + 2, 3), metal[1]);
}

fn crossbow(g: &mut Grip, p: &Pose, metal: Ramp) {
    let loose = (65..=67).contains(&p.f);
    for s in [-1, 1] {
        g.line((7, s * 12), (if loose { 7 } else { 0 }, 0), BONE[1]);
        g.panel(&[(7, s * 12), (13, s * 7), (16, 0), (12, 0)], metal[0]);
        g.line((7, s * 12), (14, s * 4), metal[1]);
        g.line((13, s * 7), (16, 0), metal[2]);
        g.dot((7, s * 12), 1, TEAL[2]);
    }
    stock(g, p, metal);
    g.line((3, 0), (16, 0), INK);
    if !loose {
        g.line((0, 0), (19, 0), STEEL[2]);
        g.panel(&[(16, -2), (21, 0), (16, 2)], STEEL[1]);
        g.line((16, -2), (21, 0), STEEL[2]);
    }
}

fn nailer(g: &mut Grip, p: &Pose, metal: Ramp) {
    stock(g, p, metal);
    // The nails stand on top, whichever side it points to.
    let is_left = p.d < 2 && matches!(p.f, 0..=13 | 33..=39);
    let top = if is_left { 1 } else { -1 };
    for i in 0..3 {
        let is_shot = p.f == 65 + i as usize;
        let u = 4 + 4 * i;
        let v = top * if is_shot { 6 } else { 9 };
        g.line((u, v), (u, 2 * top), STEEL[1]);
        g.line((u - 1, v), (u + 1, v), STEEL[2]);
        let rail = (i - 1) * 3;
        g.line((4, rail), (17, rail), metal[1]);
        g.line((4, rail - 1), (17, rail - 1), metal[2]);
        g.line((4, rail + 1), (17, rail + 1), metal[0]);
        // A point looks out of each barrel until it is shot.
        if !is_shot {
            g.line((18, rail), (21, rail), STEEL[2]);
        }
    }
    g.line((15, -4), (15, 4), STEEL[0]);
    g.line((14, -4), (14, 4), STEEL[1]);
    g.dot((7, 0), 5, metal[0]);
    g.dot((7, 0), 4, RED[0]);
    g.dot((7, 0), 3, RED[1]);
    g.line((5, -1), (7, -1), RED[2]);
}

fn bellows(g: &mut Grip, p: &Pose, metal: Ramp) {
    let width = match p.f {
        62..=67 => [7, 8, 8, 3, 4, 6][p.f - 62],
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
        g.line((-4, s * width), (2, s * width), BARK[2]);
        g.line((2, s * width), (15, s * 2), metal[1]);
    }
    g.panel(&[(13, -3), (15, -3), (15, 3), (13, 3)], metal[0]);
    g.panel(&[(15, -2), (22, -1), (22, 1), (15, 2)], metal[1]);
    g.line((15, -1), (20, -1), metal[2]);
    g.line((21, 0), (22, 0), FIRE[2]);
}

fn brazier(g: &mut Grip, p: &Pose, metal: Ramp) {
    g.line((-5, 0), (10, 0), OBSIDIAN[1]);
    g.line((-5, -1), (10, -1), metal[1]);
    g.dot((-5, 0), 1, metal[0]);
    g.panel(&[(6, -3), (13, -7), (13, 7), (6, 3)], OBSIDIAN[1]);
    for v in [-5, 0, 5] {
        g.line((7, v / 2), (13, v), metal[1]);
        let tip = 24 - v.abs() / 2 + p.wind / 2;
        g.panel(
            &[(13, v - 3), (tip, v + 1), (17, v + 3), (13, v + 3)],
            FIRE[0],
        );
        g.panel(&[(13, v - 2), (tip - 2, v), (13, v + 2)], FIRE[1]);
        g.line((14, v), (17, v), FIRE[2]);
    }
    g.line((12, -7), (12, 7), metal[1]);
    g.line((13, -7), (13, 7), metal[2]);
}

fn lantern(g: &mut Grip, p: &Pose, metal: Ramp) {
    // The cage hangs below the fist; the lava lags behind the shake.
    let lag = p.wind.clamp(-3, 3);
    for s in [-1, 1] {
        g.line((1, 0), (-2, s * 4), metal[2]);
        g.line((-2, s * 4), (-4, s * 4), metal[1]);
    }
    g.panel(
        &[
            (-3, -4),
            (-5, -6),
            (-14, -6),
            (-17, 0),
            (-14, 6),
            (-5, 6),
            (-3, 4),
        ],
        OBSIDIAN[1],
    );
    g.panel(
        &[(-13, -4), (-9, -4), (-6, lag), (-10, 4), (-13, 4)],
        FIRE[0],
    );
    g.panel(&[(-12, -3), (-8, lag), (-12, 3)], FIRE[1]);
    g.dot((-11, -1), 1, FIRE[2]);
    for v in [-5, 5] {
        g.line((-5, v), (-14, v), metal[1]);
    }
    for u in [-5, -14] {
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
    c.line((2, 14), (14, 2), STEEL[2]);
    c.line((3, 14), (15, 2), STEEL[1]);
    // Two pairs of hooks turned back along the shaft.
    for (x, y) in [(15, 2), (10, 7)] {
        c.poly(&[(x, y), (x - 8, y), (x - 3, y + 2)], RED[2]);
        c.poly(&[(x, y), (x, y + 8), (x - 2, y + 3)], RED[1]);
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
    c.oval((7, 3), 2, 2, GOLD[1]);
    c.oval((7, 3), 1, 1, INK);
    c.rect((2, 4), 11, 2, GOLD[2]);
    c.rect((3, 6), 9, 7, FIRE[0]);
    c.poly(&[(4, 12), (7, 6), (10, 12)], FIRE[1]);
    // One post is snapped and the lava runs out of the cage.
    c.rect((3, 6), 1, 7, GOLD[1]);
    c.rect((11, 6), 1, 2, GOLD[1]);
    c.rect((2, 13), 7, 2, GOLD[1]);
    c.poly(&[(8, 10), (12, 10), (16, 14), (16, 16), (9, 16)], FIRE[1]);
    c.line((8, 11), (12, 11), FIRE[2]);
    c.line((12, 11), (15, 14), FIRE[2]);
}

fn latch(c: &mut Canvas) {
    field(c, TEAL);
    // Two quarrels from the same string, a little apart.
    for (tail, head, side) in [((3, 12), (7, 2), -1), ((5, 14), (15, 10), 1)] {
        c.line(tail, head, BARK[2]);
        c.line((tail.0 + 1, tail.1), (head.0 + 1, head.1), BARK[1]);
        let (x, y) = head;
        if side < 0 {
            c.poly(&[(x + 1, y - 1), (x - 2, y + 4), (x + 4, y + 5)], STEEL[1]);
            c.line((x + 1, y - 1), (x - 2, y + 4), STEEL[2]);
        } else {
            c.poly(&[(x + 1, y), (x - 5, y - 3), (x - 4, y + 4)], STEEL[1]);
            c.line((x + 1, y), (x - 5, y - 3), STEEL[2]);
        }
    }
    c.rect((2, 13), 4, 3, GOLD[1]);
    c.rect((2, 13), 4, 1, GOLD[2]);
}

fn flare(c: &mut Canvas) {
    field(c, BLUE);
    c.line((2, 15), (7, 10), FIRE[0]);
    c.line((3, 15), (8, 10), FIRE[1]);
    // A star that lights up everything.
    c.poly(
        &[
            (10, 1),
            (12, 5),
            (16, 7),
            (12, 9),
            (10, 14),
            (8, 9),
            (4, 7),
            (8, 5),
        ],
        FIRE[1],
    );
    c.oval((10, 7), 2, 2, FIRE[2]);
    c.dot((4, 3), FIRE[2]);
    c.dot((15, 13), FIRE[2]);
    c.rect((14, 2), 2, 1, FIRE[2]);
}

fn pavise(c: &mut Canvas) {
    field(c, GRANITE);
    c.poly(
        &[(3, 3), (8, 1), (14, 3), (14, 14), (8, 16), (3, 14)],
        STEEL[1],
    );
    c.poly(
        &[(5, 4), (8, 3), (12, 4), (12, 13), (8, 14), (5, 13)],
        BARK[1],
    );
    c.rect((8, 3), 2, 12, STEEL[2]);
    c.line((3, 3), (3, 14), STEEL[2]);
    c.line((5, 5), (5, 12), BARK[2]);
    for y in [6, 11] {
        c.rect((5, y), 8, 1, BARK[0]);
    }
    c.rect((7, 7), 4, 3, GOLD[1]);
    c.rect((7, 7), 4, 1, GOLD[2]);
}

fn oil(c: &mut Canvas) {
    field(c, MEMBRANE);
    // A tilted pot, with its handle.
    c.poly(&[(1, 5), (7, 1), (11, 7), (4, 10)], STEEL[0]);
    c.line((1, 5), (7, 1), STEEL[1]);
    c.poly(&[(7, 1), (9, 2), (12, 7), (10, 8)], STEEL[1]);
    c.line((2, 7), (5, 10), STEEL[1]);
    c.poly(
        &[(9, 5), (13, 7), (14, 12), (16, 16), (6, 16), (10, 12)],
        GOLD[1],
    );
    c.line((11, 6), (12, 13), GOLD[2]);
    c.rect((7, 15), 9, 1, FIRE[0]);
    c.oval((4, 14), 1, 1, GOLD[1]);
}

fn spark(c: &mut Canvas) {
    field(c, OBSIDIAN);
    // One crooked thread, and the point where it bites.
    c.poly(
        &[(1, 14), (5, 8), (8, 11), (12, 5), (9, 13), (6, 11)],
        FIRE[0],
    );
    c.line((1, 14), (5, 9), FIRE[1]);
    c.line((5, 9), (8, 12), FIRE[1]);
    c.line((8, 12), (12, 5), FIRE[1]);
    c.oval((12, 5), 3, 3, FIRE[1]);
    c.oval((12, 5), 1, 1, FIRE[2]);
    for (x, y) in [(8, 2), (15, 9), (16, 1)] {
        c.dot((x, y), FIRE[2]);
    }
}

fn mantle(c: &mut Canvas) {
    field(c, OBSIDIAN);
    // A cloak whose hem is on fire.
    c.poly(&[(6, 2), (11, 2), (15, 13), (2, 13)], MEMBRANE[1]);
    c.poly(&[(8, 4), (10, 4), (11, 13), (6, 13)], INK);
    c.line((6, 3), (3, 12), MEMBRANE[2]);
    c.rect((6, 2), 6, 2, GOLD[1]);
    for x in [1, 5, 9, 13] {
        c.poly(&[(x, 16), (x + 1, 9), (x + 3, 16)], FIRE[1]);
        c.line((x + 1, 13), (x + 1, 15), FIRE[2]);
    }
}

fn flare_up(c: &mut Canvas) {
    field(c, MEMBRANE);
    // Three bodies that burst together.
    for (x, y, r) in [(5, 5, 3), (13, 6, 2), (9, 12, 4)] {
        for (dx, dy) in [(0, 1), (1, 0), (0, -1), (-1, 0)] {
            let tip = (x + dx * (r + 1), y + dy * (r + 1));
            c.line((x, y), tip, FIRE[1]);
        }
        c.oval((x, y), r, r, FIRE[0]);
        c.oval((x, y), r - 1, r - 1, FIRE[1]);
        c.oval((x, y), r - 2, r - 2, FIRE[2]);
    }
}

fn leap(c: &mut Canvas) {
    field(c, OBSIDIAN);
    // An arc of fire that comes down inside a burning ring.
    c.oval((11, 13), 5, 3, FIRE[0]);
    c.oval((11, 13), 3, 1, INK);
    c.poly(
        &[(1, 12), (3, 5), (8, 1), (13, 4), (12, 8), (8, 4), (5, 7)],
        FIRE[1],
    );
    c.line((3, 7), (8, 2), FIRE[2]);
    c.poly(&[(8, 7), (16, 7), (12, 13)], FIRE[1]);
    c.line((10, 8), (12, 11), FIRE[2]);
}
