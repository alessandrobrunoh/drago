//! The small enemies of the lighthouse, on the skeleton of the other characters.
use super::{
    add, mixed,
    wings::{Dyes, Sail},
};
use crate::{
    Point,
    characters::{Pose, layer, legs, link, shoulder, smear, turned},
    paint::Canvas,
    palette::*,
};

const DYES: Dyes = Dyes {
    night: [BARK[0], BRONZE[0], BRONZE[1]],
    dust: [BRONZE[1], TRAIL_MEADOW[1], BRONZE[2]],
    ring: BONE[2],
    fire: RED[1],
    glint: BONE[2],
};

/// A moth as large as a cat, always in the air.
pub fn moth(c: &mut Canvas, p: &Pose) {
    let (beat, thrust, lift) = match p.f {
        0..=5 => ([28, 4, -22, -10, 14, 32][p.f], 0, [0, 1, 3, 3, 2, 0][p.f]),
        6..=13 => {
            let i = (p.f - 6) % 4;
            ([34, 6, -26, 2][i], 4, [0, 2, 4, 1][i])
        }
        14..=20 => {
            let i = p.f - 14;
            (
                [20, 36, 42, -24, -10, 16, 24][i],
                [-1, -5, -7, 12, 13, 7, 2][i],
                [2, 5, 7, -3, -4, 0, 1][i],
            )
        }
        21..=26 => {
            let i = p.f - 21;
            ([20, 34, 40, -20, 0, 20][i], [-1, -4, -6, 13, 9, 3][i], 2)
        }
        27..=32 => ([20, 30, 36, -16, 6, 20][p.f - 27], 0, 3),
        33..=39 => {
            let i = p.f - 33;
            (
                [14, 34, 44, 40, -26, 10, 20][i],
                [0, -2, -4, -5, 5, 3, 0][i],
                [2, 4, 6, 8, 3, 2, 1][i],
            )
        }
        40..=41 => (46, -5, 4),
        _ => ([40, 20, 44, 10, -10, -16, -14][p.f - 42], 0, 0),
    };
    let ahead = [
        (0, thrust / 2),
        (thrust * 7 / 10, thrust * 7 / 20),
        (thrust, 0),
        (thrust * 7 / 10, -thrust * 7 / 20),
        (0, -thrust / 2),
    ][p.d];
    let chest = add(ahead, (0, -19 - lift));
    let sides: [(f32, f32, f32); 2] = [
        [(1., 14., 0.21), (-1., 14., 0.21)],
        [(1., 28., 0.17), (-1., 8., 0.21)],
        [(-1., 50., 0.18), (-1., 20., 0.21)],
        [(1., 24., 0.18), (-1., 10., 0.21)],
        [(1., 14., 0.21), (-1., 14., 0.21)],
    ][p.d];
    for (i, (side, rest, size)) in sides.into_iter().enumerate() {
        let dyes = if i == 0 && (1..=3).contains(&p.d) {
            DYES.shaded()
        } else {
            DYES
        };
        let root = add(chest, ((side * 1.5) as i32, 0));
        let beat = beat as f32;
        layer(c, |c| {
            let angle = rest * 0.3 - 14. + beat * 0.5;
            let sail = Sail::new(add(root, (0, 2)), side, angle, (size * 0.8, 0.17));
            #[rustfmt::skip]
            sail.fill(c, dyes.night[1], &[
                (0.,-8.),(40.,-12.),(66.,10.),(66.,36.),(50.,56.),(24.,50.),(4.,24.),
            ]);
            sail.fill(
                c,
                dyes.dust[0],
                &[(6., 0.), (38., -4.), (52., 14.), (40., 36.), (16., 26.)],
            );
            sail.disc(c, dyes.dust[2], (44., 18.), 7.);
        });
        layer(c, |c| {
            let sail = Sail::new(root, side, rest + beat, (size, 0.21));
            #[rustfmt::skip]
            sail.fill(c, dyes.night[1], &[
                (0.,-4.),(30.,-20.),(74.,-22.),(104.,0.),(98.,26.),(84.,48.),(50.,54.),(16.,30.),
            ]);
            #[rustfmt::skip]
            sail.fill(c, dyes.dust[1], &[
                (6.,-2.),(32.,-13.),(70.,-14.),(86.,2.),(78.,28.),(50.,40.),(20.,22.),
            ]);
            sail.fill(
                c,
                dyes.dust[2],
                &[(8., -4.), (32., -13.), (68., -14.), (44., -2.)],
            );
            sail.trace(c, dyes.dust[0], &[(10., 6.), (50., 38.)]);
            sail.disc(c, dyes.night[0], (58., 10.), 13.);
            sail.disc(c, dyes.ring, (58., 10.), 7.);
            sail.trace(c, dyes.dust[2], &[(98., 0.), (92., 26.), (80., 42.)]);
        });
    }
    let body = |c: &mut Canvas| {
        let tip = [(0, 11), (-6, 9), (-9, 7), (-5, 10), (0, 12)][p.d];
        for i in 0..=6 {
            let t = i as f32 / 6.;
            let at = add(
                chest,
                ((tip.0 as f32 * t) as i32, 2 + (tip.1 as f32 * t) as i32),
            );
            let r = 4 - i / 2;
            c.oval(at, r, r - 1, if i % 2 == 0 { GOLD[1] } else { BARK[0] });
        }
        c.oval(chest, 6, 5, BONE[0]);
        c.oval(add(chest, (-1, -1)), 5, 4, BONE[1]);
        c.oval(add(chest, (-2, -2)), 3, 2, BONE[2]);
    };
    let head = |c: &mut Canvas| {
        let (x, y) = add(chest, [(0, -4), (5, -4), (8, -4), (5, -6), (0, -6)][p.d]);
        let flick = p.wind.clamp(-2, 3);
        for (dx, dy) in match p.d {
            0 | 4 => [(-8, -9), (8, -9)],
            1 => [(-4, -11), (9, -8)],
            2 => [(3, -11), (10, -7)],
            _ => [(-7, -9), (8, -8)],
        } {
            let tip = (x + dx, y + dy + flick);
            let bend = (x + dx / 4, y + dy);
            c.line((x + dx.signum(), y - 2), bend, GOLD[1]);
            c.line(bend, tip, GOLD[1]);
            c.rect(add(tip, (-1, 0)), 2, 2, GOLD[2]);
        }
        c.oval((x, y), 4, 4, BARK[0]);
        c.oval((x - 1, y - 1), 3, 3, BARK[1]);
        let eyes: &[Point] = match p.d {
            0 => &[(-4, 0), (1, 0)],
            1 => &[(-1, 0), (3, 0)],
            2 => &[(2, 0)],
            _ => &[],
        };
        for &eye in eyes {
            c.rect(add((x, y), eye), 3, 3, RED[0]);
            c.rect(add((x, y), eye), 2, 2, RED[1]);
            c.dot(add((x, y), eye), HOLY[2]);
        }
    };
    if p.d < 3 {
        layer(c, body);
        layer(c, head);
    } else {
        layer(c, head);
        layer(c, body);
    }
    c.outline(INK);
}

