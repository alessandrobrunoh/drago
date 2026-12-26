//! Furniture of the carcass. The first four pieces are taller than a person: one
//! hides behind them when the heart beats.
use super::{EMBER, FLESH, MEAT, PALE, RIB, SILK, Skin, ball, bent, cord, crack, edge, lump, tube};
use crate::{paint::Canvas, palette::INK};

pub fn prop(c: &mut Canvas, kind: usize, v: usize) {
    match kind {
        0 => rib(c, v),
        1 => fangs(c, v),
        2 => cocoon(c, v),
        3 => windpipe(c, v),
        4 => eggs(c, v),
        5 => folds(c, v),
        6 => hairs(c, v),
        7 => return bones(c, v),
        _ => return puddle(c, v),
    }
    edge(c);
}

/// -1 for the variants that look to the other side.
fn way(v: usize) -> f32 {
    if v % 2 == 0 { 1.0 } else { -1.0 }
}

/// Swollen flesh around the foot of what comes out of it.
fn collar(c: &mut Canvas, wide: f32) {
    ball(c, (0.0, 0.0), (wide, wide * 0.45), &PALE);
    ball(c, (-wide * 0.45, -1.0), (wide * 0.5, wide * 0.32), &FLESH);
    ball(c, (wide * 0.42, 0.0), (wide * 0.48, wide * 0.3), &FLESH);
    ball(c, (0.0, 2.0), (wide * 0.55, wide * 0.3), &FLESH);
}

/// A rib as wide as its tile, that bends over who hides behind it.
fn rib(c: &mut Canvas, v: usize) {
    let s = way(v);
    let tall = [66.0, 62.0, 58.0, 64.0][v];
    collar(c, 18.0);
    let curve = bent(
        (-3.0 * s, 0.0),
        (-13.0 * s, -tall * 0.7),
        (9.0 * s, -tall),
        (9.5, 3.6),
    );
    cord(c, &curve, &RIB);
    // The groove of the vessels, on its darker side.
    let groove: Vec<_> = curve[1..7]
        .iter()
        .map(|&(x, y, r)| (x + r * 0.35, y, 0.9))
        .collect();
    tube(c, &groove, &[RIB[0]; 5]);
    // Flesh still climbs on it, and ends in strips.
    let sleeve: Vec<_> = curve[..2]
        .iter()
        .map(|&(x, y, r)| (x, y, r + 1.4))
        .collect();
    cord(c, &sleeve, &FLESH);
    let (x, y, r) = curve[1];
    for (dx, up) in [(-0.8, 13.0), (0.05, 8.0), (0.8, 17.0)] {
        let (x, tip) = (x + dx * r, y - up * [1.0, 0.8, 1.1, 0.9][v]);
        tube(c, &[(x, y, 2.6), (x - 1.4 * s, tip, 1.2)], &FLESH);
    }
    if v >= 2 {
        // Something bit its edge.
        let (x, y, r) = curve[5];
        ball(c, (x - r * s, y), (2.6, 2.6), &[RIB[0]; 5]);
    }
    // Folds all around the foot, as where a nail comes out of the skin.
    for (x, y, wide) in [
        (-14.0, 0.0, 6.0),
        (11.0, 0.0, 7.0),
        (-7.0, 3.6, 8.0),
        (4.0, 4.0, 8.4),
    ] {
        ball(c, (x * s, y), (wide, wide * 0.5), &FLESH);
    }
}

/// Broken bones that came through the flesh.
fn fangs(c: &mut Canvas, v: usize) {
    let s = way(v);
    collar(c, 16.0);
    for (x, y, lean, tall, thick) in [
        (6.0, -4.0, 9.0, 34.0, 4.6),
        (-7.0, -3.0, -10.0, 41.0, 5.4),
        (1.0, 1.0, 3.0, 50.0 - 4.0 * v as f32, 6.6),
        (10.0, 3.0, 17.0, 23.0, 4.0),
        (-10.0, 4.0, -18.0, 19.0, 3.6),
    ] {
        let curve = bent(
            (x * s, y),
            (x * s, y - tall * 0.6),
            ((x + lean) * s, y - tall),
            (thick, 1.2),
        );
        cord(c, &curve, &RIB);
        ball(c, (x * s, y + 2.0), (thick + 2.0, 3.4), &FLESH);
    }
}

