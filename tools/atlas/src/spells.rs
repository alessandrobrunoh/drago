//! Icons of the spells drawn with brushes. Each fills the cell from 1 to 16.
use crate::{
    Point, arsenal,
    dungeons::{dead_dragon::signs, lighthouse::signs as lighthouse},
    paint::Canvas,
    palette::*,
};
use std::f32::consts::TAU;

type Draw = fn(&mut Canvas);

pub const DRAWN: &[(&str, Draw)] = &[
    ("Thrust", thrust),
    ("Cleave", cleave),
    ("FuriousBlade", furious_blade),
    ("TripleArrow", triple_arrow),
    ("SkyArrow", sky_arrow),
    ("ExplosiveArrows", explosive_arrows),
    ("QuickHand", quick_hand),
    ("Fireball", fireball),
    ("FirePool", fire_pool),
    ("FireWall", fire_wall),
    ("FireTongue", fire_tongue),
    ("Meteor", meteor),
    ("HolyTouch", holy_touch),
    ("HolyShield", holy_shield),
    ("Miracle", miracle),
    ("HeavyBlow", heavy_blow),
    ("Shockwave", shockwave),
    ("Chain", chain),
    ("Stomp", stomp),
    ("Earthquake", earthquake),
    ("ArcaneShield", arcane_shield),
    ("Purity", purity),
    ("Inspiration", inspiration),
    ("BattleRoar", battle_roar),
    ("Taunt", taunt),
    ("ProtectionCircle", protection_circle),
    ("Spikes", spikes),
    ("Bloodthirst", bloodthirst),
    ("Adrenaline", adrenaline),
    ("Barrier", barrier),
    ("Charge", charge),
    ("HeavyStep", heavy_step),
    ("LightStep", light_step),
    ("Dodge", dodge),
    ("Tailwind", tailwind),
    ("Heartbeat", signs::heartbeat),
    ("Embers", signs::embers),
    ("Pounce", signs::pounce),
    ("Grasp", signs::grasp),
    ("Drain", signs::drain),
    ("Bile", signs::bile),
    ("Rupture", signs::rupture),
    ("MirrorCut", mirror_cut),
    ("MirrorStep", mirror_step),
    ("VainCurse", vain_curse),
    ("Swoop", lighthouse::swoop),
    ("WingDust", lighthouse::wing_dust),
    ("Gale", lighthouse::gale),
    ("SnuffingWings", lighthouse::snuffing_wings),
    ("DustPuff", lighthouse::dust_puff),
];

/// The field stays clear along the rim, like in the stamped icons.
pub fn draw(c: &mut Canvas, index: usize) {
    match index.checked_sub(DRAWN.len()) {
        Some(other) => arsenal::spells().nth(other).expect("one for each name").1(c),
        None => DRAWN[index].1(c),
    }
    for i in 0..18 {
        for p in [(i, 0), (i, 17), (0, i), (17, i)] {
            c.dot(p, INK);
        }
    }
}

pub(crate) fn arc(c: &mut Canvas, (x, y): Point, r: f32, from: f32, to: f32, color: Color) {
    for i in 0..=48 {
        let (sin, cos) = ((from + (to - from) * i as f32 / 48.0) * TAU).sin_cos();
        let at = (
            (x as f32 + cos * r).round() as i32,
            (y as f32 + sin * r).round() as i32,
        );
        c.dot(at, color);
    }
}

/// Four long points and a bright heart.
pub(crate) fn star(c: &mut Canvas, (x, y): Point, r: i32, ramp: Ramp) {
    for (dx, dy) in [(1, 0), (0, 1)] {
        c.line((x - dx * r, y - dy * r), (x + dx * r, y + dy * r), ramp[1]);
    }
    if r > 2 {
        c.rect((x - 1, y - 1), 3, 3, ramp[1]);
        let s = r - 2;
        c.line((x - s, y), (x + s, y), ramp[2]);
        c.line((x, y - s), (x, y + s), ramp[2]);
    }
    c.dot((x, y), ramp[2]);
}

/// Tongue of fire on its base, leaning at the tip.
fn flame(c: &mut Canvas, x: i32, base: i32, w: i32, h: i32, lean: i32, ramp: Ramp) {
    for (step, color) in ramp.into_iter().enumerate() {
        let step = step as i32;
        let (w, h) = (w - step, h - step * h / 4);
        if w < 0 {
            break;
        }
        c.poly(
            &[
                (x - w / 2, base),
                (x - w, base - h / 4),
                (x - w * 2 / 3, base - h / 2),
                (x + lean * h / 10, base - h),
                (x + w * 2 / 3, base - h / 2),
                (x + w, base - h / 4),
                (x + w / 2, base),
            ],
            color,
        );
    }
}

/// Diagonal sword from the lower left to the upper right.
fn sword(c: &mut Canvas) {
    c.line((5, 11), (13, 3), STEEL[2]);
    c.line((5, 12), (14, 3), STEEL[1]);
    c.line((6, 11), (14, 3), STEEL[1]);
    c.line((6, 12), (14, 4), STEEL[0]);
    c.line((13, 3), (15, 2), STEEL[2]);
    c.line((2, 15), (5, 12), LEATHER[1]);
    c.line((3, 15), (5, 13), LEATHER[0]);
    c.line((3, 9), (8, 14), GOLD[1]);
    c.line((3, 10), (7, 14), GOLD[0]);
    c.dot((3, 9), GOLD[2]);
    c.dot((5, 11), GOLD[2]);
    c.rect((1, 15), 2, 2, GOLD[1]);
}

