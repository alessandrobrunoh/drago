//! Sparks, shadows and icons.

use std::f32::consts::TAU;

use image::{Rgba, RgbaImage};

use crate::{
    paint::{Canvas, Paint, Point, View, at, flat, glowing, rough},
    palette::{
        BONE, CRYSTAL, DARK, FIRE, FROST, GOBLIN, GOLD, HAIR, HOLY, LEAF, LEATHER, NIGHT, PETAL,
        RED, ROCK, Ramp, SCALE, SKIN, STEEL, TEAL, VIOLET,
    },
};

/// Particles of each look, same order as `Look` in the game. Four frames, from
/// the brightest to the last trace.
pub const SPARKS: [Ramp; 8] = [STEEL, BONE, HOLY, FIRE, FROST, DARK, ROCK, RED];
pub const SPARK_SIZE: i32 = 16;

pub fn spark(look: usize, frame: usize) -> RgbaImage {
    let ramp = SPARKS[look];
    let mut c = flat_canvas(SPARK_SIZE);
    let size = [5.6, 4.6, 3.2, 1.8][frame];
    let glow = [0.5, 0.25, 0.0, -0.2][frame];
    match look {
        // Flames and dust are round, the rest are four-pointed glints.
        3 | 6 => {
            disc(&mut c, 8.0, 9.0, size, 0.0, glowing(ramp, glow - 0.1));
            disc(
                &mut c,
                8.0 + frame as f32 * 0.6,
                5.0,
                size * 0.55,
                1.0,
                glowing(ramp, glow),
            );
        }
        _ => {
            let reach = size * 1.3;
            line(
                &mut c,
                (8.0 - reach, 8.0),
                (8.0 + reach, 8.0),
                0.8,
                0.0,
                glowing(ramp, glow),
            );
            line(
                &mut c,
                (8.0, 8.0 - reach),
                (8.0, 8.0 + reach),
                0.8,
                0.0,
                glowing(ramp, glow),
            );
            disc(&mut c, 8.0, 8.0, size * 0.5, 1.0, glowing(ramp, glow + 0.2));
        }
    }
    c.finish_soft()
}

pub const ARROW_ANGLES: usize = 16;

/// An arrow in flight, pointing at one of sixteen angles on the screen.
pub fn arrow(angle: usize) -> RgbaImage {
    let mut c = flat_canvas(32);
    let (sin, cos) = (angle as f32 * TAU / ARROW_ANGLES as f32).sin_cos();
    let point = |along: f32, aside: f32| {
        (
            16.0 + cos * along - sin * aside,
            16.0 + sin * along + cos * aside,
        )
    };
    line(
        &mut c,
        point(-11.0, 0.0),
        point(9.0, 0.0),
        0.9,
        0.0,
        flat(LEATHER),
    );
    line(
        &mut c,
        point(9.0, 0.0),
        point(13.0, 0.0),
        1.8,
        1.0,
        glowing(STEEL, 0.3),
    );
    for side in [1.0, -1.0] {
        line(
            &mut c,
            point(-8.0, 0.0),
            point(-12.0, 2.6 * side),
            1.0,
            1.0,
            flat(RED),
        );
    }
    c.finish()
}

/// Falling rock on fire.
pub fn meteor() -> RgbaImage {
    let mut c = Canvas::new(48, 64, View::Front, (24.0, 32.0));
    let place = |x: f32, y: f32, layer: f32| screen((24.0, 32.0), x, y, layer);
    for step in 0..12 {
        let t = step as f32 / 12.0;
        let sway = if step % 2 == 0 { 2.0 } else { -2.0 };
        c.ball(
            place(24.0 + sway * t * 2.0, 44.0 - t * 38.0, 0.0),
            10.0 * (1.0 - t) + 1.5,
            glowing(FIRE, 0.45 - t * 0.6),
        );
    }
    c.ball(
        place(24.0, 48.0, 8.0),
        10.0,
        rough(crate::palette::CINDER, 0.4, 3.0),
    );
    c.ball(place(21.0, 45.0, 13.0), 3.0, glowing(FIRE, 0.3));
    c.finish_soft()
}

pub const SHADOWS: [(i32, i32); 4] = [(26, 12), (44, 20), (70, 32), (150, 66)];