/// Somebody is about to come out of it.
fn cocoon(c: &mut Canvas, v: usize) {
    let s = way(v);
    let lean = [2.0, 0.0, -2.0, 3.0][v] * s;
    collar(c, 16.0);
    // Fat in the middle, and twisted at the top.
    let shape = [
        (0.0, -6.0, 8.0),
        (lean * 0.6, -17.0, 13.4),
        (lean, -29.0, 13.6),
        (lean, -37.0, 10.0),
        (lean + 1.0 * s, -45.0, 5.0),
        (lean + 5.0 * s, -52.0, 2.6),
        (lean + 11.0 * s, -55.0, 1.3),
    ];
    cord(c, &shape, &SILK);
    // What is inside shines through its thinner side: it is curled up.
    let glow: Skin = [EMBER[0], EMBER[1], EMBER[1], EMBER[2], EMBER[3]];
    ball(c, (lean + 1.0, -23.0), (8.4, 11.4), &glow);
    let sleeper = bent(
        (lean + 4.0, -20.0),
        (lean + 3.0, -11.0),
        (lean - 3.0, -17.0),
        (3.0, 1.2),
    );
    let dark = [MEAT[0], MEAT[0], MEAT[0], MEAT[1], MEAT[1]];
    tube(c, &sleeper, &dark);
    ball(c, (lean + 1.6, -27.0), (5.0, 4.6), &dark);
    ball(c, (lean + 3.6, -23.0), (3.0, 4.0), &dark);
    c.rect(((lean - 1.0) as i32, -28), 2, 2, EMBER[3]);
    // Bands of silk around it, one over the other.
    for (y, from, to) in [
        (-40.0, 7.0, 3.0),
        (-35.0, 10.6, -3.0),
        (-11.0, 13.0, 3.0),
        (-7.0, 11.0, -4.0),
    ] {
        let band = bent(
            (lean - from, y),
            (lean, y + 5.0),
            (lean + from, y + to),
            (1.2, 1.2),
        );
        tube(c, &band, &[SILK[1], SILK[2], SILK[3], SILK[4], SILK[4]]);
    }
    // Threads that still hold it to the floor.
    for (x, y, high) in [(-20.0, 2.0, -10.0), (19.0, 3.0, -8.0), (-13.0, 6.0, -5.0)] {
        let from = (lean + x * 0.55, high);
        tube(
            c,
            &[(from.0, from.1, 1.0), (x, y, 0.8)],
            &[SILK[2], SILK[3], SILK[3], SILK[4], SILK[4]],
        );
    }
    ball(c, (-7.0 * s, 3.0), (9.0, 4.0), &FLESH);
    ball(c, (7.0 * s, 4.0), (8.0, 3.6), &FLESH);
}

/// A piece of the windpipe with its branches, among the lungs.
fn windpipe(c: &mut Canvas, v: usize) {
    let s = way(v);
    collar(c, 14.0);
    let ends = [
        ((0.0, -34.0), (14.0 * s, -44.0), (17.0 * s, -57.0)),
        ((0.0, -30.0), (-14.0 * s, -36.0), (-18.0 * s, -50.0)),
        ((0.0, -36.0), (-2.0 * s, -52.0), (-3.0 * s, -66.0)),
    ];
    for (from, middle, to) in ends {
        cord(c, &bent(from, middle, to, (4.2, 2.2)), &FLESH);
    }
    let trunk = bent((3.0 * s, 0.0), (-4.0 * s, -20.0), (0.0, -37.0), (8.0, 5.6));
    cord(c, &trunk, &FLESH);
    // Rings of gristle.
    for &(x, y, r) in &trunk[1..8] {
        let ring = [
            (x - r + 1.0, y - 1.0, 1.3),
            (x, y + 1.6, 1.3),
            (x + r - 1.0, y - 1.0, 1.3),
        ];
        tube(c, &ring, &[FLESH[1], SILK[1], SILK[2], SILK[3], SILK[4]]);
    }
    // Bunches of little sacks at the ends.
    for (index, (_, _, (x, y))) in ends.into_iter().enumerate() {
        for (dx, dy, r) in [
            (-4.5, 1.0, 4.4),
            (4.5, 1.5, 4.0),
            (0.0, -4.0, 5.0),
            (0.5, 3.0, 4.2),
        ] {
            lump(c, (x + dx, y + dy), (r, r), &MEAT);
        }
        if (index + v) % 3 == 0 {
            ball(c, (x, y - 4.0), (2.6, 2.6), &EMBER);
        }
    }
    ball(c, (6.0 * s, 2.0), (8.0, 4.0), &FLESH);
}

