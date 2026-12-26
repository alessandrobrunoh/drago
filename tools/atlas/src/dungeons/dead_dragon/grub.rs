//! The larva: a fat worm with a hard head, and embers in its belly.
use super::{EMBER, RIB, Skin, Turn, ball, cord, edge, lump, skin, tube};
use crate::{characters::VIEW, paint::Canvas, palette::INK};
use std::f32::consts::TAU;

const BODY: Skin = skin([0x6a3a52, 0xa8706c, 0xdcae88, 0xf6d9a8, 0xfff6d8]);
const HEAD: Skin = skin([0x32163a, 0x5c2440, 0x8f3a3f, 0xc4633f, 0xf09a56]);
const RINGS: usize = 6;

/// How the body is held: each number goes from the tail to the head.
struct Pose {
    /// Of the whole body.
    forward: f32,
    /// Distance between two rings, and how high the middle goes.
    pitch: f32,
    arch: f32,
    /// Of the head only.
    reach: f32,
    rise: f32,
    /// How open the jaws are, from 0 to 1.
    jaws: f32,
    puff: f32,
    /// From 0 to 1, once it is dead.
    flat: f32,
}

impl Pose {
    fn new(f: usize) -> Self {
        let mut pose = Self {
            forward: 0.0,
            pitch: 4.6,
            arch: 0.0,
            reach: 0.0,
            rise: 0.0,
            jaws: 0.25,
            puff: 0.0,
            flat: 0.0,
        };
        match f {
            0..6 => {
                let turn = f as f32 / 6.0 * TAU;
                pose.puff = 0.35 * turn.sin();
                pose.rise = 0.7 + 0.8 * turn.cos();
            }
            6..14 => {
                // It gathers, then throws itself forward.
                let turn = (f - 6) as f32 / 8.0 * TAU;
                pose.arch = 4.0 - 4.0 * turn.cos();
                pose.pitch = 4.3 + 0.8 * turn.cos();
                pose.forward = 1.5 * turn.sin();
                pose.rise = 1.0 + turn.sin();
            }
            14..21 => {
                let i = f - 14;
                pose.arch = [3.0, 7.0, 9.0, 1.0, 0.0, 0.0, 0.0][i];
                pose.pitch = [4.2, 3.7, 3.5, 5.6, 5.4, 5.0, 4.7][i];
                pose.reach = [-1.0, -3.0, -4.0, 5.0, 4.0, 2.0, 0.5][i];
                pose.rise = [2.0, 5.0, 7.0, 4.0, 1.0, 0.0, 0.5][i];
                pose.jaws = [0.4, 0.8, 1.0, 1.0, 0.1, 0.0, 0.2][i];
                pose.forward = [0.0, -2.0, -3.0, 4.0, 4.0, 2.0, 0.0][i];
            }
            21..42 => {
                let i = (f - 21) % 7;
                pose.puff = [0.2, 0.5, 0.9, 1.2, 0.0, 0.2, 0.1][i];
                pose.rise = [1.0, 3.0, 5.0, 5.0, 1.0, 1.0, 0.5][i];
                pose.jaws = [0.2, 0.3, 0.3, 0.6, 1.0, 0.6, 0.3][i];
                if f >= 40 {
                    pose.forward = -3.0;
                    pose.arch = 5.0;
                    pose.pitch = 3.9;
                    pose.puff = 0.0;
                }
            }
            _ => {
                let i = f - 42;
                pose.arch = [7.0, 9.0, 5.0, 2.0, 0.0, 0.0, 0.0][i];
                pose.pitch = [3.8, 3.5, 4.0, 4.4, 4.7, 4.8, 4.8][i];
                pose.rise = [5.0, 7.0, 3.0, 0.0, -1.0, -1.0, -1.0][i];
                pose.jaws = 0.8;
                pose.flat = [0.0, 0.1, 0.3, 0.55, 0.8, 0.9, 1.0][i];
            }
        }
        pose
    }
}