/// Transparent ellipse under characters and scenery.
pub fn shadow(size: usize) -> RgbaImage {
    let (width, height) = SHADOWS[size];
    RgbaImage::from_fn(width as u32, height as u32, |x, y| {
        let nx = (x as f32 + 0.5) / width as f32 * 2.0 - 1.0;
        let ny = (y as f32 + 0.5) / height as f32 * 2.0 - 1.0;
        if nx * nx + ny * ny <= 1.0 {
            Rgba([20, 14, 36, 96])
        } else {
            Rgba([0; 4])
        }
    })
}

/// Stars that turn over a stunned head.
pub fn stars(frame: usize) -> RgbaImage {
    let mut c = Canvas::new(32, 16, View::Front, (16.0, 8.0));
    for star in 0..3 {
        let angle = (star as f32 / 3.0 + frame as f32 / 12.0) * TAU;
        let (x, y) = (16.0 + angle.cos() * 11.0, 8.0 + angle.sin() * 4.0);
        let spot = |dx: f32, dy: f32| screen((16.0, 8.0), x + dx, y + dy, 0.0);
        c.limb(
            spot(-2.2, 0.0),
            spot(2.2, 0.0),
            0.7,
            0.7,
            glowing(GOLD, 0.4),
        );
        c.limb(
            spot(0.0, -2.2),
            spot(0.0, 2.2),
            0.7,
            0.7,
            glowing(GOLD, 0.4),
        );
        c.ball(spot(0.0, 0.0), 1.4, glowing(HOLY, 0.4));
    }
    c.finish()
}

// Icons.

pub const ICON: i32 = 24;

fn flat_canvas(size: i32) -> Canvas {
    let middle = size as f32 / 2.0;
    Canvas::new(size, size, View::Front, (middle, middle))
}

/// Point that appears at the given pixel; higher layers cover lower ones.
fn screen(origin: (f32, f32), x: f32, y: f32, layer: f32) -> Point {
    const SIDE: f32 = std::f32::consts::FRAC_1_SQRT_2;
    const UP: f32 = 0.866;
    let across = (x - origin.0) / SIDE / 2.0;
    let up = (origin.1 - y) / UP;
    // The depth of flat drawings must not depend on their height.
    let push = layer - up * 0.5 / (SIDE * UP * 2.0 + SIDE / UP * 0.5);
    at(across + push, push - across, up + push * SIDE / UP)
}

fn icon_point(c: &Canvas, x: f32, y: f32, layer: f32) -> Point {
    let origin = (c.width as f32 / 2.0, c.height as f32 / 2.0);
    screen(origin, x, y, layer)
}

fn disc(c: &mut Canvas, x: f32, y: f32, radius: f32, layer: f32, paint: Paint) {
    let point = icon_point(c, x, y, layer * 8.0);
    c.ball(point, radius, paint);
}

fn line(c: &mut Canvas, from: (f32, f32), to: (f32, f32), radius: f32, layer: f32, paint: Paint) {
    let a = icon_point(c, from.0, from.1, layer * 8.0);
    let b = icon_point(c, to.0, to.1, layer * 8.0);
    c.limb(a, b, radius, radius, paint);
}

fn taper(
    c: &mut Canvas,
    from: (f32, f32),
    to: (f32, f32),
    radii: (f32, f32),
    layer: f32,
    paint: Paint,
) {
    let a = icon_point(c, from.0, from.1, layer * 8.0);
    let b = icon_point(c, to.0, to.1, layer * 8.0);
    c.limb(a, b, radii.0, radii.1, paint);
}

/// Arc between two angles, in turns; 0 is right, 0.25 is down.
fn arc(
    c: &mut Canvas,
    center: (f32, f32),
    radius: f32,
    turns: (f32, f32),
    width: f32,
    layer: f32,
    paint: Paint,
) {
    let steps = 24;
    for step in 0..=steps {
        let t = step as f32 / steps as f32;
        let angle = (turns.0 + (turns.1 - turns.0) * t) * TAU;
        // Thin at both ends, like the trail of a blade.
        let size = width * (0.35 + 0.65 * (t * TAU / 2.0).sin());
        disc(
            c,
            center.0 + angle.cos() * radius,
            center.1 + angle.sin() * radius,
            size,
            layer,
            paint,
        );
    }
}

/// Background color of each spell, by look.
fn backdrop(spell: usize) -> Ramp {
    match spell {
        0..=2 | 9 => NIGHT,
        3..=5 => TEAL,
        6..=8 | 12 | 15 => LEATHER,
        10 | 14 | 19 => HAIR,
        11 | 20 => SCALE,
        13 | 16 | 21 => RED,
        17 => NIGHT,
        _ => VIOLET,
    }
}

