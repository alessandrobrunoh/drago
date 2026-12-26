//! The heart: the same from every side, because it never turns.
use super::{
    EMBER, MEAT, PALE, Skin, Spot, ball, bent, cord, crack, edge, lump, mixed, skin, tube,
};
use crate::{paint::Canvas, palette::INK};
use std::f32::consts::TAU;

/// Just before it beats.
const HOT: Skin = skin([0x8a1c2e, 0xd63a2a, 0xff6a2c, 0xffa03e, 0xffe07a]);
/// Its vessels, darker than the rest.
const VESSEL: Skin = skin([0x35173c, 0x5a2450, 0x86385c, 0xb25a68, 0xd98a80]);
/// Of the small ones that feed the muscle.
const RUN: Skin = skin([0x5a1434, 0x7c1c3c, 0xa02c46, 0xcc4c54, 0xf0887a]);

struct Mood {
    /// From 1, full of fire, to -1, when it has thrown everything out.
    swell: f32,
    /// How much light comes out of its cracks, from 0 to 4.
    heat: usize,
    /// From 0 to 1, once it is dead.
    sag: f32,
}

impl Mood {
    fn new(f: usize) -> Self {
        let calm = |f: usize, count: usize| {
            let turn = f as f32 / count as f32;
            Self {
                swell: 0.14 + 0.2 * (turn * TAU).sin(),
                heat: 1 + usize::from((turn * TAU).sin() > 0.4),
                sag: 0.0,
            }
        };
        match f {
            0..6 => calm(f, 6),
            6..14 => calm(f - 6, 8),
            21..30 => Self {
                swell: [0.3, 0.52, 0.74, 0.9, 1.0, -1.0, -0.7, -0.3, 0.05][f - 21],
                heat: [2, 2, 3, 3, 4, 4, 3, 2, 1][f - 21],
                sag: 0.0,
            },
            38..45 => Self {
                swell: [0.25, 0.4, 0.5, -0.5, -0.3, -0.1, 0.1][f - 38],
                heat: [2, 2, 3, 3, 2, 2, 1][f - 38],
                sag: 0.0,
            },
            45..55 => Self {
                swell: [0.5, -0.6, 0.3, -0.3, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0][f - 45],
                heat: [3, 3, 2, 2, 1, 1, 1, 0, 0, 0][f - 45],
                sag: [0.0, 0.04, 0.1, 0.22, 0.4, 0.6, 0.78, 0.92, 1.0, 1.0][f - 45],
            },
            _ => calm(f % 7, 7),
        }
    }

    fn at(&self, (x, y): Spot) -> Spot {
        let (wide, tall) = self.size();
        (x * wide, y * tall)
    }

    fn size(&self) -> Spot {
        (
            1.0 + 0.12 * self.swell + 0.2 * self.sag,
            (1.0 + 0.1 * self.swell) * (1.0 - 0.52 * self.sag),
        )
    }

    fn joints(&self, joints: &[(f32, f32, f32)]) -> Vec<(f32, f32, f32)> {
        joints
            .iter()
            .map(|&(x, y, r)| {
                let (x, y) = self.at((x, y));
                (
                    x,
                    y,
                    r * (1.0 + 0.08 * self.swell) * (1.0 - 0.25 * self.sag),
                )
            })
            .collect()
    }

    fn skin(&self, of: &Skin) -> Skin {
        let hot = [0.0, 0.0, 0.12, 0.3, 0.55][self.heat];
        let dead = (self.sag * 1.2).min(0.85);
        std::array::from_fn(|i| mixed(mixed(of[i], HOT[i], hot), PALE[i], dead))
    }
}

