//! Inside the dead dragon: flesh and membranes, walls held up by ribs, embers
//! that still run in the veins, and what feeds on them.
//!
//! Everything here is round, so shapes are not made of flat pieces: a [`ball`]
//! or a [`tube`] takes one of the five tones of its [`Skin`] at each pixel, from
//! the light that comes from the top left.

pub mod bloat;
pub mod grub;
mod heart;
pub mod leech;
mod portals;
mod props;
pub mod signs;

use super::{Boss, Look};
use crate::{
    paint::Canvas,
    palette::{Color, INK},
    scenery,
};
use std::f32::consts::TAU;

pub const LOOK: Look = Look {
    tile,
    wall,
    prop: props::prop,
    portal: portals::portal,
    ways: super::passages::CARCASS,
    boss: Some(Boss {
        actor: "Heart",
        group: "HEART",
        paint: heart::frame,
    }),
};

/// From the deepest shadow to the reflections.
type Skin = [Color; 5];
/// A point of the screen before it falls on a pixel.
type Spot = (f32, f32);

const fn skin(tones: [u32; 5]) -> Skin {
    let mut skin = [[0; 3]; 5];
    let mut index = 0;
    while index < 5 {
        let n = tones[index];
        skin[index] = [(n >> 16) as u8, (n >> 8) as u8, n as u8];
        index += 1;
    }
    skin
}

const FLESH: Skin = skin([0x3d1631, 0x642443, 0x933550, 0xc05560, 0xe88a7c]);
const MEAT: Skin = skin([0x4a1230, 0x861a3a, 0xc02f41, 0xe85a4c, 0xff9c7a]);
const RIB: Skin = skin([0x5a4560, 0x93798a, 0xcdb096, 0xecd7ac, 0xfff6d4]);
const EMBER: Skin = skin([0x8a1c2e, 0xd63a2a, 0xff7f26, 0xffc64a, 0xfff4ae]);
const SILK: Skin = skin([0x4b2a52, 0x7f4a70, 0xb87c8c, 0xdeb0a6, 0xf8dcc4]);
/// Of what is dead, and of what hangs behind.
const PALE: Skin = skin([0x341a38, 0x533049, 0x76495c, 0x966474, 0xb58a8e]);

/// Darker than what walks on it, with little between a tone and the next.
const FLOOR: [Color; 4] = [
    [0x47, 0x1f, 0x35],
    [0x52, 0x25, 0x3b],
    [0x5d, 0x2c, 0x43],
    [0x70, 0x38, 0x4d],
];
/// Of the thin veins under the floor, as long as the heart rests.
const VEIN: Color = [0x68, 0x28, 0x3d];
const SPINE: [Color; 4] = [
    [0x52, 0x39, 0x4b],
    [0x72, 0x59, 0x67],
    [0x84, 0x6b, 0x74],
    [0x9d, 0x86, 0x88],
];

/// Tone of a round surface, from its slope: `x` and `y` go from -1 to 1 between
/// its edges.
fn tone(x: f32, y: f32) -> usize {
    let z = (1.0 - x * x - y * y).max(0.0).sqrt();
    match 0.6 * z - 0.46 * x - 0.64 * y {
        light if light > 0.92 => 4,
        light if light > 0.66 => 3,
        light if light > 0.26 => 2,
        light if light > -0.12 => 1,
        _ => 0,
    }
}

fn pixels((left, top): Spot, (right, bottom): Spot) -> impl Iterator<Item = (i32, i32)> {
    let columns = left.floor() as i32..=right.ceil() as i32;
    (top.floor() as i32..=bottom.ceil() as i32)
        .flat_map(move |y| columns.clone().map(move |x| (x, y)))
}

fn ball(c: &mut Canvas, (x, y): Spot, (rx, ry): Spot, skin: &Skin) {
    for p in pixels((x - rx, y - ry), (x + rx, y + ry)) {
        let (u, v) = ((p.0 as f32 - x) / rx, (p.1 as f32 - y) / ry);
        if u * u + v * v <= 1.0 {
            c.dot(p, skin[tone(u, v)]);
        }
    }
}

/// The same, with a dark edge that keeps it apart from what is behind.
fn lump(c: &mut Canvas, at: Spot, (rx, ry): Spot, skin: &Skin) {
    ball(c, at, (rx + 1.0, ry + 1.0), &[INK; 5]);
    ball(c, at, (rx, ry), skin);
}