/// Upright sword. `way` is -1 with the tip up, 1 with the tip down.
pub(crate) fn upright(c: &mut Canvas, x: i32, hilt: i32, way: i32) {
    let y = |along: i32| hilt + way * along;
    c.line((x - 1, y(1)), (x - 1, y(9)), STEEL[2]);
    c.line((x, y(1)), (x, y(11)), STEEL[1]);
    c.line((x + 1, y(1)), (x + 1, y(9)), STEEL[0]);
    c.line((x, y(9)), (x, y(11)), STEEL[2]);
    c.line((x - 3, y(0)), (x + 3, y(0)), GOLD[1]);
    c.line((x - 3, y(1)), (x - 3, y(1)), GOLD[2]);
    c.dot((x + 3, y(1)), GOLD[0]);
    c.line((x, y(-1)), (x, y(-3)), LEATHER[2]);
    c.dot((x, y(-4)), GOLD[2]);
}

/// Arrow with a wide head, feathers and a dark side.
pub(crate) fn arrow(c: &mut Canvas, tail: Point, tip: Point, head: Ramp, feathers: Ramp) {
    let (dx, dy) = ((tip.0 - tail.0) as f32, (tip.1 - tail.1) as f32);
    let length = dx.hypot(dy);
    let (dx, dy) = (dx / length, dy / length);
    let at = |from: Point, along: f32, side: f32| {
        (
            (from.0 as f32 + dx * along - dy * side).round() as i32,
            (from.1 as f32 + dy * along + dx * side).round() as i32,
        )
    };
    c.line(tail, tip, BARK[2]);
    for step in [0.0, 1.5] {
        let root = at(tail, step + 1.5, 0.0);
        c.line(root, at(tail, step - 0.5, 1.8), feathers[1]);
        c.line(root, at(tail, step - 0.5, -1.8), feathers[2]);
    }
    c.poly(&[tip, at(tip, -4.0, 2.3), at(tip, -3.0, 0.0)], head[1]);
    c.poly(&[tip, at(tip, -4.0, -2.3), at(tip, -3.0, 0.0)], head[2]);
    c.dot(at(tip, -4.0, 2.3), head[0]);
}

fn shield(c: &mut Canvas, (x, y): Point, r: i32, face: Ramp, rim: Ramp) {
    for (r, light, dark) in [(r, rim[2], rim[0]), (r - 1, face[1], face[0])] {
        let half = |side: i32| {
            [
                (x, y - r),
                (x + side * r, y - r + 1),
                (x + side * r, y + r / 3),
                (x + side * r / 2, y + r - 1),
                (x, y + r + 1),
            ]
        };
        c.poly(&half(1), dark);
        c.poly(&half(-1), light);
    }
}

/// Boot that looks right; `y` is where the sole stands.
pub(crate) fn boot(c: &mut Canvas, (x, y): Point, body: Ramp, trim: Ramp) {
    c.poly(
        &[(x, y - 10), (x + 4, y - 10), (x + 4, y - 4), (x, y - 1)],
        body[1],
    );
    c.poly(
        &[
            (x, y - 4),
            (x + 5, y - 4),
            (x + 9, y - 2),
            (x + 9, y - 1),
            (x, y - 1),
        ],
        body[1],
    );
    c.line((x, y - 8), (x, y - 1), body[0]);
    c.line((x + 1, y - 1), (x + 9, y - 1), body[0]);
    c.line((x + 3, y - 8), (x + 3, y - 5), body[2]);
    c.line((x + 5, y - 4), (x + 8, y - 3), body[2]);
    c.rect((x - 1, y - 11), 7, 2, trim[1]);
    c.line((x, y - 11), (x + 5, y - 11), trim[2]);
    c.line((x - 1, y), (x + 9, y), trim[0]);
    c.line((x + 1, y - 5), (x + 4, y - 5), trim[1]);
}

/// Round head with a light from the upper left.
pub(crate) fn ball(c: &mut Canvas, (x, y): Point, r: i32, ramp: Ramp) {
    c.oval((x, y), r, r, ramp[0]);
    c.oval((x - 1, y - 1), r - 1, r - 1, ramp[1]);
    c.oval((x - r / 2, y - r / 2), r / 3, r / 3, ramp[2]);
}

fn thrust(c: &mut Canvas) {
    c.line((2, 8), (7, 3), RED[1]);
    c.line((5, 3), (8, 1), RED[0]);
    c.line((10, 15), (15, 10), RED[1]);
    c.line((13, 14), (16, 12), RED[0]);
    sword(c);
    star(c, (14, 3), 2, FIRE);
}

fn cleave(c: &mut Canvas) {
    for (r, color) in [(8.0, FROST[0]), (7.0, FROST[1]), (6.3, FROST[1])] {
        arc(c, (7, 9), r, -0.2, 0.15, color);
    }
    arc(c, (7, 9), 8.0, -0.12, 0.05, FROST[2]);
    upright(c, 7, 4, 1);
    c.line((3, 15), (6, 15), GOLD[1]);
    c.line((8, 15), (12, 15), GOLD[1]);
    c.line((2, 12), (5, 14), GOLD[2]);
    c.line((12, 13), (10, 14), GOLD[2]);
    c.line((5, 16), (10, 16), GOLD[0]);
}

