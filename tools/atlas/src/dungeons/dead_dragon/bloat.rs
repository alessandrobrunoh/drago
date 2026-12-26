//! The bloat: a bag of burning bile on short legs. It swells before it bursts.
use super::{EMBER, RIB, Skin, Turn, ball, cord, crack, edge, lump, skin};
use crate::{characters::VIEW, paint::Canvas, palette::INK};
use std::f32::consts::TAU;

const BODY: Skin = skin([0x2e1a4c, 0x542a70, 0x86429a, 0xb96cb6, 0xecaed2]);
const LEGS: Skin = skin([0x281640, 0x45245e, 0x6a367c, 0x92549a, 0xc084b4]);

struct Pose {
    /// Size of the bag, and how high it is.
    wide: f32,
    tall: f32,
    high: f32,
    forward: f32,
    /// How bright the bile is, from 1 to 3.
    heat: usize,
    mouth: f32,
}

impl Pose {
    fn new(f: usize) -> Self {
        let mut pose = Self {
            wide: 12.6,
            tall: 12.0,
            high: 15.0,
            forward: 0.0,
            heat: 1,
            mouth: 0.2,
        };
        match f {
            0..6 => {
                let breath = (f as f32 / 6.0 * TAU).sin();
                pose.wide += 0.6 * breath;
                pose.tall += 0.7 * breath;
                pose.high += 0.5 * breath;
            }
            6..14 => {
                let turn = (f - 6) as f32 / 8.0 * TAU;
                pose.high += 1.2 * (turn * 2.0).sin();
                pose.wide += 0.6 * (turn * 2.0).cos();
                pose.tall -= 0.5 * (turn * 2.0).cos();
                pose.forward = 1.5;
            }
            14..33 => {
                // It strikes with its whole weight.
                let i = if f < 21 { f - 14 } else { (f - 21) % 6 };
                pose.forward = [-1.0, -3.0, -4.0, 6.0, 5.0, 2.0, 0.0][i];
                pose.high = [15.0, 17.0, 19.0, 13.0, 13.0, 14.0, 15.0][i];
                pose.tall = [12.0, 12.8, 13.4, 10.4, 11.0, 11.8, 12.0][i];
                pose.wide = [12.6, 12.0, 11.6, 14.4, 13.8, 13.0, 12.6][i];
                pose.mouth = [0.3, 0.6, 0.9, 1.0, 0.5, 0.3, 0.2][i];
            }
            33..40 => {
                let i = f - 33;
                pose.wide = [13.8, 15.4, 17.0, 18.4, 11.4, 12.0, 12.5][i];
                pose.tall = [13.2, 14.8, 16.4, 17.6, 11.0, 11.6, 12.0][i];
                pose.high = [16.0, 17.6, 19.4, 21.0, 14.0, 14.4, 15.0][i];
                pose.heat = [1, 2, 2, 3, 3, 2, 1][i];
                pose.mouth = [0.1, 0.0, 0.0, 0.1, 1.0, 0.7, 0.3][i];
            }
            40..42 => {
                pose.forward = -2.5;
                pose.wide = 13.6;
                pose.tall = 11.0;
                pose.mouth = 0.8;
            }
            _ => {}
        }
        pose
    }
}

pub fn paint(c: &mut Canvas, index: usize) {
    let (turn, f) = (Turn::new(index / VIEW), index % VIEW);
    if f >= 42 {
        burst(c, f - 42);
        return edge(c);
    }
    let pose = Pose::new(f);
    let walk = if (6..14).contains(&f) {
        (f - 6) as f32 / 8.0 * TAU
    } else {
        0.0
    };
    let mut legs: Vec<(f32, f32)> = [-1.0, 1.0]
        .into_iter()
        .flat_map(|side| [(side, 7.0), (side, 0.0), (side, -7.0)])
        .collect();
    legs.sort_by(|a, b| {
        turn.near(a.0 * 9.0, a.1)
            .total_cmp(&turn.near(b.0 * 9.0, b.1))
    });
    let (behind, before): (Vec<_>, Vec<_>) = legs
        .into_iter()
        .partition(|&(side, forward)| turn.near(side * 9.0, forward) <= 0.0);
    for &(side, forward) in &behind {
        leg(c, turn, side, forward, walk);
    }
    if !turn.shows_face() {
        face(c, turn, &pose);
    }
    bag(c, turn, &pose, f);
    if turn.shows_face() {
        face(c, turn, &pose);
    }
    for &(side, forward) in &before {
        leg(c, turn, side, forward, walk);
    }
    edge(c);
}