/// Something long and round that goes through some points, each with its radius.
fn tube(c: &mut Canvas, joints: &[(f32, f32, f32)], skin: &Skin) {
    let wide = joints.iter().map(|joint| joint.2).fold(0.0, f32::max);
    let bound = |pick: fn(f32, f32) -> f32, start: f32, way: f32| {
        let edge = |of: fn(&(f32, f32, f32)) -> f32| {
            joints.iter().map(of).fold(start, pick) + way * (wide + 1.0)
        };
        (edge(|joint| joint.0), edge(|joint| joint.1))
    };
    let (from, to) = (
        bound(f32::min, f32::INFINITY, -1.0),
        bound(f32::max, f32::NEG_INFINITY, 1.0),
    );
    for p in pixels(from, to) {
        let (x, y) = (p.0 as f32, p.1 as f32);
        let near = joints
            .windows(2)
            .map(|pair| {
                let ((ax, ay, ar), (bx, by, br)) = (pair[0], pair[1]);
                let (dx, dy) = (bx - ax, by - ay);
                let long = (dx * dx + dy * dy).max(0.01);
                let part = (((x - ax) * dx + (y - ay) * dy) / long).clamp(0.0, 1.0);
                let radius = ar + (br - ar) * part;
                ((x - ax - dx * part) / radius, (y - ay - dy * part) / radius)
            })
            .min_by(|a, b| a.0.hypot(a.1).total_cmp(&b.0.hypot(b.1)));
        if let Some((u, v)) = near.filter(|(u, v)| u * u + v * v <= 1.0) {
            c.dot(p, skin[tone(u, v)]);
        }
    }
}

/// The same, with a dark edge.
fn cord(c: &mut Canvas, joints: &[(f32, f32, f32)], skin: &Skin) {
    let wider: Vec<_> = joints.iter().map(|&(x, y, r)| (x, y, r + 1.0)).collect();
    tube(c, &wider, &[INK; 5]);
    tube(c, joints, skin);
}

/// Points of a curve that bends once, from thick to thin.
fn bent(from: Spot, middle: Spot, to: Spot, radii: Spot) -> Vec<(f32, f32, f32)> {
    (0..=8)
        .map(|step| {
            let t = step as f32 / 8.0;
            let mix = |a: f32, b: f32, c: f32| {
                a * (1.0 - t) * (1.0 - t) + 2.0 * b * t * (1.0 - t) + c * t * t
            };
            (
                mix(from.0, middle.0, to.0),
                mix(from.1, middle.1, to.1),
                radii.0 + (radii.1 - radii.0) * t,
            )
        })
        .collect()
}

/// A crack through which the fire inside is seen.
fn crack(c: &mut Canvas, points: &[Spot], heat: usize) {
    let at = |(x, y): Spot| (x.round() as i32, y.round() as i32);
    for pair in points.windows(2) {
        let ((ax, ay), (bx, by)) = (at(pair[0]), at(pair[1]));
        c.line((ax, ay + 1), (bx, by + 1), EMBER[heat.saturating_sub(2)]);
    }
    for pair in points.windows(2) {
        c.line(at(pair[0]), at(pair[1]), EMBER[heat]);
    }
}

/// Draw the dark edge where a [`lump`] or a [`cord`] did not leave its own.
fn edge(c: &mut Canvas) {
    let source = c.image.clone();
    let is_bare = |x: i64, y: i64| {
        let inside = u32::try_from(x).ok().zip(u32::try_from(y).ok());
        inside
            .and_then(|(x, y)| source.get_pixel_checked(x, y))
            .is_some_and(|p| p[3] != 0 && [p[0], p[1], p[2]] != INK)
    };
    for (x, y, pixel) in source.enumerate_pixels() {
        let (u, w) = (i64::from(x), i64::from(y));
        let near = [(u - 1, w), (u + 1, w), (u, w - 1), (u, w + 1)];
        if pixel[3] == 0 && near.into_iter().any(|(x, y)| is_bare(x, y)) {
            c.dot((x as i32 - c.anchor.0, y as i32 - c.anchor.1), INK);
        }
    }
}

