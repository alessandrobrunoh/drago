//! Frost and holy light.
use super::{Grip, Group, Weapon};
use crate::{characters::Pose, paint::Canvas, palette::*};

pub const GROUP: Group = Group {
    weapons: &[
        Weapon {
            icon: (
                "FrostStaff",
                (
                    [WHITE_BARK, STEEL, FROST],
                    [
                        "..........99....",
                        "......9...987..9",
                        "......98.9987.98",
                        "......9879887987",
                        ".......88887887.",
                        ".......5877785..",
                        ".......6555544..",
                        "......332144....",
                        ".....3321.......",
                        "....3321........",
                        "...3321.........",
                        "..3321..........",
                        ".3321...........",
                        "6651............",
                        "554.............",
                        "44..............",
                    ],
                ),
            ),
            angle: upright,
            draw: frost_staff,
        },
        Weapon {
            icon: (
                "Icicle",
                (
                    [FROST, STEEL, BLUE],
                    [
                        "..............33",
                        "............3332",
                        "..........33322.",
                        "........3333221.",
                        "......33333221..",
                        "....3333332221..",
                        "...5333322221...",
                        "...6533222211...",
                        "....65522111....",
                        "....965511......",
                        "...998454.......",
                        "..9987..........",
                        ".9987...........",
                        "6587............",
                        "554.............",
                        ".4..............",
                    ],
                ),
            ),
            angle: aside,
            draw: icicle,
        },
        Weapon {
            icon: (
                "WinterMirror",
                (
                    [CRYSTAL, STEEL, FROST],
                    [
                        ".........88.....",
                        ".......665555...",
                        "......65333225..",
                        ".....6533322285.",
                        "....653332228825",
                        "....533322288215",
                        "....532222882114",
                        "....522228821114",
                        "....45228821114.",
                        ".....452211114..",
                        "....884555544...",
                        "...8854.........",
                        "..8854..........",
                        ".8854...........",
                        "6554............",
                        "554.............",
                    ],
                ),
            ),
            angle: aside,
            draw: mirror,
        },
        Weapon {
            icon: (
                "DawnChime",
                (
                    [HOLY, GOLD, PETAL],
                    [
                        ".......66.......",
                        "......6554......",
                        ".......54.......",
                        "....99858888....",
                        "...9988547888...",
                        "...87.6554.77...",
                        ".....633225.....",
                        "....63332215....",
                        "....53322214....",
                        "....53222214....",
                        "...6322222114...",
                        "..633222211114..",
                        ".66555555555554.",
                        ".54444444444444.",
                        ".......98.......",
                        ".......87.......",
                    ],
                ),
            ),
            angle: aside,
            draw: chime,
        },
        Weapon {
            icon: (
                "Reliquary",
                (
                    [BONE, GOLD, HOLY],
                    [
                        ".......99.......",
                        "......9887......",
                        ".......55.......",
                        ".....665555.....",
                        "...6655334455...",
                        ".66553333314454.",
                        "..544444444444..",
                        "..653119911354..",
                        "..653198871354..",
                        "..653198871354..",
                        "..653117711354..",
                        "..653222222354..",
                        ".66555555555554.",
                        ".54444444444444.",
                        "...55......55...",
                        "...44......44...",
                    ],
                ),
            ),
            angle: aside,
            draw: reliquary,
        },
    ],
    spells: &[
        ("IceShard", ice_shard),
        ("Rime", rime),
        ("IceSheet", ice_sheet),
        ("WinterBreath", winter_breath),
        ("Avalanche", avalanche),
        ("Spire", spire),
        ("Reflection", reflection),
        ("FirstSong", first_song),
        ("Vow", vow),
        ("Snowball", snowball),
        ("IceCocoon", ice_cocoon),
        ("Shatter", shatter),
        ("Snowfall", snowfall),
        ("Ray", ray),
        ("LightChain", light_chain),
        ("Dazzle", dazzle),
        ("Penance", penance),
    ],
};

fn upright(p: &Pose) -> i32 {
    if p.f < 14 || (33..40).contains(&p.f) {
        [-105, -112, -74, -74, -81][p.d] + p.wind
    } else {
        p.blade
    }
}

/// Wide things on a short handle lean away from the face.
fn aside(p: &Pose) -> i32 {
    if p.f < 14 || (33..40).contains(&p.f) {
        [-118, -124, -50, -62, -68][p.d] + p.wind
    } else {
        p.blade
    }
}

fn handle(g: &mut Grip, start: i32, end: i32, wood: Ramp, metal: Ramp) {
    for (v, color) in [(-1, wood[2]), (0, wood[1]), (1, wood[0])] {
        g.line((start, v), (end, v), color);
    }
    for u in [start, end] {
        g.dot((u, 0), 2, metal[0]);
        g.dot((u, -1), 1, metal[2]);
    }
}

