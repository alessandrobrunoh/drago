//! The ways between the floors of a dungeon: stairs, holes, secret passages and
//! shortcuts. The shapes are the same everywhere, the materials are not.
use crate::{
    Point,
    paint::Canvas,
    palette::{
        BONE, Color, FIRE, GOLD, GRANITE, INK, LENS, MARBLE, MEMBRANE, PLANKS, ROCK, Ramp, TEAL,
        VELVET, VIOLET, WALNUT,
    },
};
use std::f32::consts::TAU;

/// Ways of each dungeon, in the order of `Way` in the rules.
pub const WAYS: usize = 5;
/// Each one is there closed, then open.
pub const ROWS: usize = WAYS * 2;
pub const FRAMES: usize = 8;
pub const SIZE: Point = (104, 112);
pub const ANCHOR: Point = (52, 82);

/// What the ways of a dungeon are made of.
pub struct Style {
    stone: Ramp,
    /// Bars, frames and ropes.
    trim: Ramp,
    /// What shines where the way is open.
    glow: Ramp,
    /// Whether the next floor is above.
    climbs: bool,
}

pub const CARCASS: Style = Style {
    stone: MEMBRANE,
    trim: BONE,
    glow: FIRE,
    climbs: false,
};
pub const TOWER: Style = Style {
    stone: ROCK,
    trim: PLANKS,
    glow: LENS,
    climbs: true,
};
pub const PALACE: Style = Style {
    stone: MARBLE,
    trim: GOLD,
    glow: VIOLET,
    climbs: false,
};

pub fn paint(c: &mut Canvas, style: &Style, row: usize, frame: usize) {
    let is_open = row % 2 == 1;
    match row / 2 {
        0 if style.climbs => climb(c, style, is_open, frame),
        0 => pit(c, style, is_open, frame),
        // The way back is always open: it does not shine.
        1 if style.climbs => pit(c, style, is_open, frame),
        1 => climb(c, style, is_open, frame),
        2 if style.climbs => rope(c, style, is_open, frame),
        2 => hole(c, style, is_open, frame),
        3 => crack(c, style, frame),
        _ => arch(c, style, is_open, frame),
    }
    c.outline(INK);
}

/// Half of the sides of the diamond of the stairs.
const WIDE: f32 = 32.0;
const TALL: f32 = 16.0;
const STEPS: usize = 6;

fn mixed(a: Color, b: Color, part: f32) -> Color {
    let part = part.clamp(0.0, 1.0);
    std::array::from_fn(|i| (f32::from(a[i]) * (1.0 - part) + f32::from(b[i]) * part) as u8)
}

/// Pixels of a diamond, with how far each one is along the stairs and across
/// them, from 0 to 1.
fn diamond(grow: f32) -> impl Iterator<Item = (Point, f32, f32)> {
    let (wide, tall) = (WIDE + grow, TALL + grow / 2.0);
    let (w, h) = (wide as i32, tall as i32);
    (-h..=h).flat_map(move |y| {
        (-w..=w).filter_map(move |x| {
            let (u, v) = (x as f32 / wide, y as f32 / tall);
            let is_inside = u.abs() + v.abs() <= 1.0;
            is_inside.then_some(((x, y), (1.0 - u + v) / 2.0, (1.0 + u + v) / 2.0))
        })
    })
}

/// A light that comes and goes, from 0 to 1.
fn pulse(frame: usize, shift: f32) -> f32 {
    ((frame as f32 / FRAMES as f32 + shift) * TAU).sin() * 0.5 + 0.5
}

/// Sparks that rise from an open way.
fn sparks(c: &mut Canvas, style: &Style, frame: usize, wide: f32, rise: f32) {
    for i in 0..6 {
        let part = (frame as f32 / FRAMES as f32 + i as f32 * 0.29).fract();
        let x = ((i as f32 * 2.4).sin() * wide + (part * TAU).sin() * 1.5) as i32;
        let y = (i as f32 * 1.7).cos() * wide * 0.25 - part * rise;
        let color = style.glow[if part < 0.5 { 2 } else { 1 }];
        c.rect((x, y as i32), 1, if part < 0.7 { 2 } else { 1 }, color);
    }
}