/// Eggs of larvae, some of them already open.
fn eggs(c: &mut Canvas, v: usize) {
    let s = way(v);
    ball(c, (0.0, 0.0), (20.0, 8.0), &PALE);
    ball(c, (-6.0, 2.0), (12.0, 5.0), &FLESH);
    let all = [
        (-8.0, -7.0, 6.2),
        (7.0, -7.0, 6.8),
        (-1.0, -4.0, 7.4),
        (-13.0, 0.0, 5.2),
        (12.0, 0.0, 5.6),
        (2.0, 3.0, 5.0),
    ];
    for (index, (x, y, r)) in all.into_iter().enumerate() {
        let at = (x * s, y - r * 0.6);
        lump(c, at, (r, r * 1.25), &SILK);
        if (index + v) % 4 == 3 {
            // An empty shell.
            ball(c, (at.0, at.1 - r * 0.6), (r * 0.7, r * 0.45), &[INK; 5]);
            ball(
                c,
                (at.0, at.1 - r * 0.4),
                (r * 0.5, r * 0.25),
                &[MEAT[0]; 5],
            );
            continue;
        }
        let glow: Skin = [SILK[2], EMBER[1], EMBER[1], EMBER[2], EMBER[3]];
        ball(
            c,
            (at.0 + r * 0.15, at.1 + r * 0.25),
            (r * 0.55, r * 0.7),
            &glow,
        );
        // The larva is curled up in there.
        let (x, y) = (at.0 + r * 0.2, at.1 + r * 0.35);
        tube(
            c,
            &[(x - 1.5, y, 0.9), (x, y + 1.5, 0.9), (x + 1.5, y, 0.8)],
            &[MEAT[0]; 5],
        );
    }
}

/// Loose membranes that part in front of who walks through them.
fn folds(c: &mut Canvas, v: usize) {
    let s = way(v);
    for (x, y, lean, tall) in [
        (-9.0, -3.0, -5.0, 19.0),
        (8.0, -3.0, 5.0, 17.0),
        (-2.0, -1.0, 1.0, 24.0),
        (-13.0, 3.0, -7.0, 12.0),
        (13.0, 3.0, 8.0, 13.0),
        (3.0, 4.0, 3.0, 15.0),
    ] {
        let tall = tall - 2.0 * (v / 2) as f32;
        let leaf = bent(
            (x * s, y),
            (x * s, y - tall * 0.6),
            ((x + lean) * s, y - tall),
            (4.2, 5.6),
        );
        cord(c, &leaf, &PALE);
        let inner: Vec<_> = leaf
            .iter()
            .map(|&(x, y, r)| (x - 0.8, y, r * 0.5))
            .collect();
        tube(c, &inner[1..], &FLESH);
    }
}

