//! Icons of the spells of the plates.
use super::Group;
use crate::{Point, paint::Canvas, palette::*};

pub const GROUP: Group = Group {
    weapons: &[],
    spells: &[
        ("Headbutt", headbutt),
        ("LoweredVisor", lowered_visor),
        ("Rally", rally),
        ("Lodestone", lodestone),
        ("PlateBurst", plate_burst),
        ("Bulwark", bulwark),
        ("QuakeLeap", quake_leap),
        ("Furrow", furrow),
        ("Planted", planted),
        ("WindWall", wind_wall),
        ("CounterBeat", counter_beat),
        ("ShieldWall", shield_wall),
    ],
};

/// Three gusts that move forward side by side.
fn wind_wall(c: &mut Canvas) {
    for (x, y) in [(2, 4), (5, 9), (3, 14)] {
        c.line((x, y), (x + 8, y), FROST[2]);
        c.line((x + 8, y), (x + 10, y - 2), FROST[2]);
        c.line((x + 1, y + 1), (x + 7, y + 1), FROST[0]);
    }
}

/// A shield and the blade that glances off it.
fn counter_beat(c: &mut Canvas) {
    shield(c, (6, 3), 5, 12, STEEL, GOLD);
    c.line((16, 2), (10, 8), STEEL[2]);
    c.line((10, 8), (15, 13), STEEL[1]);
    c.dot((10, 8), FIRE[2]);
}

/// Two shields side by side behind a taller one.
fn shield_wall(c: &mut Canvas) {
    shield(c, (4, 5), 3, 10, STEEL, ROCK);
    shield(c, (13, 5), 3, 10, STEEL, ROCK);
    shield(c, (9, 2), 4, 14, STEEL, GOLD);
}

/// A shield with a pointed base, lit from the left. `x` is its middle.
fn shield(c: &mut Canvas, (x, y): Point, w: i32, h: i32, field: Ramp, rim: Ramp) {
    let shape = |w: i32, top: i32, base: i32| {
        [
            (x - w, top),
            (x + w, top),
            (x + w, top + (base - top) / 2),
            (x, base),
            (x - w, top + (base - top) / 2),
        ]
    };
    c.poly(&shape(w, y, y + h), rim[1]);
    c.line((x - w, y), (x + w, y), rim[2]);
    c.line((x - w, y), (x - w, y + h / 2), rim[2]);
    c.line((x + w, y + h / 2), (x, y + h), rim[0]);
    c.poly(&shape(w - 1, y + 1, y + h - 1), field[1]);
    c.line((x - w + 1, y + 1), (x - w + 1, y + h / 2), field[2]);
}

/// A plated boot with the toe to the right. `at` is its heel on the ground.
fn boot(c: &mut Canvas, (x, y): Point) {
    c.poly(
        &[
            (x, y - 8),
            (x + 5, y - 8),
            (x + 5, y - 4),
            (x + 9, y - 2),
            (x + 9, y),
            (x, y),
        ],
        STEEL[1],
    );
    c.line((x, y - 8), (x, y - 1), STEEL[2]);
    c.line((x + 5, y - 4), (x + 8, y - 3), STEEL[2]);
    c.line((x + 1, y - 5), (x + 5, y - 5), STEEL[0]);
    c.line((x, y), (x + 9, y), STEEL[0]);
    c.rect((x - 1, y - 9), 8, 2, GOLD[1]);
    c.line((x - 1, y - 9), (x + 5, y - 9), GOLD[2]);
}