pub fn paint(c: &mut Canvas, index: usize) {
    let (turn, f) = (Turn::new(index / VIEW), index % VIEW);
    let pose = Pose::new(f);
    let is_dead = f >= 42;
    let ring = |i: usize| {
        let along = i as f32 / (RINGS - 1) as f32;
        let forward = pose.forward + (i as f32 - 2.9) * pose.pitch;
        let swell = (along * TAU / 2.0 * 0.9 + 0.35).sin();
        let r = (3.2 + 3.6 * swell + pose.puff * swell) * (1.0 - 0.3 * pose.flat);
        let lift = pose.arch * (along * TAU / 2.0).sin();
        (forward, r, r * 0.86 + lift)
    };
    let mut order: Vec<usize> = (0..RINGS).collect();
    if !turn.shows_face() {
        order.reverse();
        head(c, turn, &pose, is_dead);
    }
    for i in order {
        let (forward, r, high) = ring(i);
        let (x, y) = turn.at(0.0, forward, high);
        legs(c, turn, forward, r, high, i, f);
        lump(c, (x, y), (r, r * 0.92), &BODY);
        // Embers seen through the belly, on the side that is not in the light.
        if i > 0 && pose.flat < 0.7 {
            let heat = 1 + usize::from((f + i).is_multiple_of(3));
            let skin = [
                EMBER[0],
                EMBER[heat],
                EMBER[heat],
                EMBER[heat + 1],
                EMBER[heat + 1],
            ];
            let lower = r * 0.42;
            ball(c, (x + 0.8, y + lower), (r * 0.6, r * 0.36), &skin);
        }
        // Short bristles on the back.
        if i % 2 == 1 {
            let (x, y) = (x - 0.5, y - r * 0.9);
            tube(c, &[(x, y, 0.8), (x - 0.8 * turn.sin, y - 2.4, 0.7)], &RIB);
        }
    }
    if turn.shows_face() {
        head(c, turn, &pose, is_dead);
    }
    edge(c);
}

fn legs(c: &mut Canvas, turn: Turn, forward: f32, r: f32, high: f32, i: usize, f: usize) {
    if i == 0 || i > 4 {
        return;
    }
    let step = if (6..14).contains(&f) {
        1.6 * ((f - 6) as f32 / 8.0 * TAU + i as f32 * 1.6).sin()
    } else {
        0.0
    };
    for side in [-1.0, 1.0] {
        let hip = turn.at(side * r * 0.6, forward, high * 0.6);
        let foot = turn.at(side * (r + 2.2), forward + step, 0.0);
        tube(c, &[(hip.0, hip.1, 1.2), (foot.0, foot.1, 1.0)], &HEAD);
    }
}

fn head(c: &mut Canvas, turn: Turn, pose: &Pose, is_dead: bool) {
    let forward = pose.forward + 2.7 * pose.pitch + pose.reach;
    let high = (5.6 + pose.rise) * (1.0 - 0.35 * pose.flat);
    let (x, y) = turn.at(0.0, forward, high);
    // The jaws come out of the sides and close in front.
    let jaws = |c: &mut Canvas| {
        for side in [-1.0, 1.0] {
            let open = 1.8 + 3.2 * pose.jaws;
            let from = turn.at(side * 3.4, forward + 3.0, high - 1.6);
            let elbow = turn.at(side * (open + 2.4), forward + 7.0, high - 2.4);
            let tip = turn.at(side * open * 0.5, forward + 10.5, high - 2.8);
            let claw = [
                (from.0, from.1, 1.6),
                (elbow.0, elbow.1, 1.4),
                (tip.0, tip.1, 1.0),
            ];
            cord(c, &claw, &RIB);
        }
    };
    if !turn.shows_face() {
        jaws(c);
    }
    lump(c, (x, y), (5.8, 5.2), &HEAD);
    if turn.shows_face() {
        // The mouth, then what is around it.
        let mouth = turn.at(0.0, forward + 5.0, high - 2.6);
        let open = 0.8 + 1.4 * pose.jaws;
        ball(
            c,
            mouth,
            (1.6 + open * (1.0 - 0.4 * turn.sin), open),
            &[INK; 5],
        );
        jaws(c);
        for side in [-1.0, 1.0] {
            if turn.view == 2 && side < 0.0 {
                continue;
            }
            let (x, y) = turn.at(side * 3.2, forward + 3.4, high + 1.4);
            ball(c, (x, y), (1.9, 1.7), &[INK; 5]);
            if !is_dead {
                ball(c, (x, y), (1.2, 1.1), &[EMBER[3]; 5]);
                c.dot((x.round() as i32, y.round() as i32), EMBER[4]);
            }
        }
    }
    // A plate over its neck.
    let (x, y) = turn.at(0.0, forward - 2.4, high + 2.4);
    ball(c, (x, y), (4.0, 2.4), &HEAD);
}
