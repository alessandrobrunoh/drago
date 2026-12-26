//! The great moth. It hangs in the air over its place on the ground, and the
//! wings carry it: everything else follows their beat.
use super::{
    add, layered, mixed,
    wings::{Dyes, Sail, fore, hind},
};
use crate::{Point, paint::Canvas, palette::*};

const DYES: Dyes = Dyes {
    night: MOTH_NIGHT,
    dust: MOTH,
    ring: GOLD[1],
    fire: FIRE[0],
    glint: HOLY[2],
};

/// How a frame differs from the moth at rest.
struct Pose {
    /// Degrees by which the wings are raised.
    beat: f32,
    /// Share of the length and of the width of the wings.
    span: f32,
    chord: f32,
    /// Pixels upwards, and forward.
    lift: i32,
    lean: i32,
    /// Pixels by which the head goes down.
    nod: i32,
    /// Share of the height of the body: on the ground it lies flat.
    stand: f32,
}

#[rustfmt::skip]
fn pose(f: usize) -> Pose {
    let (beat, span, chord, lift, lean, nod) = match f {
        0..=5 => [
            (4., 1., 1., 0, 0, 0),
            (15., 1., 1., -1, 0, 0),
            (23., 0.97, 0.96, -1, 0, 1),
            (14., 1., 1., 0, 0, 0),
            (0., 1., 0.94, 2, 0, 0),
            (-8., 1., 0.86, 2, 0, -1),
        ][f],
        6..=13 => [
            (14., 1., 1., 0, 5, 1),
            (25., 0.96, 0.95, -2, 5, 2),
            (30., 0.93, 0.9, -2, 6, 2),
            (16., 1., 1., 0, 6, 2),
            (-4., 1., 0.9, 3, 7, 1),
            (-16., 0.98, 0.78, 5, 7, 0),
            (-12., 0.98, 0.8, 4, 6, 0),
            (2., 1., 0.92, 2, 5, 0),
        ][f - 6],
        14..=20 => [
            (16., 0.98, 1., 3, -4, -2),
            (28., 0.92, 0.95, 7, -8, -4),
            (33., 0.88, 0.9, 10, -10, -5),
            (-6., 1.05, 0.95, -2, 12, 6),
            (-18., 1.05, 0.8, -7, 15, 8),
            (-10., 1., 0.86, -4, 9, 4),
            (0., 1., 0.95, 0, 3, 1),
        ][f - 14],
        21..=25 => [
            (8., 1., 1., 2, -2, 0),
            (20., 0.96, 0.98, 3, -4, -1),
            (28., 0.9, 0.92, 5, -6, -2),
            (32., 0.86, 0.88, 6, -7, -3),
            (34., 0.84, 0.86, 7, -8, -3),
        ][f - 21],
        26..=29 => [
            (-10., 1.05, 0.84, 1, 6, 4),
            (12., 1.02, 1., 3, 5, 3),
            (-14., 1.05, 0.8, 1, 7, 4),
            (18., 1., 0.96, 3, 5, 3),
        ][f - 26],
        30..=37 => [
            (12., 0.94, 1., 2, 0, 1),
            (24., 0.8, 0.98, 4, 0, 3),
            (34., 0.64, 0.95, 6, 0, 5),
            (38., 0.54, 0.92, 8, 0, 6),
            (12., 1.08, 1., 6, 0, -3),
            (-16., 1.1, 0.82, -2, 0, -4),
            (-12., 1.06, 0.8, -3, 0, -1),
            (0., 1., 0.92, 0, 0, 0),
        ][f - 30],
        38..=44 => [
            (10., 1., 1., 2, 0, 1),
            (24., 0.95, 0.96, 6, -2, 2),
            (31., 0.9, 0.92, 9, -3, -2),
            (33., 0.92, 0.94, 12, -4, -6),
            (26., 0.98, 1., 13, -4, -7),
            (33., 0.92, 0.94, 12, -4, -6),
            (16., 1., 1., 6, -1, -2),
        ][f - 38],
        45..=54 => [
            (30., 0.9, 0.9, 6, -5, -4),
            (12., 1., 1., 9, -7, -6),
            (28., 0.86, 0.8, 4, -5, -2),
            (2., 0.98, 0.72, -5, -2, 2),
            (18., 0.9, 0.62, -13, 0, 4),
            (-4., 0.96, 0.55, -21, 2, 5),
            (6., 0.94, 0.5, -26, 3, 5),
            (-5., 0.96, 0.46, -28, 3, 5),
            (-3., 0.96, 0.45, -28, 3, 5),
            (-6., 0.96, 0.44, -28, 3, 5),
        ][f - 45],
        _ => unreachable!(),
    };
    let stand = if f < 48 { 1. } else { (1. - (f - 47) as f32 * 0.16).max(0.4) };
    Pose { beat, span, chord, lift, lean, nod, stand }
}

/// Pixels in a direction on the ground.
fn forward(d: usize, distance: i32) -> Point {
    let diagonal = distance * 7 / 10;
    [
        (0, distance / 2),
        (diagonal, diagonal / 2),
        (distance, 0),
        (diagonal, -diagonal / 2),
        (0, -distance / 2),
    ][d]
}