/// Icon of a spell, same order as `SpellId` in the game.
pub fn spell_icon(spell: usize) -> RgbaImage {
    let mut c = flat_canvas(ICON);
    let blade = glowing(STEEL, 0.3);
    let holy = glowing(HOLY, 0.2);
    let fire = glowing(FIRE, 0.2);
    match spell {
        0 => {
            arc(
                &mut c,
                (6.0, 18.0),
                13.0,
                (-0.24, 0.0),
                2.0,
                0.0,
                glowing(FROST, 0.4),
            );
            sword(&mut c, (5.0, 19.0), (16.0, 8.0), 1.0);
        }
        1 => {
            sword(&mut c, (6.0, 5.0), (14.0, 15.0), 1.0);
            for turn in 0..6 {
                let angle = turn as f32 / 6.0 * TAU;
                line(
                    &mut c,
                    (15.0, 17.0),
                    (15.0 + angle.cos() * 5.0, 17.0 + angle.sin() * 5.0),
                    0.8,
                    2.0,
                    glowing(GOLD, 0.4),
                );
            }
        }
        2 => {
            for turn in 0..3 {
                let start = turn as f32 / 3.0;
                arc(
                    &mut c,
                    (12.0, 12.0),
                    8.0 - turn as f32,
                    (start, start + 0.3),
                    1.9,
                    turn as f32 * 0.2,
                    glowing(FROST, 0.35),
                );
            }
            disc(&mut c, 12.0, 12.0, 2.4, 1.0, blade);
        }
        3 => icon_arrow(&mut c, (5.0, 19.0), (18.0, 6.0), 1.0),
        4 => {
            for (x, y) in [(6.0, 2.0), (12.0, 5.0), (18.0, 1.0)] {
                icon_arrow(&mut c, (x, y), (x - 1.0, y + 15.0), 1.0);
            }
        }
        5 => {
            arc(
                &mut c,
                (12.0, 12.0),
                7.0,
                (0.3, 0.7),
                1.2,
                0.0,
                glowing(GOLD, 0.2),
            );
            arc(
                &mut c,
                (12.0, 12.0),
                7.0,
                (0.8, 1.2),
                1.2,
                0.0,
                glowing(GOLD, 0.2),
            );
            icon_arrow(&mut c, (3.0, 12.0), (20.0, 12.0), 1.0);
        }
        6 => {
            for ray in 0..8 {
                let angle = ray as f32 / 8.0 * TAU;
                line(
                    &mut c,
                    (12.0, 12.0),
                    (12.0 + angle.cos() * 8.5, 12.0 + angle.sin() * 8.5),
                    0.8,
                    0.0,
                    flat(GOLD),
                );
            }
            disc(&mut c, 12.0, 12.0, 4.6, 1.0, holy);
        }
        7 => cross(&mut c, 12.0, 12.0, 7.5, 2.4, glowing(LEAF, 0.35)),
        8 => {
            arc(&mut c, (12.0, 12.0), 8.5, (0.0, 1.0), 1.9, 0.0, holy);
            cross(&mut c, 12.0, 12.0, 4.6, 1.5, holy);
        }
        9 => {
            for mark in 0..3 {
                let x = 6.0 + mark as f32 * 5.0;
                taper(
                    &mut c,
                    (x + 3.0, 3.5),
                    (x - 1.0, 20.0),
                    (0.6, 1.9),
                    0.0,
                    glowing(FIRE, 0.1),
                );
            }
        }
        10 => {
            for row in 0..3 {
                for column in 0..3 {
                    let x = 6.0 + column as f32 * 6.0 + if row % 2 == 1 { 3.0 } else { 0.0 };
                    disc(
                        &mut c,
                        x,
                        17.0 - row as f32 * 5.0,
                        3.9,
                        2.0 - row as f32,
                        flat(SCALE),
                    );
                }
            }
        }
        11 => {
            for step in 0..9 {
                let t = step as f32 / 8.0;
                disc(
                    &mut c,
                    4.0 + t * 14.0,
                    19.0 - t * 12.0,
                    1.4 + t * 4.2,
                    0.0,
                    glowing(FIRE, 0.4 - t * 0.35),
                );
            }
            disc(&mut c, 13.0, 11.0, 2.2, 1.0, glowing(HOLY, 0.3));
        }
        12 => {
            taper(
                &mut c,
                (12.0, 4.0),
                (12.0, 14.0),
                (0.7, 5.2),
                0.0,
                glowing(FROST, 0.15),
            );
            disc(&mut c, 12.0, 14.5, 5.4, 0.0, glowing(FROST, 0.15));
            glint(&mut c, 19.0, 6.0);
            glint(&mut c, 5.0, 9.0);
        }
        13 => {
            taper(
                &mut c,
                (4.5, 17.0),
                (15.0, 9.0),
                (1.2, 4.6),
                0.0,
                flat(BONE),
            );
            disc(&mut c, 15.5, 8.8, 3.0, 1.0, flat(HAIR));
            for wave in 0..2 {
                arc(
                    &mut c,
                    (14.0, 10.0),
                    7.0 + wave as f32 * 3.0,
                    (-0.18, 0.05),
                    0.9,
                    1.0,
                    glowing(GOLD, 0.3),
                );
            }
        }
        14 => {
            shield(&mut c, rough(ROCK, 0.25, 3.0));
            line(
                &mut c,
                (9.0, 7.0),
                (12.0, 12.0),
                0.5,
                2.0,
                glowing(ROCK, -0.5),
            );
            line(
                &mut c,
                (12.0, 12.0),
                (10.0, 17.0),
                0.5,
                2.0,
                glowing(ROCK, -0.5),
            );
        }
        15 => {
            let heart = glowing(PETAL, 0.0);
            disc(&mut c, 8.5, 9.5, 4.2, 0.0, heart);
            disc(&mut c, 15.5, 9.5, 4.2, 0.0, heart);
            taper(&mut c, (12.0, 11.5), (12.0, 19.0), (6.2, 0.8), 0.0, heart);
            cross(&mut c, 12.0, 11.5, 3.0, 1.0, holy);
        }
        16 => {
            boot(&mut c, flat(LEATHER));
            for row in 0..3 {
                line(
                    &mut c,
                    (2.0, 8.0 + row as f32 * 4.0),
                    (6.0, 8.0 + row as f32 * 4.0),
                    0.7,
                    0.0,
                    glowing(GOLD, 0.4),
                );
            }
        }
        17 => {
            for ray in 0..6 {
                let angle = ray as f32 / 6.0 * TAU + 0.26;
                let tip = |length: f32, turn: f32| {
                    (
                        12.0 + (angle + turn).cos() * length,
                        12.0 + (angle + turn).sin() * length,
                    )
                };
                line(
                    &mut c,
                    (12.0, 12.0),
                    tip(9.0, 0.0),
                    0.9,
                    0.0,
                    glowing(FROST, 0.3),
                );
                line(
                    &mut c,
                    tip(5.0, 0.0),
                    tip(7.5, 0.35),
                    0.7,
                    0.0,
                    glowing(FROST, 0.3),
                );
                line(
                    &mut c,
                    tip(5.0, 0.0),
                    tip(7.5, -0.35),
                    0.7,
                    0.0,
                    glowing(FROST, 0.3),
                );
            }
        }
        18 => {
            disc(&mut c, 12.0, 10.5, 6.4, 0.0, flat(BONE));
            line(&mut c, (9.5, 17.0), (14.5, 17.0), 2.2, 0.0, flat(BONE));
            for x in [9.5, 14.5] {
                disc(&mut c, x, 11.0, 1.9, 1.0, glowing(DARK, 0.2));
            }
            line(
                &mut c,
                (12.0, 15.0),
                (12.0, 18.5),
                0.4,
                1.0,
                glowing(BONE, -0.6),
            );
        }
        19 => {
            for step in 0..18 {
                let t = step as f32 / 17.0;
                let angle = 2.6 + t * 4.0;
                disc(
                    &mut c,
                    12.0 + angle.cos() * 7.0,
                    12.5 + angle.sin() * 6.5,
                    4.0 - t * 3.0,
                    t,
                    flat(SCALE),
                );
            }
            glint(&mut c, 18.0, 5.0);
        }
        20 => {
            for (x, y, size) in [(7.0, 16.0, 3.4), (16.0, 18.0, 2.6), (16.5, 9.0, 2.2)] {
                taper(&mut c, (x + 5.0, y - 9.0), (x, y), (0.5, size), 0.0, fire);
                disc(&mut c, x, y, size, 1.0, rough(HAIR, 0.3, 2.0));
            }
        }
        _ => {
            for ring in 0..3 {
                arc(
                    &mut c,
                    (3.0, 12.0),
                    7.0 + ring as f32 * 5.0,
                    (-0.14, 0.14),
                    1.5,
                    0.0,
                    glowing(FIRE, 0.3 - ring as f32 * 0.15),
                );
            }
            disc(&mut c, 3.5, 12.0, 3.4, 1.0, flat(SCALE));
        }
    }
    framed(c.finish(), backdrop(spell))
}