/// The first color when `part` is 0, the second when it is 1.
fn mixed(a: Color, b: Color, part: f32) -> Color {
    std::array::from_fn(|i| (f32::from(a[i]) * (1.0 - part) + f32::from(b[i]) * part).round() as u8)
}

/// Which way a character looks, in five views from the front to the back.
#[derive(Clone, Copy)]
struct Turn {
    view: usize,
    sin: f32,
    cos: f32,
}

impl Turn {
    fn new(view: usize) -> Self {
        let (sin, cos) = [(0.0, 1.0), (0.8, 0.6), (1.0, 0.0), (0.8, -0.6), (0.0, -1.0)][view];
        Self { view, sin, cos }
    }

    /// Where a point of the body is seen: how much on the right of who looks at
    /// it from the front, how much forward, and how high.
    fn at(self, side: f32, forward: f32, height: f32) -> Spot {
        (
            self.cos * side + self.sin * forward,
            self.near(side, forward) - height,
        )
    }

    /// Nearer to who looks when greater.
    fn near(self, side: f32, forward: f32) -> f32 {
        (self.cos * forward - self.sin * side) / 2.0
    }

    /// Whether the face can be seen.
    fn shows_face(self) -> bool {
        self.view < 3
    }
}

/// Tiles are 48 steps wide along each of the two sides.
fn tile(c: &mut Canvas, row: usize, v: usize) {
    scenery::diamond(|p, u, w| {
        let (gx, gy) = (u as f32 / 48.0, w as f32 / 48.0);
        c.dot(
            p,
            if row == 0 {
                fibre(gx, gy)
            } else {
                bone(u, w, v)
            },
        );
    });
    if row == 0 {
        mark(c, v);
    }
}

/// Muscle that goes on from a tile to the next, whatever their variants.
fn fibre(gx: f32, gy: f32) -> Color {
    let sway = 0.16 * (gx * TAU).sin() + 0.05 * ((gx * 2.0 + gy) * TAU).sin();
    let fold = ((gy * 2.0 + sway) * TAU).sin();
    let thin = ((gx + 0.1 * (gy * TAU).cos()) * TAU).cos();
    if fold < -0.88 && thin > -0.75 {
        FLOOR[0]
    } else if fold > 0.72 && thin < 0.45 {
        FLOOR[2]
    } else {
        FLOOR[1]
    }
}

/// What makes a tile of flesh different from the others.
fn mark(c: &mut Canvas, v: usize) {
    match v {
        // A pore.
        0 => c.stamp((18, 10), &[".3333.", "300003", ".2222."], &FLOOR),
        // A thin vein under the skin.
        1 => {
            for (from, to) in [
                ((14, 12), (20, 9)),
                ((20, 9), (27, 11)),
                ((27, 11), (33, 9)),
            ] {
                c.line(from, to, VEIN);
            }
            c.line((21, 9), (24, 6), VEIN);
        }
        2 => {
            c.stamp((26, 13), &[".33.", "3221", ".11."], &FLOOR);
            c.stamp((16, 8), &[".33", "321"], &FLOOR);
        }
        _ => {}
    }
}

/// One of the bones of the back on each tile, worn by who walked over them.
fn bone(u: i32, w: i32, v: usize) -> Color {
    let (near, far) = (u.min(w), u.max(w));
    let corner = u.min(47 - u) + w.min(47 - w);
    if near < 3 || far > 44 || corner < 13 {
        return FLOOR[if near < 1 || corner < 8 { 0 } else { 1 }];
    }
    if near < 5 || corner < 15 && u + w < 47 {
        return SPINE[3];
    }
    if far > 42 || corner < 16 {
        return SPINE[0];
    }
    // The hole for the marrow, and a few scratches.
    let hole = (u - 24).pow(2) + (w - 24).pow(2);
    let is_scratched = match v {
        0 => (13..17).contains(&u) && (10..30).contains(&w),
        1 => (30..34).contains(&w) && (12..26).contains(&u),
        2 => u - w == 14 && w > 10,
        _ => false,
    };
    match hole {
        0..20 => SPINE[0],
        20..48 => SPINE[2],
        _ if is_scratched => SPINE[0],
        _ if (u + w * 2) % 48 < 13 => SPINE[2],
        _ => SPINE[1],
    }
}

/// Pixels of a wall above the ground, without the ribs.
const WALL: i32 = 34;

