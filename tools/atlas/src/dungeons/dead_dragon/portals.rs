//! The gash through which one goes in and out: in the open world it is among
//! dead scales, with fire behind; inside it is in the flesh, with the day behind.
use super::{EMBER, FLESH, PALE, RIB, Skin, ball, bent, cord, edge, skin, tube};
use crate::{paint::Canvas, palette::Color};
use std::f32::consts::TAU;

/// Scales without their color, some of them fallen.
const SCALES: Skin = skin([0x2c1f3b, 0x493350, 0x6b4c63, 0x93707a, 0xc09c97]);
const DAY: [Color; 4] = [
    [0x4f, 0x9f, 0xc4],
    [0x8f, 0xd8, 0xe2],
    [0xd8, 0xf6, 0xe0],
    [0xff, 0xff, 0xf0],
];

/// Half of the width of the gash at a height from 0, on the ground, to 1.
fn gash(part: f32) -> f32 {
    let wave = 1.6 * (part * 17.0).sin();
    ((part * 0.86 + 0.12) * TAU / 2.0).sin().max(0.0).powf(0.7) * 14.5 + wave
}

const TALL: f32 = 66.0;

pub fn portal(c: &mut Canvas, row: usize, frame: usize) {
    let is_exit = row == 1;
    let turn = frame as f32 / 8.0;
    if is_exit {
        flesh(c)
    } else {
        hide(c)
    }
    // Something breathes behind the gash.
    let breath = 0.8 * (turn * TAU).sin();
    for y in 0..TALL as i32 {
        let part = (y as f32 + 0.5) / TALL;
        let half = gash(part) + breath * (part * TAU / 2.0).sin();
        let middle = 2.0 * (part * 5.0).sin();
        for x in -26..=26 {
            let far = (x as f32 - middle).abs() / half.max(0.1);
            if far > 1.0 {
                continue;
            }
            let color = if is_exit {
                day(x, y, far, turn)
            } else {
                fire(x, y, far, turn)
            };
            c.dot((x, -y), color);
        }
    }
    lips(c, is_exit);
    edge(c);
}

/// Tongues that go up inside: the pattern moves by one of its lengths each turn.
fn fire(x: i32, y: i32, far: f32, turn: f32) -> Color {
    let (x, y) = (x as f32, y as f32);
    let flow =
        (y / 22.0 - turn + 0.22 * (x * 0.42 + (y / 22.0 - turn) * TAU).sin()).rem_euclid(1.0);
    let heat = 1.0 - far + 0.32 * (flow - 0.5);
    match heat {
        h if h > 0.83 => EMBER[4],
        h if h > 0.56 => EMBER[3],
        h if h > 0.32 => EMBER[2],
        h if h > 0.12 => EMBER[1],
        _ => EMBER[0],
    }
}

/// Light from outside, with dust that crosses it slowly.
fn day(x: i32, y: i32, far: f32, turn: f32) -> Color {
    let (u, w) = (x as f32, y as f32);
    let ray = ((u * 0.9 + w * 0.5) / 13.0 + turn).rem_euclid(1.0);
    let is_dust = [(-5, 12), (4, 30), (-2, 47), (6, 20)]
        .iter()
        .any(|&(a, b)| {
            let up = (b as f32 + turn * 8.0) as i32;
            x == a && y == up
        });
    match 1.0 - far {
        _ if is_dust => DAY[3],
        h if h > 0.55 + 0.12 * ray => DAY[3],
        h if h > 0.3 + 0.1 * ray => DAY[2],
        h if h > 0.13 => DAY[1],
        _ => DAY[0],
    }
}

