//! Icons of the spells of cloth and leather.
use super::Group;
use crate::{paint::Canvas, palette::*};

pub const GROUP: Group = Group {
    weapons: &[],
    spells: &[
        ("KindledMind", kindled_mind),
        ("LifeThread", life_thread),
        ("Quarry", quarry),
        ("ColdBlood", cold_blood),
        ("Whistle", whistle),
        ("Chrysalis", chrysalis),
        ("RuneLining", rune_lining),
        ("PatchUp", patch_up),
        ("Caltrops", caltrops),
        ("SmokeScreen", smoke_screen),
        ("Gust", gust),
        ("DewTrail", dew_trail),
        ("StaticSteps", static_steps),
        ("Trip", trip),
        ("OnTheTrail", on_the_trail),
    ],
};

/// A head seen from the side, open at the top, with a fire inside.
fn kindled_mind(c: &mut Canvas) {
    c.stamp(
        (1, 1),
        &[
            ".......4........",
            "...4...44..4....",
            "...44.4554.44...",
            "...454556554....",
            "....455665544...",
            "...4556666554...",
            "..122222222221..",
            "..1222222222231.",
            "..122222220223..",
            "..122222220222..",
            "..1222222222223.",
            "...122222222223.",
            "...12222222223..",
            "....1222221122..",
            "....12222222....",
            "...112222.......",
        ],
        &[INK, SKIN[0], SKIN[1], SKIN[2], FIRE[0], FIRE[1], FIRE[2]],
    );
}

/// A golden thread leaves its needle and draws a heart.
fn life_thread(c: &mut Canvas) {
    c.stamp(
        (1, 1),
        &[
            "..222....222....",
            ".21112..21112...",
            "21...1221...12..",
            "2.....11.....1..",
            "2............1..",
            "21..........11..",
            ".2..........1...",
            ".21........11.45",
            "..21......11.455",
            "...21....11.455.",
            "....21..11.455..",
            ".....2111.455...",
            "......21.455....",
            "........455.....",
            ".......355......",
            ".......33.......",
        ],
        &[INK, HOLY[0], HOLY[1], STEEL[0], STEEL[1], STEEL[2]],
    );
}

/// The head of a stag inside four corners.
fn quarry(c: &mut Canvas) {
    for (x, y, u, v) in [
        (1, 1, 1, 1),
        (16, 1, -1, 1),
        (1, 16, 1, -1),
        (16, 16, -1, -1),
    ] {
        c.line((x, y), (x + 3 * u, y), RED[1]);
        c.line((x, y), (x, y + 3 * v), RED[1]);
        c.dot((x, y), RED[2]);
    }
    c.stamp(
        (3, 3),
        &[
            "4..4....4..4",
            "4.44....44.4",
            "444......444",
            ".444....444.",
            "...443344...",
            ".22.3333.22.",
            "..23333312..",
            "...303303...",
            "...333321...",
            "....3321....",
            "....2221....",
            ".....00.....",
        ],
        &[INK, LEATHER[0], LEATHER[1], LEATHER[2], BONE[1]],
    );
}

/// A drop of blood, half of it turned to ice.
fn cold_blood(c: &mut Canvas) {
    let half = |side: i32| {
        [
            (8, 1),
            (8 + side * 3, 6),
            (8 + side * 6, 11),
            (8 + side * 4, 15),
            (8, 16),
        ]
    };
    c.poly(&half(1), FROST[0]);
    c.poly(&[(9, 4), (12, 11), (11, 14), (9, 14)], FROST[1]);
    c.poly(&half(-1), RED[0]);
    c.poly(&[(7, 5), (4, 11), (5, 14), (7, 14)], RED[1]);
    c.rect((5, 10), 1, 3, RED[2]);
    for (from, to) in [((9, 9), (13, 11)), ((9, 13), (12, 9)), ((9, 6), (10, 7))] {
        c.line(from, to, FROST[2]);
    }
    c.line((8, 2), (8, 15), INK);
}

