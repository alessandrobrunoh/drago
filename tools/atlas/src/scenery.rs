//! Ground tiles, vegetation, rocks and the chest.

use std::f32::consts::TAU;

use image::{Rgba, RgbaImage};

use crate::{
    paint::{Canvas, Paint, Point, View, at, darken, flat, glowing, hash, rough},
    palette::{
        ARENA, BARK, BONE, CINDER, CLOUD, CRYSTAL, FIRE, GOLD, GOLD_LEAF, GRASS_FOREST,
        GRASS_MEADOW, GRASS_SKY, GROUND_ASH, GROUND_ROCKS, HOLY, LEAF, LEATHER, PETAL, PINE, RED,
        ROCK, Ramp, TRAIL_ASH, TRAIL_FOREST, TRAIL_MEADOW, TRAIL_ROCKS, VIOLET, WHITE_BARK,
    },
};

/// Same order as `Prop` in the game.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Prop {
    Oak,
    Birch,
    Pine,
    DeadTree,
    Boulder,
    Crystal,
    Pillar,
    Stump,
    Bush,
    Fern,
    Flowers,
    Grass,
    Mushrooms,
    Pebbles,
    Bones,
}

pub const PROPS: [Prop; 15] = [
    Prop::Oak,
    Prop::Birch,
    Prop::Pine,
    Prop::DeadTree,
    Prop::Boulder,
    Prop::Crystal,
    Prop::Pillar,
    Prop::Stump,
    Prop::Bush,
    Prop::Fern,
    Prop::Flowers,
    Prop::Grass,
    Prop::Mushrooms,
    Prop::Pebbles,
    Prop::Bones,
];

pub const VARIANTS: usize = 4;
pub const PROP_SIZE: (i32, i32) = (128, 144);
pub const PROP_FOOT: (f32, f32) = (64.0, 124.0);

struct Random {
    seed: i32,
    next: i32,
}

impl Random {
    fn new(prop: Prop, variant: usize) -> Self {
        Self {
            seed: prop as i32 * 97 + variant as i32 * 13 + 5,
            next: 0,
        }
    }

    fn between(&mut self, low: f32, high: f32) -> f32 {
        self.next += 1;
        low + hash(self.seed, self.next * 31) * (high - low)
    }
}

fn around(angle: f32, distance: f32, z: f32) -> Point {
    at(angle.cos() * distance, angle.sin() * distance, z)
}

pub fn prop(prop: Prop, variant: usize) -> RgbaImage {
    let mut canvas = Canvas::new(PROP_SIZE.0, PROP_SIZE.1, View::Front, PROP_FOOT);
    let c = &mut canvas;
    let mut random = Random::new(prop, variant);
    let r = &mut random;
    match prop {
        Prop::Oak => broadleaf(c, r, BARK, LEAF, 1.0),
        Prop::Birch => broadleaf(
            c,
            r,
            WHITE_BARK,
            if variant < 2 { GOLD_LEAF } else { LEAF },
            0.78,
        ),
        Prop::Pine => pine(c, r, variant),
        Prop::DeadTree => dead_tree(c, r),
        Prop::Boulder => boulder(c, r, if variant == 3 { CINDER } else { ROCK }),
        Prop::Crystal => crystal(c, r),
        Prop::Pillar => pillar(c, r, variant),
        Prop::Stump => stump(c, r),
        Prop::Bush => bush(c, r, variant),
        Prop::Fern => fern(c, r),
        Prop::Flowers => flowers(c, r, variant),
        Prop::Grass => grass(c, r),
        Prop::Mushrooms => mushrooms(c, r, variant),
        Prop::Pebbles => pebbles(c, r),
        Prop::Bones => bones(c, r, variant),
    }
    canvas.finish()
}

fn roots(c: &mut Canvas, r: &mut Random, bark: Paint, size: f32) {
    for root in 0..5 {
        let angle = root as f32 * TAU / 5.0 + r.between(-0.3, 0.3);
        c.limb(
            at(0.0, 0.0, 6.0 * size),
            around(angle, 9.0 * size, 0.5),
            3.6 * size,
            1.2,
            bark,
        );
    }
}