/// The one who kept the lamp: a tall old man in a yellow oilskin, with bandaged
/// eyes, and a gaff to feel the way and to strike.
pub fn keeper(c: &mut Canvas, p: &Pose) {
    // Taller than the others, and bent forward.
    let bow = [0, 1, 2, 1, 0][p.d];
    let (x, y) = add(p.neck, (bow, -3));
    let gaff = |c: &mut Canvas| layer(c, |c| gaff(c, p));
    oilskin_arm(c, p, 1);
    if p.behind {
        gaff(c);
        oilskin_arm(c, p, 0);
    }
    legs(c, p, NIGHT[1], 2, DARK_BARK);
    let ground = p.feet[0].1.max(p.feet[1].1);
    let sway = p.wind.clamp(-2, 3) + if p.running() { [0, 2, 3, 2, 0][p.d] } else { 0 };
    let hem = ground - 5;
    let hip = p.hip.0;
    let [dark, mid, light] = OILSKIN;
    // The long coat, open in front over a dark jersey.
    c.poly(
        &[
            // The collar goes up to the hat.
            (x - 4, y - 6),
            (x + 4, y - 6),
            (x + 7, y),
            (hip + 10 - sway / 2, hem),
            (hip + 3 - sway, hem + 1),
            (hip - 4 - sway, hem + 1),
            (hip - 11 - sway, hem - 1),
            (x - 7, y),
        ],
        dark,
    );
    c.poly(
        &[
            (x - 7, y),
            (x - 4, y - 5),
            (x + 1, y - 5),
            (x + 3, y + 1),
            (hip + 5 - sway, hem - 1),
            (hip - 4 - sway, hem),
            (hip - 11 - sway, hem - 2),
        ],
        mid,
    );
    c.poly(
        &[
            (x - 6, y + 2),
            (x - 2, y + 2),
            (hip - 6 - sway, hem - 3),
            (hip - 10 - sway, hem - 3),
        ],
        light,
    );
    if p.d < 3 {
        let front = [0, 3, 5][p.d];
        c.poly(
            &[
                (x + front - 2, y + 2),
                (x + front + 2, y + 2),
                (hip + front + 2 - sway, hem),
                (hip + front - 2 - sway, hem),
            ],
            NIGHT[1],
        );
        for row in [5, 9] {
            c.rect((x + front - 4, y + row), 2, 2, BRONZE[2]);
        }
    }
    // A rope for a belt, and the keys that he still carries.
    let waist = (y + hem) / 2 + 1;
    c.line(
        (hip - 8 - sway / 2, waist),
        (hip + 8 - sway / 2, waist),
        BARK[0],
    );
    c.line(
        (hip - 8 - sway / 2, waist - 1),
        (hip + 7 - sway / 2, waist - 1),
        BONE[1],
    );
    let keys = (hip - 6 - sway, waist + 2);
    c.rect(keys, 3, 2, GOLD[1]);
    c.rect(add(keys, (0, 2)), 1, 3, GOLD[2]);
    c.rect(add(keys, (2, 2)), 1, 2, GOLD[0]);
    if !p.behind {
        oilskin_arm(c, p, 0);
    }
    layer(c, |c| old_head(c, p, (x, y)));
    if !p.behind {
        gaff(c);
        layer(c, |c| glove(c, p.hands[0]));
    }
    c.outline(INK);
}