fn furious_blade(c: &mut Canvas) {
    flame(c, 4, 15, 3, 11, -1, FIRE);
    flame(c, 13, 15, 3, 11, 1, FIRE);
    flame(c, 8, 13, 4, 12, 0, [RED[0], RED[1], RED[1]]);
    c.rect((6, 3), 5, 10, INK);
    upright(c, 8, 12, -1);
}

fn triple_arrow(c: &mut Canvas) {
    for side in [-1, 1] {
        let at = |x: i32, y: i32| (8 + side * x, y);
        c.line(at(0, 14), at(5, 7), BARK[2]);
        c.poly(&[at(7, 4), at(7, 9), at(5, 7)], STEEL[1]);
        c.poly(&[at(7, 4), at(3, 7), at(5, 7)], STEEL[2]);
        c.line(at(3, 15), at(1, 13), TEAL[1]);
        c.line(at(4, 13), at(2, 11), TEAL[2]);
        c.line(at(4, 14), at(1, 12), TEAL[1]);
    }
    c.line((8, 5), (8, 16), BARK[2]);
    c.poly(&[(8, 1), (6, 6), (8, 5)], STEEL[2]);
    c.poly(&[(8, 1), (10, 6), (8, 5)], STEEL[1]);
}

fn sky_arrow(c: &mut Canvas) {
    c.poly(&[(5, 4), (11, 4), (13, 14), (3, 14)], BLUE[1]);
    c.poly(&[(6, 4), (10, 4), (11, 14), (5, 14)], BLUE[2]);
    c.oval((8, 14), 7, 2, FROST[0]);
    c.oval((8, 14), 5, 1, FROST[1]);
    c.rect((7, 5), 3, 5, GOLD[0]);
    c.line((8, 5), (8, 10), HOLY[2]);
    c.poly(&[(4, 9), (12, 9), (8, 15)], GOLD[0]);
    c.poly(&[(4, 9), (8, 9), (8, 15)], GOLD[2]);
    c.poly(&[(9, 9), (11, 9), (9, 12)], GOLD[1]);
    for (x, r) in [(4, 2), (13, 2), (8, 3)] {
        c.oval((x, 4), r + 1, 2, CLOUD[0]);
        c.oval((x, 3), r, 2, CLOUD[2]);
    }
}

fn explosive_arrows(c: &mut Canvas) {
    let points = [
        (10, 1),
        (11, 3),
        (15, 1),
        (14, 5),
        (16, 7),
        (14, 8),
        (15, 12),
        (11, 10),
        (9, 12),
        (8, 9),
        (5, 8),
        (8, 6),
        (6, 3),
        (9, 4),
    ];
    c.poly(&points, FIRE[0]);
    c.oval((11, 6), 3, 3, FIRE[1]);
    c.oval((11, 6), 2, 2, FIRE[2]);
    arrow(c, (2, 15), (12, 5), STEEL, RED);
    c.dot((4, 4), FIRE[1]);
    c.dot((13, 14), FIRE[1]);
}

fn quick_hand(c: &mut Canvas) {
    for (x, y, end) in [(1, 5, 5), (2, 8, 5), (1, 11, 4), (3, 14, 6)] {
        c.line((x, y), (end, y), TEAL[2]);
        c.line((x + 1, y + 1), (end, y + 1), TEAL[1]);
    }
    hand(c, 7);
}

/// Open palm with four fingers from `x`, and the thumb before it.
fn hand(c: &mut Canvas, x: i32) {
    for (finger, top) in [(0, 3), (2, 1), (4, 2), (6, 4)] {
        c.line((x + finger, top), (x + finger, 9), SKIN[2]);
        c.line((x + finger + 1, top), (x + finger + 1, 9), SKIN[0]);
    }
    c.poly(
        &[(x, 8), (x + 7, 8), (x + 7, 11), (x + 5, 13), (x + 1, 13)],
        SKIN[1],
    );
    c.line((x, 11), (x - 2, 8), SKIN[2]);
    c.line((x, 12), (x - 2, 9), SKIN[1]);
    c.line((x + 6, 9), (x + 6, 11), SKIN[0]);
    c.rect((x + 1, 13), 5, 3, LEATHER[1]);
    c.line((x + 1, 13), (x + 5, 13), GOLD[1]);
    c.line((x + 5, 14), (x + 5, 15), LEATHER[0]);
}

fn fireball(c: &mut Canvas) {
    c.poly(&[(1, 1), (7, 6), (13, 7), (7, 14), (6, 8)], FIRE[0]);
    c.poly(&[(6, 1), (10, 5), (14, 8), (9, 9)], FIRE[0]);
    c.poly(&[(1, 7), (5, 9), (9, 9), (9, 13)], FIRE[0]);
    c.poly(&[(3, 3), (8, 7), (12, 9), (8, 11)], FIRE[1]);
    c.oval((11, 11), 5, 5, FIRE[0]);
    c.oval((11, 11), 4, 4, FIRE[1]);
    c.oval((11, 11), 3, 3, FIRE[2]);
    c.oval((11, 11), 1, 1, HOLY[2]);
}