fn broadleaf(c: &mut Canvas, r: &mut Random, trunk: Ramp, leaves: Ramp, size: f32) {
    let bark = rough(trunk, 0.35, 2.0);
    let height = r.between(38.0, 46.0) * size;
    let top = at(r.between(-3.0, 3.0), r.between(-3.0, 3.0), height);
    roots(c, r, bark, size);
    c.limb(at(0.0, 0.0, 1.0), top, 5.6 * size, 3.6 * size, bark);
    let foliage = rough(leaves, 0.42, 2.0);
    let crown = top + at(0.0, 0.0, 14.0 * size);
    // Clumps on the surface of the crown: the gaps between them make the shape readable.
    for ring in 0..4 {
        let level = ring as f32 / 3.0;
        let count = [9, 9, 7, 3][ring];
        let width = [24.0, 27.0, 20.0, 8.0][ring] * size;
        for clump in 0..count {
            let angle = clump as f32 * TAU / count as f32 + r.between(-0.25, 0.25) + level;
            let spot = crown
                + around(
                    angle,
                    width + r.between(-3.0, 2.0),
                    (level * 40.0 - 14.0) * size,
                );
            c.limb(top, spot, 2.0 * size, 1.0, bark);
            c.ball(spot, r.between(9.5, 13.0) * size, foliage);
        }
    }
    c.ball(crown + at(0.0, 0.0, 6.0), 20.0 * size, foliage);
}

fn pine(c: &mut Canvas, r: &mut Random, variant: usize) {
    let size = [1.0, 0.86, 1.12, 0.72][variant];
    let bark = rough(BARK, 0.3, 2.0);
    let needles = rough(PINE, 0.34, 2.0);
    c.limb(
        at(0.0, 0.0, 0.0),
        at(0.0, 0.0, 28.0 * size),
        4.4 * size,
        3.0 * size,
        bark,
    );
    roots(c, r, bark, 0.7 * size);
    for tier in 0..6 {
        let t = tier as f32 / 5.0;
        let width = (25.0 - 20.0 * t) * size;
        let low = (17.0 + 15.0 * tier as f32) * size;
        let peak = at(0.0, 0.0, low + 23.0 * size);
        let count = 13 - tier * 2;
        for branch in 0..count {
            let angle =
                branch as f32 * TAU / count as f32 + tier as f32 * 0.7 + r.between(-0.1, 0.1);
            let tip = around(angle, width * r.between(0.9, 1.08), low);
            let next = around(angle + TAU / count as f32, width * 0.72, low + 4.0 * size);
            c.limb(peak, tip, 1.5, 3.2 * size, needles);
            c.triangle([peak, tip, next], needles);
        }
    }
}

fn dead_tree(c: &mut Canvas, r: &mut Random) {
    let bark = rough(CINDER, 0.3, 2.0);
    roots(c, r, bark, 0.9);
    let bend = at(r.between(-6.0, 6.0), r.between(-6.0, 6.0), 30.0);
    c.limb(at(0.0, 0.0, 0.0), bend, 5.4, 3.8, bark);
    for limb in 0..4 {
        let angle = limb as f32 * TAU / 4.0 + r.between(-0.5, 0.5);
        let start = bend.lerp(at(0.0, 0.0, 20.0), r.between(0.0, 0.5));
        let elbow = start + around(angle, r.between(10.0, 16.0), r.between(10.0, 18.0));
        c.limb(start, elbow, 3.2, 2.0, bark);
        for twig in [-0.7, 0.6] {
            let tip = elbow + around(angle + twig, r.between(7.0, 13.0), r.between(6.0, 18.0));
            c.limb(elbow, tip, 1.9, 0.6, bark);
        }
    }
}

/// A faceted stone: rings of irregular corners joined by flat faces.
fn boulder(c: &mut Canvas, r: &mut Random, stone: Ramp) {
    let sides = 7;
    let width = r.between(17.0, 22.0);
    let height = r.between(20.0, 34.0);
    let paint = rough(stone, 0.12, 3.0);
    let mut rings = Vec::new();
    for (level, spread) in [(0.0, 1.0), (0.45, 1.08), (0.85, 0.66)] {
        let ring: Vec<Point> = (0..sides)
            .map(|side| {
                let angle = side as f32 * TAU / sides as f32 + r.between(-0.2, 0.2) + level;
                let distance = width * spread * r.between(0.82, 1.1);
                around(angle, distance, height * level * r.between(0.9, 1.1))
            })
            .collect();
        rings.push(ring);
    }
    let peak = at(r.between(-4.0, 4.0), r.between(-4.0, 4.0), height);
    for side in 0..sides {
        let next = (side + 1) % sides;
        for pair in rings.windows(2) {
            c.triangle([pair[0][side], pair[0][next], pair[1][side]], paint);
            c.triangle([pair[0][next], pair[1][next], pair[1][side]], paint);
        }
        c.triangle([rings[2][side], rings[2][next], peak], paint);
    }
    for pebble in 0..3 {
        let angle = pebble as f32 * 2.0 + r.between(0.0, 1.0);
        c.ball(around(angle, width + 3.0, 1.0), r.between(2.5, 4.5), paint);
    }
}

