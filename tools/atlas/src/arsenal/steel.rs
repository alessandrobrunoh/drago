//! Sword spells of the wooden sword.
use super::Group;
use crate::{paint::Canvas, palette::*};

pub const GROUP: Group = Group {
    weapons: &[],
    spells: &[
        ("Riposte", riposte),
        ("Onslaught", onslaught),
        ("CrossedGuard", crossed_guard),
        ("ThrownBlade", thrown_blade),
    ],
};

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
