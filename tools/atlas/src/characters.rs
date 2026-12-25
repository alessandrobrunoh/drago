//! Player, small enemies and weapons: one skeleton, different clothes.

use image::RgbaImage;

use crate::{
    paint::{Canvas, FACE_LIGHT, Paint, Point, View, at, flat, glowing, key, rough, wave},
    palette::{
        BONE, CRYSTAL, Color, FIRE, GOBLIN, GOLD, HAIR, HOLY, LEATHER, NIGHT, RED, SCALE, SKIN,
        STEEL, TEAL, VIOLET,
    },
};

pub const SIZE: i32 = 64;
/// Pixel where the feet touch the ground.
pub const FEET: (f32, f32) = (32.0, 54.0);

/// Animations in the order they appear in a strip, with their frame count.
pub const ANIMATIONS: [(Animation, usize); 5] = [
    (Animation::Idle, 4),
    (Animation::Walk, 8),
    (Animation::Attack, 6),
    (Animation::Cast, 6),
    (Animation::Death, 6),
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Animation {
    Idle,
    Walk,
    Attack,
    Cast,
    Death,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Who {
    Player,
    Goblin,
    Archer,
    Shaman,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Weapon {
    Sword,
    Bow,
    Staff,
    Spear,
    Club,
    Totem,
}

/// Angles in degrees: 0 points forward, 90 up, -90 down.
struct Pose {
    bob: f32,
    lean: f32,
    /// Forward shift of the right foot; the left one mirrors it.
    stride: f32,
    lift: f32,
    right_arm: f32,
    left_arm: f32,
    /// Angle of the weapon.
    grip: f32,
    /// Rotation of the whole body while falling.
    fall: f32,
    glow: bool,
}

fn pose(animation: Animation, frame: usize) -> Pose {
    let rest = Pose {
        bob: 0.0,
        lean: 0.0,
        stride: 0.0,
        lift: 0.0,
        right_arm: -62.0,
        left_arm: -72.0,
        grip: 38.0,
        fall: 0.0,
        glow: false,
    };
    match animation {
        Animation::Idle => Pose {
            bob: key(&[0.0, 0.5, 1.0, 0.5], frame),
            ..rest
        },
        Animation::Walk => {
            let phase = frame as f32 / 8.0;
            Pose {
                bob: wave(phase * 2.0 + 0.1) * 0.8,
                lean: 1.5,
                stride: wave(phase) * 6.0,
                lift: wave(phase + 0.25),
                right_arm: -80.0 - wave(phase) * 32.0,
                left_arm: -80.0 + wave(phase) * 32.0,
                grip: 30.0,
                ..rest
            }
        }
        Animation::Attack => Pose {
            lean: key(&[-1.0, -2.0, -2.5, 3.5, 4.0, 1.5], frame),
            stride: key(&[-1.0, -2.0, -2.0, 4.0, 4.0, 2.0], frame),
            right_arm: key(&[30.0, 95.0, 120.0, 20.0, -25.0, -50.0], frame),
            left_arm: key(&[-60.0, -30.0, -20.0, -100.0, -110.0, -80.0], frame),
            grip: key(&[70.0, 130.0, 160.0, 10.0, -40.0, 10.0], frame),
            ..rest
        },
        Animation::Cast => Pose {
            bob: key(&[0.0, 0.5, 1.0, 1.5, 1.0, 0.0], frame),
            right_arm: key(&[-30.0, 10.0, 40.0, 55.0, 30.0, -30.0], frame),
            left_arm: key(&[-40.0, 0.0, 30.0, 45.0, 10.0, -40.0], frame),
            grip: key(&[50.0, 70.0, 85.0, 90.0, 60.0, 45.0], frame),
            glow: (1..5).contains(&frame),
            ..rest
        },
        Animation::Death => Pose {
            bob: key(&[0.0, -1.0, -1.0, 0.0, 0.0, 0.0], frame),
            lean: key(&[-2.0, -2.0, 0.0, 0.0, 0.0, 0.0], frame),
            fall: key(&[0.0, 18.0, 45.0, 74.0, 90.0, 90.0], frame),
            right_arm: key(&[0.0, 30.0, 50.0, 20.0, 0.0, 0.0], frame),
            left_arm: key(&[0.0, 30.0, 50.0, 20.0, 0.0, 0.0], frame),
            ..rest
        },
    }
}

struct Rig {
    canvas: Canvas,
    fall: f32,
    /// Vertical size of the character compared to the player.
    scale: f32,
}

impl Rig {
    /// Applies the size and the fall backwards.
    fn place(&self, point: Point) -> Point {
        let point = point * self.scale;
        let (sin, cos) = self.fall.to_radians().sin_cos();
        at(
            point.x * cos - point.z * sin,
            point.y,
            point.x * sin + point.z * cos + sin * 3.5,
        )
    }

    fn ball(&mut self, center: Point, radius: f32, paint: Paint) {
        let center = self.place(center);
        self.canvas.ball(center, radius * self.scale, paint);
    }

    fn limb(&mut self, from: Point, to: Point, start: f32, end: f32, paint: Paint) {
        let (from, to) = (self.place(from), self.place(to));
        self.canvas
            .limb(from, to, start * self.scale, end * self.scale, paint);
    }

    fn triangle(&mut self, corners: [Point; 3], paint: Paint) {
        let corners = corners.map(|corner| self.place(corner));
        self.canvas.triangle(corners, paint);
    }

    fn dot(&mut self, point: Point, shift: (i32, i32), color: Color) {
        let point = self.place(point);
        self.canvas.dot(point, shift, color);
    }
}

fn along(angle: f32, length: f32) -> Point {
    let (sin, cos) = angle.to_radians().sin_cos();
    at(cos * length, 0.0, sin * length)
}

const HIP: f32 = 14.0;
const SHOULDER: f32 = 26.0;
const ARM: f32 = 10.5;

fn right_hand(pose: &Pose) -> Point {
    at(pose.lean, 6.2, SHOULDER - 1.0 + pose.bob) + along(pose.right_arm, ARM)
}

fn left_hand(pose: &Pose) -> Point {
    at(pose.lean, -6.2, SHOULDER - 1.0 + pose.bob) + along(pose.left_arm, ARM)
}

/// One frame of a character, with its own weapon for enemies.
pub fn character(who: Who, view: View, animation: Animation, frame: usize) -> RgbaImage {
    let pose = pose(animation, frame);
    let mut rig = rig(who, view, &pose);
    draw_body(&mut rig, who, &pose, view);
    match who {
        Who::Player => {}
        Who::Goblin => draw_weapon(&mut rig, Weapon::Club, &pose),
        Who::Archer => draw_weapon(&mut rig, Weapon::Bow, &pose),
        Who::Shaman => draw_weapon(&mut rig, Weapon::Totem, &pose),
    }
    rig.canvas.finish()
}

/// Only the weapon, already cut where the player's body hides it.
pub fn weapon(weapon: Weapon, view: View, animation: Animation, frame: usize) -> RgbaImage {
    let pose = pose(animation, frame);
    let mut rig = rig(Who::Player, view, &pose);
    rig.canvas.is_mask = true;
    draw_body(&mut rig, Who::Player, &pose, view);
    rig.canvas.is_mask = false;
    draw_weapon(&mut rig, weapon, &pose);
    rig.canvas.finish()
}

fn rig(who: Who, view: View, pose: &Pose) -> Rig {
    // A fallen body is moved forward to stay centered in its frame.
    let sink = pose.fall / 90.0 * 13.0;
    let shift = match view {
        View::Front => (sink * 0.8, sink * 0.35),
        View::Back => (sink * 0.8, -sink * 0.25),
    };
    let mut canvas = Canvas::new(SIZE, SIZE, view, (FEET.0 + shift.0, FEET.1 + shift.1));
    canvas.light = FACE_LIGHT;
    Rig {
        canvas,
        fall: pose.fall,
        scale: match who {
            Who::Player => 1.0,
            Who::Goblin => 0.82,
            Who::Archer => 0.98,
            Who::Shaman => 0.92,
        },
    }
}

struct Outfit {
    skin: Paint,
    torso: Paint,
    sleeves: Paint,
    legs: Paint,
    boots: Paint,
    /// Thickness of limbs and torso.
    bulk: f32,
}

fn outfit(who: Who) -> Outfit {
    match who {
        Who::Player => Outfit {
            skin: flat(SKIN),
            torso: flat(TEAL),
            sleeves: flat(TEAL),
            legs: flat(LEATHER),
            boots: flat(HAIR),
            bulk: 1.0,
        },
        Who::Goblin => Outfit {
            skin: flat(GOBLIN),
            torso: rough(LEATHER, 0.2, 2.0),
            sleeves: flat(GOBLIN),
            legs: flat(RED),
            boots: flat(GOBLIN),
            bulk: 1.05,
        },
        Who::Archer => Outfit {
            skin: flat(BONE),
            torso: rough(NIGHT, 0.15, 2.0),
            sleeves: flat(BONE),
            legs: flat(BONE),
            boots: flat(LEATHER),
            bulk: 0.72,
        },
        Who::Shaman => Outfit {
            skin: flat(GOBLIN),
            torso: flat(VIOLET),
            sleeves: flat(VIOLET),
            legs: flat(VIOLET),
            boots: flat(LEATHER),
            bulk: 1.0,
        },
    }
}

fn draw_body(rig: &mut Rig, who: Who, pose: &Pose, view: View) {
    let outfit = outfit(who);
    let bulk = outfit.bulk;
    let up = pose.bob;
    let hip = at(pose.lean * 0.3, 0.0, HIP + up * 0.6);

    for side in [1.0, -1.0] {
        let step = pose.stride * side;
        let lift = (pose.lift * side).max(0.0) * 2.5;
        let top = hip + at(0.0, 2.9 * side, 0.0);
        let foot = at(step, 3.1 * side, 2.2 + lift);
        let knee = top.lerp(foot, 0.5) + at(1.4 + lift * 0.5, 0.0, 0.0);
        rig.limb(top, knee, 3.0 * bulk, 2.5 * bulk, outfit.legs);
        rig.limb(knee, foot, 2.5 * bulk, 2.3 * bulk, outfit.boots);
        rig.limb(foot, foot + at(2.4, 0.0, -0.4), 2.2, 1.9, outfit.boots);
    }

    let chest = at(pose.lean * 0.9, 0.0, SHOULDER - 3.0 + up);
    if who == Who::Shaman {
        // A robe instead of visible legs.
        rig.limb(at(0.0, 0.0, 4.5), chest, 6.6, 4.8, outfit.torso);
        rig.limb(at(0.0, 0.0, 4.0), at(0.0, 0.0, 4.6), 6.9, 6.8, flat(GOLD));
    } else {
        rig.limb(hip, chest, 4.6 * bulk, 5.4 * bulk, outfit.torso);
        // Tunic hem and belt.
        rig.limb(
            hip,
            hip + at(0.0, 0.0, -2.5),
            4.9 * bulk,
            5.2 * bulk,
            outfit.torso,
        );
        rig.limb(
            hip + at(0.0, 0.0, 1.8),
            hip + at(0.0, 0.0, 2.4),
            5.1 * bulk,
            5.1 * bulk,
            flat(HAIR),
        );
        rig.dot(hip + at(5.2, 0.6, 2.2), (0, 0), GOLD[3]);
    }
    if who == Who::Player {
        // Shoulder pads and a short scarf.
        for side in [1.0, -1.0] {
            rig.ball(chest + at(0.0, 5.4 * side, 2.6), 3.2, flat(LEATHER));
        }
        rig.limb(
            chest + at(0.0, -2.0, 5.0),
            chest + at(0.0, 2.0, 5.0),
            3.6,
            3.6,
            flat(RED),
        );
        rig.limb(
            chest + at(-3.5, -1.0, 4.5),
            chest + at(-8.0 - pose.stride.abs() * 0.4, -2.0, 0.5 + pose.bob),
            2.0,
            1.0,
            flat(RED),
        );
    }

    for (side, hand) in [(1.0, right_hand(pose)), (-1.0, left_hand(pose))] {
        let shoulder = at(pose.lean, 6.0 * side, SHOULDER - 1.0 + up);
        let elbow = shoulder.lerp(hand, 0.55) + at(-0.8, 0.6 * side, -0.6);
        rig.limb(shoulder, elbow, 2.7 * bulk, 2.2 * bulk, outfit.sleeves);
        rig.limb(elbow, hand, 2.0 * bulk, 1.8 * bulk, outfit.skin);
        rig.ball(hand, 2.2, outfit.skin);
        if pose.glow && who != Who::Archer {
            let ramp = if who == Who::Shaman { VIOLET } else { HOLY };
            rig.ball(hand + at(1.5, 0.0, 1.5), 2.4, glowing(ramp, 0.4));
        }
    }

    let head = at(pose.lean * 1.2 + 0.6, 0.0, SHOULDER + 7.6 + up);
    draw_head(rig, who, head, view);
}

fn draw_head(rig: &mut Rig, who: Who, head: Point, view: View) {
    let eyes = [at(6.2, 2.2, -0.6), at(6.2, -2.2, -0.6)];
    match who {
        Who::Player => {
            rig.ball(head, 6.6, flat(SKIN));
            let hair = flat(HAIR);
            rig.ball(head + at(-3.0, 0.0, 1.8), 6.6, hair);
            for (y, z) in [(-4.2, 4.4), (-1.5, 5.6), (1.5, 5.8), (4.2, 4.6)] {
                rig.limb(
                    head + at(-0.5, y, z),
                    head + at(1.8, y * 0.9, z + 0.2),
                    2.2,
                    1.4,
                    hair,
                );
            }
            rig.limb(
                head + at(-2.0, 0.0, 6.0),
                head + at(-4.5, 1.5, 8.4),
                2.2,
                0.8,
                hair,
            );
            if view == View::Front {
                for eye in eyes {
                    let eye = head + eye + at(0.0, 0.0, 2.4);
                    // One pixel in, away from the line around the face.
                    rig.dot(eye, (-1, 0), NIGHT[0]);
                    rig.dot(eye, (-1, 1), NIGHT[0]);
                }
            }
        }
        Who::Goblin => {
            rig.ball(head, 6.8, flat(GOBLIN));
            for side in [1.0, -1.0] {
                rig.limb(
                    head + at(-0.5, 5.6 * side, 0.6),
                    head + at(-2.5, 13.0 * side, 3.6),
                    2.6,
                    0.7,
                    flat(GOBLIN),
                );
            }
            rig.limb(
                head + at(5.6, 0.0, -1.2),
                head + at(9.2, 0.0, -2.6),
                1.9,
                1.0,
                flat(GOBLIN),
            );
            // Red headband with a tail.
            for step in -6..=6 {
                let angle = step as f32 * 0.28;
                let point = at(angle.cos() * 5.6, angle.sin() * 5.6, 3.4);
                rig.ball(head + point, 1.9, flat(RED));
            }
            rig.limb(
                head + at(-5.0, 0.0, 3.0),
                head + at(-10.0, 1.0, 0.0),
                1.8,
                0.9,
                flat(RED),
            );
            if view == View::Front {
                for eye in eyes {
                    rig.dot(head + eye, (0, 0), HOLY[2]);
                    rig.dot(head + eye, (1, 0), RED[2]);
                }
                rig.dot(head + at(6.4, 1.4, -4.0), (0, 0), BONE[4]);
                rig.dot(head + at(6.4, -1.4, -4.0), (0, 0), BONE[4]);
            }
        }
        Who::Archer => {
            rig.ball(head, 5.9, flat(BONE));
            rig.ball(head + at(1.6, 0.0, -4.0), 3.6, flat(BONE));
            let hood = rough(NIGHT, 0.12, 2.0);
            rig.ball(head + at(-2.2, 0.0, 1.6), 7.2, hood);
            rig.limb(
                head + at(-3.0, 0.0, 5.0),
                head + at(-9.5, 0.0, 3.0),
                4.0,
                1.0,
                hood,
            );
            rig.limb(
                head + at(-3.0, -4.0, -7.0),
                head + at(-3.0, 4.0, -7.0),
                4.2,
                4.2,
                hood,
            );
            if view == View::Front {
                for eye in eyes {
                    rig.dot(head + eye, (0, 0), CRYSTAL[3]);
                    rig.dot(head + eye, (0, 1), NIGHT[0]);
                    rig.dot(head + eye, (1, 0), NIGHT[0]);
                }
            }
        }
        Who::Shaman => {
            rig.ball(head, 6.4, flat(GOBLIN));
            let hood = flat(VIOLET);
            rig.ball(head + at(-1.8, 0.0, 1.2), 7.2, hood);
            // Bone mask.
            rig.ball(head + at(3.2, 0.0, 0.4), 4.7, flat(BONE));
            for (y, ramp) in [(-3.4, RED), (0.0, GOLD), (3.4, TEAL)] {
                rig.limb(
                    head + at(-0.5, y, 6.0),
                    head + at(-3.5, y * 1.9, 14.0),
                    1.6,
                    1.0,
                    flat(ramp),
                );
            }
            if view == View::Front {
                for eye in eyes {
                    rig.dot(head + eye + at(1.4, 0.0, 0.6), (0, 0), FIRE[1]);
                    rig.dot(head + eye + at(1.4, 0.0, 0.6), (0, 1), VIOLET[0]);
                }
                rig.dot(head + at(7.8, 0.0, 3.2), (0, 0), RED[2]);
                rig.dot(head + at(7.8, 0.0, 3.2), (0, 1), RED[2]);
            }
        }
    }
}

fn draw_weapon(rig: &mut Rig, weapon: Weapon, pose: &Pose) {
    let hand = right_hand(pose) + at(0.8, 0.6, 0.0);
    let toward = along(pose.grip, 1.0);
    let across = along(pose.grip + 90.0, 1.0);
    let wood = rough(LEATHER, 0.1, 2.0);
    match weapon {
        Weapon::Sword => {
            rig.limb(
                hand - toward * 3.0,
                hand + toward * 2.0,
                1.2,
                1.2,
                flat(LEATHER),
            );
            rig.ball(hand - toward * 3.6, 1.6, flat(GOLD));
            let guard = hand + toward * 2.8;
            rig.limb(
                guard - across * 3.6,
                guard + across * 3.6,
                1.2,
                1.2,
                flat(GOLD),
            );
            let tip = hand + toward * 21.0;
            rig.triangle(
                [guard + across * 1.9, guard - across * 0.1, tip],
                glowing(STEEL, 0.55),
            );
            rig.triangle(
                [guard - across * 1.9, guard + across * 0.1, tip],
                glowing(STEEL, 0.2),
            );
            rig.limb(guard, hand + toward * 16.0, 1.3, 0.9, glowing(STEEL, 0.3));
        }
        Weapon::Bow => {
            // The bow stays upright in front of the hand.
            let center = hand + along(pose.grip * 0.35, 1.5);
            let mut last = None;
            for step in -8..=8 {
                let t = step as f32 / 8.0;
                let point = center + at(4.6 * (1.0 - t * t), 0.0, t * 13.5);
                if let Some(last) = last {
                    rig.limb(last, point, 1.3, 1.3, flat(LEATHER));
                }
                last = Some(point);
            }
            let (low, high) = (center + at(0.0, 0.0, -13.0), center + at(0.0, 0.0, 13.0));
            let pull = if pose.right_arm > 60.0 { -5.0 } else { -0.5 };
            let middle = center + at(pull, 0.0, 0.0);
            rig.limb(low, middle, 0.5, 0.5, flat(BONE));
            rig.limb(middle, high, 0.5, 0.5, flat(BONE));
            rig.ball(center + at(4.6, 0.0, 0.0), 1.8, flat(GOLD));
        }
        Weapon::Staff => {
            let (low, high) = (hand - toward * 14.0, hand + toward * 14.0);
            rig.limb(low, high, 1.2, 1.4, rough(BONE, 0.1, 2.0));
            for side in [1.0, -1.0] {
                rig.limb(
                    high,
                    high + toward * 3.0 + across * 3.4 * side,
                    1.2,
                    0.9,
                    flat(GOLD),
                );
                rig.limb(
                    high + toward * 3.0 + across * 3.4 * side,
                    high + toward * 7.0 + across * 1.8 * side,
                    0.9,
                    0.7,
                    flat(GOLD),
                );
            }
            rig.ball(high + toward * 3.8, 2.5, glowing(HOLY, 0.3));
        }
        Weapon::Spear => {
            let (low, high) = (hand - toward * 15.0, hand + toward * 13.0);
            rig.limb(low, high, 1.2, 1.2, flat(CRYSTAL_WOOD));
            rig.ball(high, 2.2, flat(GOLD));
            for side in [1.0, -1.0] {
                rig.limb(
                    high,
                    high - toward * 1.0 + across * 5.0 * side,
                    1.4,
                    0.5,
                    flat(SCALE),
                );
            }
            let tip = high + toward * 11.0;
            rig.triangle(
                [high + across * 2.8, high - across * 0.1, tip],
                glowing(FIRE, 0.2),
            );
            rig.triangle(
                [high - across * 2.8, high + across * 0.1, tip],
                glowing(FIRE, 0.0),
            );
        }
        Weapon::Club => {
            let end = hand + toward * 13.0;
            rig.limb(hand - toward * 3.0, end, 1.3, 3.4, wood);
            for (reach, side) in [(9.0, 1.0), (12.0, -1.0), (13.0, 1.0)] {
                let base = hand + toward * reach;
                rig.limb(base, base + across * 4.6 * side, 1.1, 0.4, flat(BONE));
            }
        }
        Weapon::Totem => {
            let (low, high) = (hand - toward * 13.0, hand + toward * 13.0);
            rig.limb(low, high, 1.2, 1.3, wood);
            rig.ball(high + toward * 2.5, 3.6, flat(BONE));
            for side in [1.0, -1.0] {
                rig.limb(
                    high + toward * 3.0 + across * 2.5 * side,
                    high + toward * 7.0 + across * 5.5 * side,
                    1.3,
                    0.5,
                    flat(BONE),
                );
            }
            rig.dot(high + toward * 2.5 + at(3.2, 1.2, 0.0), (0, 0), VIOLET[4]);
            rig.dot(high + toward * 2.5 + at(3.2, -1.2, 0.0), (0, 0), VIOLET[4]);
        }
    }
}

/// Dark shaft of the dragon spear.
const CRYSTAL_WOOD: crate::palette::Ramp = crate::palette::CINDER;