fn crystal(c: &mut Canvas, r: &mut Random) {
    for shard in 0..7 {
        let angle = shard as f32 * TAU / 6.0 + r.between(-0.3, 0.3);
        let is_main = shard == 6;
        let lean = if is_main { 2.0 } else { r.between(8.0, 15.0) };
        let height = if is_main { 46.0 } else { r.between(16.0, 32.0) };
        let width = if is_main { 6.5 } else { r.between(3.0, 5.0) };
        let base = around(angle, if is_main { 0.0 } else { 6.0 }, 0.0);
        let shoulder = base + around(angle, lean * 0.7, height * 0.72);
        let tip = base + around(angle, lean, height);
        for side in 0..6 {
            let corner = |index: i32, center: Point, scale: f32| {
                center + around(index as f32 * TAU / 6.0, width * scale, 0.0)
            };
            let shine = glowing(CRYSTAL, if side % 2 == 0 { 0.3 } else { 0.08 });
            c.quad(
                [
                    corner(side, base, 0.8),
                    corner(side + 1, base, 0.8),
                    corner(side + 1, shoulder, 1.0),
                    corner(side, shoulder, 1.0),
                ],
                shine,
            );
            c.triangle(
                [
                    corner(side, shoulder, 1.0),
                    corner(side + 1, shoulder, 1.0),
                    tip,
                ],
                shine,
            );
        }
    }
    for pebble in 0..4 {
        c.ball(
            around(pebble as f32 * 1.7, 12.0, 1.0),
            r.between(2.0, 4.0),
            rough(ROCK, 0.1, 2.0),
        );
    }
}

fn pillar(c: &mut Canvas, r: &mut Random, variant: usize) {
    let stone = rough(ROCK, 0.18, 2.0);
    let side = 13.0;
    let slab = |c: &mut Canvas, half: f32, low: f32, high: f32| {
        let corner = |x: f32, y: f32, z: f32| at(x * half, y * half, z);
        c.quad(
            [
                corner(1.0, -1.0, low),
                corner(1.0, 1.0, low),
                corner(1.0, 1.0, high),
                corner(1.0, -1.0, high),
            ],
            stone,
        );
        c.quad(
            [
                corner(-1.0, 1.0, low),
                corner(1.0, 1.0, low),
                corner(1.0, 1.0, high),
                corner(-1.0, 1.0, high),
            ],
            stone,
        );
        c.quad(
            [
                corner(-1.0, -1.0, high),
                corner(1.0, -1.0, high),
                corner(1.0, 1.0, high),
                corner(-1.0, 1.0, high),
            ],
            stone,
        );
    };
    slab(c, side, 0.0, 6.0);
    slab(c, side - 3.0, 6.0, 10.0);
    let height = [62.0, 40.0, 74.0, 28.0][variant];
    let drums = (height / 10.0) as i32;
    for drum in 0..drums {
        let low = 10.0 + drum as f32 * 10.0;
        let shift = at(r.between(-0.8, 0.8), r.between(-0.8, 0.8), 0.0);
        c.limb(
            at(0.0, 0.0, low) + shift,
            at(0.0, 0.0, low + 8.6) + shift,
            8.6,
            8.2,
            stone,
        );
    }
    let top = 10.0 + drums as f32 * 10.0;
    if variant == 2 {
        slab(c, side - 2.0, top, top + 6.0);
    } else {
        c.limb(at(0.0, 0.0, top), at(4.0, -3.0, top + 5.0), 6.0, 2.5, stone);
    }
    // Ivy climbs on one side.
    for leaf in 0..18 {
        let z = r.between(2.0, height * 0.7);
        let angle = 1.2 + (z * 0.09).sin() * 0.6 + r.between(-0.2, 0.2);
        c.ball(
            around(angle, 9.4, z),
            r.between(1.6, 2.8),
            rough(LEAF, 0.3, 1.0),
        );
        if leaf % 6 == 0 {
            c.ball(around(angle, 11.0, z), 1.2, flat(PETAL));
        }
    }
}