fn leg(c: &mut Canvas, turn: Turn, side: f32, forward: f32, walk: f32) {
    // Three legs at a time stay on the ground.
    let phase = walk
        + if (forward == 0.0) == (side > 0.0) {
            TAU / 2.0
        } else {
            0.0
        };
    let (step, lift) = if walk == 0.0 {
        (0.0, 0.0)
    } else {
        (2.4 * phase.cos(), 2.0 * phase.sin().max(0.0))
    };
    let hip = turn.at(side * 7.0, forward * 0.8, 7.0);
    let knee = turn.at(side * 12.0, forward * 1.2 + step * 0.5, 7.5 + lift);
    let foot = turn.at(side * 13.0, forward * 1.4 + step, 0.6 + lift);
    let joints = [
        (hip.0, hip.1, 2.6),
        (knee.0, knee.1, 2.1),
        (foot.0, foot.1, 1.3),
    ];
    cord(c, &joints, &LEGS);
}

fn bag(c: &mut Canvas, turn: Turn, pose: &Pose, f: usize) {
    let (x, y) = turn.at(0.0, pose.forward - 1.0, pose.high);
    lump(c, (x, y), (pose.wide, pose.tall), &BODY);
    // Where the skin is thin one sees the bile, that moves from side to side.
    let slosh = 1.2 * (f as f32 / 6.0 * TAU).sin();
    let glow: Skin = match pose.heat {
        1 => [BODY[1], EMBER[0], EMBER[1], EMBER[2], EMBER[3]],
        2 => [EMBER[0], EMBER[1], EMBER[2], EMBER[3], EMBER[4]],
        _ => [EMBER[1], EMBER[2], EMBER[3], EMBER[4], EMBER[4]],
    };
    let share = [0.0, 0.62, 0.7, 0.8][pose.heat];
    let low = (x + 1.5 + slosh * 0.4, y + pose.tall * 0.22);
    ball(c, low, (pose.wide * share, pose.tall * share * 0.86), &glow);
    // Bubbles, and the veins that keep everything together.
    let (w, t) = (pose.wide, pose.tall);
    for (dx, dy, r) in [(-0.3, 0.3, 1.9), (0.3, 0.05, 1.4), (0.12, 0.55, 1.6)] {
        let at = (x + dx * w + slosh, y + dy * t);
        ball(c, at, (r, r), &[EMBER[pose.heat + 1]; 5]);
    }
    for points in [
        [(-0.86, 0.1), (-0.5, 0.0), (-0.3, -0.42), (-0.34, -0.8)],
        [(0.2, -0.92), (0.3, -0.45), (0.66, -0.15), (0.92, -0.1)],
        [(-0.5, 0.0), (-0.42, 0.4), (-0.12, 0.62), (0.0, 0.94)],
        [(0.66, -0.15), (0.6, 0.35), (0.36, 0.7), (0.4, 0.86)],
    ] {
        for pair in points.windows(2) {
            let at =
                |(dx, dy): (f32, f32)| ((x + dx * w).round() as i32, (y + dy * t).round() as i32);
            c.line(at(pair[0]), at(pair[1]), BODY[1]);
        }
    }
    // Warts on the back.
    if turn.view >= 2 {
        for (dx, dy) in [(-0.45, -0.5), (0.1, -0.66), (0.42, -0.5)] {
            ball(c, (x + dx * w, y + dy * t), (2.2, 2.0), &BODY);
        }
    }
    if pose.heat == 3 {
        crack(
            c,
            &[
                (x - w * 0.7, y - t * 0.3),
                (x - w * 0.4, y - t * 0.5),
                (x - 1.0, y - t * 0.45),
            ],
            4,
        );
    }
}