fn headbutt(c: &mut Canvas) {
    // The blow, on the right, with the helmet in front of it.
    c.poly(
        &[
            (12, 1),
            (13, 5),
            (16, 4),
            (15, 8),
            (16, 12),
            (13, 11),
            (12, 16),
            (9, 8),
        ],
        FIRE[1],
    );
    c.poly(&[(12, 4), (14, 8), (12, 12), (9, 8)], FIRE[2]);
    c.poly(
        &[(1, 7), (3, 3), (7, 2), (10, 4), (12, 8), (10, 14), (3, 14)],
        STEEL[1],
    );
    c.line((2, 6), (3, 3), STEEL[2]);
    c.line((3, 3), (7, 2), STEEL[2]);
    c.line((7, 2), (10, 4), STEEL[2]);
    c.line((3, 14), (10, 14), STEEL[0]);
    c.line((1, 7), (3, 13), STEEL[0]);
    c.rect((6, 7), 5, 2, INK);
    for y in [10, 12] {
        c.line((7, y), (9, y), STEEL[0]);
    }
    c.line((4, 4), (4, 12), GOLD[1]);
}

fn lowered_visor(c: &mut Canvas) {
    c.oval((8, 8), 6, 6, STEEL[1]);
    c.poly(&[(2, 8), (14, 8), (12, 14), (8, 16), (4, 14)], STEEL[1]);
    c.line((3, 5), (6, 2), STEEL[2]);
    c.line((6, 2), (9, 2), STEEL[2]);
    // The plate that has come down over the eyes.
    c.poly(&[(2, 7), (14, 7), (13, 11), (8, 14), (3, 11)], STEEL[2]);
    c.line((14, 7), (13, 11), STEEL[0]);
    c.line((13, 11), (8, 14), STEEL[0]);
    c.rect((4, 8), 9, 2, INK);
    for x in [6, 8, 10] {
        c.line((x, 11), (x, 12), STEEL[0]);
    }
    for x in [2, 14] {
        c.rect((x - 1, 6), 2, 2, GOLD[1]);
    }
    c.rect((7, 1), 3, 6, GOLD[1]);
    c.line((7, 1), (7, 6), GOLD[2]);
}

fn rally(c: &mut Canvas) {
    // Ranks closed behind the captain, under the call.
    shield(c, (4, 6), 3, 8, TEAL, STEEL);
    shield(c, (13, 6), 3, 8, TEAL, STEEL);
    shield(c, (8, 5), 4, 11, RED, GOLD);
    c.line((8, 7), (8, 12), GOLD[2]);
    c.line((6, 9), (10, 9), GOLD[2]);
    for (from, to) in [((8, 1), (8, 3)), ((3, 1), (4, 3)), ((13, 1), (12, 3))] {
        c.line(from, to, HOLY[1]);
    }
}

fn lodestone(c: &mut Canvas) {
    // A horseshoe with its tips up, and filings on the way in.
    c.oval((8, 10), 6, 6, RED[1]);
    c.rect((2, 4), 13, 7, INK);
    c.oval((8, 10), 2, 2, INK);
    for (x, lit) in [(2, true), (11, false)] {
        c.rect((x, 7), 4, 4, RED[1]);
        c.rect((x, 4), 4, 3, STEEL[1]);
        c.line((x, 4), (x + 3, 4), STEEL[2]);
        c.line((x + 3, 5), (x + 3, 6), STEEL[0]);
        if lit {
            c.line((x, 7), (x, 11), RED[2]);
        }
    }
    c.line((5, 15), (11, 15), RED[0]);
    for (x, y) in [(1, 1), (6, 2), (10, 1), (15, 2), (8, 5)] {
        c.rect((x, y), 2, 1, GOLD[2]);
    }
}

fn plate_burst(c: &mut Canvas) {
    for (from, to) in [((3, 8), (14, 8)), ((8, 3), (8, 14))] {
        c.line(from, to, FIRE[1]);
    }
    c.poly(
        &[
            (8, 3),
            (10, 6),
            (14, 8),
            (10, 10),
            (8, 14),
            (6, 10),
            (3, 8),
            (6, 6),
        ],
        FIRE[1],
    );
    c.oval((8, 8), 2, 2, FIRE[2]);
    // Four plates, each turned by its own flight.
    for (plate, edge) in [
        ([(1, 3), (4, 1), (6, 4), (3, 6)], ((1, 3), (4, 1))),
        ([(12, 1), (16, 3), (14, 6), (11, 4)], ((12, 1), (16, 3))),
        ([(1, 13), (3, 11), (6, 13), (4, 16)], ((1, 13), (3, 11))),
        (
            [(13, 11), (16, 13), (13, 16), (11, 13)],
            ((11, 13), (13, 11)),
        ),
    ] {
        c.poly(&plate, STEEL[1]);
        c.line(plate[2], plate[3], STEEL[0]);
        c.line(edge.0, edge.1, STEEL[2]);
    }
}