fn stump(c: &mut Canvas, r: &mut Random) {
    let bark = rough(BARK, 0.35, 2.0);
    roots(c, r, bark, 1.2);
    let height = r.between(9.0, 13.0);
    c.limb(at(0.0, 0.0, 1.0), at(0.0, 0.0, height), 9.0, 8.0, bark);
    let sides = 12;
    let top = at(0.0, 0.0, height + 6.5);
    for ring in [8.0, 5.0, 2.0] {
        let paint = if ring == 5.0 {
            flat(LEATHER)
        } else {
            glowing(LEATHER, 0.2)
        };
        for side in 0..sides {
            let corner = |i: i32| top + around(i as f32 * TAU / sides as f32, ring, 8.0 - ring);
            c.triangle(
                [
                    top + at(0.0, 0.0, 8.0 - ring),
                    corner(side),
                    corner(side + 1),
                ],
                paint,
            );
        }
    }
    c.ball(around(1.0, 9.0, 4.0), 3.0, rough(LEAF, 0.3, 1.0));
    c.ball(around(1.5, 9.5, 2.0), 3.5, rough(LEAF, 0.3, 1.0));
}

fn bush(c: &mut Canvas, r: &mut Random, variant: usize) {
    let leaves = rough([LEAF, PINE, LEAF, GOLD_LEAF][variant], 0.42, 2.0);
    for clump in 0..9 {
        let angle = clump as f32 * TAU / 8.0;
        let distance = if clump == 8 {
            0.0
        } else {
            r.between(8.0, 12.0)
        };
        let height = if clump == 8 {
            11.0
        } else {
            r.between(4.0, 8.0)
        };
        c.ball(around(angle, distance, height), r.between(6.0, 8.5), leaves);
    }
    if variant == 0 || variant == 2 {
        let berry = flat(if variant == 0 { RED } else { PETAL });
        for _ in 0..9 {
            let angle = r.between(-0.8, 2.2);
            c.ball(around(angle, 15.0, r.between(5.0, 15.0)), 1.6, berry);
        }
    }
}

fn fern(c: &mut Canvas, r: &mut Random) {
    for frond in 0..9 {
        let angle = frond as f32 * TAU / 9.0 + r.between(-0.2, 0.2);
        let reach = r.between(12.0, 17.0);
        let paint = rough(if frond % 2 == 0 { LEAF } else { PINE }, 0.2, 2.0);
        let point = |t: f32| {
            around(
                angle,
                reach * t,
                14.0 * (t * 2.4).sin().max(0.0) * 0.9 + 1.0,
            )
        };
        for step in 0..7 {
            let (t, next) = (step as f32 / 7.0, (step + 1) as f32 / 7.0);
            let width = 3.6 * (1.0 - t) + 0.6;
            let side = around(angle + TAU / 4.0, width, 0.0);
            c.triangle([point(t) + side, point(t) - side, point(next)], paint);
        }
    }
}

fn flowers(c: &mut Canvas, r: &mut Random, variant: usize) {
    let petals = [PETAL, HOLY, VIOLET, RED][variant];
    for flower in 0..6 {
        let base = around(flower as f32 * 1.9, r.between(4.0, 15.0), 0.0);
        let head = base + at(r.between(-1.0, 1.0), 0.0, r.between(5.0, 9.0));
        c.limb(base, head, 0.7, 0.6, flat(LEAF));
        c.ball(base + at(1.0, 1.0, 1.0), 1.7, flat(LEAF));
        for petal in 0..4 {
            let spot = head + around(petal as f32 * TAU / 4.0, 1.7, 0.6);
            c.ball(spot, 1.4, glowing(petals, 0.2));
        }
        c.dot(head + at(0.0, 0.0, 1.4), (0, 0), GOLD[3]);
    }
}

fn grass(c: &mut Canvas, r: &mut Random) {
    for blade in 0..11 {
        let base = around(blade as f32 * 2.4, r.between(0.0, 9.0), 0.0);
        let tip = base
            + at(
                r.between(-4.0, 4.0),
                r.between(-4.0, 4.0),
                r.between(6.0, 12.0),
            );
        c.triangle(
            [base + at(1.0, -1.0, 0.0), base + at(-1.0, 1.0, 0.0), tip],
            glowing(LEAF, r.between(-0.1, 0.25)),
        );
    }
}