/// Side, angle at rest and length of the wing that is farther from who looks, and
/// of the nearer one.
const WINGS: [[(f32, f32, f32); 2]; 5] = [
    [(1., 12., 0.87), (-1., 12., 0.87)],
    [(1., 26., 0.68), (-1., 6., 0.87)],
    [(-1., 40., 0.68), (-1., 14., 0.82)],
    [(1., 22., 0.72), (-1., 8., 0.86)],
    [(1., 12., 0.87), (-1., 12., 0.87)],
];

pub fn frame(c: &mut Canvas, d: usize, f: usize) {
    let p = pose(f);
    // Up to six pixels above its place in the air: more would leave the picture.
    let chest = add(forward(d, p.lean), (0, -40 - p.lift.min(6)));
    let has_far = (1..=3).contains(&d);
    for (i, (side, rest, size)) in WINGS[d].into_iter().enumerate() {
        let dyes = if i == 0 && has_far {
            DYES.shaded()
        } else {
            DYES
        };
        let long = size * p.span;
        let wide = 0.86 * p.chord * if has_far && i == 0 { 0.92 } else { 1. };
        let out = if d == 2 {
            [2, -3][i]
        } else {
            (side * 7.) as i32
        };
        // The wings behind follow a little later, and move less.
        let late = rest * 0.35 - 4. + p.beat * 0.55;
        layered(c, |c| {
            let root = add(chest, (out, 7));
            hind(
                c,
                &Sail::new(root, side, late, (long * 0.72, wide * 0.68)),
                &dyes,
            );
        });
        layered(c, |c| {
            let root = add(chest, (out, -3));
            fore(
                c,
                &Sail::new(root, side, rest + p.beat, (long, wide)),
                &dyes,
            );
        });
    }
    if d < 3 {
        legs(c, d, f, chest, &p);
        layered(c, |c| belly(c, d, chest, &p));
        layered(c, |c| ruff(c, chest, &p));
        head(c, d, f, chest, &p);
    } else {
        head(c, d, f, chest, &p);
        layered(c, |c| belly(c, d, chest, &p));
        layered(c, |c| ruff(c, chest, &p));
        spine(c, d, chest);
    }
}

/// Fur around the chest, in tufts.
fn ruff(c: &mut Canvas, (x, y): Point, p: &Pose) {
    let ring = |r: f32, drop: f32, wave: f32| -> Vec<Point> {
        (0..22)
            .map(|i| {
                let (s, k) = (i as f32 / 22.0 * std::f32::consts::TAU).sin_cos();
                let r = if i % 2 == 0 { r } else { r - wave };
                (
                    x + (k * r).round() as i32,
                    y + ((s * r * 0.92 + drop) * p.stand.max(0.6)).round() as i32,
                )
            })
            .collect()
    };
    let [shade, dust, light] = MOTH;
    c.poly(&ring(15.5, 1., 3.5), shade);
    let shifted = |points: Vec<Point>, by: Point| -> Vec<Point> {
        points.into_iter().map(|q| add(q, by)).collect()
    };
    c.poly(&shifted(ring(13., 0., 3.), (-1, -1)), dust);
    c.poly(&shifted(ring(9., -2., 3.), (-3, -3)), light);
}

/// The dark line and the two spots on the back.
fn spine(c: &mut Canvas, d: usize, (x, y): Point) {
    let turn = if d == 3 { -2 } else { 0 };
    c.stamp(
        (x - 4 + turn, y - 5),
        &[
            "..000....",
            ".01110...",
            "0121210..",
            "0111110..",
            ".01110...",
            ".01.10...",
            "..000....",
            "...0.....",
            "...0.....",
        ],
        &[MOTH_NIGHT[0], MOTH_NIGHT[1], GOLD[1]],
    );
}

/// The body behind the chest, in rings.
fn belly(c: &mut Canvas, d: usize, chest: Point, p: &Pose) {
    let tip = [(0, 33), (-11, 31), (-21, 25), (-9, 33), (0, 36)][d];
    let sway = (p.beat / 9.) as i32;
    const RINGS: i32 = 18;
    for i in 0..=RINGS {
        let t = i as f32 / RINGS as f32;
        let r = (9.5 * (1. - t * t * 0.72)).round() as i32;
        let at = add(
            chest,
            (
                (tip.0 as f32 * t) as i32,
                ((5. + (tip.1 + sway) as f32 * t) * p.stand) as i32,
            ),
        );
        let ry = ((r as f32 * 0.8) * p.stand.max(0.6)) as i32;
        let is_dark = i / 3 % 2 == 1;
        let ramp = if is_dark {
            MOTH_NIGHT
        } else {
            [GOLD[0], BRONZE[2], GOLD[2]]
        };
        c.oval(at, r, ry, ramp[0]);
        c.oval(add(at, (-1, 0)), r - 1, ry, ramp[1]);
        if r > 4 {
            c.oval(add(at, (-r / 2, 0)), r / 3, ry - 1, ramp[2]);
        }
    }
}