pub fn frame(c: &mut Canvas, _: usize, index: usize) {
    let f = index % 55;
    let mood = Mood::new(f);
    let (meat, vessel) = (mood.skin(&MEAT), mood.skin(&VESSEL));
    roots(c, &mood, &vessel);

    // What brought the blood to the rest of the dragon, cut long ago.
    let arch = mood.joints(&[
        (-6.0, -56.0, 8.5),
        (-8.0, -76.0, 8.5),
        (2.0, -88.0, 8.0),
        (17.0, -88.0, 7.4),
        (27.0, -79.0, 6.8),
    ]);
    let left = mood.joints(&[
        (-16.0, -56.0, 6.0),
        (-24.0, -72.0, 5.8),
        (-37.0, -78.0, 5.2),
    ]);
    let right = mood.joints(&[(16.0, -54.0, 5.4), (30.0, -62.0, 5.0), (41.0, -61.0, 4.4)]);
    for (joints, depth) in [(&left, 0.7), (&right, 0.7), (&arch, 0.75)] {
        cord(c, joints, &vessel);
        let &(x, y, r) = joints.last().unwrap();
        lump(c, (x, y), (r * 0.96, r * 0.96), &vessel);
        ball(c, (x, y), (r * depth, r * depth), &[INK; 5]);
        if mood.heat > 1 {
            let core = r * depth * 0.6;
            ball(c, (x, y + 0.6), (core, core), &[EMBER[mood.heat - 1]; 5]);
        }
    }
    let (wide, tall) = mood.size();
    let part = |c: &mut Canvas, (x, y): Spot, (rx, ry): Spot, skin: &Skin| {
        lump(c, mood.at((x, y)), (rx * wide, ry * tall), skin);
    };
    part(c, (-21.0, -55.0), (15.0, 12.5), &vessel);
    part(c, (21.0, -53.0), (14.0, 12.0), &vessel);
    // Its two halves, that become narrow towards the floor.
    cord(
        c,
        &mood.joints(&[(17.0, -37.0, 21.0), (11.0, -17.0, 12.0)]),
        &meat,
    );
    cord(
        c,
        &mood.joints(&[(-7.0, -39.0, 27.0), (3.0, -17.0, 15.0)]),
        &meat,
    );
    fibres(c, &mood, &meat);

    // Vessels that run on it, from the furrow between its two halves.
    let runs: [&[(f32, f32, f32)]; 5] = [
        &[
            (6.0, -61.0, 2.8),
            (17.0, -46.0, 2.4),
            (18.0, -28.0, 2.0),
            (12.0, -10.0, 1.2),
        ],
        &[(18.0, -44.0, 1.8), (26.0, -38.0, 1.5), (32.0, -28.0, 1.0)],
        &[(18.0, -28.0, 1.6), (8.0, -20.0, 1.3), (4.0, -10.0, 1.0)],
        &[
            (-2.0, -63.0, 2.4),
            (-14.0, -55.0, 2.0),
            (-25.0, -43.0, 1.5),
            (-28.0, -30.0, 1.0),
        ],
        &[
            (-14.0, -55.0, 1.6),
            (-10.0, -45.0, 1.3),
            (-13.0, -39.0, 1.0),
        ],
    ];
    let run_skin = mood.skin(&RUN);
    for run in runs {
        // A line of shadow keeps it on the muscle.
        let below: Vec<_> = run.iter().map(|&(x, y, r)| (x + 1.0, y + 1.0, r)).collect();
        tube(c, &mood.joints(&below), &[meat[0]; 5]);
        tube(c, &mood.joints(run), &run_skin);
    }
    if mood.heat > 0 {
        embers(c, &mood);
    }
    if (41..44).contains(&f) {
        spit(c, &mood, f - 41);
    }
    edge(c);
}