/// Steps that go down in the ground.
fn pit(c: &mut Canvas, style: &Style, is_open: bool, frame: usize) {
    for (at, ..) in diamond(9.0) {
        c.dot((at.0, at.1 + 3), style.stone[0]);
    }
    for (at, along, across) in diamond(9.0) {
        let is_lit = along + across < 0.9;
        c.dot(at, style.stone[if is_lit { 2 } else { 1 }]);
    }
    for (at, along, across) in diamond(0.0) {
        let place = along * STEPS as f32;
        let depth = place.floor() / STEPS as f32;
        // The edge of each step catches some light.
        let is_edge = place.fract() < 0.16;
        let base = mixed(style.stone[1], INK, 0.2 + depth * 0.75);
        let mut color = if is_edge {
            mixed(base, style.stone[2], 0.35 * (1.0 - depth))
        } else {
            base
        };
        if across < 0.08 {
            color = mixed(color, INK, 0.5);
        }
        if is_open {
            let light = depth * (0.35 + 0.3 * pulse(frame, 0.0));
            color = mixed(color, style.glow[1], light);
        }
        c.dot(at, color);
    }
    if is_open {
        sparks(c, style, frame, 14.0, 26.0);
    } else {
        bars(c, style);
    }
}

/// Bars that cross the mouth of a closed way.
fn bars(c: &mut Canvas, style: &Style) {
    for i in 1..5 {
        let part = i as f32 / 5.0;
        // From the edge on the top right to the one on the bottom left.
        let from = (WIDE * part, -TALL * (1.0 - part));
        let to = (from.0 - WIDE, from.1 + TALL);
        let at = |p: (f32, f32), down: i32| (p.0 as i32, p.1 as i32 + down);
        for (down, tone) in [(2, 0), (1, 0), (0, 1), (-1, 2)] {
            c.line(at(from, down), at(to, down), style.trim[tone]);
        }
    }
    for part in [0.3, 0.7] {
        let from = (-WIDE * (1.0 - part), -TALL * part);
        let to = (from.0 + WIDE, from.1 + TALL);
        let at = |p: (f32, f32), down: i32| (p.0 as i32, p.1 as i32 + down);
        for (down, tone) in [(1, 0), (0, 1), (-1, 2)] {
            c.line(at(from, down), at(to, down), style.trim[tone]);
        }
    }
}

/// Steps that go up, towards the top of the screen on the right.
fn climb(c: &mut Canvas, style: &Style, is_open: bool, frame: usize) {
    const RISE: i32 = 7;
    for step in 0..STEPS {
        let height = (STEPS - step) as i32 * RISE;
        for ((x, y), along, across) in diamond(0.0) {
            if (along * STEPS as f32).min(STEPS as f32 - 0.01) as usize != step {
                continue;
            }
            let side = if across > 0.95 {
                style.stone[0]
            } else {
                mixed(style.stone[0], style.stone[1], 0.6)
            };
            for up in 0..height {
                // Courses of the masonry.
                let is_joint = up % RISE == 0;
                let color = if is_joint {
                    mixed(side, INK, 0.35)
                } else {
                    side
                };
                c.dot((x, y - up), color);
            }
            let is_edge = (along * STEPS as f32).fract() > 0.75;
            let top = if is_edge {
                style.stone[2]
            } else {
                mixed(style.stone[1], style.stone[2], 0.45)
            };
            c.dot((x, y - height), top);
        }
    }
    if is_open {
        // Light from the floor above, on the last steps.
        for ((x, y), along, _) in diamond(-4.0) {
            let step = (along * STEPS as f32) as usize;
            if step < 2 && (x + y + frame as i32) % 3 != 0 {
                let height = (STEPS - step) as i32 * RISE;
                let light = 0.25 + 0.35 * pulse(frame, step as f32 * 0.2);
                let base = mixed(style.stone[1], style.stone[2], 0.45);
                c.dot((x, y - height), mixed(base, style.glow[2], light));
            }
        }
    } else {
        // A chain, or what serves as one, across the first steps.
        for (x, y, up) in [(-26, 5, 24), (-6, 15, 24)] {
            c.rect((x - 1, y - up), 4, up, style.trim[0]);
            c.rect((x - 1, y - up), 2, up, style.trim[1]);
            c.rect((x - 2, y - up - 3), 6, 4, style.trim[2]);
        }
        for i in 0..=20 {
            let sag = (i as f32 / 20.0 * TAU / 2.0).sin() * 5.0;
            let at = (-26 + i, -15 + i / 2 + sag as i32);
            c.rect(at, 1, 3, style.trim[usize::from(i % 4 < 2) + 1]);
        }
    }
}