/// A bone whistle with its sound.
fn whistle(c: &mut Canvas) {
    c.oval((6, 11), 5, 4, BONE[0]);
    c.oval((6, 10), 4, 3, BONE[1]);
    c.poly(&[(5, 7), (15, 7), (15, 10), (7, 11)], BONE[1]);
    c.line((4, 7), (15, 7), BONE[2]);
    c.line((10, 11), (15, 11), BONE[0]);
    c.rect((8, 7), 2, 3, INK);
    c.oval((5, 11), 1, 1, INK);
    c.line((1, 13), (3, 16), TEAL[1]);
    c.line((3, 16), (8, 16), TEAL[2]);
    for (x, y, u, v) in [(6, 5, 3, 1), (9, 5, 9, 1), (12, 5, 15, 1)] {
        c.line((x, y), (u, v), GOLD[1]);
        c.line((x, y - 1), (u, v), GOLD[2]);
    }
}

/// A green case that hangs from a twig.
fn chrysalis(c: &mut Canvas) {
    c.line((1, 3), (16, 1), BARK[2]);
    c.line((1, 4), (16, 2), BARK[0]);
    c.rect((8, 3), 1, 2, BONE[2]);
    c.poly(
        &[(8, 4), (12, 7), (12, 11), (8, 16), (4, 11), (4, 7)],
        LEAF[0],
    );
    c.poly(
        &[(8, 5), (11, 7), (10, 11), (8, 14), (5, 11), (5, 7)],
        LEAF[1],
    );
    c.poly(&[(7, 5), (5, 7), (5, 11), (7, 13)], LEAF[2]);
    // The windings of the thread.
    for y in [7, 10, 13] {
        c.line((5, y), (11, y - 1), LEAF[0]);
    }
    c.line((6, 6), (6, 5), GOLD[2]);
}

/// The hem of a robe turned over, with three runes inside.
fn rune_lining(c: &mut Canvas) {
    c.poly(&[(1, 1), (16, 1), (16, 16), (1, 16)], VIOLET[0]);
    c.poly(&[(1, 1), (12, 1), (1, 12)], VIOLET[1]);
    c.line((1, 1), (11, 1), VIOLET[2]);
    c.line((13, 1), (1, 13), GOLD[1]);
    c.line((14, 1), (1, 14), GOLD[2]);
    c.stamp(
        (6, 6),
        &[
            ".......2.2.",
            ".......222.",
            "........2..",
            "...22...2..",
            "...2.2.....",
            "...22......",
            "...2.......",
            ".2....2..2.",
            "222...22.2.",
            ".2....2.22.",
        ],
        &[INK, FROST[0], FROST[1]],
    );
}

/// A square of leather sewn over a tear.
fn patch_up(c: &mut Canvas) {
    c.rect((1, 1), 16, 16, TEAL[0]);
    c.line((1, 1), (16, 1), TEAL[1]);
    c.line((1, 1), (1, 16), TEAL[1]);
    c.line((1, 2), (15, 16), INK);
    c.line((2, 2), (16, 16), INK);
    c.rect((4, 4), 10, 10, LEATHER[0]);
    c.rect((4, 4), 9, 9, LEATHER[1]);
    c.line((4, 4), (12, 4), LEATHER[2]);
    c.line((4, 4), (4, 12), LEATHER[2]);
    for i in [7, 11] {
        c.line((i, 2), (i, 5), HOLY[2]);
        c.line((i, 12), (i, 15), HOLY[2]);
        c.line((2, i), (5, i), HOLY[2]);
        c.line((12, i), (15, i), HOLY[2]);
    }
}

/// Three iron stars with a point always up.
fn caltrops(c: &mut Canvas) {
    for (x, y) in [(8, 6), (4, 13), (13, 13)] {
        c.line((x, y), (x - 3, y + 3), STEEL[0]);
        c.line((x, y), (x + 3, y + 3), STEEL[0]);
        c.line((x - 1, y), (x - 3, y + 2), STEEL[1]);
        c.line((x + 1, y), (x + 3, y + 2), STEEL[1]);
        c.poly(&[(x - 1, y), (x, y - 5), (x + 1, y)], STEEL[1]);
        c.line((x, y - 5), (x, y), STEEL[2]);
        c.dot((x, y + 1), STEEL[2]);
    }
}

/// A round pot, broken, under its own smoke.
fn smoke_screen(c: &mut Canvas) {
    for (x, y, r) in [(4, 7, 3), (13, 7, 3), (8, 5, 4), (6, 10, 3), (11, 10, 3)] {
        c.oval((x, y), r, r, ROCK[0]);
        c.oval((x, y - 1), r - 1, r - 1, ROCK[1]);
        c.oval((x - 1, y - 2), r - 2, r - 2, ROCK[2]);
    }
    c.poly(&[(4, 12), (12, 12), (11, 16), (5, 16)], RED[0]);
    c.poly(&[(5, 12), (9, 12), (8, 15), (6, 15)], RED[1]);
    c.line((4, 12), (12, 12), GOLD[1]);
    c.dot((8, 11), FIRE[2]);
}