fn fire_pool(c: &mut Canvas) {
    c.oval((8, 13), 7, 3, FIRE[0]);
    c.oval((8, 13), 6, 2, FIRE[1]);
    c.oval((8, 13), 3, 1, FIRE[2]);
    flame(c, 4, 12, 2, 7, -1, FIRE);
    flame(c, 13, 12, 2, 7, 1, FIRE);
    flame(c, 8, 13, 3, 12, 0, FIRE);
}

fn fire_wall(c: &mut Canvas) {
    flame(c, 6, 13, 3, 10, 0, [FIRE[0]; 3]);
    flame(c, 11, 13, 3, 10, 0, [FIRE[0]; 3]);
    flame(c, 3, 14, 2, 12, 0, FIRE);
    flame(c, 14, 14, 2, 12, 0, FIRE);
    flame(c, 8, 14, 3, 13, 0, FIRE);
    c.rect((1, 14), 16, 2, CINDER[1]);
    c.line((1, 14), (16, 14), CINDER[2]);
    for x in [3, 7, 11, 15] {
        c.dot((x, 15), FIRE[1]);
    }
}

fn fire_tongue(c: &mut Canvas) {
    c.poly(
        &[
            (3, 8),
            (9, 4),
            (12, 1),
            (13, 4),
            (16, 5),
            (15, 9),
            (16, 13),
            (13, 13),
            (12, 16),
            (9, 13),
            (3, 10),
        ],
        FIRE[0],
    );
    c.poly(
        &[(4, 9), (10, 5), (14, 7), (13, 9), (14, 12), (10, 12)],
        FIRE[1],
    );
    c.poly(&[(4, 9), (9, 7), (12, 9), (9, 11)], FIRE[2]);
    c.line((5, 9), (8, 9), HOLY[2]);
    c.line((1, 15), (3, 11), BARK[2]);
    c.line((2, 15), (4, 11), BARK[1]);
    ball(c, (3, 9), 2, RED);
}

fn meteor(c: &mut Canvas) {
    c.poly(&[(16, 1), (12, 13), (3, 7)], FIRE[0]);
    c.poly(&[(10, 1), (9, 6), (4, 8)], FIRE[0]);
    c.poly(&[(16, 7), (12, 9), (11, 13)], FIRE[0]);
    c.poly(&[(14, 3), (11, 11), (5, 7)], FIRE[1]);
    c.poly(&[(12, 5), (10, 10), (7, 7)], FIRE[2]);
    c.oval((6, 11), 5, 5, FIRE[1]);
    ball(c, (6, 11), 4, ROCK);
    c.oval((7, 12), 1, 1, CINDER[0]);
    c.dot((4, 13), CINDER[0]);
    c.dot((8, 9), CINDER[0]);
    c.line((3, 14), (6, 15), FIRE[2]);
}

fn cross(c: &mut Canvas, (x, y): Point, r: i32, ramp: Ramp) {
    c.rect((x - 1, y - r), 3, 2 * r + 1, ramp[1]);
    c.rect((x - r, y - 1), 2 * r + 1, 3, ramp[1]);
    c.line((x, y - r), (x, y + r), ramp[2]);
    c.line((x - r, y), (x + r, y), ramp[2]);
}

fn holy_touch(c: &mut Canvas) {
    c.oval((8, 8), 7, 7, HOLY[0]);
    c.oval((8, 8), 6, 6, HOLY[1]);
    arc(c, (8, 8), 7.0, 0.5, 0.8, HOLY[2]);
    hand(c, 5);
    c.oval((8, 9), 2, 2, HOLY[0]);
    cross(c, (8, 9), 2, [HOLY[1], HOLY[2], CLOUD[2]]);
}

fn holy_shield(c: &mut Canvas) {
    shield(
        c,
        (8, 8),
        7,
        [HOLY[0], GOLD[1], GOLD[2]],
        [GOLD[0], GOLD[1], HOLY[2]],
    );
    cross(c, (8, 7), 4, [HOLY[1], HOLY[2], CLOUD[2]]);
    c.dot((4, 3), CLOUD[2]);
}

fn miracle(c: &mut Canvas) {
    for side in [-1, 1] {
        let at = |x: i32, y: i32| (8 + side * x, y);
        c.poly(
            &[at(2, 9), at(4, 5), at(8, 2), at(8, 8), at(5, 12)],
            CLOUD[1],
        );
        c.line(at(4, 5), at(8, 2), CLOUD[2]);
        c.line(at(3, 8), at(8, 5), CLOUD[0]);
        c.line(at(3, 10), at(7, 8), CLOUD[0]);
        c.line(at(2, 15), at(1, 12), HOLY[0]);
        c.line(at(5, 14), at(4, 13), HOLY[0]);
    }
    c.line((8, 14), (8, 16), HOLY[1]);
    c.oval((8, 9), 4, 4, HOLY[0]);
    c.oval((8, 9), 3, 3, HOLY[1]);
    c.oval((8, 9), 1, 1, HOLY[2]);
    c.line((6, 2), (10, 2), HOLY[2]);
    c.line((5, 3), (11, 3), HOLY[1]);
    c.rect((7, 3), 3, 1, INK);
    c.line((6, 4), (10, 4), HOLY[0]);
}