fn face(c: &mut Canvas, turn: Turn, pose: &Pose) {
    let forward = pose.forward + pose.wide - 2.0;
    let high = pose.high - 5.0;
    let (x, y) = turn.at(0.0, forward, high);
    lump(c, (x, y), (6.0, 5.0), &LEGS);
    if !turn.shows_face() {
        return;
    }
    let mouth = turn.at(0.0, forward + 3.0, high - 1.8);
    let open = 0.9 + 2.0 * pose.mouth;
    ball(c, mouth, (3.6 - 1.2 * turn.sin, open), &[INK; 5]);
    if pose.mouth > 0.5 {
        ball(c, mouth, (2.0 - 0.6 * turn.sin, open - 1.2), &[EMBER[2]; 5]);
    }
    for side in [-1.0, 1.0] {
        let tooth = turn.at(side * 2.2, forward + 3.4, high - 0.8);
        cord(
            c,
            &[(tooth.0, tooth.1, 0.6), (tooth.0, tooth.1 + 1.6, 0.4)],
            &RIB,
        );
        if turn.view == 2 && side < 0.0 {
            continue;
        }
        let eye = turn.at(side * 3.4, forward + 2.0, high + 2.6);
        ball(c, eye, (1.7, 1.5), &[INK; 5]);
        ball(c, eye, (1.0, 0.9), &[EMBER[4]; 5]);
    }
}

/// The skin opens, and the bile runs on the ground.
fn burst(c: &mut Canvas, i: usize) {
    let spread = [10.0, 15.0, 19.0, 21.0, 22.0, 22.0, 21.0][i];
    let heat = [3, 3, 2, 2, 1, 1, 0][i];
    ball(c, (0.0, 1.0), (spread, spread * 0.42), &[EMBER[0]; 5]);
    ball(
        c,
        (0.0, 1.0),
        (spread - 2.0, spread * 0.42 - 1.4),
        &[EMBER[heat]; 5],
    );
    ball(
        c,
        (-2.0, 1.4),
        (spread * 0.5, spread * 0.18),
        &[EMBER[heat + 1]; 5],
    );
    // What is left of the bag falls on itself.
    let tall = [15.0, 11.0, 8.0, 6.0, 5.0, 4.4, 4.0][i];
    let wide = [15.0, 15.0, 14.0, 13.0, 12.0, 11.6, 11.4][i];
    lump(c, (0.0, 2.0 - tall), (wide, tall), &BODY);
    ball(
        c,
        (1.0, 1.0 - tall * 1.3),
        (wide * 0.6, tall * 0.5),
        &[INK; 5],
    );
    ball(
        c,
        (1.0, 1.6 - tall * 1.2),
        (wide * 0.48, tall * 0.34),
        &[EMBER[heat]; 5],
    );
    for (x, lean) in [(-0.7, -5.0), (0.1, 1.0), (0.75, 5.0)] {
        let x = x * wide;
        let flap = [(x, 1.0 - tall, 2.6), (x + lean, -1.0 - tall * 1.5, 1.2)];
        cord(c, &flap, &BODY);
    }
    // Drops in the air, for a moment.
    if i < 4 {
        let far = 12.0 + 5.0 * i as f32;
        let fall = (i * i) as f32 * 2.0;
        for (dx, dy) in [
            (-1.0, -0.9),
            (-0.45, -1.4),
            (0.3, -1.5),
            (0.9, -1.1),
            (1.25, -0.5),
        ] {
            let r = 2.8 - 0.4 * i as f32;
            ball(c, (dx * far, dy * far - 4.0 + fall), (r, r), &EMBER);
        }
    }
}