fn oilskin_arm(c: &mut Canvas, p: &Pose, i: usize) {
    let from = add(shoulder(p, i), (0, -2));
    let hand = p.hands[i];
    let cuff = ((from.0 + 3 * hand.0) / 4, (from.1 + 3 * hand.1) / 4);
    link(c, from, cuff, 3, OILSKIN[0]);
    link(c, add(from, (-1, -1)), add(cuff, (-1, -1)), 2, OILSKIN[1]);
    c.line(add(from, (-2, -2)), add(cuff, (-2, -2)), OILSKIN[2]);
    glove(c, hand);
}

fn glove(c: &mut Canvas, (x, y): Point) {
    c.stamp(
        (x - 2, y - 2),
        &[".111.", "13221", "12221", "12221", ".111."],
        &[INK, LEATHER[0], LEATHER[1], LEATHER[2]],
    );
}

#[rustfmt::skip]
fn old_head(c: &mut Canvas, p: &Pose, (x, y): Point) {
    let colors = &[
        INK, OILSKIN[0], OILSKIN[1], OILSKIN[2], SKIN[0], SKIN[1], BONE[0], BONE[1], BONE[2],
        MEMBRANE[1],
    ];
    // Hat with a brim that is long behind, bandage, nose and beard.
    let rows: &[&str] = match p.d {
        0 => &[
            "......3333.......",
            ".....332222......",
            "....33222221.....",
            "....32222221.....",
            "...3322222221....",
            ".33322222222211..",
            "3322222222222221.",
            ".111111111111111.",
            "...8888878877....",
            "...8779877796....",
            "....45555544.....",
            "....88455478.....",
            "...8887777876....",
            "...888777877.....",
            "....8877876......",
            ".....887.6.......",
            "......7..........",
        ],
        1 => &[
            ".......3333......",
            ".....3332222.....",
            "....332222221....",
            "....322222221....",
            "...33222222221...",
            "..332222222222211",
            "3322222222222221.",
            "211111111111111..",
            ".221.8888788877..",
            "..11.7877987796..",
            ".....45555555544.",
            ".....8845555478..",
            ".....88887777876.",
            "......8887778877.",
            ".......88777876..",
            "........88776....",
            "..........7......",
        ],
        2 => &[
            "......3333.......",
            "....3332222......",
            "...332222221.....",
            "...322222221.....",
            "..33222222221....",
            ".3322222222222211",
            "3222222222222221.",
            "2211111111111....",
            "221..888888777...",
            ".11..878789776...",
            "......455555555..",
            "......4455554....",
            "......88877777...",
            "......888877877..",
            ".......888777876.",
            "........8877876..",
            "..........87.6...",
        ],
        3 => &[
            ".....3333........",
            "....3322222......",
            "...332222221.....",
            "...322222221.....",
            "..33222222221....",
            ".33222222222221..",
            ".32222222222222..",
            "332222222222221..",
            "322222222221188..",
            "322222222211.96..",
            ".2222222211.555..",
            "..2222211....8...",
            "...11111.........",
        ],
        _ => &[
            "......3333.......",
            ".....332222......",
            "....33222221.....",
            "....32222221.....",
            "...3322222221....",
            "..33222222222....",
            "..322222222221...",
            ".3322222222222...",
            ".32222222222211..",
            ".32222222222211..",
            "..222222222211...",
            "...2222222211....",
            ".....111111......",
        ],
    };
    let nod = i32::from(p.f == 2 || p.f == 3);
    c.stamp((x - 8, y - 17 + nod), rows, colors);
}