/// Broken ground, with the floor below in the dark.
fn hole(c: &mut Canvas, style: &Style, is_open: bool, frame: usize) {
    let rim = |angle: f32| 1.0 + 0.12 * (angle * 5.0).sin() + 0.08 * (angle * 9.0 + 1.0).cos();
    for y in -19..=22 {
        for x in -36..=36 {
            let (u, v) = (x as f32, y as f32 * 2.0);
            let far = u.hypot(v) / rim(v.atan2(u));
            if far > 34.0 {
                continue;
            }
            let color = if far > 29.0 {
                style.stone[if v < 0.0 { 1 } else { 2 }]
            } else if far > 26.0 {
                style.stone[0]
            } else {
                let deep = 1.0 - far / 26.0;
                // The far side of the hole is still seen.
                let wall = if v < -6.0 { 0.45 } else { 0.85 };
                let base = mixed(style.stone[0], INK, wall + deep * 0.3);
                if is_open {
                    let ring = (far / 9.0 + frame as f32 / FRAMES as f32).fract();
                    let light = deep * if ring < 0.4 { 0.6 } else { 0.25 };
                    mixed(base, style.glow[0], light)
                } else {
                    base
                }
            };
            c.dot((x, y), color);
        }
    }
    // Cracks around it.
    for i in 0..5 {
        let angle = i as f32 * 1.3 + 0.4;
        let (sin, cos) = angle.sin_cos();
        let near = ((cos * 32.0) as i32, (sin * 16.0) as i32);
        let far = ((cos * 41.0) as i32, (sin * 20.0) as i32 + 1);
        c.line(near, far, style.stone[0]);
    }
    if is_open {
        sparks(c, style, frame, 12.0, 18.0);
    } else {
        // Whatever fell over it.
        for (from, to) in [
            ((-30, -4), (24, 9)),
            ((-22, 9), (28, -5)),
            ((-6, -15), (4, 15)),
        ] {
            for (down, tone) in [(2, 0), (1, 1), (0, 1), (-1, 2)] {
                c.line(
                    (from.0, from.1 + down),
                    (to.0, to.1 + down),
                    style.trim[tone],
                );
            }
        }
    }
}