fn frost_staff(g: &mut Grip, _: &Pose, metal: Ramp) {
    handle(g, -12, 17, WHITE_BARK, metal);
    for side in [-1, 1] {
        g.panel(
            &[(18, 0), (22, side * 5), (28, side * 8), (24, side * 2)],
            FROST[0],
        );
        g.line((21, side * 3), (28, side * 8), FROST[2]);
    }
    g.panel(&[(17, 0), (24, -4), (32, 0), (24, 4)], FROST[0]);
    g.panel(&[(18, 0), (24, -4), (32, 0)], FROST[1]);
    g.line((24, -3), (31, 0), FROST[2]);
    g.line((18, -5), (18, 5), metal[1]);
    g.line((19, -5), (19, 0), metal[2]);
}

fn icicle(g: &mut Grip, _: &Pose, metal: Ramp) {
    handle(g, -6, 6, BLUE, metal);
    g.panel(&[(6, -5), (11, -6), (32, 0), (13, 5), (6, 4)], FROST[0]);
    g.panel(&[(6, -5), (11, -6), (32, 0), (10, 1)], FROST[1]);
    g.panel(&[(7, -4), (11, -6), (31, 0), (12, -2)], FROST[2]);
    g.panel(&[(5, -6), (8, -6), (8, 5), (5, 5)], metal[1]);
    g.line((6, -5), (6, 0), metal[2]);
}

fn mirror(g: &mut Grip, _: &Pose, metal: Ramp) {
    handle(g, -4, 8, CRYSTAL, metal);
    g.dot((16, 0), 9, metal[0]);
    g.dot((16, -1), 8, metal[2]);
    g.dot((16, 0), 7, CRYSTAL[0]);
    g.dot((17, -1), 6, CRYSTAL[1]);
    for i in [0, 1, 4] {
        g.line((12 + i, -4), (18 + i, 3), FROST[2]);
    }
    g.panel(&[(23, -3), (29, 0), (23, 3)], metal[1]);
    g.dot((25, 0), 1, FROST[1]);
}

fn chime(g: &mut Grip, p: &Pose, metal: Ramp) {
    // The bell hangs from the top of the rod, with its mouth towards the hand.
    handle(g, -4, 26, WHITE_BARK, metal);
    let swing = if (68..75).contains(&p.f) {
        [0, -2, -4, -5, 5, 3, 0][p.f - 68]
    } else {
        0
    };
    g.dot((8, swing), 2, PETAL[1]);
    g.dot((8, swing - 1), 1, PETAL[2]);
    g.panel(
        &[
            (24, 0),
            (22, -5),
            (16, -6),
            (11, -9),
            (11, 9),
            (16, 6),
            (22, 5),
        ],
        HOLY[0],
    );
    g.panel(
        &[(23, 0), (21, -5), (16, -6), (12, -8), (12, 3), (21, 3)],
        HOLY[1],
    );
    g.line((21, -4), (14, -5), HOLY[2]);
    g.line((12, -9), (12, 9), metal[2]);
    g.line((11, -9), (11, 9), metal[0]);
    for side in [-1, 1] {
        g.panel(&[(23, 0), (26, side * 6), (21, side * 6)], PETAL[1]);
    }
}

fn reliquary(g: &mut Grip, _: &Pose, metal: Ramp) {
    handle(g, -4, 6, BONE, metal);
    g.panel(&[(6, -7), (17, -7), (17, 7), (6, 7)], BONE[0]);
    for v in [-6, 6] {
        g.line((6, v), (17, v), metal[1]);
        g.line((6, v - 1), (17, v - 1), metal[2]);
    }
    g.panel(&[(16, -10), (24, 0), (16, 10)], metal[0]);
    g.panel(&[(17, -9), (24, 0), (17, 1)], metal[2]);
    g.line((6, -8), (6, 8), metal[1]);
    g.panel(&[(7, 0), (12, -4), (16, 0), (12, 4)], HOLY[1]);
    g.dot((12, -1), 2, HOLY[2]);
    g.dot((25, 0), 2, HOLY[1]);
}

fn ice_shard(c: &mut Canvas) {
    c.poly(&[(2, 10), (16, 1), (8, 15), (4, 14)], FROST[0]);
    c.poly(&[(2, 10), (16, 1), (6, 12)], FROST[1]);
    c.line((3, 10), (15, 2), FROST[2]);
    c.line((6, 12), (13, 5), FROST[2]);
    c.line((1, 16), (4, 13), CRYSTAL[1]);
}

fn rime(c: &mut Canvas) {
    c.oval((8, 10), 7, 5, CRYSTAL[1]);
    c.oval((8, 10), 5, 3, BLUE[0]);
    for (x, y) in [(5, 9), (11, 9), (8, 6)] {
        c.rect((x - 1, y - 4), 2, 7, FROST[1]);
        c.line((x - 2, y - 3), (x, y - 1), FROST[2]);
        c.line((x, y - 1), (x + 2, y - 3), FROST[2]);
    }
}

