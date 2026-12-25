//! The dragon, with the same renderer as the other characters.

use image::RgbaImage;

use crate::{
    paint::{Canvas, Paint, Point, View, at, flat, glowing, key, rough, wave},
    palette::{BELLY, BONE, FIRE, HOLY, MEMBRANE, NIGHT, SCALE},
};

pub const SIZE: i32 = 256;
/// Pixel under the middle of the body.
pub const FEET: (f32, f32) = (124.0, 176.0);

/// Animations in the order they appear in a strip, with their frame count.
pub const ANIMATIONS: [(Animation, usize); 6] = [
    (Animation::Idle, 4),
    (Animation::Walk, 4),
    (Animation::Claw, 5),
    (Animation::Breath, 5),
    (Animation::Tail, 5),
    (Animation::Death, 8),
];

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Animation {
    Idle,
    Walk,
    Claw,
    Breath,
    Tail,
    Death,
}

struct Pose {
    /// Height of the body above its resting position.
    rise: f32,
    /// Lift of the wing tips, from folded (0) to raised (1).
    wings: f32,
    neck: (f32, f32),
    jaw: f32,
    stride: f32,
    /// Raise of the right front leg.
    claw: f32,
    /// Sideways swing of the tail.
    tail: f32,
    fire: bool,
    closed_eyes: bool,
}

fn pose(animation: Animation, frame: usize) -> Pose {
    let rest = Pose {
        rise: 0.0,
        wings: 0.35,
        neck: (44.0, 58.0),
        jaw: 0.0,
        stride: 0.0,
        claw: 0.0,
        tail: 0.0,
        fire: false,
        closed_eyes: false,
    };
    let phase = frame as f32 / 4.0;
    match animation {
        Animation::Idle => Pose {
            rise: wave(phase) * 1.2,
            wings: 0.35 + wave(phase) * 0.06,
            neck: (44.0, 58.0 + wave(phase + 0.15) * 2.0),
            tail: wave(phase) * 5.0,
            ..rest
        },
        Animation::Walk => Pose {
            rise: wave(phase * 2.0) * 1.5,
            stride: wave(phase) * 9.0,
            wings: 0.3 + wave(phase) * 0.08,
            neck: (46.0 + wave(phase) * 2.0, 54.0),
            tail: wave(phase) * 9.0,
            ..rest
        },
        Animation::Claw => Pose {
            rise: key(&[2.0, 5.0, 6.0, -1.0, 0.0], frame),
            claw: key(&[0.5, 1.0, 1.1, -0.35, -0.1], frame),
            neck: (
                key(&[42.0, 36.0, 34.0, 54.0, 48.0], frame),
                key(&[60.0, 66.0, 68.0, 44.0, 52.0], frame),
            ),
            jaw: key(&[0.2, 0.5, 0.7, 1.0, 0.3], frame),
            wings: key(&[0.4, 0.6, 0.7, 0.5, 0.4], frame),
            ..rest
        },
        Animation::Breath => Pose {
            rise: key(&[2.0, 4.0, 5.0, 0.0, 0.0], frame),
            neck: (
                key(&[36.0, 28.0, 26.0, 58.0, 60.0], frame),
                key(&[64.0, 72.0, 74.0, 46.0, 44.0], frame),
            ),
            jaw: key(&[0.1, 0.2, 0.5, 1.2, 1.2], frame),
            wings: key(&[0.5, 0.8, 1.0, 0.85, 0.8], frame),
            fire: frame >= 2,
            ..rest
        },
        Animation::Tail => Pose {
            rise: key(&[1.0, 2.0, 3.0, 1.0, 0.0], frame),
            wings: key(&[0.5, 0.7, 0.9, 0.6, 0.4], frame),
            neck: (key(&[42.0, 38.0, 36.0, 44.0, 44.0], frame), 60.0),
            tail: key(&[-16.0, -34.0, -46.0, 46.0, 24.0], frame),
            jaw: key(&[0.2, 0.4, 0.5, 0.9, 0.2], frame),
            ..rest
        },
        Animation::Death => {
            let down = key(&[0.0, 0.1, 0.3, 0.55, 0.8, 0.95, 1.0, 1.0], frame);
            Pose {
                rise: 3.0 * (1.0 - down) - 17.0 * down,
                wings: key(&[0.8, 1.0, 0.8, 0.5, 0.2, 0.05, 0.0, 0.0], frame),
                neck: (44.0 + 14.0 * down, 66.0 - 58.0 * down),
                jaw: key(&[1.0, 1.2, 1.0, 0.8, 0.5, 0.4, 0.3, 0.3], frame),
                tail: 20.0 * down,
                closed_eyes: frame >= 4,
                ..rest
            }
        }
    }
}

const SCALES: Paint = rough(SCALE, 0.16, 2.0);
const UNDER: Paint = rough(BELLY, 0.06, 2.0);