fn mace(c: &mut Canvas) {
    c.line((2, 15), (9, 8), BARK[2]);
    c.line((3, 15), (9, 9), BARK[1]);
    c.dot((1, 16), GOLD[1]);
    c.line((3, 12), (5, 14), GOLD[1]);
    for (from, to) in [
        ((11, 6), (6, 5)),
        ((11, 6), (12, 1)),
        ((11, 6), (16, 5)),
        ((11, 6), (12, 11)),
        ((11, 6), (15, 2)),
        ((11, 6), (15, 10)),
    ] {
        c.line(from, to, STEEL[2]);
    }
    ball(c, (11, 6), 3, STEEL);
}

fn heavy_blow(c: &mut Canvas) {
    c.poly(
        &[
            (1, 1),
            (5, 3),
            (8, 1),
            (8, 5),
            (10, 8),
            (6, 7),
            (2, 10),
            (4, 6),
        ],
        RED[1],
    );
    c.poly(&[(3, 3), (7, 4), (6, 6), (4, 7)], RED[2]);
    mace(c);
    c.line((13, 14), (15, 16), RED[2]);
    c.line((10, 14), (10, 16), RED[1]);
}

fn shockwave(c: &mut Canvas) {
    for (r, ramp) in [(13.0, GOLD), (9.0, GOLD), (5.0, GOLD)] {
        arc(c, (2, 15), r, 0.73, 1.02, ramp[1]);
        arc(c, (2, 15), r + 0.8, 0.73, 1.02, ramp[2]);
        arc(c, (2, 15), r - 0.9, 0.75, 1.0, ramp[0]);
    }
    star(c, (3, 14), 3, HOLY);
}

/// Long ring that rises to the right.
fn link(c: &mut Canvas, (x, y): Point) {
    for (shift, color) in [(1, STEEL[0]), (0, STEEL[1])] {
        for along in -1..=2 {
            c.oval((x + along + shift, y - along + shift), 2, 2, color);
        }
    }
    c.line((x - 3, y), (x, y - 3), STEEL[2]);
    c.line((x - 1, y + 1), (x + 2, y - 2), INK);
    c.line((x - 1, y), (x + 1, y - 2), INK);
}

fn chain(c: &mut Canvas) {
    link(c, (3, 13));
    link(c, (10, 6));
    // Seen from the side, it holds the other two.
    c.line((4, 11), (8, 7), INK);
    c.line((6, 13), (10, 9), INK);
    c.line((4, 12), (8, 8), GOLD[2]);
    c.line((5, 12), (9, 8), GOLD[1]);
    c.line((5, 13), (9, 9), GOLD[0]);
    // The barbed point that drags the target.
    c.poly(&[(16, 1), (10, 2), (12, 5)], GOLD[2]);
    c.poly(&[(16, 1), (15, 7), (12, 5)], GOLD[1]);
    c.line((15, 7), (13, 5), GOLD[0]);
}

fn stomp(c: &mut Canvas) {
    boot(c, (4, 12), STEEL, GOLD);
    c.line((1, 14), (16, 14), ROCK[2]);
    c.line((1, 15), (16, 15), ROCK[1]);
    c.line((1, 16), (16, 16), ROCK[0]);
    for points in [[(8, 14), (6, 15), (5, 16)], [(9, 14), (11, 15), (12, 16)]] {
        c.line(points[0], points[1], INK);
        c.line(points[1], points[2], INK);
    }
    for (from, to) in [
        ((2, 12), (1, 10)),
        ((15, 12), (16, 9)),
        ((2, 8), (1, 6)),
        ((15, 6), (16, 4)),
    ] {
        c.line(from, to, GOLD[2]);
    }
}

fn earthquake(c: &mut Canvas) {
    c.oval((8, 11), 7, 5, ROCK[0]);
    c.oval((8, 10), 7, 5, ROCK[1]);
    arc(c, (8, 10), 6.0, 0.55, 0.8, ROCK[2]);
    let cracks: [&[Point]; 4] = [
        &[(8, 9), (6, 7), (7, 5)],
        &[(8, 9), (12, 8), (14, 10)],
        &[(8, 9), (9, 12), (7, 15)],
        &[(8, 9), (4, 11), (2, 10)],
    ];
    for crack in cracks {
        for pair in crack.windows(2) {
            c.line(
                (pair[0].0, pair[0].1 + 1),
                (pair[1].0, pair[1].1 + 1),
                FIRE[0],
            );
            c.line(pair[0], pair[1], FIRE[2]);
        }
    }
    c.rect((7, 9), 3, 2, FIRE[2]);
    for (x, y) in [(3, 3), (12, 2), (8, 1)] {
        c.rect((x, y), 3, 2, ROCK[1]);
        c.line((x, y), (x + 1, y), ROCK[2]);
        c.dot((x + 2, y + 1), ROCK[0]);
    }
}

fn arcane_shield(c: &mut Canvas) {
    c.oval((8, 8), 7, 7, CRYSTAL[1]);
    c.oval((8, 8), 6, 6, BLUE[1]);
    c.oval((9, 9), 5, 5, BLUE[0]);
    arc(c, (8, 8), 7.0, 0.5, 0.8, CRYSTAL[2]);
    arc(c, (8, 8), 5.0, 0.55, 0.7, BLUE[2]);
    star(c, (8, 9), 4, VIOLET);
    star(c, (8, 9), 2, FROST);
    c.dot((4, 14), CRYSTAL[2]);
}

