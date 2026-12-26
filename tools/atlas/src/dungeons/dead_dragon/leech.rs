//! The leech: it stands on its tail, with a round mouth full of teeth on top.
use super::{EMBER, RIB, Skin, Spot, Turn, ball, bent, cord, edge, lump, skin, tube};
use crate::{characters::VIEW, paint::Canvas, palette::INK};
use std::f32::consts::TAU;

const BODY: Skin = skin([0x122a42, 0x1c5064, 0x2f8288, 0x58b8a2, 0xb2ead0]);
const BELLY: Skin = skin([0x38506a, 0x5f8c90, 0x93bfa8, 0xc8e2bc, 0xf2f8dc]);
const GUMS: Skin = skin([0x5c1838, 0x962846, 0xd0485a, 0xf08076, 0xffc0a4]);

struct Pose {
    /// Where the head is, from the tail: forward, height, and to one side.
    head: (f32, f32, f32),
    /// How much the neck goes back before it comes to the head.
    neck: f32,
    /// How open the mouth is, from 0 to 1.
    mouth: f32,
    /// Length of the tongue.
    tongue: f32,
    thick: f32,
}

impl Pose {
    fn new(f: usize) -> Self {
        let turn = |count: f32, from: usize| (f - from) as f32 / count * TAU;
        let mut pose = Self {
            head: (6.0, 27.0, 0.0),
            neck: -6.0,
            mouth: 0.4,
            tongue: 0.0,
            thick: 1.0,
        };
        match f {
            0..6 => {
                let turn = turn(6.0, 0);
                pose.head = (6.0 + 0.8 * turn.cos(), 27.0 + 1.2 * turn.sin(), turn.cos());
                pose.mouth = 0.35 + 0.1 * turn.sin();
            }
            6..14 => {
                // It drags itself forward, low, from side to side.
                let turn = turn(8.0, 6);
                pose.head = (
                    10.0 + 2.5 * turn.cos(),
                    20.0 + 2.4 * turn.sin(),
                    3.0 * turn.sin(),
                );
                pose.neck = -5.0 - 2.5 * turn.cos();
            }
            14..21 => {
                let i = f - 14;
                pose.head = [
                    (3.0, 29.0, 0.0),
                    (-2.0, 31.0, 0.0),
                    (-5.0, 32.0, 0.0),
                    (17.0, 15.0, 0.0),
                    (16.0, 13.0, 0.0),
                    (12.0, 19.0, 0.0),
                    (8.0, 24.0, 0.0),
                ][i];
                pose.neck = [-7.0, -9.0, -11.0, 0.0, 0.0, -3.0, -5.0][i];
                pose.mouth = [0.5, 0.8, 1.0, 1.0, 0.5, 0.4, 0.4][i];
            }
            21..33 => {
                let i = (f - 21) % 6;
                pose.head.0 = [4.0, 1.0, -1.0, 14.0, 11.0, 8.0][i];
                pose.mouth = [0.5, 0.7, 0.9, 1.0, 0.7, 0.5][i];
            }
            33..40 => {
                // The tongue leaves, or it holds on to its prey.
                let i = f - 33;
                pose.head = [
                    (3.0, 28.0, 0.0),
                    (0.0, 30.0, 0.0),
                    (-3.0, 31.0, 0.0),
                    (-5.0, 31.0, 0.0),
                    (14.0, 20.0, 0.0),
                    (14.0, 19.0, 0.0),
                    (12.0, 20.0, 0.0),
                ][i];
                pose.neck = [-7.0, -8.0, -10.0, -11.0, -1.0, -1.0, -2.0][i];
                pose.mouth = [0.5, 0.7, 0.9, 1.0, 1.0, 1.0, 0.95][i];
                pose.tongue = [0.0, 0.0, 0.0, 2.0, 13.0, 10.0, 7.0][i];
                pose.thick = [1.0, 1.02, 1.05, 1.1, 1.0, 1.05, 1.08][i];
            }
            40..42 => {
                pose.head = if f == 40 {
                    (-3.0, 24.0, 2.0)
                } else {
                    (1.0, 26.0, 1.0)
                };
                pose.mouth = 0.9;
            }
            _ => {
                let i = f - 42;
                pose.head = [
                    (-2.0, 26.0, 1.0),
                    (-4.0, 27.0, 3.0),
                    (2.0, 22.0, 5.0),
                    (10.0, 13.0, 6.0),
                    (15.0, 5.0, 7.0),
                    (16.0, 4.0, 7.0),
                    (16.0, 3.0, 7.0),
                ][i];
                pose.neck = [-7.0, -9.0, -5.0, -1.0, 3.0, 4.0, 4.0][i];
                pose.mouth = [0.9, 1.0, 0.8, 0.6, 0.4, 0.3, 0.3][i];
                pose.thick = [1.0, 1.0, 0.98, 0.94, 0.9, 0.84, 0.8][i];
            }
        }
        pose
    }
}

