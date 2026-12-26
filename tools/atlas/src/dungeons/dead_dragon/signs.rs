//! What the heart does to its room, and the icons of the spells of the carcass.
use super::{EMBER, FLESH, MEAT, RIB, SILK, Skin, Spot, ball, bent, cord, crack, skin, tube};
use crate::{
    paint::Canvas,
    palette::{Color, INK},
};
use std::f32::consts::TAU;

/// How bright the veins of the floor can be.
pub const LIGHTS: usize = 4;
/// Frames of the crest of the wave.
pub const CREST: usize = 6;

/// Veins of a tile, brighter with each row. They cross its sides in the middle:
/// so they go on from a tile to the next, whatever their variants. In most
/// variants one of them ends early, or the floor would look like a net.
pub fn veins(c: &mut Canvas, light: usize, v: usize) {
    let middle: Spot = [(2.0, -2.0), (-5.0, 1.5), (6.0, 1.0), (-2.0, 2.5)][v];
    let ends: [Spot; 4] = [
        [(12.0, 6.0), (-12.0, 6.0), (-12.0, -6.0), (12.0, -6.0)],
        [(12.0, 6.0), (-12.0, 6.0), (-12.0, -6.0), (3.0, -5.0)],
        [(12.0, 6.0), (-4.0, 6.0), (-12.0, -6.0), (12.0, -6.0)],
        [(6.0, 0.0), (-12.0, 6.0), (-12.0, -6.0), (12.0, -6.0)],
    ][v];
    let (wide, core) = [(0.8, 0.0), (1.2, 0.0), (1.5, 0.7), (2.0, 1.0)][light];
    let bows = [3.0, -3.5, 3.5, -3.0];
    let runs: [_; 4] = std::array::from_fn(|index| {
        let end = ends[index];
        let bow = bows[(index + v) % 4];
        // One that ends here becomes thin.
        let thin = if end.0.abs() < 12.0 { 0.6 } else { 1.0 };
        bent(
            middle,
            ((middle.0 + end.0) / 2.0, (middle.1 + end.1) / 2.0 + bow),
            end,
            (wide, wide * thin),
        )
    });
    let halo: [Color; LIGHTS] = [[0x86, 0x26, 0x38], EMBER[0], EMBER[1], EMBER[1]];
    for run in &runs {
        tube(c, run, &[halo[light]; 5]);
    }
    if light == 3 {
        ball(c, middle, (4.4, 2.4), &[EMBER[1]; 5]);
    }
    // Thin ones that end in the flesh.
    if light > 0 {
        let (x, y) = middle;
        for (dx, dy) in [(8.0, 1.0), (-7.0, -1.5)] {
            crack(
                c,
                &[(x, y), (x + dx * 0.6, y + dy), (x + dx, y + dy * 0.4)],
                1,
            );
        }
    }
    if core > 0.0 {
        for run in &runs {
            let inner: Vec<_> = run.iter().map(|&(x, y, _)| (x, y, core)).collect();
            tube(c, &inner, &[EMBER[light]; 5]);
        }
        ball(c, middle, (core + 1.4, core + 0.4), &[EMBER[light + 1]; 5]);
    }
}

/// A piece of the wall of fire that leaves the heart.
pub fn crest(c: &mut Canvas, _: usize, f: usize) {
    let turn = f as f32 / CREST as f32 * TAU;
    for (color, wide, share) in [
        (EMBER[0], 9.5, 1.0),
        (EMBER[1], 8.0, 0.86),
        (EMBER[2], 6.4, 0.66),
        (EMBER[3], 4.4, 0.44),
        (EMBER[4], 2.4, 0.24),
    ] {
        for (x, tall, phase) in [(-5.0, 21.0, 0.0), (5.0, 24.0, 2.3), (0.0, 33.0, 4.2)] {
            let tall = (tall + 4.0 * (turn + phase).sin()) * share;
            let lean = 3.6 * (turn + phase + 1.0).cos();
            let wide = wide * if x == 0.0 { 0.8 } else { 0.62 };
            let tongue = bent(
                (x * 0.9, -wide * 0.4),
                (x - lean * 0.6, -tall * 0.55),
                (x + lean, -tall),
                (wide, 0.5),
            );
            tube(c, &tongue, &[color; 5]);
        }
        ball(c, (0.0, -1.0), (wide * 1.25, wide * 0.5), &[color; 5]);
    }
    // Sparks that leave the tips.
    for (index, x) in [-7.0, 6.0].into_iter().enumerate() {
        let part = (f as f32 / CREST as f32 + index as f32 * 0.5).fract();
        let at = (x + 2.0 * (part * TAU).sin(), -22.0 - 13.0 * part);
        ball(c, at, (1.4 - part, 1.4 - part), &[EMBER[3]; 5]);
    }
}

/// The dark flesh behind the icons.
const DEPTH: Color = [0x3a, 0x14, 0x30];
const TEAL: Skin = skin([0x122a42, 0x1c5064, 0x2f8288, 0x58b8a2, 0xb2ead0]);

fn field(c: &mut Canvas) {
    c.rect((1, 1), 16, 16, DEPTH);
}