/// Flesh between two ribs for each tile. The row tells which neighbors it joins:
/// 1 on the bottom right, 2 bottom left, 4 top left, 8 top right.
fn wall(c: &mut Canvas, joins: usize, v: usize) {
    const HALF: f32 = 0.27;
    let arms: Vec<Spot> = [(1.0, 0.0), (0.0, 1.0), (-1.0, 0.0), (0.0, -1.0)]
        .into_iter()
        .enumerate()
        .filter(|(bit, _)| joins & (1 << bit) != 0)
        .map(|(_, way)| way)
        .collect();
    // From the middle of the tile: how far the middle line of the wall is, and
    // its nearest point.
    let nearest = |x: f32, y: f32| {
        arms.iter()
            .map(|&(u, w)| {
                let part = (x * u + y * w).clamp(0.0, 0.5);
                (u * part, w * part)
            })
            .chain([(0.0, 0.0)])
            .map(|(u, w)| ((x - u).hypot(y - w), u + w))
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .unwrap()
    };
    // How much a rib comes out there, from 0 to 1. There is one between each
    // tile and the next: half of it belongs to each of them.
    let rib = |along: f32| {
        let far = (along.abs() - 0.5) / 0.1;
        (1.0 - far * far).max(0.0).sqrt()
    };
    let half = |along: f32| HALF + 0.055 * rib(along);
    let top = |along: f32| {
        // Flesh hangs from the ribs, lower in the middle.
        let sag = ((along * TAU).cos() * 2.4).round() as i32;
        WALL - sag + (rib(along) * 5.0) as i32
    };
    // Only where the wall goes straight on.
    let burns = v == 1 && matches!(joins, 5 | 10);
    for y in -WALL - 24..14 {
        for x in -24..24 {
            for up in (0..=WALL + 9).rev() {
                let across = (x as f32 + 0.5) / 24.0;
                let down = ((y + up) as f32 + 0.5) / 12.0;
                let (gx, gy) = ((down + across) / 2.0, (down - across) / 2.0);
                if gx.abs().max(gy.abs()) > 0.5 {
                    continue;
                }
                let (far, line) = nearest(gx, gy);
                let height = top(line);
                if far > half(line) || up > height {
                    continue;
                }
                let color = if up == height {
                    let is_edge = far > half(line) - 0.07;
                    match (rib(line) > 0.3, is_edge) {
                        (true, true) => RIB[3],
                        (true, false) => RIB[2],
                        (false, true) => FLESH[3],
                        (false, false) => FLESH[1],
                    }
                } else {
                    let is_open = |x: f32, y: f32| {
                        let (far, line) = nearest(x, y);
                        far > half(line) || up > top(line)
                    };
                    let (right, left) = (is_open(gx + 0.05, gy), is_open(gx, gy + 0.05));
                    // The side on the bottom left is in the light.
                    let is_lit = if left == right { gy >= gx } else { left };
                    let along = if is_lit { gx } else { gy };
                    side(along, up, is_lit, rib(along), burns)
                };
                c.dot((x, y), color);
                break;
            }
        }
    }
}

fn side(along: f32, up: i32, is_lit: bool, rib: f32, burns: bool) -> Color {
    let shade = usize::from(!is_lit);
    if rib > 0.0 {
        // Bone is round: its left side is in the light.
        let slope = (along - 0.5 * along.signum()) * if is_lit { 1.0 } else { -1.0 };
        let tone = match slope {
            s if s < -0.02 => 3,
            s if s < 0.05 => 2,
            _ => 1,
        };
        return RIB[usize::saturating_sub(tone, shade + usize::from(up < 5))];
    }
    // A vein that still burns.
    if burns {
        let way = 15.0 + 4.0 * (along * 11.0).sin();
        let far = (up as f32 - way).abs();
        if far < 0.8 {
            return EMBER[2 - shade];
        }
        if far < 1.8 {
            return EMBER[0];
        }
    }
    // Folds that hang between the ribs, a tone apart from the rest.
    let fold = (up as f32 / 11.0 + 0.4 * (along * TAU).cos() + 0.1).rem_euclid(1.0);
    let tone = match fold {
        f if f > 0.86 => 3,
        f if f > 0.13 => 2,
        _ => 1,
    };
    FLESH[usize::saturating_sub(tone, shade + usize::from(up < 4))]
}