fn purity(c: &mut Canvas) {
    c.poly(
        &[
            (7, 1),
            (11, 7),
            (12, 10),
            (10, 14),
            (7, 15),
            (4, 14),
            (2, 10),
            (3, 7),
        ],
        FROST[0],
    );
    c.poly(
        &[(7, 3), (10, 8), (10, 11), (7, 13), (4, 12), (3, 10), (4, 7)],
        FROST[1],
    );
    c.line((5, 7), (4, 10), FROST[2]);
    c.line((5, 8), (5, 11), FROST[2]);
    star(c, (13, 4), 3, HOLY);
    star(c, (13, 13), 2, HOLY);
}

fn inspiration(c: &mut Canvas) {
    for (from, to) in [
        ((3, 3), (5, 4)),
        ((13, 3), (11, 4)),
        ((2, 7), (4, 7)),
        ((14, 7), (12, 7)),
    ] {
        c.line(from, to, BLUE[2]);
    }
    star(c, (8, 5), 4, CRYSTAL);
    c.poly(
        &[(1, 10), (8, 12), (15, 10), (15, 15), (8, 16), (1, 15)],
        BLUE[1],
    );
    c.poly(&[(2, 9), (7, 11), (7, 14), (2, 13)], BONE[2]);
    c.poly(&[(9, 11), (14, 9), (14, 13), (9, 14)], BONE[1]);
    c.line((8, 11), (8, 16), BLUE[0]);
    for y in [11, 12] {
        c.line((3, y - 1), (6, y + 1), BONE[0]);
        c.line((10, y + 1), (13, y - 1), BONE[0]);
    }
}

fn battle_roar(c: &mut Canvas) {
    for side in [-1, 1] {
        arc(
            c,
            (8, 8),
            7.5,
            0.25 - 0.14 * side as f32 - 0.18,
            0.25 - 0.14 * side as f32 + 0.18,
            INK,
        );
    }
    c.oval((8, 8), 7, 7, RED[0]);
    c.oval((8, 7), 6, 6, RED[1]);
    arc(c, (8, 7), 6.0, 0.55, 0.9, RED[2]);
    c.oval((8, 9), 5, 5, MEMBRANE[0]);
    c.oval((8, 13), 3, 2, PETAL[1]);
    c.line((7, 12), (9, 12), PETAL[2]);
    for (x, h) in [(4, 4), (12, 4), (7, 2), (10, 2)] {
        c.poly(&[(x - 1, 4), (x + 1, 4), (x, 4 + h)], BONE[2]);
        c.line((x + 1, 4), (x, 4 + h), BONE[1]);
    }
    for (x, h) in [(5, 3), (11, 3)] {
        c.poly(&[(x - 1, 14), (x + 1, 14), (x, 14 - h)], BONE[2]);
    }
}

fn taunt(c: &mut Canvas) {
    let points: Vec<_> = (0..20)
        .map(|i| {
            let r = if i % 2 == 0 { 7.8 } else { 5.2 };
            let (sin, cos) = (i as f32 / 20.0 * TAU).sin_cos();
            ((8.5 + cos * r) as i32, (8.5 + sin * r) as i32)
        })
        .collect();
    c.poly(&points, RED[1]);
    c.oval((8, 8), 5, 5, RED[0]);
    arc(c, (8, 8), 5.0, 0.55, 0.9, RED[2]);
    c.poly(&[(7, 3), (10, 3), (9, 9), (8, 9)], GOLD[2]);
    c.line((10, 3), (9, 9), GOLD[1]);
    c.rect((7, 11), 3, 3, GOLD[2]);
    c.line((9, 11), (9, 13), GOLD[1]);
}

fn protection_circle(c: &mut Canvas) {
    c.oval((8, 12), 7, 4, TEAL[1]);
    c.oval((8, 12), 6, 3, TEAL[0]);
    arc(c, (8, 12), 0.0, 0.0, 1.0, TEAL[2]);
    for (x, y) in [(1, 12), (4, 15), (12, 15), (15, 12)] {
        c.dot((x, y), TEAL[2]);
    }
    for x in [2, 14] {
        c.line((x, 4), (x, 10), TEAL[1]);
        c.line((x, 6), (x, 8), TEAL[2]);
    }
    shield(c, (8, 7), 5, [TEAL[1], TEAL[2], TEAL[2]], STEEL);
}

fn spikes(c: &mut Canvas) {
    for (x, y) in [
        (0, -7),
        (5, -5),
        (7, 0),
        (5, 5),
        (0, 7),
        (-5, 5),
        (-7, 0),
        (-5, -5),
    ] {
        let (sx, sy) = (i32::signum(y), -i32::signum(x));
        let wide = if x == 0 || y == 0 { 2 } else { 1 };
        let at = |k: i32| (8 + sx * k + x.signum() * 2, 8 + sy * k + y.signum() * 2);
        c.poly(&[at(wide), at(-wide), (8 + x, 8 + y)], STEEL[1]);
        c.line(at(-wide), (8 + x, 8 + y), STEEL[2]);
        c.dot((8 + x, 8 + y), RED[1]);
    }
    ball(c, (8, 8), 3, RED);
}