/// Two curls of wind that open to the sides.
fn gust(c: &mut Canvas) {
    c.stamp(
        (1, 1),
        &[
            ".........3333...",
            "........32222...",
            "........2...22..",
            "............22..",
            "33333333333322..",
            "22222222222221..",
            "................",
            "..3333333333333.",
            "..22222222222222",
            "..............22",
            "3333333....2..22",
            "22222222...22222",
            ".......22...111.",
            "...2...22.......",
            "...222222.......",
            "....1111........",
        ],
        &[INK, FROST[0], FROST[1], FROST[2]],
    );
}

/// Two drops and a puddle on the grass.
fn dew_trail(c: &mut Canvas) {
    c.poly(&[(1, 12), (16, 5), (16, 16), (1, 16)], LEAF[0]);
    c.line((1, 12), (16, 5), LEAF[2]);
    for (x, y, r) in [(5, 9, 2), (12, 8, 3)] {
        c.poly(&[(x, y - 2 * r), (x + r, y), (x - r, y)], FROST[0]);
        c.oval((x, y + 1), r, r, FROST[0]);
        c.oval((x, y + 1), r - 1, r - 1, FROST[1]);
        c.line((x, y - 2 * r + 1), (x, y), FROST[1]);
        c.dot((x - 1, y + 1), FROST[2]);
        c.dot((x - 1, y), FROST[2]);
    }
    c.oval((6, 14), 3, 1, FROST[1]);
    c.dot((5, 14), FROST[2]);
}

/// The print of a foot between two bolts.
fn static_steps(c: &mut Canvas) {
    c.stamp(
        (1, 1),
        &[
            "......33.2......",
            "......33.22.2...",
            "...5.....22.2.5.",
            "..55..2222...55.",
            "..5..222222..5..",
            ".55..222221.55..",
            ".5555222221.5555",
            ".6665.22221.6665",
            "...6..2221....6.",
            "..66..221....66.",
            "..6..2221....6..",
            ".66..22221..66..",
            ".6...22221..6...",
            "6....22221.6....",
            "......221.......",
            "................",
        ],
        &[INK, VIOLET[0], VIOLET[1], VIOLET[2], INK, HOLY[2], HOLY[1]],
    );
}

/// Someone falls over a boot left in the way.
fn trip(c: &mut Canvas) {
    // Legs in the air, arms forward.
    for (from, to) in [((6, 7), (2, 2)), ((6, 9), (1, 7))] {
        c.line(from, to, BONE[1]);
        c.line((from.0, from.1 - 1), (to.0, to.1 - 1), BONE[2]);
    }
    c.line((11, 9), (15, 13), SKIN[1]);
    c.line((10, 9), (13, 13), SKIN[0]);
    c.poly(&[(5, 6), (11, 5), (12, 8), (6, 10)], TEAL[1]);
    c.line((5, 6), (11, 5), TEAL[2]);
    c.oval((14, 6), 2, 2, SKIN[1]);
    c.line((13, 4), (15, 4), HAIR[1]);
    // The boot, with its toe up.
    c.rect((1, 13), 6, 4, RED[1]);
    c.line((1, 13), (6, 13), RED[2]);
    c.line((1, 16), (6, 16), RED[0]);
    c.poly(&[(6, 11), (9, 11), (9, 16), (6, 16)], LEATHER[1]);
    c.line((6, 11), (6, 15), LEATHER[2]);
    c.line((9, 11), (9, 16), LEATHER[0]);
}

/// Paws that go up, the last ones still warm.
fn on_the_trail(c: &mut Canvas) {
    for (x, y, ramp) in [(4, 13, LEATHER), (11, 9, SCALE), (5, 4, FIRE)] {
        c.oval((x, y + 1), 2, 2, ramp[1]);
        c.line((x - 1, y + 3), (x + 1, y + 3), ramp[0]);
        c.dot((x - 1, y), ramp[2]);
        for (u, v) in [(-3, -1), (-1, -3), (1, -3), (3, -1)] {
            c.rect((x + u, y + v), 1, 2, ramp[2]);
        }
    }
}