pub fn paint(c: &mut Canvas, index: usize) {
    let (turn, f) = (Turn::new(index / VIEW), index % VIEW);
    let pose = Pose::new(f);
    let (forward, high, side) = pose.head;
    let thick = pose.thick;

    // The tail stays on the ground, and moves a little.
    let sway = if (6..14).contains(&f) {
        4.0 * ((f - 6) as f32 / 8.0 * TAU + 2.0).sin()
    } else {
        2.0
    };
    let ends = [
        turn.at(0.0, 1.0, 5.0),
        turn.at(sway * 0.6, -8.0, 4.0),
        turn.at(sway, -15.0, 2.0),
    ];
    let tail = bent(ends[0], ends[1], ends[2], (6.2 * thick, 1.6));
    // From the ground to the head it bends as an S.
    let middle = high * 0.55;
    let low = turn.at(0.0, 0.0, 5.0);
    let knee = turn.at(side * 0.3, pose.neck * 0.3 + 3.0, middle * 0.6);
    let neck = turn.at(side * 0.7, pose.neck, middle + 3.0);
    let top = turn.at(side, forward - 3.0, high);
    let mut body = bent(low, knee, neck, (7.0 * thick, 6.4 * thick));
    let upper = bent(
        neck,
        turn.at(side, pose.neck + 1.0, high),
        top,
        (6.4 * thick, 5.4),
    );
    body.extend(&upper[1..]);

    let is_behind = turn.view >= 3;
    if !is_behind {
        cord(c, &tail, &BODY);
    }
    if is_behind {
        mouth(c, turn, &pose);
    }
    cord(c, &body, &BODY);
    rings(c, turn, &body);
    if is_behind {
        cord(c, &tail, &BODY);
        // Seen from behind, spots go along its back.
        for &(x, y, r) in body.iter().skip(2).step_by(4) {
            ball(c, (x, y), (r * 0.34, r * 0.3), &[BODY[4]; 5]);
        }
    } else {
        mouth(c, turn, &pose);
    }
    edge(c);
}

/// Folds of the skin, and a pale belly on the side of the face.
fn rings(c: &mut Canvas, turn: Turn, body: &[(f32, f32, f32)]) {
    if turn.shows_face() {
        let front = 2.6 * turn.sin;
        let belly: Vec<_> = body[1..]
            .iter()
            .map(|&(x, y, r)| (x + front, y + 0.6, r * (0.56 - 0.12 * turn.sin)))
            .collect();
        tube(c, &belly, &BELLY);
    }
    for pair in body.windows(2).step_by(2) {
        let ((x, y, r), (u, w, _)) = (pair[0], pair[1]);
        let long = (u - x).hypot(w - y).max(0.1);
        let across = (-(w - y) / long, (u - x) / long);
        for step in -8..=8 {
            let t = step as f32 / 8.0;
            let sag = 1.2 * (1.0 - t * t);
            let p = (
                (x + across.0 * r * t).round() as i32,
                (y + across.1 * r * t + sag).round() as i32,
            );
            if let Some(color) = c
                .image
                .get_pixel_checked((p.0 + c.anchor.0) as u32, (p.1 + c.anchor.1) as u32)
            {
                let color = [color[0], color[1], color[2]];
                for skin in [&BODY, &BELLY] {
                    if let Some(tone @ 1..) = skin.iter().position(|tone| *tone == color) {
                        c.dot(p, skin[tone - 1]);
                    }
                }
            }
        }
    }
}

/// A round mouth, seen more or less from the side.
fn mouth(c: &mut Canvas, turn: Turn, pose: &Pose) {
    let (forward, high, side) = pose.head;
    let at = turn.at(side, forward, high);
    let grow = 0.8 + 0.35 * pose.mouth;
    // Narrow in profile, a full circle from the front.
    let (wide, tall) = [(8.2, 7.8), (7.0, 7.8), (4.6, 7.8), (6.6, 6.6), (7.4, 5.6)][turn.view];
    let size: Spot = (wide * grow, tall * grow);
    if !turn.shows_face() {
        tongue(c, turn, pose, at);
        lump(c, at, size, &BODY);
        return;
    }
    lump(c, at, size, &BODY);
    let shift = 1.4 * turn.sin;
    let inner = (at.0 + shift, at.1 + 0.4);
    ball(c, inner, (size.0 * 0.8, size.1 * 0.8), &GUMS);
    let hole = (size.0 * 0.52 * grow, size.1 * 0.52 * grow);
    ball(c, inner, hole, &[INK; 5]);
    // Teeth all around, that point to the middle.
    for step in 0..8 {
        let angle = (step as f32 + 0.5) / 8.0 * TAU;
        let (sin, cos) = angle.sin_cos();
        let from = (inner.0 + cos * size.0 * 0.68, inner.1 + sin * size.1 * 0.68);
        let to = (inner.0 + cos * size.0 * 0.36, inner.1 + sin * size.1 * 0.36);
        tube(
            c,
            &[(from.0, from.1, 1.1), (to.0, to.1, 0.5)],
            &[RIB[3], RIB[3], RIB[4], RIB[4], RIB[4]],
        );
    }
    tongue(c, turn, pose, inner);
}

fn tongue(c: &mut Canvas, turn: Turn, pose: &Pose, from: Spot) {
    if pose.tongue <= 0.0 {
        return;
    }
    let (forward, high, side) = pose.head;
    let tip = turn.at(side, forward + pose.tongue, high - 3.0);
    let middle = turn.at(side, forward + pose.tongue * 0.6, high + 2.0);
    cord(c, &bent(from, middle, tip, (2.6, 1.8)), &GUMS);
    ball(
        c,
        tip,
        (2.6, 2.4),
        &[GUMS[1], GUMS[2], GUMS[3], GUMS[4], EMBER[4]],
    );
}