fn mushrooms(c: &mut Canvas, r: &mut Random, variant: usize) {
    let cap = [RED, GOLD, VIOLET, RED][variant];
    for index in 0..4 {
        let base = around(index as f32 * 1.8, r.between(2.0, 11.0), 0.0);
        let size = r.between(0.7, 1.3);
        let top = base + at(0.0, 0.0, 7.0 * size);
        c.limb(base, top, 1.8 * size, 1.4 * size, flat(BONE));
        c.limb(
            top,
            top + at(0.0, 0.0, 1.8 * size),
            4.4 * size,
            3.2 * size,
            flat(cap),
        );
        c.dot(top + at(3.0 * size, 0.0, 3.0 * size), (0, 0), BONE[4]);
        c.dot(top + at(0.0, 3.0 * size, 3.0 * size), (0, 0), BONE[4]);
    }
}

fn pebbles(c: &mut Canvas, r: &mut Random) {
    for index in 0..6 {
        let spot = around(index as f32 * 2.1, r.between(3.0, 15.0), 0.8);
        c.ball(spot, r.between(1.8, 4.2), rough(ROCK, 0.15, 2.0));
    }
}

fn bones(c: &mut Canvas, r: &mut Random, variant: usize) {
    let bone = rough(BONE, 0.12, 2.0);
    if variant.is_multiple_of(2) {
        // Half-buried ribs along a spine.
        c.limb(at(-14.0, 0.0, 1.0), at(12.0, 0.0, 2.0), 1.6, 1.6, bone);
        for rib in 0..4 {
            let x = -11.0 + rib as f32 * 6.0;
            for side in [1.0, -1.0] {
                let elbow = at(x + 1.0, 8.0 * side, 8.0);
                c.limb(at(x, 0.0, 2.0), elbow, 1.3, 1.2, bone);
                c.limb(elbow, at(x + 2.0, 5.0 * side, 13.0), 1.2, 0.5, bone);
            }
        }
    }
    let skull = at(r.between(6.0, 14.0), r.between(4.0, 8.0), 4.6);
    c.ball(skull, 4.8, bone);
    c.ball(skull + at(3.2, 0.0, -2.0), 3.0, bone);
    c.dot(skull + at(4.6, 1.8, 0.0), (0, 0), VIOLET[0]);
    c.dot(skull + at(4.6, -1.8, 0.0), (0, 0), VIOLET[0]);
    c.limb(at(-6.0, 9.0, 1.0), at(4.0, 13.0, 1.0), 1.2, 1.2, bone);
}

pub const CHEST_SIZE: (i32, i32) = (64, 64);
pub const CHEST_FOOT: (f32, f32) = (32.0, 46.0);

/// A closed or open chest, seen from the front.
pub fn chest(is_open: bool) -> RgbaImage {
    let mut c = Canvas::new(CHEST_SIZE.0, CHEST_SIZE.1, View::Front, CHEST_FOOT);
    let wood = rough(LEATHER, 0.2, 2.0);
    let (depth, width, height) = (9.0, 14.0, 13.0);
    let corner = |x: f32, y: f32, z: f32| at(x * depth, y * width, z);
    c.quad(
        [
            corner(1.0, -1.0, 0.0),
            corner(1.0, 1.0, 0.0),
            corner(1.0, 1.0, height),
            corner(1.0, -1.0, height),
        ],
        wood,
    );
    c.quad(
        [
            corner(-1.0, 1.0, 0.0),
            corner(1.0, 1.0, 0.0),
            corner(1.0, 1.0, height),
            corner(-1.0, 1.0, height),
        ],
        wood,
    );
    let metal = flat(GOLD);
    for y in [-1.0, 0.0, 1.0] {
        c.limb(corner(1.0, y, 0.0), corner(1.0, y, height), 1.4, 1.4, metal);
    }
    c.limb(
        corner(-1.0, 1.0, 0.0),
        corner(-1.0, 1.0, height),
        1.4,
        1.4,
        metal,
    );
    c.limb(
        corner(1.0, -1.0, height),
        corner(1.0, 1.0, height),
        1.4,
        1.4,
        metal,
    );
    c.limb(
        corner(-1.0, 1.0, height),
        corner(1.0, 1.0, height),
        1.4,
        1.4,
        metal,
    );
    if is_open {
        c.quad(
            [
                corner(-0.9, -0.9, height),
                corner(0.9, -0.9, height),
                corner(0.9, 0.9, height),
                corner(-0.9, 0.9, height),
            ],
            glowing(FIRE, 0.1),
        );
        for coin in 0..22 {
            let spot = corner(
                hash(coin, 3) * 1.6 - 0.8,
                hash(coin, 9) * 1.6 - 0.8,
                height + hash(coin, 5) * 4.0,
            );
            c.ball(spot, 1.8, glowing(GOLD, 0.2));
        }
        // The lid leans back.
        c.quad(
            [
                corner(-1.0, -1.0, height),
                corner(-1.0, 1.0, height),
                corner(-1.9, 1.0, height + 15.0),
                corner(-1.9, -1.0, height + 15.0),
            ],
            wood,
        );
        c.limb(
            corner(-1.9, -1.0, height + 15.0),
            corner(-1.9, 1.0, height + 15.0),
            1.6,
            1.6,
            metal,
        );
    } else {
        for slice in 0..=20 {
            let angle = slice as f32 / 20.0 * TAU / 2.0;
            let (x, z) = (angle.cos(), height + angle.sin() * 8.0);
            c.limb(
                corner(x * 0.95, -0.95, z),
                corner(x * 0.95, 0.95, z),
                1.3,
                1.3,
                wood,
            );
            for y in [-1.0, 0.0, 1.0] {
                c.ball(corner(x, y, z + 0.4), 1.9, metal);
            }
        }
        c.ball(corner(1.1, 0.0, height - 1.0), 2.8, glowing(GOLD, 0.15));
        c.dot(corner(1.35, 0.0, height - 1.0), (0, 0), LEATHER[0]);
    }
    c.finish()
}