fn bulwark(c: &mut Canvas) {
    // Somebody safe behind a shield larger than them.
    c.oval((11, 4), 3, 3, HAIR[1]);
    c.oval((11, 5), 2, 2, SKIN[1]);
    c.poly(&[(9, 8), (14, 8), (16, 11), (16, 16), (9, 16)], LEAF[1]);
    c.line((14, 8), (16, 11), LEAF[2]);
    shield(c, (6, 4), 5, 12, BLUE, STEEL);
    c.line((6, 6), (6, 13), GOLD[1]);
    c.line((3, 8), (9, 8), GOLD[1]);
    c.dot((6, 8), GOLD[2]);
}

fn quake_leap(c: &mut Canvas) {
    boot(c, (4, 10));
    // Lines of the fall, and the ground open under the sole.
    for (x, y) in [(1, 3), (12, 1), (15, 4)] {
        c.line((x, y), (x, y + 3), TEAL[2]);
    }
    c.poly(
        &[
            (1, 13),
            (6, 12),
            (8, 14),
            (10, 12),
            (16, 13),
            (16, 16),
            (1, 16),
        ],
        ROCK[1],
    );
    c.line((1, 13), (6, 12), ROCK[2]);
    c.line((10, 12), (16, 13), ROCK[2]);
    c.line((8, 12), (7, 14), FIRE[2]);
    c.line((7, 14), (9, 16), FIRE[1]);
    c.line((4, 13), (3, 16), INK);
    c.line((13, 13), (14, 16), INK);
}

fn furrow(c: &mut Canvas) {
    // A groove across a meadow, with the earth thrown on both sides.
    c.poly(&[(1, 5), (16, 3), (16, 16), (1, 16)], LEAF[1]);
    c.line((1, 5), (16, 3), LEAF[2]);
    c.poly(
        &[(1, 10), (13, 4), (16, 4), (16, 8), (7, 16), (1, 16)],
        BARK[1],
    );
    c.poly(&[(1, 13), (14, 5), (16, 5), (3, 16), (1, 16)], INK);
    c.line((2, 15), (13, 7), BARK[0]);
    for (x, y, r) in [(3, 9, 2), (7, 7, 1), (11, 5, 1), (14, 9, 1), (10, 12, 2)] {
        c.oval((x, y), r, r, BARK[2]);
        c.dot((x - 1, y - 1), PLASTER[2]);
    }
    c.line((13, 14), (13, 15), LEAF[2]);
    c.line((15, 12), (15, 13), LEAF[2]);
}

fn planted(c: &mut Canvas) {
    boot(c, (4, 13));
    // Stones closed around the foot, higher at each beat.
    for (x, y, w) in [(1, 13, 5), (6, 14, 5), (11, 13, 6), (1, 10, 3), (14, 10, 3)] {
        c.rect((x, y), w, 3, ROCK[1]);
        c.line((x, y), (x + w - 1, y), ROCK[2]);
        c.line((x + w - 1, y + 1), (x + w - 1, y + 2), ROCK[0]);
    }
    c.rect((1, 7), 2, 3, ROCK[1]);
    c.rect((15, 7), 2, 3, ROCK[1]);
    for x in [1, 15] {
        c.line((x, 7), (x + 1, 7), CRYSTAL[2]);
    }
    c.line((4, 2), (8, 1), CRYSTAL[1]);
    c.line((8, 1), (12, 2), CRYSTAL[1]);
}