fn bloodthirst(c: &mut Canvas) {
    c.poly(
        &[(1, 2), (5, 1), (8, 3), (12, 1), (16, 2), (14, 6), (3, 6)],
        RED[1],
    );
    c.line((2, 2), (5, 1), RED[2]);
    c.line((9, 2), (12, 1), RED[2]);
    c.line((3, 6), (14, 6), RED[0]);
    for x in [4, 11] {
        c.poly(&[(x - 1, 5), (x + 2, 5), (x + 1, 12)], BONE[2]);
        c.line((x + 2, 5), (x + 1, 12), BONE[1]);
        c.dot((x + 1, 12), RED[1]);
        c.dot((x + 1, 14), RED[1]);
    }
    c.rect((7, 5), 3, 2, BONE[1]);
    c.poly(&[(8, 8), (10, 13), (8, 15), (6, 13)], RED[1]);
    c.line((10, 13), (8, 15), RED[0]);
    c.line((7, 12), (7, 13), PETAL[2]);
}

fn adrenaline(c: &mut Canvas) {
    c.oval((5, 6), 4, 4, RED[1]);
    c.oval((11, 6), 4, 4, RED[1]);
    c.poly(&[(1, 7), (15, 7), (8, 15)], RED[1]);
    c.line((15, 7), (8, 15), RED[0]);
    c.line((14, 7), (8, 14), RED[0]);
    c.oval((4, 5), 1, 1, PETAL[2]);
    let bolt = [(10, 1), (5, 9), (8, 9), (6, 16), (13, 7), (9, 7), (12, 1)];
    for (dx, color) in [(-1, INK), (1, INK), (0, HOLY[1])] {
        c.poly(&bolt.map(|(x, y)| (x + dx, y)), color);
    }
    c.line((10, 2), (6, 8), HOLY[2]);
    c.line((8, 9), (7, 13), HOLY[2]);
}

fn barrier(c: &mut Canvas) {
    // A single cut crystal, with a light for each facet.
    let rim = [(8, 1), (15, 4), (15, 12), (8, 16), (1, 12), (1, 4)];
    let facets = [BLUE[2], BLUE[1], BLUE[0], BLUE[0], BLUE[1], CRYSTAL[1]];
    for (i, color) in facets.into_iter().enumerate() {
        c.poly(&[rim[i], rim[(i + 1) % 6], (8, 8)], color);
    }
    for (i, &from) in rim.iter().enumerate() {
        c.line(from, (8, 8), CRYSTAL[0]);
        let color = if matches!(i, 0 | 4 | 5) {
            CRYSTAL[2]
        } else {
            CRYSTAL[1]
        };
        c.line(from, rim[(i + 1) % 6], color);
    }
    c.poly(
        &[(8, 5), (11, 7), (11, 10), (8, 12), (5, 10), (5, 7)],
        CRYSTAL[1],
    );
    c.poly(&[(8, 5), (8, 8), (5, 10), (5, 7)], CRYSTAL[2]);
    c.line((11, 13), (13, 11), BLUE[2]);
}

fn charge(c: &mut Canvas) {
    for (y, from) in [(3, 3), (6, 1), (9, 2), (12, 1), (15, 4)] {
        c.line((from, y), (8, y), GOLD[1]);
        c.line((from + 3, y), (8, y), GOLD[2]);
    }
    c.poly(&[(7, 2), (12, 3), (16, 8), (12, 14), (7, 15)], STEEL[2]);
    c.poly(&[(8, 4), (11, 5), (14, 8), (11, 12), (8, 13)], BLUE[1]);
    c.poly(&[(8, 9), (14, 9), (11, 12), (8, 13)], BLUE[0]);
    c.line((7, 15), (12, 14), STEEL[0]);
    c.line((12, 14), (16, 8), STEEL[1]);
    c.line((8, 8), (15, 8), GOLD[2]);
    ball(c, (10, 8), 2, GOLD);
}

fn heavy_step(c: &mut Canvas) {
    boot(c, (4, 13), ROCK, STEEL);
    for y in [6, 9] {
        c.rect((5, y), 3, 1, GOLD[1]);
    }
    c.rect((10, 10), 2, 2, GOLD[1]);
    c.poly(
        &[(1, 15), (3, 14), (15, 14), (16, 15), (14, 16), (3, 16)],
        CINDER[2],
    );
    c.line((2, 16), (15, 16), CINDER[0]);
    // A weight that nothing moves.
    for x in [12, 14] {
        c.line((x, 2), (x, 5), GOLD[2]);
    }
    c.poly(&[(10, 5), (13, 8), (16, 5)], GOLD[1]);
}

fn light_step(c: &mut Canvas) {
    boot(c, (6, 14), [HOLY[0], HOLY[1], HOLY[2]], BONE);
    for (y, x) in [(4, 1), (6, 2), (8, 3)] {
        c.poly(&[(7, y + 2), (x, y - 1), (x + 1, y + 1)], CLOUD[1]);
        c.line((x, y - 1), (6, y + 1), CLOUD[2]);
    }
    star(c, (14, 5), 2, HOLY);
    c.dot((3, 13), HOLY[2]);
    c.dot((2, 15), HOLY[1]);
    c.line((4, 16), (13, 16), HOLY[0]);
}