fn legs(c: &mut Canvas, d: usize, f: usize, (x, y): Point, p: &Pose) {
    if f >= 49 {
        return;
    }
    let reach = match f {
        17 | 18 => 14,
        19 => 8,
        _ => 0,
    };
    let (u, w) = forward(d, reach);
    let trail = -p.lean / 3;
    let pairs: &[(i32, i32)] = if d == 2 {
        &[(4, 1), (9, 1)]
    } else {
        &[(-7, -1), (7, 1)]
    };
    for &(from, side) in pairs {
        for (spread, drop) in [(12, 20), (7, 27)] {
            let hip = (x + from, y + 9);
            let knee = (
                x + from + side * spread + u / 2 + trail,
                y + drop - 5 + w / 2,
            );
            let foot = (x + from + side * (spread - 3) + u + trail, y + drop + 5 + w);
            layered(c, |c| {
                for (a, b) in [(hip, knee), (knee, foot)] {
                    c.line(a, b, MOTH_NIGHT[2]);
                    c.line(add(a, (1, 0)), add(b, (1, 0)), MOTH_NIGHT[1]);
                }
                c.rect((foot.0, foot.1), 2, 2, BONE[2]);
            });
        }
    }
}

fn head(c: &mut Canvas, d: usize, f: usize, chest: Point, p: &Pose) {
    let place = [(0, -11), (10, -11), (15, -11), (9, -17), (0, -16)][d];
    let at = add(
        chest,
        (place.0, ((place.1 + p.nod) as f32 * p.stand) as i32),
    );
    let (x, y) = at;
    let droop = if f >= 48 { 14 } else { 0 };
    // Feathers with which it feels the light.
    let feelers: &[(Point, Point)] = match d {
        0 => &[((-4, -5), (-25, -25)), ((4, -5), (25, -25))],
        1 => &[((-2, -6), (-12, -30)), ((5, -5), (28, -21))],
        2 => &[((1, -6), (6, -31)), ((5, -5), (28, -22))],
        3 => &[((-3, -5), (-16, -24)), ((4, -4), (24, -20))],
        _ => &[((-4, -4), (-23, -23)), ((4, -4), (23, -23))],
    };
    for &(from, to) in feelers {
        let to = (to.0, to.1 + droop + p.nod + (p.beat / 12.) as i32);
        layered(c, |c| feeler(c, add(at, from), add(at, to)));
    }
    layered(c, |c| {
        c.oval(at, 9, 8, MOTH_NIGHT[1]);
        c.oval(add(at, (-1, -1)), 8, 7, MOTH_NIGHT[2]);
        c.oval(add(at, (-3, -4)), 4, 2, mixed(MOTH_NIGHT[2], MOTH[1]));
    });
    let is_dead = f >= 51;
    let mut look = |(u, w): Point, rx: i32, ry: i32| {
        let eye = (x + u, y + w);
        c.oval(eye, rx + 1, ry + 1, INK);
        let [dark, mid, light] = if is_dead { CINDER } else { FIRE };
        c.oval(eye, rx, ry, dark);
        c.oval(add(eye, (-1, -1)), rx - 1, ry - 1, mid);
        c.oval(add(eye, (-1, -2)), (rx - 2).max(0), (ry - 3).max(0), light);
    };
    match d {
        0 => {
            look((-5, 1), 4, 5);
            look((5, 1), 4, 5);
        }
        1 => {
            look((-1, 1), 4, 5);
            look((8, 0), 3, 5);
        }
        2 => look((5, 0), 4, 5),
        3 => look((8, 1), 2, 4),
        _ => {}
    }
    // A curled tongue between two fangs.
    let mouth = match d {
        0 => (x, y + 7),
        1 => (x + 4, y + 7),
        2 => (x + 9, y + 6),
        _ => return,
    };
    c.stamp(
        (mouth.0 - 3, mouth.1 - 1),
        &[".00000.", "0210120", "0200020", ".0.0.0."],
        &[INK, BRONZE[1], BONE[2]],
    );
}

/// An antenna like a feather: a bent stem with barbs on both sides.
fn feeler(c: &mut Canvas, from: Point, to: Point) {
    let side = (to.0 - from.0).signum();
    let bend = (from.0 + (to.0 - from.0) / 5, to.1 - 3);
    const STEPS: i32 = 14;
    let at = |i: i32| {
        let t = i as f32 / STEPS as f32;
        let mix = |a: i32, b: i32, z: i32| {
            (a as f32 * (1. - t) * (1. - t) + 2. * b as f32 * t * (1. - t) + z as f32 * t * t)
                .round() as i32
        };
        (mix(from.0, bend.0, to.0), mix(from.1, bend.1, to.1))
    };
    for i in 2..=STEPS {
        let (x, y) = at(i);
        let long = [0, 0, 2, 3, 5, 6, 6, 6, 5, 5, 4, 4, 3, 2, 1][i as usize];
        let color = if i % 2 == 0 { GOLD[0] } else { BRONZE[1] };
        c.line((x, y), (x + side * long / 2, y + long), color);
        c.line((x, y), (x + side * long, y - long / 2), color);
    }
    for i in 0..STEPS {
        c.line(at(i), at(i + 1), GOLD[2]);
    }
}