/// Hairs that swept the throat, with a spark at the tip of a few of them.
fn hairs(c: &mut Canvas, v: usize) {
    let s = way(v);
    for (index, (x, y, lean, tall)) in [
        (-11.0, -2.0, -5.0, 14.0),
        (-4.0, -4.0, -1.0, 21.0),
        (5.0, -4.0, 5.0, 19.0),
        (12.0, -1.0, 8.0, 13.0),
        (-8.0, 3.0, -6.0, 15.0),
        (1.0, 3.0, 3.0, 17.0),
        (8.0, 4.0, 7.0, 11.0),
    ]
    .into_iter()
    .enumerate()
    {
        let hair = bent(
            (x * s, y),
            ((x - lean * 0.4) * s, y - tall * 0.7),
            ((x + lean) * s, y - tall),
            (2.0, 0.9),
        );
        tube(c, &hair, &[PALE[0], PALE[1], PALE[2], PALE[3], PALE[4]]);
        let tip = ((x + lean) * s, y - tall);
        if (index + v) % 3 == 0 {
            ball(c, tip, (2.0, 2.0), &EMBER);
        } else {
            ball(c, tip, (1.6, 1.6), &FLESH);
        }
    }
}

/// What is left of who was here before. People walk over it.
fn bones(c: &mut Canvas, v: usize) {
    let s = way(v);
    let long = |c: &mut Canvas, (x, y): (f32, f32), (u, w): (f32, f32)| {
        let (x, u) = (x * s, u * s);
        cord(c, &[(x, y, 1.4), (u, w, 1.4)], &RIB);
        for (a, b, dx) in [(x, y, u - x), (u, w, x - u)] {
            let out = -dx.signum();
            ball(c, (a + out, b - 1.4), (1.9, 1.7), &RIB);
            ball(c, (a + out, b + 1.4), (1.9, 1.7), &RIB);
        }
    };
    if v < 2 {
        long(c, (-13.0, 2.0), (3.0, -3.0));
        long(c, (-2.0, 5.0), (12.0, 2.0));
        // A skull on its side.
        lump(c, (9.0 * s, -4.0), (5.0, 4.4), &RIB);
        ball(c, (5.5 * s, -1.4), (3.0, 2.2), &RIB);
        ball(c, (8.0 * s, -3.6), (1.4, 1.4), &[INK; 5]);
        ball(c, (11.4 * s, -3.4), (1.2, 1.3), &[INK; 5]);
    } else {
        // Part of a small chest.
        cord(c, &[(-13.0 * s, -3.0, 1.4), (13.0 * s, 1.0, 1.4)], &RIB);
        for step in 0..4 {
            let x = (-9.0 + 6.0 * step as f32) * s;
            let y = -2.0 + step as f32;
            let curve = bent(
                (x, y),
                (x + 3.0 * s, y + 3.0),
                (x - 1.0 * s, y + 7.0),
                (1.4, 0.8),
            );
            cord(c, &curve, &RIB);
        }
    }
}

/// Embers that do not go out, in a hollow of the flesh.
fn puddle(c: &mut Canvas, v: usize) {
    let s = way(v);
    for (color, grow) in [(FLESH[0], 2.4), (FLESH[2], 1.2), (EMBER[0], 0.0)] {
        ball(
            c,
            (-3.0 * s, 0.0),
            (13.0 + grow, 5.6 + grow * 0.6),
            &[color; 5],
        );
        ball(
            c,
            (8.0 * s, 2.0),
            (8.0 + grow, 3.8 + grow * 0.6),
            &[color; 5],
        );
    }
    ball(c, (-3.0 * s, 0.6), (11.0, 4.2), &[EMBER[1]; 5]);
    ball(c, (8.0 * s, 2.4), (6.0, 2.4), &[EMBER[1]; 5]);
    ball(c, (-4.0 * s, 1.0), (7.0, 2.4), &[EMBER[2]; 5]);
    ball(c, (-5.0 * s, 1.0), (3.4, 1.2), &[EMBER[3]; 5]);
    // Darker crusts that float.
    for (x, y) in [(2.0, -1.0), (-9.0, 2.0), (7.0, 3.0)] {
        ball(c, (x * s, y), (2.0, 1.0), &[MEAT[0]; 5]);
    }
    if v >= 2 {
        crack(
            c,
            &[(-15.0 * s, 1.0), (-20.0 * s, 4.0), (-22.0 * s, 3.0)],
            1,
        );
        crack(c, &[(14.0 * s, 3.0), (18.0 * s, 1.0)], 1);
    }
}