/// Puts a drawing on a shaded square.
fn framed(drawing: RgbaImage, ramp: Ramp) -> RgbaImage {
    let mut image = RgbaImage::from_fn(ICON as u32, ICON as u32, |x, y| {
        let light = (x + y) as f32 / (ICON * 2) as f32;
        let [r, g, b] = ramp[if light < 0.36 {
            2
        } else if light < 0.72 {
            1
        } else {
            0
        }];
        Rgba([r, g, b, 255])
    });
    image::imageops::overlay(&mut image, &drawing, 0, 0);
    image
}

fn sword(c: &mut Canvas, hilt: (f32, f32), tip: (f32, f32), layer: f32) {
    let (dx, dy) = (tip.0 - hilt.0, tip.1 - hilt.1);
    let length = (dx * dx + dy * dy).sqrt();
    let (ux, uy) = (dx / length, dy / length);
    let guard = (hilt.0 + ux * 3.5, hilt.1 + uy * 3.5);
    taper(
        c,
        guard,
        (tip.0 + ux * 3.0, tip.1 + uy * 3.0),
        (2.0, 0.6),
        layer,
        glowing(STEEL, 0.25),
    );
    line(c, hilt, guard, 1.1, layer, flat(LEATHER));
    let half = 3.2;
    line(
        c,
        (guard.0 - uy * half, guard.1 + ux * half),
        (guard.0 + uy * half, guard.1 - ux * half),
        1.1,
        layer + 0.5,
        flat(GOLD),
    );
}