pub const TOWER_SIZE: (i32, i32) = (160, 220);
pub const TOWER_FOOT: (f32, f32) = (80.0, 176.0);

/// A tower with a large crystal, of the color of its owner.
pub fn tower(light: Ramp) -> RgbaImage {
    let mut canvas = Canvas::new(TOWER_SIZE.0, TOWER_SIZE.1, View::Front, TOWER_FOOT);
    let c = &mut canvas;
    let stone = rough(ROCK, 0.16, 2.0);
    let shine = glowing(light, 0.12);
    // Steps, then a body that narrows towards the top.
    ring(c, stone, (38.0, 0.0), (38.0, 7.0));
    ring(c, stone, (32.0, 7.0), (31.0, 14.0));
    for (low, high) in [(14.0, 40.0), (43.0, 68.0), (71.0, 94.0)] {
        let width = |z: f32| 25.0 - z * 0.1;
        ring(c, stone, (width(low), low), (width(high), high));
        // A band of light between one floor and the next.
        ring(
            c,
            shine,
            (width(high) - 1.0, high),
            (width(high) - 1.0, high + 3.0),
        );
    }
    ring(c, stone, (17.0, 97.0), (24.0, 105.0));
    for tooth in 0..8 {
        let foot = around(tooth as f32 * TAU / 8.0, 21.0, 105.0);
        c.limb(foot, foot + at(0.0, 0.0, 6.0), 4.0, 3.0, stone);
    }
    // The crystal floats over the battlements.
    let (low, middle, high) = (at(0.0, 0.0, 112.0), 128.0, at(0.0, 0.0, 154.0));
    for side in 0..6 {
        let corner = |index: i32| around(index as f32 * TAU / 6.0, 11.0, middle);
        let shine = glowing(light, if side % 2 == 0 { 0.35 } else { 0.1 });
        c.triangle([corner(side), corner(side + 1), high], shine);
        c.triangle([corner(side), corner(side + 1), low], shine);
    }
    canvas.finish()
}

/// Side of a round wall between two radii and heights, closed above.
fn ring(c: &mut Canvas, paint: Paint, low: (f32, f32), high: (f32, f32)) {
    const SIDES: i32 = 14;
    let corner =
        |index: i32, (radius, z): (f32, f32)| around(index as f32 * TAU / SIDES as f32, radius, z);
    for side in 0..SIDES {
        c.quad(
            [
                corner(side, low),
                corner(side + 1, low),
                corner(side + 1, high),
                corner(side, high),
            ],
            paint,
        );
        c.triangle(
            [
                corner(side, high),
                corner(side + 1, high),
                at(0.0, 0.0, high.1),
            ],
            paint,
        );
    }
}

pub const FLAG_SIZE: (i32, i32) = (128, 160);
pub const FLAG_FOOT: (f32, f32) = (64.0, 140.0);