fn ice_sheet(c: &mut Canvas) {
    for i in 0..3 {
        let x = 1 + 3 * i;
        let y = 13 - 4 * i;
        c.poly(
            &[(x, y), (x + 3, y - 3), (x + 9, y), (x + 6, y + 3)],
            FROST[0],
        );
        c.poly(
            &[(x, y), (x + 3, y - 3), (x + 9, y), (x + 6, y + 1)],
            FROST[1],
        );
        c.line((x, y), (x + 3, y - 3), FROST[2]);
    }
}

fn winter_breath(c: &mut Canvas) {
    for slope in [-1, 0, 1] {
        let y = 8 + slope * 5;
        c.poly(&[(1, 8), (13, y - 2), (13, y + 2)], FROST[0]);
        c.line((2, 8), (13, y), FROST[1]);
        c.oval((14, y), 2, 2, FROST[1]);
        c.rect((13, y - 1), 2, 2, FROST[2]);
    }
}

fn avalanche(c: &mut Canvas) {
    c.poly(&[(1, 15), (6, 1), (16, 15)], BLUE[1]);
    c.poly(&[(3, 9), (6, 1), (12, 9), (7, 6)], FROST[2]);
    for (x, y, r) in [(7, 7, 2), (10, 10, 3), (6, 12, 3), (12, 12, 4)] {
        c.oval((x, y), r, r, FROST[0]);
        c.oval((x, y - 1), r - 1, r - 1, FROST[1]);
        c.rect((x - 1, y - r), 2, 2, FROST[2]);
    }
}

fn spire(c: &mut Canvas) {
    c.oval((8, 13), 7, 3, CRYSTAL[1]);
    c.oval((8, 13), 5, 2, BLUE[0]);
    c.poly(&[(3, 3), (8, 1), (13, 3), (8, 14)], FROST[0]);
    c.poly(&[(3, 3), (8, 1), (8, 14)], FROST[1]);
    c.line((3, 3), (8, 13), FROST[2]);
    c.line((3, 3), (8, 1), FROST[2]);
}

fn reflection(c: &mut Canvas) {
    for (x, side) in [(7, -1), (10, 1)] {
        c.poly(
            &[(x, 1), (x + side * 6, 6), (x + side * 5, 11), (x, 16)],
            CRYSTAL[1],
        );
        c.poly(&[(x, 2), (x + side * 5, 6), (x, 10)], FROST[1]);
        c.line((x, 2), (x, 15), FROST[2]);
        c.line((x, 6), (x + side * 4, 9), FROST[2]);
    }
}

fn first_song(c: &mut Canvas) {
    // Two notes under one beam.
    c.stamp(
        (1, 1),
        &[
            "............333.",
            "........3333222.",
            ".....3332222222.",
            ".....2222222122.",
            ".....2222111.22.",
            ".....2211....22.",
            ".....22......22.",
            ".....22......22.",
            ".....22......22.",
            ".....22...33222.",
            ".....22..332222.",
            "..33222..322221.",
            ".332222...2211..",
            ".322221.........",
            "..2211..........",
        ],
        &[INK, HOLY[0], HOLY[1], HOLY[2]],
    );
}

fn vow(c: &mut Canvas) {
    c.poly(
        &[(2, 3), (8, 1), (15, 3), (14, 11), (8, 16), (3, 11)],
        HOLY[0],
    );
    c.poly(
        &[(3, 4), (8, 2), (14, 4), (13, 10), (8, 14), (4, 10)],
        HOLY[1],
    );
    c.poly(&[(5, 5), (12, 5), (12, 10), (8, 13), (5, 10)], PETAL[0]);
    c.rect((7, 4), 3, 8, HOLY[2]);
    c.rect((5, 6), 7, 3, HOLY[2]);
}

fn snowball(c: &mut Canvas) {
    // Three lines of speed behind a packed ball.
    for (x, y) in [(1, 11), (2, 14), (5, 16)] {
        c.line((x, y), (x + 4, y - 4), FROST[1]);
    }
    c.oval((10, 7), 6, 6, FROST[0]);
    c.oval((10, 6), 5, 5, ICE_FUR[1]);
    c.oval((9, 5), 4, 3, FROST[2]);
    c.rect((11, 9), 2, 1, FROST[0]);
    c.rect((13, 6), 1, 2, FROST[0]);
}