fn icon_arrow(c: &mut Canvas, tail: (f32, f32), tip: (f32, f32), layer: f32) {
    let (dx, dy) = (tip.0 - tail.0, tip.1 - tail.1);
    let length = (dx * dx + dy * dy).sqrt();
    let (ux, uy) = (dx / length, dy / length);
    line(c, tail, tip, 0.8, layer, flat(LEATHER));
    for side in [1.0, -1.0] {
        let wing = |back: f32, out: f32, from: (f32, f32)| {
            (
                from.0 - ux * back - uy * out * side,
                from.1 - uy * back + ux * out * side,
            )
        };
        line(
            c,
            tip,
            wing(4.0, 2.8, tip),
            0.9,
            layer + 0.3,
            glowing(STEEL, 0.35),
        );
        line(c, tail, wing(-1.0, 2.2, tail), 0.8, layer, flat(RED));
    }
}

fn cross(c: &mut Canvas, x: f32, y: f32, reach: f32, width: f32, paint: Paint) {
    line(
        c,
        (x - reach + width, y),
        (x + reach - width, y),
        width,
        1.0,
        paint,
    );
    line(
        c,
        (x, y - reach + width),
        (x, y + reach - width),
        width,
        1.0,
        paint,
    );
}

fn glint(c: &mut Canvas, x: f32, y: f32) {
    line(c, (x - 2.0, y), (x + 2.0, y), 0.6, 2.0, glowing(HOLY, 0.5));
    line(c, (x, y - 2.0), (x, y + 2.0), 0.6, 2.0, glowing(HOLY, 0.5));
}

fn shield(c: &mut Canvas, paint: Paint) {
    for row in 0..16 {
        let t = row as f32 / 15.0;
        let half = 7.0 * (1.0 - (t * 1.1 - 0.35).max(0.0).powi(2) * 1.6).max(0.05);
        line(
            c,
            (12.0 - half, 5.0 + t * 14.0),
            (12.0 + half, 5.0 + t * 14.0),
            1.2,
            0.0,
            paint,
        );
    }
}

fn boot(c: &mut Canvas, paint: Paint) {
    line(c, (11.0, 6.0), (11.0, 15.0), 3.4, 0.0, paint);
    taper(c, (11.0, 17.0), (17.5, 18.0), (3.4, 2.5), 0.0, paint);
    line(c, (8.5, 20.5), (19.0, 20.5), 0.9, 1.0, flat(HAIR));
    line(
        c,
        (8.0, 5.0),
        (14.0, 5.0),
        1.5,
        1.0,
        glowing(paint.ramp, 0.2),
    );
}