/// A rope that comes down from a broken ceiling, for who has to go up.
fn rope(c: &mut Canvas, style: &Style, is_open: bool, frame: usize) {
    // Rubble in a ring, and the light of the floor above in the middle.
    for y in -16..=16 {
        for x in -32..=32 {
            let far = (x as f32).hypot(y as f32 * 2.0);
            if far > 32.0 {
                continue;
            }
            let light = (1.0 - far / 32.0) * (0.35 + 0.2 * pulse(frame, 0.0));
            let base = mixed(style.stone[0], style.stone[1], 0.4);
            let light = if is_open { light } else { 0.0 };
            c.dot((x, y), mixed(base, style.glow[2], light));
        }
    }
    for i in 0..11 {
        let angle = i as f32 * TAU / 11.0;
        let at = ((angle.cos() * 27.0) as i32, (angle.sin() * 13.0) as i32);
        let size = 3 + (i * 7) % 3;
        c.oval(at, size, size * 2 / 3, style.stone[0]);
        c.oval((at.0 - 1, at.1 - 1), size - 1, size / 2, style.stone[2]);
    }
    // Out of reach until somebody can go up.
    let end = if is_open { -3 } else { -46 };
    for y in -76_i32..=end {
        let sway = if is_open {
            let part = (y + 76) as f32 / 73.0;
            (part * 2.5 * (frame as f32 / FRAMES as f32 * TAU).sin()).round() as i32
        } else {
            0
        };
        let tone = usize::from(y.rem_euclid(4) < 2) + 1;
        c.rect((sway - 1, y), 3, 1, crate::palette::BRONZE[tone]);
    }
    if is_open {
        for y in [-14, -30, -46, -62] {
            c.oval((0, y), 3, 2, crate::palette::BRONZE[1]);
        }
        sparks(c, style, frame, 13.0, 30.0);
    } else {
        c.oval((0, -44), 7, 5, crate::palette::BRONZE[0]);
        c.oval((0, -45), 6, 4, crate::palette::BRONZE[1]);
        c.oval((0, -45), 2, 1, INK);
    }
}

/// A crack in a slab, with a draught: one sees it only by looking for it.
fn crack(c: &mut Canvas, style: &Style, frame: usize) {
    for y in -9..=9 {
        for x in -18..=18_i32 {
            if x.abs() + 2 * i32::abs(y) <= 18 {
                let is_lit = x + 2 * y < -9;
                c.dot((x, y), style.stone[usize::from(is_lit)]);
            }
        }
    }
    let way = [(-12, -1), (-6, 1), (-1, -2), (4, 1), (11, 0)];
    for pair in way.windows(2) {
        c.line(pair[0], pair[1], INK);
        c.line((pair[0].0, pair[0].1 + 1), (pair[1].0, pair[1].1 + 1), INK);
    }
    let gleam = way[1 + frame % 3];
    if frame % 4 < 2 {
        c.dot(gleam, style.glow[1]);
    }
}

/// A small arch, with a light that goes round when there is somewhere to go.
fn arch(c: &mut Canvas, style: &Style, is_open: bool, frame: usize) {
    c.oval((0, 2), 23, 9, style.stone[0]);
    c.oval((0, 0), 22, 8, style.stone[1]);
    c.oval((-2, -1), 18, 6, style.stone[2]);
    let body = |c: &mut Canvas, grow: i32, color: Color| {
        c.rect((-11 - grow, -30), 23 + 2 * grow, 30, color);
        c.oval((0, -30), 11 + grow, 12 + grow, color);
    };
    body(c, 6, INK);
    body(c, 5, style.trim[0]);
    body(c, 4, style.trim[1]);
    body(c, 1, style.trim[0]);
    c.rect((-15, -30), 2, 28, style.trim[2]);
    for y in [-6, -16, -26] {
        for x in [-15, 12] {
            c.rect((x, y), 4, 1, style.trim[0]);
        }
    }
    // The key stone.
    c.poly(&[(-4, -48), (4, -48), (3, -40), (-3, -40)], style.stone[2]);
    c.rect((-1, -46), 3, 3, if is_open { TEAL[2] } else { GRANITE[0] });
    for y in -42..=-1 {
        for x in -11..=11_i32 {
            let (u, v) = (x as f32 / 11.0, (y + 30) as f32 / 12.0);
            if y < -30 && u * u + v * v > 1.0 {
                continue;
            }
            let color = if is_open {
                let (u, v) = (x as f32, (y + 22) as f32 * 0.6);
                let turn = v.atan2(u) / TAU + u.hypot(v) / 14.0;
                let ring = (turn * 2.0 - frame as f32 / FRAMES as f32).rem_euclid(1.0);
                TEAL[match ring {
                    r if r < 0.2 => 2,
                    r if r < 0.6 => 1,
                    _ => 0,
                }]
            } else {
                // Closed with a cloth, that is always the same.
                [VELVET[0], WALNUT[0]][usize::from((x + 11) % 6 < 2)]
            };
            c.dot((x, y), color);
        }
    }
}