fn ice_cocoon(c: &mut Canvas) {
    // Someone sleeps in an egg of ice.
    c.stamp(
        (1, 1),
        &[
            "......1111......",
            "....11333311....",
            "...1332222221...",
            "..133222222221..",
            "..132224422221..",
            ".13222444422211.",
            ".13222444422221.",
            ".12222244222221.",
            ".12222444422221.",
            ".12224444442221.",
            ".12224444442231.",
            ".11222444422331.",
            "..122222222331..",
            "..112222223311..",
            "...1112233111...",
            ".....111111.....",
        ],
        &[INK, FROST[0], FROST[1], FROST[2], BLUE[0]],
    );
}

fn shatter(c: &mut Canvas) {
    // A crystal in four pieces, thrown apart by the blow in the middle.
    c.stamp(
        (1, 1),
        &[
            "333........3332.",
            "32222.....32222.",
            ".32221...322221.",
            ".322221.322221..",
            "..3221...3221...",
            "...21..4..21....",
            "......444.......",
            ".....44444......",
            "......444.......",
            "...32..4..32....",
            "..3221...3221...",
            ".322221.322221..",
            ".32221...322221.",
            "32211.....32221.",
            "211........2211.",
        ],
        &[INK, FROST[0], FROST[1], FROST[2], HOLY[2]],
    );
}

fn snowfall(c: &mut Canvas) {
    // A cloud, and flakes on white ground.
    c.oval((5, 5), 4, 3, ICE_FUR[0]);
    c.oval((11, 5), 5, 3, ICE_FUR[0]);
    c.oval((8, 4), 4, 3, ICE_FUR[1]);
    c.oval((11, 4), 3, 2, ICE_FUR[1]);
    c.line((6, 2), (10, 2), ICE_FUR[2]);
    for (x, y) in [(4, 10), (9, 11), (13, 10)] {
        c.rect((x - 1, y), 3, 1, FROST[2]);
        c.rect((x, y - 1), 1, 3, FROST[2]);
    }
    c.oval((8, 15), 7, 1, FROST[1]);
    c.line((4, 14), (12, 14), FROST[2]);
}

fn ray(c: &mut Canvas) {
    c.poly(&[(1, 12), (13, 1), (16, 4), (4, 16)], HOLY[0]);
    c.poly(&[(1, 13), (13, 2), (15, 4), (4, 15)], HOLY[1]);
    c.line((3, 14), (14, 3), HOLY[2]);
    c.line((3, 13), (13, 3), HOLY[2]);
    // It hurts on one side and heals on the other.
    c.rect((2, 5), 5, 1, PETAL[1]);
    c.rect((4, 3), 1, 5, PETAL[1]);
    c.line((11, 14), (15, 10), RED[1]);
    c.line((11, 10), (15, 14), RED[1]);
}

fn light_chain(c: &mut Canvas) {
    // Three lights, each half as big as the one before.
    c.line((5, 11), (10, 4), HOLY[0]);
    c.line((6, 11), (11, 4), HOLY[1]);
    c.line((11, 4), (14, 12), HOLY[0]);
    for (x, y, r) in [(5, 11, 4), (11, 4, 3), (14, 13, 2)] {
        c.oval((x, y), r, r, HOLY[0]);
        c.oval((x, y), r - 1, r - 1, HOLY[1]);
    }
    c.rect((3, 11), 5, 1, HOLY[2]);
    c.rect((5, 9), 1, 5, HOLY[2]);
    c.rect((10, 4), 3, 1, HOLY[2]);
    c.rect((11, 3), 1, 3, HOLY[2]);
}

fn dazzle(c: &mut Canvas) {
    // Rays in front of a closed eye.
    c.stamp(
        (1, 1),
        &[
            ".......33.......",
            "..3....33....3..",
            "..33...22...33..",
            "...32..22..23...",
            "....2......2....",
            "33............33",
            ".332..2222..233.",
            "....22333322....",
            "..223333333322..",
            ".22333333333322.",
            "4433333333333344",
            ".44433333333444.",
            "..4444444444444.",
            ".4..44444444..4.",
            "4..4..4..4..4..4",
            "...4..4..4..4...",
        ],
        &[INK, HOLY[0], HOLY[1], HOLY[2], BARK[0]],
    );
}

fn penance(c: &mut Canvas) {
    // A weight of gold comes down on a wound.
    c.rect((7, 1), 3, 9, HOLY[1]);
    c.rect((4, 3), 9, 3, HOLY[1]);
    c.line((7, 1), (7, 9), HOLY[2]);
    c.line((4, 3), (12, 3), HOLY[2]);
    c.line((9, 6), (9, 9), HOLY[0]);
    c.poly(&[(4, 9), (13, 9), (8, 14)], HOLY[0]);
    c.poly(&[(6, 10), (11, 10), (8, 12)], HOLY[2]);
    c.line((1, 15), (5, 13), RED[1]);
    c.line((15, 15), (11, 13), RED[1]);
    c.line((3, 16), (13, 16), RED[1]);
}