pub fn frame(view: View, animation: Animation, index: usize) -> RgbaImage {
    let pose = pose(animation, index);
    let mut canvas = Canvas::new(SIZE, SIZE, view, FEET);
    let body = at(0.0, 0.0, 30.0 + pose.rise);
    draw_legs(&mut canvas, body, &pose);
    draw_trunk(&mut canvas, body);
    draw_tail(&mut canvas, body, &pose);
    for side in [1.0, -1.0] {
        draw_wing(&mut canvas, body, side, &pose);
    }
    draw_neck_and_head(&mut canvas, body, &pose, view);
    canvas.finish()
}

fn draw_trunk(canvas: &mut Canvas, body: Point) {
    canvas.limb(
        body + at(-24.0, 0.0, -1.0),
        body + at(2.0, 0.0, 1.0),
        15.0,
        20.0,
        SCALES,
    );
    canvas.limb(
        body + at(2.0, 0.0, 1.0),
        body + at(22.0, 0.0, 6.0),
        20.0,
        16.0,
        SCALES,
    );
    canvas.limb(
        body + at(-14.0, 0.0, -7.0),
        body + at(20.0, 0.0, -2.0),
        15.0,
        15.5,
        UNDER,
    );
    // Spines along the back.
    for step in 0..6 {
        let x = -26.0 + step as f32 * 8.5;
        let base = body + at(x, 0.0, 17.0 - (x + 2.0).abs() * 0.12);
        canvas.limb(base, base + at(-4.0, 0.0, 8.0), 3.0, 0.7, flat(BONE));
    }
}

fn draw_legs(canvas: &mut Canvas, body: Point, pose: &Pose) {
    for (x, side, swing) in [
        (-20.0, 1.0, 1.0),
        (-20.0, -1.0, -1.0),
        (18.0, 1.0, -1.0),
        (18.0, -1.0, 1.0),
    ] {
        let is_claw = x > 0.0 && side > 0.0;
        let raise = if is_claw { pose.claw } else { 0.0 };
        let step = pose.stride * swing;
        let hip = body + at(x, 13.0 * side, -4.0);
        let foot = at(
            x + 3.0 + step + raise.abs() * 22.0,
            (17.0 - raise.max(0.0) * 4.0) * side,
            4.0 + (step * 0.4).max(0.0) + raise.max(0.0) * 40.0,
        );
        let knee = hip.lerp(foot, 0.5) + at(if x > 0.0 { -5.0 } else { 6.0 }, 3.0 * side, 2.0);
        canvas.limb(hip, knee, 10.0, 7.0, SCALES);
        canvas.limb(knee, foot, 6.5, 5.0, SCALES);
        for toe in [-1.0, 0.0, 1.0] {
            let tip = foot + at(9.0, 4.0 * toe, -2.0);
            canvas.limb(foot, tip, 4.0, 2.4, SCALES);
            canvas.limb(tip, tip + at(4.0, 0.6 * toe, -1.4), 1.8, 0.6, flat(BONE));
        }
    }
}

fn draw_tail(canvas: &mut Canvas, body: Point, pose: &Pose) {
    let steps = 40;
    let point = |t: f32| {
        body + at(
            -26.0 - t * 58.0,
            (t * t) * pose.tail * 1.3 + wave(t * 0.5) * 6.0,
            -2.0 - t * 19.0 + (t * 3.1).sin() * 3.0,
        )
    };
    for step in 0..=steps {
        let t = step as f32 / steps as f32;
        canvas.ball(point(t), 13.0 * (1.0 - t).powf(0.75) + 1.8, SCALES);
        if step % 7 == 3 {
            let base = point(t) + at(0.0, 0.0, 10.0 * (1.0 - t));
            canvas.limb(base, base + at(-3.0, 0.0, 5.0), 2.2, 0.6, flat(BONE));
        }
    }
    // Barbed point at the end, solid so that it reads from both views.
    let end = point(1.0);
    canvas.limb(end, end + at(-6.0, 0.0, 1.0), 2.4, 4.2, SCALES);
    canvas.limb(
        end + at(-6.0, 0.0, 1.0),
        end + at(-18.0, 0.0, 4.0),
        4.2,
        0.6,
        SCALES,
    );
    for side in [1.0, -1.0] {
        let base = end + at(-4.0, 2.0 * side, 1.0);
        canvas.limb(base, base + at(4.0, 7.0 * side, 3.0), 2.4, 0.6, flat(BONE));
    }
}