/// The flag of a team on its pole.
pub fn flag(cloth: Ramp) -> RgbaImage {
    let mut canvas = Canvas::new(FLAG_SIZE.0, FLAG_SIZE.1, View::Front, FLAG_FOOT);
    let c = &mut canvas;
    let stone = rough(ROCK, 0.16, 2.0);
    ring(c, stone, (15.0, 0.0), (14.0, 7.0));
    ring(c, stone, (10.0, 7.0), (9.0, 13.0));
    c.limb(
        at(0.0, 0.0, 12.0),
        at(0.0, 0.0, 122.0),
        2.4,
        1.8,
        flat(BARK),
    );
    c.ball(at(0.0, 0.0, 125.0), 4.4, glowing(GOLD, 0.15));
    // Waves grow away from the pole.
    let point = |step: i32, z: f32| {
        let part = step as f32 / 12.0;
        let wave = (part * TAU * 0.9).sin() * 6.0 * part;
        at(part * 26.0 + wave, -part * 42.0 + wave, z - part * 5.0)
    };
    for step in 0..12 {
        for (low, high, paint) in [
            // It is seen against the light, but its color matters.
            (84.0, 118.0, glowing(cloth, 0.38)),
            (80.0, 84.0, flat(GOLD)),
        ] {
            c.quad(
                [
                    point(step, low),
                    point(step + 1, low),
                    point(step + 1, high),
                    point(step, high),
                ],
                paint,
            );
        }
    }
    canvas.finish()
}

pub const CLIFF_HEIGHT: i32 = 56;

/// Rock that hangs under the edge of the island, aligned with the tile above
/// it. Sides: bottom left, bottom right.
pub fn cliff(side: usize, variant: usize) -> RgbaImage {
    let height = TILE.1 + CLIFF_HEIGHT;
    let mut image = RgbaImage::new(TILE.0 as u32, height as u32);
    let half = TILE.0 / 2;
    for step in 0..half {
        let (x, top) = if side == 0 {
            (step, half / 2 + step / 2)
        } else {
            (half + step, half - 1 - step / 2)
        };
        // Both ends are the same in every picture, so that they join.
        let part = step as f32 / (half - 1) as f32;
        let bump = (part * TAU / 2.0).sin();
        let tooth = hash(step / 5 + variant as i32 * 17, side as i32 + 60);
        let length = 24.0 + bump * (8.0 + 18.0 * tooth);
        for down in 0..length as i32 {
            let deep = down as f32 / length;
            let layer = hash(x / 5 + variant as i32 * 7, down / 4 + side as i32 * 31);
            let tone = match layer {
                l if l > 0.82 => 3,
                l if l < 0.25 => 1,
                _ => 2,
            };
            let mut color = if down < 3 { GRASS_SKY[1] } else { ROCK[tone] };
            // The right side is in the shade.
            let light = if side == 0 { 1.0 } else { 0.8 };
            color = darken(color, light * (1.0 - deep * 0.45));
            put(&mut image, x, top + down, color);
        }
    }
    image
}

pub const CLOUD_SIZE: (i32, i32) = (190, 90);

pub fn cloud(variant: usize) -> RgbaImage {
    let origin = (CLOUD_SIZE.0 as f32 / 2.0, 62.0);
    let mut c = Canvas::new(CLOUD_SIZE.0, CLOUD_SIZE.1, View::Front, origin);
    let seed = variant as i32 * 53 + 7;
    let puffs = 7 + variant as i32;
    for puff in 0..puffs {
        let part = puff as f32 / (puffs - 1) as f32 * 2.0 - 1.0;
        let along = part * 78.0;
        let size = (1.0 - part * part) * 16.0 + 9.0 + hash(seed, puff) * 7.0;
        // Along the screen, not along the ground.
        let spot = at(along * 0.7, -along * 0.7, hash(seed, puff + 40) * 8.0);
        c.ball(spot, size, glowing(CLOUD, 0.25));
    }
    c.finish_soft()
}

/// Ground materials: wild and trail for each zone, the arena, then the island
/// in the sky. A material spills over those that come before it.
pub const MATERIALS: [Material; 10] = [
    Material::Grass(GRASS_MEADOW),
    Material::Grass(GRASS_FOREST),
    Material::Stone(GROUND_ROCKS),
    Material::Stone(GROUND_ASH),
    Material::Dirt(TRAIL_MEADOW),
    Material::Dirt(TRAIL_FOREST),
    Material::Dirt(TRAIL_ROCKS),
    Material::Dirt(TRAIL_ASH),
    Material::Slabs(ARENA),
    Material::Grass(GRASS_SKY),
];

#[derive(Clone, Copy)]
pub enum Material {
    Grass(Ramp),
    Stone(Ramp),
    Dirt(Ramp),
    Slabs(Ramp),
}

pub const TILE: (i32, i32) = (64, 32);