pub fn heartbeat(c: &mut Canvas) {
    field(c);
    for (r, color) in [(8.0, EMBER[0]), (7.0, EMBER[1])] {
        ring(c, (8.5, 9.0), r, color);
    }
    cord(
        c,
        &[(7.0, 5.0, 1.4), (8.0, 2.4, 1.4), (11.0, 2.6, 1.2)],
        &FLESH,
    );
    ball(c, (6.4, 8.0), (4.0, 3.8), &MEAT);
    ball(c, (10.8, 8.0), (3.8, 3.6), &MEAT);
    ball(c, (8.4, 10.4), (4.6, 4.2), &MEAT);
    crack(c, &[(6.0, 7.0), (8.0, 9.0), (7.0, 11.0), (9.0, 13.0)], 4);
}

fn ring(c: &mut Canvas, (x, y): Spot, r: f32, color: Color) {
    for step in 0..56 {
        let (sin, cos) = (step as f32 / 56.0 * TAU).sin_cos();
        c.dot(
            ((x + cos * r).round() as i32, (y + sin * r).round() as i32),
            color,
        );
    }
}

pub fn embers(c: &mut Canvas) {
    field(c);
    for (x, y, r) in [(5.0, 11.0, 3.0), (12.0, 7.0, 2.4), (11.0, 14.0, 1.7)] {
        tube(c, &[(x, y, r), (x + 3.0, y - 7.0, 0.5)], &[EMBER[1]; 5]);
        tube(
            c,
            &[(x, y, r * 0.7), (x + 1.8, y - 4.0, 0.4)],
            &[EMBER[2]; 5],
        );
        ball(
            c,
            (x, y),
            (r * 0.8, r * 0.8),
            &[EMBER[1], EMBER[2], EMBER[3], EMBER[4], EMBER[4]],
        );
    }
}

pub fn pounce(c: &mut Canvas) {
    field(c);
    for (y, from) in [(5, 1), (9, 2), (13, 1)] {
        c.line((from, y), (from + 5, y), FLESH[2]);
    }
    ball(c, (7.0, 8.5), (4.4, 4.2), &SILK);
    ball(c, (10.0, 8.5), (3.4, 3.4), &MEAT);
    for s in [-1.0, 1.0] {
        let jaw = [
            (11.0, 8.5 + 2.4 * s, 1.3),
            (14.4, 8.5 + 4.4 * s, 1.1),
            (15.4, 8.5 + 1.2 * s, 0.5),
        ];
        tube(c, &jaw, &RIB);
    }
    c.rect((10, 7), 2, 1, EMBER[4]);
}

pub fn grasp(c: &mut Canvas) {
    field(c);
    ball(c, (4.0, 5.0), (4.0, 4.4), &TEAL);
    ball(c, (5.0, 5.4), (2.4, 2.8), &[INK; 5]);
    let tongue = bent((5.0, 5.6), (13.0, 3.0), (11.0, 11.0), (1.7, 1.4));
    cord(c, &tongue, &MEAT);
    cord(
        c,
        &[(11.0, 11.0, 1.4), (13.0, 14.0, 1.6), (9.4, 14.4, 0.8)],
        &MEAT,
    );
}

pub fn drain(c: &mut Canvas) {
    field(c);
    ball(c, (8.5, 8.5), (7.4, 7.4), &TEAL);
    ball(c, (8.5, 8.5), (5.8, 5.8), &MEAT);
    ball(c, (8.5, 8.5), (3.6, 3.6), &[INK; 5]);
    for step in 0..8 {
        let (sin, cos) = ((step as f32 + 0.5) / 8.0 * TAU).sin_cos();
        let at = |r: f32| (8.5 + cos * r, 8.5 + sin * r);
        let (from, to) = (at(5.0), at(2.6));
        tube(c, &[(from.0, from.1, 0.9), (to.0, to.1, 0.4)], &[RIB[4]; 5]);
    }
}

pub fn bile(c: &mut Canvas) {
    field(c);
    ball(c, (8.5, 13.4), (7.0, 2.8), &[EMBER[0]; 5]);
    ball(c, (8.0, 13.2), (5.0, 1.7), &[EMBER[2]; 5]);
    tube(c, &[(8.5, 7.6, 3.6), (9.4, 1.8, 0.5)], &[EMBER[1]; 5]);
    ball(c, (8.4, 7.8), (3.0, 3.0), &EMBER);
    c.rect((3, 9), 2, 2, EMBER[2]);
    c.rect((13, 8), 1, 2, EMBER[3]);
}

pub fn rupture(c: &mut Canvas) {
    field(c);
    for step in 0..9 {
        let (sin, cos) = (step as f32 / 9.0 * TAU).sin_cos();
        let far = if step % 2 == 0 { 8.0 } else { 6.4 };
        let ray = [(8.5, 8.5, 2.4), (8.5 + cos * far, 8.5 + sin * far, 0.5)];
        tube(c, &ray, &[EMBER[1 + step % 2]; 5]);
    }
    ball(
        c,
        (8.5, 8.5),
        (4.6, 4.6),
        &skin([0x2e1a4c, 0x542a70, 0x86429a, 0xb96cb6, 0xecaed2]),
    );
    ball(c, (9.0, 9.4), (2.8, 2.6), &EMBER);
    crack(c, &[(5.0, 7.0), (7.0, 8.0), (8.0, 5.0)], 4);
}