/// A pole with an iron hook.
fn gaff(c: &mut Canvas, p: &Pose) {
    let angle = p.blade;
    if p.f == 17 {
        smear(c, p, p.hands[0], angle, 27, STEEL);
    }
    let at = turned(p.hands[0], angle);
    let mut panel = |points: &[Point], color| {
        let points: Vec<_> = points.iter().map(|&(u, v)| at(u, v)).collect();
        c.poly(&points, color);
    };
    panel(&[(-12, -1), (19, -1), (19, 1), (-12, 1)], BARK[0]);
    panel(&[(-12, -1), (19, -1), (19, 0), (-12, 0)], BARK[2]);
    // Socket, point and hook.
    panel(&[(15, -2), (20, -2), (20, 2), (15, 2)], STEEL[0]);
    panel(&[(19, -2), (29, 0), (19, 1)], STEEL[1]);
    panel(&[(20, 1), (26, 4), (27, 8), (23, 11), (18, 9)], STEEL[0]);
    panel(
        &[
            (20, 1),
            (25, 4),
            (25, 8),
            (22, 9),
            (18, 9),
            (22, 7),
            (22, 5),
        ],
        STEEL[1],
    );
    c.line(at(19, -2), at(28, 0), STEEL[2]);
    c.line(at(25, 5), at(25, 8), STEEL[2]);
}

/// Thin and bent under a snuffer of brass, which is hat and helmet. In its hands
/// a longer one, for the flames that are high.
pub fn snuffer(c: &mut Canvas, p: &Pose) {
    let (x, y) = add(p.neck, ([0, 1, 2, 1, 0][p.d], 3));
    let pole = |c: &mut Canvas| layer(c, |c| snuffing_pole(c, p));
    thin_arm(c, p, 1);
    if p.behind {
        pole(c);
        thin_arm(c, p, 0);
    }
    legs(c, p, INK, 1, MOTH_NIGHT);
    let ground = p.feet[0].1.max(p.feet[1].1);
    let sway = p.wind.clamp(-2, 3) + if p.running() { [0, 3, 4, 3, 0][p.d] } else { 0 };
    let hip = p.hip.0;
    // Rags that end in points.
    let rags = |wide: i32, up: i32| -> Vec<Point> {
        let mut points = vec![(x - 4, y), (x + 4, y)];
        for i in 0..=6 {
            let across = wide - i * wide / 3;
            let drop = [0, -4, 1, -3, 1, -4, -1][i as usize];
            points.push((hip + across - sway, ground - 2 - up + drop));
        }
        points
    };
    c.poly(&rags(9, 0), MOTH_NIGHT[0]);
    let left: Vec<Point> = rags(7, 2).into_iter().map(|q| add(q, (-2, 0))).collect();
    c.poly(&left, MOTH_NIGHT[1]);
    c.poly(
        &[
            (x - 4, y + 1),
            (x - 1, y + 1),
            (hip - 5 - sway, ground - 7),
            (hip - 7 - sway, ground - 7),
        ],
        MOTH_NIGHT[2],
    );
    // Candle ends hang from its belt.
    let waist = p.hip.1 - 1;
    c.line((hip - 6, waist), (hip + 5, waist), LEATHER[1]);
    for (dx, tall) in [(-5, 4), (-1, 3), (3, 4)] {
        c.rect((hip + dx - sway / 2, waist + 1), 2, tall, BONE[1]);
        c.rect((hip + dx - sway / 2, waist + 1), 1, tall, BONE[2]);
    }
    if !p.behind {
        thin_arm(c, p, 0);
    }
    layer(c, |c| hat(c, p, (x, y)));
    if !p.behind {
        pole(c);
        layer(c, |c| claw(c, p.hands[0]));
    }
    c.outline(INK);
}