/// Position inside the tile, `0..1` on both ground axes, or None outside it.
fn inside_tile(x: i32, y: i32) -> Option<(f32, f32)> {
    let half = if y < 16 { 2 * y + 1 } else { 2 * (31 - y) + 1 };
    if x < 32 - half || x >= 32 + half {
        return None;
    }
    let across = (x as f32 + 0.5 - 32.0) / 32.0;
    let down = (y as f32 + 0.5) / 16.0;
    let clamp = |value: f32| value.clamp(0.0, 1.0);
    Some((clamp((down + across) / 2.0), clamp((down - across) / 2.0)))
}

fn material_tone(material: Material, seed: i32, x: i32, y: i32) -> [u8; 3] {
    let fine = hash(x + seed * 131, y + seed * 57);
    let patch = hash(x / 3 + seed * 71, y / 2 + seed * 29);
    match material {
        Material::Grass(ramp) => {
            // Short vertical blades: light tip, dark base.
            let column = hash(x + seed * 17, (y + x % 3) / 4 + seed * 41);
            let tone = match column {
                c if c > 0.93 && (y + x % 3) % 4 == 0 => 4,
                c if c > 0.86 => 3,
                c if c < 0.09 => 1,
                _ if patch > 0.86 => 3,
                _ => 2,
            };
            ramp[tone]
        }
        Material::Stone(ramp) => {
            let tone = match patch {
                p if p > 0.92 => 4,
                p if p > 0.78 => 3,
                p if p < 0.12 => 1,
                _ if fine > 0.93 => 3,
                _ if fine < 0.05 => 0,
                _ => 2,
            };
            ramp[tone]
        }
        Material::Dirt(ramp) => {
            let streak = hash(x / 5 + seed * 19, y + seed * 23);
            let tone = match streak {
                s if s > 0.9 => 3,
                s if s < 0.1 => 1,
                _ if fine > 0.97 => 4,
                _ if fine < 0.03 => 0,
                _ => 2,
            };
            ramp[tone]
        }
        Material::Slabs(ramp) => {
            let tone = match patch {
                p if p > 0.9 => 3,
                p if p < 0.15 => 1,
                _ if fine > 0.95 => 4,
                _ => 2,
            };
            ramp[tone]
        }
    }
}

pub fn tile(material: Material, variant: usize) -> RgbaImage {
    let mut image = RgbaImage::new(TILE.0 as u32, TILE.1 as u32);
    for y in 0..TILE.1 {
        for x in 0..TILE.0 {
            let Some((u, v)) = inside_tile(x, y) else {
                continue;
            };
            let mut color = material_tone(material, variant as i32, x, y);
            if let Material::Slabs(ramp) = material {
                // Worn joints between the slabs, sometimes glowing underneath.
                let bend = (hash(variant as i32, 3) - 0.5) * 0.3;
                let near_joint = (u - 0.5 - bend * (v - 0.5)).abs() < 0.018
                    && variant.is_multiple_of(2)
                    || (v - 0.5 + bend * (u - 0.5)).abs() < 0.018 && variant != 1;
                if near_joint {
                    color = if variant == 2 && hash(x / 4, y / 2) > 0.6 {
                        FIRE[1]
                    } else {
                        ramp[0]
                    };
                }
            }
            put(&mut image, x, y, color);
        }
    }
    image
}

/// Ragged border of a material that spills from one side of the next tile.
/// Sides: `u = 0`, `u = 1`, `v = 0`, `v = 1`.
pub fn edge(material: Material, side: usize) -> RgbaImage {
    let mut image = RgbaImage::new(TILE.0 as u32, TILE.1 as u32);
    let depth_at = |t: f32| {
        // The ends always match, so that borders join from tile to tile.
        let bump = (t * TAU / 2.0).sin();
        let ragged = hash((t * 14.0) as i32, side as i32 + 40);
        0.13 + bump * (0.06 + 0.12 * ragged)
    };
    for y in 0..TILE.1 {
        for x in 0..TILE.0 {
            let Some((u, v)) = inside_tile(x, y) else {
                continue;
            };
            let (inward, t) = match side {
                0 => (u, v),
                1 => (1.0 - u, v),
                2 => (v, u),
                _ => (1.0 - v, u),
            };
            let limit = depth_at(t);
            if inward < limit {
                let color = material_tone(material, side as i32 + 9, x, y);
                let is_rim = inward > limit - 0.045;
                put(
                    &mut image,
                    x,
                    y,
                    if is_rim { darken(color, 0.78) } else { color },
                );
            }
        }
    }
    image
}

fn put(image: &mut RgbaImage, x: i32, y: i32, [r, g, b]: [u8; 3]) {
    image.put_pixel(x as u32, y as u32, Rgba([r, g, b, 255]));
}