fn dodge(c: &mut Canvas) {
    for (r, color) in [(6.0, TEAL[0]), (6.7, TEAL[1]), (7.4, TEAL[2])] {
        arc(c, (8, 9), r, 0.32, 1.02, color);
    }
    c.poly(&[(11, 8), (16, 8), (14, 13)], TEAL[2]);
    // Curled up inside the turn.
    let rows = [
        "..222...", ".25588..", ".5558881", ".5.98881", ".5998871", "..599771", "..22211.",
        "........",
    ];
    let colors = [
        INK, HAIR[0], HAIR[1], HAIR[2], SKIN[0], SKIN[1], SKIN[2], BLUE[1], BLUE[2], LEATHER[1],
    ];
    c.stamp((4, 6), &rows, &colors);
}

fn tailwind(c: &mut Canvas) {
    for (y, end, r, ramp) in [(6, 9, 2.0, FROST), (10, 12, 3.0, TEAL)] {
        for (dy, color) in [(0, ramp[2]), (1, ramp[1])] {
            c.line((1, y + dy), (end, y + dy), color);
        }
        let turn = (end, y - r as i32);
        arc(c, turn, r + 0.6, 0.6, 1.25, ramp[1]);
        arc(c, turn, r, 0.6, 1.25, ramp[2]);
    }
    c.line((3, 13), (9, 13), FROST[2]);
    c.line((4, 14), (9, 14), FROST[1]);
    arc(c, (9, 15), 1.5, 0.75, 1.3, FROST[1]);
    c.poly(&[(3, 3), (5, 1), (6, 3), (4, 4)], LEAF[2]);
    c.line((3, 4), (5, 2), LEAF[1]);
}

/// Two crossed cuts, the second longer, and what is left of a mirror.
fn mirror_cut(c: &mut Canvas) {
    c.rect((1, 1), 16, 16, BLUE[0]);
    for (from, to, wide) in [((2, 4), (13, 15), 1), ((15, 2), (2, 15), 2)] {
        c.poly(
            &[from, (to.0, to.1 - wide), to, (to.0 - wide, to.1)],
            CRYSTAL[1],
        );
        c.line(from, to, MARBLE[2]);
        c.line((from.0, from.1 + 1), (to.0, to.1 + 1), CRYSTAL[0]);
    }
    star(c, (8, 9), 3, [CRYSTAL[0], CRYSTAL[2], MARBLE[2]]);
    for [a, b, d] in [
        [(8, 1), (11, 3), (8, 4)],
        [(1, 8), (4, 9), (2, 11)],
        [(13, 7), (16, 9), (13, 11)],
        [(7, 14), (10, 14), (8, 16)],
    ] {
        c.poly(&[a, b, d], CRYSTAL[1]);
        c.line(a, b, CRYSTAL[2]);
    }
}

/// A gilded mirror and who runs out of it.
fn mirror_step(c: &mut Canvas) {
    c.oval((10, 8), 6, 7, GOLD[0]);
    c.oval((9, 7), 5, 6, GOLD[2]);
    c.oval((10, 8), 5, 6, GOLD[1]);
    c.oval((10, 8), 4, 6, BLUE[0]);
    c.oval((9, 7), 3, 4, BLUE[1]);
    c.line((11, 3), (13, 6), CRYSTAL[2]);
    // Its cloak is still in the glass, its face is already out.
    c.poly(
        &[(6, 8), (9, 8), (13, 14), (10, 16), (2, 16), (4, 12)],
        VELVET[0],
    );
    c.poly(&[(6, 8), (8, 8), (8, 16), (2, 16), (4, 12)], VELVET[1]);
    c.line((5, 11), (3, 16), VELVET[2]);
    c.oval((7, 6), 3, 4, INK);
    c.oval((7, 6), 2, 3, MARBLE[1]);
    c.oval((6, 6), 1, 3, MARBLE[2]);
    c.dot((6, 6), INK);
    c.dot((8, 6), INK);
    for (y, to) in [(4, 3), (7, 2), (10, 3)] {
        c.line((1, y), (to, y), CRYSTAL[1]);
        c.dot((to, y), CRYSTAL[2]);
    }
}

/// A white mask that cries over a ring of dark light.
fn vain_curse(c: &mut Canvas) {
    c.oval((8, 13), 7, 3, VIOLET[0]);
    arc(c, (8, 13), 0.0, 0.0, 1.0, VIOLET[1]);
    for (x, y) in [(1, 13), (4, 16), (12, 16), (15, 13)] {
        c.rect((x, y - 1), 1, 2, VIOLET[2]);
    }
    c.oval((8, 7), 6, 6, INK);
    c.oval((8, 7), 5, 6, MARBLE[1]);
    c.oval((7, 6), 4, 5, MARBLE[2]);
    c.rect((4, 6), 3, 2, INK);
    c.rect((9, 6), 3, 2, INK);
    c.rect((5, 8), 1, 4, VIOLET[1]);
    c.rect((10, 8), 1, 3, VIOLET[1]);
    c.rect((7, 11), 3, 1, VELVET[1]);
    c.rect((4, 1), 9, 1, GOLD[1]);
}