fn draw_wing(canvas: &mut Canvas, body: Point, side: f32, pose: &Pose) {
    let open = pose.wings;
    let shoulder = body + at(8.0, 13.0 * side, 13.0);
    let elbow = shoulder + at(-8.0, (14.0 + 12.0 * open) * side, 14.0 + 26.0 * open);
    let wrist = elbow + at(6.0, (12.0 + 22.0 * open) * side, 4.0 + 18.0 * open);
    let tips = [
        wrist + at(-4.0, (6.0 + 16.0 * open) * side, 10.0 * open - 8.0),
        wrist + at(-26.0, (2.0 + 10.0 * open) * side, -10.0 - 4.0 * open),
        wrist + at(-42.0, (-6.0 + 2.0 * open) * side, -22.0 - 2.0 * open),
        shoulder + at(-34.0, 5.0 * side, -2.0),
    ];
    let skin = rough(MEMBRANE, 0.1, 3.0);
    canvas.triangle([elbow, wrist, tips[0]], skin);
    for pair in tips.windows(2) {
        // The edge curves inwards between two fingers.
        let dip = pair[0].lerp(pair[1], 0.5).lerp(elbow, 0.22);
        canvas.triangle([elbow, pair[0], dip], skin);
        canvas.triangle([elbow, dip, pair[1]], skin);
    }
    canvas.triangle([shoulder, elbow, tips[3]], skin);
    canvas.limb(shoulder, elbow, 4.6, 3.4, SCALES);
    canvas.limb(elbow, wrist, 3.2, 2.4, SCALES);
    for tip in &tips[..3] {
        let from = if *tip == tips[0] { wrist } else { elbow };
        canvas.limb(from, *tip, 1.9, 0.7, SCALES);
    }
    canvas.limb(wrist, wrist + at(5.0, 0.0, 7.0), 1.9, 0.6, flat(BONE));
}

fn draw_neck_and_head(canvas: &mut Canvas, body: Point, pose: &Pose, view: View) {
    let base = body + at(22.0, 0.0, 8.0);
    let head = at(pose.neck.0, 0.0, pose.neck.1 + pose.rise * 0.5).max_height(9.0);
    // A curve that leaves the chest upwards and reaches the head from behind.
    let bend = base.lerp(head, 0.5) + at(6.0, 0.0, 8.0);
    let steps = 30;
    for step in 0..=steps {
        let t = step as f32 / steps as f32;
        let point = base.lerp(bend, t).lerp(bend.lerp(head, t), t);
        let radius = 13.5 - 5.5 * t;
        canvas.ball(point, radius, SCALES);
        canvas.ball(point + at(2.4, 0.0, -1.8), radius - 1.2, UNDER);
        if step % 6 == 2 {
            let spine = point + at(-radius * 0.55, 0.0, radius * 0.75);
            canvas.limb(spine, spine + at(-4.5, 0.0, 4.5), 2.2, 0.6, flat(BONE));
        }
    }
    canvas.ball(head, 9.5, SCALES);
    let drop = pose.jaw * 7.0;
    let nose = head + at(20.0, 0.0, -1.0 + pose.jaw * 2.0);
    canvas.limb(head + at(5.0, 0.0, 0.5), nose, 7.4, 4.4, SCALES);
    canvas.limb(
        head + at(3.0, 0.0, -4.5),
        head + at(17.0, 0.0, -5.5 - drop),
        5.0,
        3.0,
        UNDER,
    );
    if pose.jaw > 0.4 {
        canvas.limb(
            head + at(5.0, 0.0, -2.5),
            head + at(16.0, 0.0, -2.5 - drop * 0.5),
            4.0,
            2.6,
            glowing(FIRE, if pose.fire { 0.35 } else { -0.3 }),
        );
    }
    for side in [1.0, -1.0] {
        // Horns, brows, nostrils and teeth.
        let horn = head + at(-4.0, 5.0 * side, 6.0);
        let bend = horn + at(-9.0, 3.0 * side, 5.0);
        canvas.limb(horn, bend, 3.0, 2.2, flat(BONE));
        canvas.limb(bend, bend + at(-7.0, 1.0 * side, 9.0), 2.2, 0.6, flat(BONE));
        canvas.limb(
            head + at(8.0, 5.6 * side, 5.0),
            head + at(0.0, 7.4 * side, 6.5),
            2.4,
            1.8,
            SCALES,
        );
        canvas.limb(
            head + at(-3.0, 7.0 * side, -2.0),
            head + at(-11.0, 11.0 * side, -3.0),
            2.4,
            0.6,
            flat(MEMBRANE),
        );
        let is_visible = view == View::Front || side > 0.0;
        if is_visible {
            let eye = head + at(8.0, 6.4 * side, 2.0);
            let (white, dark) = if pose.closed_eyes {
                (SCALE[0], SCALE[0])
            } else {
                (HOLY[2], NIGHT[0])
            };
            canvas.dot(eye, (0, 0), white);
            canvas.dot(eye, (1, 0), white);
            canvas.dot(eye, (0, 1), white);
            canvas.dot(eye, (1, 1), dark);
        }
        for tooth in [10.0, 14.0, 18.0] {
            canvas.dot(head + at(tooth, 4.0 * side, -3.6), (0, 0), BONE[4]);
        }
    }
}

impl Point {
    /// Keeps the point above the ground.
    fn max_height(self, lowest: f32) -> Self {
        at(self.x, self.y, self.z.max(lowest))
    }
}