/// Icon of an item, same order as `ItemId` in the game. Transparent background.
pub fn item_icon(item: usize) -> RgbaImage {
    let mut c = flat_canvas(ICON);
    let metal = glowing(STEEL, 0.05);
    let leather = rough(LEATHER, 0.15, 2.0);
    match item {
        0 => sword(&mut c, (4.0, 20.0), (17.0, 7.0), 1.0),
        1 => {
            arc(
                &mut c,
                (6.0, 18.0),
                13.0,
                (-0.27, 0.02),
                1.7,
                0.0,
                flat(LEATHER),
            );
            line(&mut c, (4.5, 5.0), (19.0, 19.5), 0.4, 0.0, flat(BONE));
            icon_arrow(&mut c, (6.0, 18.0), (18.0, 6.0), 1.0);
        }
        2 => {
            line(&mut c, (5.0, 21.0), (15.0, 8.0), 1.1, 0.0, flat(BONE));
            arc(&mut c, (17.0, 6.0), 4.2, (0.4, 1.1), 1.2, 0.0, flat(GOLD));
            disc(&mut c, 17.0, 6.0, 2.6, 1.0, glowing(HOLY, 0.3));
        }
        3 => {
            line(
                &mut c,
                (3.0, 21.0),
                (13.0, 11.0),
                1.1,
                0.0,
                flat(crate::palette::CINDER),
            );
            taper(
                &mut c,
                (13.5, 10.5),
                (21.0, 3.0),
                (2.8, 0.5),
                1.0,
                glowing(FIRE, 0.2),
            );
            line(&mut c, (10.0, 9.0), (15.0, 14.0), 1.1, 1.5, flat(SCALE));
        }
        4 | 5 => {
            let paint = if item == 4 { leather } else { metal };
            disc(&mut c, 12.0, 11.0, 7.6, 0.0, paint);
            line(&mut c, (6.0, 15.0), (18.0, 15.0), 2.2, 0.5, paint);
            if item == 5 {
                line(&mut c, (12.0, 4.0), (12.0, 18.0), 0.9, 1.5, flat(GOLD));
                line(
                    &mut c,
                    (7.5, 14.0),
                    (16.5, 14.0),
                    0.9,
                    2.0,
                    glowing(NIGHT, -0.4),
                );
                taper(&mut c, (12.0, 4.0), (17.0, 2.0), (1.6, 0.7), 1.0, flat(RED));
            } else {
                line(&mut c, (7.0, 13.0), (17.0, 13.0), 0.8, 1.5, flat(GOLD));
            }
        }
        6 | 7 => {
            let paint = if item == 6 { leather } else { metal };
            line(&mut c, (9.0, 8.0), (9.0, 18.0), 3.6, 0.0, paint);
            line(&mut c, (15.0, 8.0), (15.0, 18.0), 3.6, 0.0, paint);
            for x in [5.0, 19.0] {
                disc(&mut c, x, 8.0, 3.2, 0.5, paint);
            }
            let trim = if item == 6 { flat(TEAL) } else { flat(GOLD) };
            line(&mut c, (12.0, 7.0), (12.0, 19.0), 0.8, 1.5, trim);
            line(&mut c, (7.0, 16.0), (17.0, 16.0), 0.9, 1.6, trim);
            disc(&mut c, 12.0, 4.5, 2.2, 1.0, glowing(SKIN, -0.5));
        }
        _ => {
            boot(&mut c, if item == 8 { leather } else { metal });
            let trim = if item == 8 { flat(GOBLIN) } else { flat(GOLD) };
            line(&mut c, (8.5, 10.0), (13.5, 10.0), 0.8, 1.5, trim);
        }
    }
    c.finish()
}

/// Small flag over the ground where the player clicked, in four frames.
pub fn click_mark(frame: usize) -> RgbaImage {
    let mut c = Canvas::new(32, 16, View::Front, (16.0, 8.0));
    let reach = [13.0, 10.0, 7.0, 4.0][frame];
    for step in 0..40 {
        let angle = step as f32 / 40.0 * TAU;
        if step % 10 < 6 {
            let spot = screen(
                (16.0, 8.0),
                16.0 + angle.cos() * reach,
                8.0 + angle.sin() * reach / 2.0,
                0.0,
            );
            c.ball(spot, 0.9, glowing(CRYSTAL, 0.5));
        }
    }
    c.finish_soft()
}