/// A flank of the dragon that comes out of the ground, covered with scales.
fn hide(c: &mut Canvas) {
    let shape = |x: f32, y: f32| {
        let (u, w) = (x / 36.0, (y + 33.0) / 47.0);
        u * u + w * w <= 1.0 && y < 5.0 - (x / 9.0).powi(2) * 0.35
    };
    for y in -84..8 {
        for x in -40..=40 {
            if !shape(x as f32, y as f32) {
                continue;
            }
            // Rows of scales, each one over half of two others.
            let row = (y + 84) / 9;
            let down = (y + 84) % 9;
            let along = x + 40 + (row % 2) * 7;
            let (scale, inside) = (along / 14, along % 14 - 7);
            let edge = 8 - (inside * inside) / 8;
            let kind = (scale * 7 + row * 5) % 6;
            let light = -(x as f32) / 36.0 * 0.6 - (y as f32 + 36.0) / 48.0 * 0.6;
            let base = match light {
                l if l > 0.42 => 3,
                l if l > -0.05 => 2,
                _ => 1,
            };
            let tone = if down == edge || down > edge {
                0
            } else if down < 2 && inside < 2 && inside > -6 {
                base + 1
            } else if inside > 3 {
                base - 1
            } else {
                base
            };
            let color = if kind == 0 && down < edge {
                // Here the scale has fallen and dry flesh is seen.
                PALE[tone.min(2)]
            } else {
                SCALES[tone.min(4)]
            };
            c.dot((x, y), color);
        }
    }
    // The ribs that keep it open.
    for s in [-1.0, 1.0] {
        let curve = bent(
            (25.0 * s, 5.0),
            (39.0 * s, -34.0),
            (13.0 * s, -86.0),
            (5.6, 1.6),
        );
        cord(c, &curve, &RIB);
        let small = bent(
            (33.0 * s, 6.0),
            (45.0 * s, -10.0),
            (38.0 * s, -32.0),
            (4.0, 1.0),
        );
        cord(c, &small, &RIB);
    }
}

fn flesh(c: &mut Canvas) {
    let folds = [
        (0.0, -36.0, 32.0, 42.0),
        (-19.0, -24.0, 15.0, 29.0),
        (19.0, -24.0, 15.0, 29.0),
    ];
    for (x, y, rx, ry) in folds {
        ball(c, (x, y), (rx, ry), &FLESH);
    }
    for (x, y, rx, ry) in [
        (-25.0, 0.0, 11.0, 6.0),
        (25.0, 0.0, 11.0, 6.0),
        (0.0, 1.0, 20.0, 6.0),
    ] {
        ball(c, (x, y), (rx, ry), &PALE);
    }
    for s in [-1.0, 1.0] {
        let curve = bent(
            (29.0 * s, 4.0),
            (42.0 * s, -40.0),
            (9.0 * s, -83.0),
            (5.2, 1.8),
        );
        cord(c, &curve, &RIB);
        // Threads of flesh between the ribs and the gash.
        for (x, y) in [(31.0, -18.0), (29.0, -38.0), (23.0, -56.0)] {
            let thread = [(x * s, y - 5.0, 1.6), (15.0 * s, y, 2.6)];
            tube(c, &thread, &FLESH);
        }
    }
}

/// The two edges of the gash, thick and wet.
fn lips(c: &mut Canvas, is_exit: bool) {
    for s in [-1.0, 1.0] {
        let edge: Vec<_> = (0..=14)
            .map(|step| {
                let part = step as f32 / 14.0;
                let x = 2.0 * (part * 5.0).sin() + s * (gash(part) + 1.6);
                let thick = 2.2 + 1.6 * (part * TAU / 2.0).sin();
                (x, -part * TALL, thick)
            })
            .collect();
        let lip: Skin = if is_exit {
            FLESH
        } else {
            [FLESH[0], FLESH[1], FLESH[2], EMBER[1], EMBER[2]]
        };
        tube(c, &edge, &lip);
    }
    // Teeth of broken bone or drops along the edge.
    for (part, s) in [(0.25, -1.0), (0.45, 1.0), (0.62, -1.0), (0.78, 1.0)] {
        let x = 2.0 * (part * 5.0_f32).sin() + s * gash(part);
        let y = -part * TALL;
        let tooth = [(x + 2.0 * s, y, 2.2), (x - 4.5 * s, y + 3.0, 0.6)];
        cord(c, &tooth, &RIB);
    }
}