fn thin_arm(c: &mut Canvas, p: &Pose, i: usize) {
    let from = add(shoulder(p, i), (0, 2));
    let hand = p.hands[i];
    link(c, from, hand, 1, MOTH_NIGHT[1]);
    c.line(add(from, (-1, -1)), add(hand, (-1, -1)), MOTH_NIGHT[2]);
    claw(c, hand);
}

fn claw(c: &mut Canvas, (x, y): Point) {
    c.stamp(
        (x - 2, y - 1),
        &[".21.", "2110", "1.1."],
        &[NIGHT[1], NIGHT[2], FROST[1]],
    );
}

fn hat(c: &mut Canvas, p: &Pose, (x, y): Point) {
    let [dark, mid, light] = GOLD;
    // The dark under the hat, with two cold eyes.
    c.oval((x, y - 3), 7, 5, INK);
    let eyes: &[i32] = match p.d {
        0 => &[-4, 2],
        1 => &[0, 5],
        2 => &[4],
        _ => &[],
    };
    for &eye in eyes {
        if p.blinking() {
            c.rect((x + eye, y - 2), 2, 1, FROST[0]);
        } else {
            c.rect((x + eye, y - 3), 2, 2, FROST[1]);
            c.dot((x + eye, y - 3), FROST[2]);
        }
    }
    // A cone that leans back.
    let back = [0, -3, -4, -3, 0][p.d] - p.wind.clamp(-1, 2);
    let tip = (x + back, y - 27);
    c.poly(&[(x - 9, y - 5), tip, (x + 9, y - 5), (x, y - 3)], dark);
    c.poly(&[(x - 9, y - 5), tip, (x + 3, y - 4), (x, y - 3)], mid);
    c.poly(&[(x - 7, y - 6), tip, (x - 3, y - 5)], light);
    // Dents and soot.
    c.line((x + 2, y - 10), (x + 4, y - 12), BRONZE[0]);
    c.line((x - 5, y - 8), (x + 5, y - 8), BRONZE[1]);
    c.line((x - 4, y - 8), (x - 2, y - 8), GOLD[2]);
    c.line((x - 9, y - 5), (x, y - 3), GOLD[2]);
    c.line((x, y - 3), (x + 9, y - 5), BRONZE[0]);
    // The ring on top.
    c.oval(add(tip, (0, -1)), 2, 2, mid);
    c.dot(add(tip, (0, -1)), INK);
}

fn snuffing_pole(c: &mut Canvas, p: &Pose) {
    let angle = match p.f {
        33..=39 => [-105, -112, -74, -74, -81][p.d] + p.wind * 2,
        _ => p.blade,
    };
    if p.f == 17 {
        smear(c, p, p.hands[0], angle, 24, VIOLET);
    }
    let at = turned(p.hands[0], angle);
    let mut panel = |points: &[Point], color| {
        let points: Vec<_> = points.iter().map(|&(u, v)| at(u, v)).collect();
        c.poly(&points, color);
    };
    panel(&[(-10, 0), (18, 0), (18, 1), (-10, 1)], DARK_BARK[2]);
    // The bell bends forward from the end of the pole.
    panel(&[(16, -2), (20, -1), (22, 9), (12, 9)], GOLD[0]);
    panel(&[(16, -2), (18, -1), (17, 9), (12, 9)], GOLD[1]);
    panel(&[(16, -1), (15, 8), (13, 8)], GOLD[2]);
    c.line(at(12, 9), at(22, 9), INK);
    // While it casts, what it has put out comes back as a cold flame.
    if (35..=38).contains(&p.f) {
        let (x, y) = at(18, 0);
        let r = [3, 4, 6, 3][p.f - 35];
        c.oval((x, y - r), r, r + 1, VIOLET[1]);
        c.poly(
            &[(x - r / 2, y - r), (x, y - 3 * r), (x + r / 2, y - r)],
            VIOLET[1],
        );
        c.oval((x, y - r), r / 2, r / 2 + 1, mixed(VIOLET[2], FROST[2]));
    }
}