/// Lines of muscle that turn around it, only a tone apart from the rest.
fn fibres(c: &mut Canvas, mood: &Mood, meat: &Skin) {
    let source = c.image.clone();
    for (x, y, pixel) in source.enumerate_pixels() {
        let p = (x as i32 - c.anchor.0, y as i32 - c.anchor.1);
        let (wide, tall) = mood.size();
        let (u, w) = (p.0 as f32 / wide, p.1 as f32 / tall);
        let bend = w + 0.018 * (u - 6.0).powi(2) + u * 0.55;
        if bend.rem_euclid(8.0) < 1.3 {
            let color = [pixel[0], pixel[1], pixel[2]];
            if let Some(tone @ 1..) = meat.iter().position(|tone| *tone == color) {
                c.dot(p, meat[tone - 1]);
            }
        }
    }
}

fn embers(c: &mut Canvas, mood: &Mood) {
    let cracks: [&[Spot]; 6] = [
        &[
            (-20.0, -41.0),
            (-14.0, -36.0),
            (-15.0, -28.0),
            (-8.0, -22.0),
            (-7.0, -14.0),
        ],
        &[(-14.0, -36.0), (-6.0, -38.0), (0.0, -33.0), (7.0, -36.0)],
        &[(-8.0, -22.0), (-1.0, -24.0), (3.0, -19.0)],
        &[(24.0, -50.0), (22.0, -42.0), (27.0, -34.0), (24.0, -28.0)],
        &[(27.0, -34.0), (33.0, -38.0)],
        &[(-28.0, -36.0), (-25.0, -29.0), (-15.0, -28.0)],
    ];
    for (index, points) in cracks.into_iter().enumerate() {
        // The smaller ones light up later.
        if index > 2 + mood.heat {
            continue;
        }
        let points: Vec<_> = points.iter().map(|&p| mood.at(p)).collect();
        if mood.heat >= 3 {
            let glow: Vec<_> = points.iter().map(|&(x, y)| (x, y, 1.9)).collect();
            tube(c, &glow, &[EMBER[mood.heat - 2]; 5]);
        }
        crack(c, &points, mood.heat);
    }
    if mood.heat >= 3 {
        // One sees through the thinnest point.
        let grow = mood.heat as f32;
        ball(c, mood.at((-11.0, -30.0)), (grow + 2.0, grow + 1.0), &EMBER);
    }
}

/// Roots with which it holds to the floor.
fn roots(c: &mut Canvas, mood: &Mood, vessel: &Skin) {
    for (x, y, bend) in [
        (-50.0, -13.0, -6.0),
        (48.0, -15.0, 5.0),
        (-62.0, 6.0, 7.0),
        (60.0, 3.0, -6.0),
        (-41.0, 20.0, -4.0),
        (38.0, 21.0, 6.0),
        (-8.0, 27.0, 5.0),
    ] {
        let root = bent(
            (x * 0.2, -6.0),
            (x * 0.55 + bend, y * 0.35 - 5.0),
            (x, y),
            (6.4, 1.3),
        );
        cord(c, &root, vessel);
        if mood.heat > 2 {
            let points: Vec<_> = root[1..5].iter().map(|&(x, y, _)| (x, y)).collect();
            crack(c, &points, mood.heat - 1);
        }
    }
    let foot = if mood.sag > 0.5 { 33.0 } else { 27.0 };
    lump(c, (0.0, -2.0), (foot, 10.0), vessel);
}

/// Embers thrown out of its open vessels.
fn spit(c: &mut Canvas, mood: &Mood, step: usize) {
    let (x, y) = mood.at((27.0, -79.0));
    let far = 5.0 + 7.0 * step as f32;
    for (dx, dy, r) in [(0.9, -0.5, 2.8), (0.4, -1.0, 2.2), (1.2, 0.1, 1.8)] {
        let at = (x + dx * far, y + dy * far);
        ball(
            c,
            at,
            (r, r),
            &[EMBER[1], EMBER[2], EMBER[3], EMBER[4], EMBER[4]],
        );
    }
    let (x, y) = mood.at((-37.0, -78.0));
    ball(c, (x - far * 0.7, y - far * 0.8), (2.2, 2.2), &EMBER);
}
