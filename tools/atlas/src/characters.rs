//! Cut-out rig. The grip and blade use the same local coordinates as the hands.
use crate::{
    Point, arsenal,
    dungeons::{self, dead_dragon},
    paint::Canvas,
    palette::*,
};
use image::imageops;

mod townsfolk;

pub struct Pose {
    /// Direction, from the front to the back, and frame inside it.
    pub d: usize,
    pub f: usize,
    pub hip: Point,
    pub neck: Point,
    pub feet: [Point; 2],
    /// The one with the weapon, then the free one.
    pub hands: [Point; 2],
    pub wind: i32,
    pub hair: i32,
    pub blade: i32,
    pub behind: bool,
}

/// Frames of a character in each direction.
pub const VIEW: usize = 75;
/// The movements that everybody has. After them come those of the arsenal.
const SHARED: usize = 49;

pub(crate) fn add((x, y): Point, (u, v): Point) -> Point {
    (x + u, y + v)
}

impl Pose {
    pub(crate) fn new(index: usize) -> Self {
        let d = index / VIEW;
        let f = index % VIEW;
        let (sin, cos) = [(0, 10), (8, 6), (10, 0), (8, -6), (0, -10)][d];
        let project = |side: i32, forward: i32, height: i32| {
            (
                (cos * side + sin * forward) / 10,
                (cos * forward - sin * side) / 20 - height,
            )
        };
        let mut feet = [project(-4, -2, 1), project(4, 2, 1)];
        if d == 0 || d == 4 {
            feet = [(-4, -1), (4, -1)];
        }
        let rest = [-116, -127, -55, -64, -72][d];
        let aim = [90, 30, 0, -30, -90][d];
        let mut blade = rest;
        let mut wind = [0, 1, 2, 1, 0, -1][f % 6];
        let mut hair = 0;
        let mut grip = (-10, 2, 11);
        let mut free = (8, 1, 10);
        // Lift at the belt, forward lean, and pitch of the head.
        let (bounce, lean, nod) = match f {
            0..=5 => {
                let rise = [0, 0, 1, 1, 1, 0][f];
                grip.2 += rise;
                free.2 += rise;
                blade += wind * 2;
                (0, 0, -rise)
            }
            6..=13 => {
                let i = f - 6;
                let step = [6, 3, -2, -6, -6, -3, 2, 6][i];
                let lift = [0, 0, 1, 3, 7, 7, 5, 2];
                feet = [
                    project(-3, step, 1 + lift[i]),
                    project(3, -step, 1 + lift[(i + 4) % 8]),
                ];
                grip = (-8, 2 - step, 12 - step / 3);
                free = (7, 2 + step, 12 + step / 3);
                blade = if d <= 1 {
                    -138 - step * 4
                } else {
                    rest + step * 4
                };
                wind = [2, 4, 3, 1, -1, -2, 0, 1][i];
                hair = [0, 1, 0, -1][i % 4];
                ([0, -1, 1, 2][i % 4], 4, 1)
            }
            14..=20 => {
                let i = f - 14;
                grip = [
                    (-10, 1, 12),
                    (-11, -3, 16),
                    (-10, -6, 20),
                    (-4, 13, 13),
                    (4, 10, 10),
                    (1, 7, 9),
                    (-6, 4, 10),
                ][i];
                free = [
                    (7, 4, 11),
                    (6, 6, 13),
                    (5, 7, 14),
                    (9, -5, 13),
                    (8, -4, 10),
                    (8, -1, 9),
                    (8, 0, 10),
                ][i];
                blade = [rest - 18, -122, -145, aim, aim + 42, aim + 22, rest + 28][i];
                if d == 0 {
                    blade = [-132, -146, -160, 108, 38, 12, -92][i];
                }
                if d == 4 {
                    blade = [-52, -22, 4, -86, -141, -165, -38][i];
                }
                wind = [0, -2, -3, 5, 4, 2, 1][i];
                (
                    [0, -1, -2, 0, -2, -1, 0][i],
                    [-1, -3, -5, 6, 5, 3, 1][i],
                    [0, 0, -1, 1, 2, 1, 0][i],
                )
            }
            21..=26 => {
                let i = f - 21;
                grip = (-6, [0, -3, -5, 15, 12, 5][i], 12);
                free = (4, [4, 6, 7, 10, 8, 4][i], 11);
                blade = [rest + 12, aim - 12, aim - 5, aim, aim + 3, aim - 20][i];
                wind = [0, -1, -3, 5, 4, 2][i];
                (
                    [0, -1, -2, 0, -1, 0][i],
                    [0, -2, -4, 6, 4, 1][i],
                    [0, 0, 1, 1, 2, 0][i],
                )
            }
            27..=32 => {
                let i = f - 27;
                grip = (-4, [6, 9, 10, 11, 12, 8][i], [12, 14, 15, 15, 16, 13][i]);
                free = (3, [5, 3, 0, -3, -6, 0][i], 15);
                (0, [1, 0, -1, -2, -3, 0][i], [0, 0, 1, 1, -1, 0][i])
            }
            33..=39 => {
                let i = f - 33;
                let h = [11, 13, 15, 17, 23, 20, 14][i];
                let spread = [7, 5, 5, 6, 11, 11, 9][i];
                grip = (-spread, [4, 6, 6, 6, 9, 6, 3][i], h);
                free = (spread, grip.1, h);
                blade = rest + [0, 3, 6, 9, -7, -4, 0][i];
                wind = [0, 1, 3, 4, 6, 4, 2][i];
                (
                    [-1, -2, -2, -1, 2, 1, 0][i],
                    [1, 2, 2, 0, -2, -1, 0][i],
                    [0, 1, 1, 0, -1, -1, 0][i],
                )
            }
            40..=41 => {
                grip = (-11, 5, 14);
                free = (11, 6, 14);
                blade = aim - 28;
                (0, if f == 40 { -6 } else { -3 }, -1)
            }
            // Both hands over the head, then down to the ground.
            49..=55 => {
                let i = f - 49;
                grip = [
                    (-6, 2, 12),
                    (-4, 0, 18),
                    (-2, -4, 24),
                    (-2, -5, 26),
                    (-1, 13, 10),
                    (-1, 12, 8),
                    (-4, 5, 10),
                ][i];
                free = (grip.0 + 5, grip.1 - 1, grip.2 - 1);
                let high = [-100, -130, -145, -165, -60][d];
                let low = [95, 50, 30, 0, -110][d];
                blade = [rest, high + 20, high, high - 10, low, low + 6, rest][i];
                wind = [0, -1, -3, -4, 6, 4, 1][i];
                (
                    [0, 0, 1, 2, -3, -3, -1][i],
                    [0, -2, -5, -6, 8, 7, 2][i],
                    [0, 0, -1, -1, 2, 2, 0][i],
                )
            }
            // One hand, then the other.
            56..=61 => {
                let i = f - 56;
                grip = (-5, [0, -4, 15, 3, -2, 2][i], 12);
                free = (5, [2, 6, -3, -4, 15, 4][i], 12);
                blade = aim;
                wind = [0, -1, 4, 1, 5, 2][i];
                (
                    [-1, -2, -1, -2, -1, 0][i],
                    [0, -2, 5, 1, 6, 2][i],
                    [0, 0, 1, 0, 1, 0][i],
                )
            }
            // Stock against the shoulder, thrown back by the shot.
            62..=67 => {
                let i = f - 62;
                let forward = [5, 8, 9, 4, 6, 7][i];
                let height = [12, 14, 15, 17, 16, 14][i];
                grip = (-3, forward, height);
                free = (2, forward + 4, height);
                blade = aim + [10, 4, 0, -12, -6, 0][i];
                wind = [0, 0, 0, -5, -3, -1][i];
                (
                    [0, -1, -1, 0, 0, 0][i],
                    [0, 1, 2, -5, -3, 0][i],
                    [0, 1, 1, -1, 0, 0][i],
                )
            }
            // Something held high and shaken.
            68..=74 => {
                let i = f - 68;
                grip = (
                    [-9, -8, -7, -5, -7, -5, -9][i],
                    [3, 4, 5, 5, 6, 5, 3][i],
                    [12, 16, 22, 25, 27, 24, 15][i],
                );
                free = (8, 3, [10, 11, 13, 14, 16, 14, 11][i]);
                blade = rest + [0, 8, -12, 14, -16, 10, 0][i];
                wind = [0, 1, -2, 3, -4, 3, 1][i];
                (
                    [0, -1, 0, 1, 2, 1, 0][i],
                    [0, 1, 0, -1, -2, -1, 0][i],
                    [0, 0, 0, -1, -1, -1, 0][i],
                )
            }
            _ => {
                grip = (-9, 4, if f < 45 { 14 } else { 9 });
                free = (9, 3, 9);
                blade = if d == 0 { -142 } else { -55 };
                (0, 0, 0)
            }
        };
        if (14..=26).contains(&f) || (49..=61).contains(&f) {
            feet = if d == 1 {
                [project(-4, -4, 1), project(4, 4, 1)]
            } else {
                [project(-4, 4, 1), project(4, -4, 1)]
            };
        } else if d == 3 && !(6..=13).contains(&f) {
            feet = [project(-4, 2, 1), project(4, -2, 1)];
        } else if d == 2 && !(6..=13).contains(&f) {
            feet = [project(-3, -3, 1), project(3, 3, 1)];
        }
        let hip = project(0, lean / 3, 8 + bounce);
        let neck = project(0, lean, 17 + bounce - nod);
        let hand = |(s, u, z)| project(s, u + lean / 2, z + bounce);
        let mut hands = [hand(grip), hand(free)];
        // A little cheat in profile keeps the upright weapon clear of the face.
        if d == 2 && f < 14 {
            hands[0].0 += 7;
        }
        if d == 1 && f < 14 {
            hands[0].0 -= 4;
        }
        if d == 3 && f < 14 {
            hands[0].0 += 2;
        }
        if d == 1 && (33..40).contains(&f) {
            hands[0].0 -= 5;
        }
        if d == 2 && (33..40).contains(&f) {
            hands[0].0 += 5;
        }
        if d == 2 && (14..17).contains(&f) {
            blade = [-123, -140, -158][f - 14];
        }
        if d == 1 && f == 20 {
            blade = -140;
        }
        if d == 4 && (17..=18).contains(&f) {
            blade += 18;
            hands[0].0 += 4;
        }
        if d == 2 && (21..=26).contains(&f) {
            hands[0].0 = [3, 0, -2, 13, 10, 6][f - 21];
        }
        if f == 20 && d == 0 {
            blade = -117;
        }
        if d == 2 && (27..33).contains(&f) {
            hands[0].0 += 4;
        }
        if d == 1 && (27..33).contains(&f) {
            hands[0].0 += 6;
        }
        if d == 0 && (27..33).contains(&f) {
            hands[0].0 += 3;
        }
        // Seen from behind, the bow is held out to the side of the head.
        if d == 4 && (27..33).contains(&f) {
            hands[0] = add(hands[0], (13, -3));
            hands[1] = add(hands[1], (12, -1));
        }
        if (42..49).contains(&f) {
            blade = 85;
        }
        if d == 1 && f == 17 {
            hands[0].1 += 2;
        }
        Self {
            d,
            f,
            hip,
            neck,
            feet,
            hands,
            wind,
            hair,
            blade,
            behind: d >= 3 && !matches!(f, 14..=16 | 50..=52),
        }
    }

    /// Exaggerates the shared skeleton into the posture of each enemy.
    fn adapt(&mut self, who: usize) {
        if who == 0 {
            return;
        }
        let (sin, cos) = [(0, 10), (8, 6), (10, 0), (8, -6), (0, -10)][self.d];
        let f = self.f;
        // Forward throw of the upper body, crouch, height of the leap.
        let (throw, crouch, leap) = match (who, f) {
            (1, 14..=20) => (
                [-1, -3, -2, 4, 4, 3, 1][f - 14],
                [2, 3, -1, 2, 3, 2, 1][f - 14],
                [0, 0, 4, 0, 0, 0, 0][f - 14],
            ),
            (1, 21..=26) => ([-1, -3, -4, 4, 3, 1][f - 21], [1, 2, 3, 1, 1, 0][f - 21], 0),
            (2, 27..=32) => (
                [0, -1, -2, -3, -5, -2][f - 27],
                [0, 1, 1, 2, 0, 1][f - 27],
                0,
            ),
            (3, 33..=39) => (
                [0, -1, -3, -3, 4, 2, 1][f - 33],
                [1, 2, 3, 3, -1, 0, 1][f - 33],
                [0, 0, 0, 0, 3, 1, 0][f - 33],
            ),
            _ => (0, 0, 0),
        };
        let shift = (sin * throw / 10, cos * throw / 20 + crouch);
        self.neck = add(self.neck, (shift.0, shift.1 - leap));
        self.hip = add(self.hip, (shift.0 / 2, crouch / 2 - leap));
        for hand in &mut self.hands {
            *hand = add(*hand, (shift.0, shift.1 - leap));
        }
        for foot in &mut self.feet {
            foot.1 -= leap;
        }
        if who == 1 {
            // Hunched, bow-legged, with the club dragged low while waiting.
            self.neck = add(self.neck, (sin / 5, 3));
            for foot in &mut self.feet {
                foot.0 += (foot.0 - self.hip.0).signum();
            }
            if f < 6 {
                self.blade = [152, 158, 24, 24, 28][self.d] + self.wind * 2;
                self.hands[0].1 += 1;
            }
            // Wide weapon: keep it below the nose in profile and in the odd poses.
            if self.d == 2 && !(14..=16).contains(&f) {
                self.blade = self.blade.max(if self.running() {
                    8 + self.wind * 4
                } else {
                    -6
                });
            }
            if self.d < 2 && (27..33).contains(&f) {
                self.blade = [70, 25][self.d];
            }
        } else if self.d == 2 && (f < 14 || (33..42).contains(&f)) {
            self.hands[0].0 += if who == 3 { 5 } else { 3 };
        }
        // The weapon drops along with the body instead of digging into the soil.
        if f >= 42 {
            self.blade = [15, 25, 45, 65, 82, 85, 85][f - 42];
        }
    }

    pub(crate) fn running(&self) -> bool {
        (6..14).contains(&self.f)
    }

    pub(crate) fn blinking(&self) -> bool {
        matches!(self.f, 4 | 40..=48)
    }

    fn falling(&self) -> bool {
        (42..49).contains(&self.f)
    }

    fn fall(&self, c: &mut Canvas) {
        if !self.falling() {
            return;
        }
        let i = self.f - 42;
        let sign = if self.d == 4 { 1. } else { -1. };
        let angle = sign * [10.0_f32, 20., 38., 66., 92., 84., 90.][i].to_radians();
        let (s, k) = angle.sin_cos();
        let source = c.image.clone();
        let (ax, ay) = c.anchor;
        for (x, y, p) in c.image.enumerate_pixels_mut() {
            let dx = (x as i32 - ax) as f32;
            let dy = (y as i32 - ay + [16, 15, 13, 9, 4, 6, 5][i]) as f32;
            let u = ax + (k * dx + s * dy).round() as i32;
            let v = ay - 16 + (k * dy - s * dx).round() as i32;
            *p = source
                .get_pixel_checked(u as u32, v as u32)
                .copied()
                .unwrap_or(image::Rgba([0; 4]));
        }
    }
}

/// Names in the game of who [`body`] draws. The dragon has its own image.
pub const BODIES: [&str; 17] = [
    "Player",
    "Goblin",
    "Archer",
    "Shaman",
    // The parasites of the dead dragon, without a skeleton: see
    // `dungeons/dead_dragon`.
    "Grub",
    "Leech",
    "Bloat",
    // The court of the masks: see `dungeons/masquerade.rs`.
    "MaskedArcher",
    "MaskedBlade",
    "MaskedGuard",
    "MaskedHealer",
    "MaskedMage",
    "Reflection",
    "Faceless",
    // Who lives in the dark of the lighthouse: see `dungeons/lighthouse`.
    "Moth",
    "Keeper",
    "Snuffer",
];
/// Names in the game of what [`equip`] draws. The others are in [`arsenal`].
const WEAPONS: [&str; 12] = [
    "Sword",
    "Bow",
    "HolyStaff",
    "DragonSpear",
    "FireStaff",
    "Mace",
    "RunicSabre",
    "RunicFlamberge",
    "RunicRecurve",
    "RunicLongbow",
    "RunicCrook",
    "RunicRod",
];
const CLASSIC_WEAPONS: usize = 6;
/// Names in the game of what [`weapon`] draws for each tier.
pub fn weapons() -> Vec<&'static str> {
    let others = arsenal::weapons().map(|weapon| weapon.icon.0);
    WEAPONS.into_iter().chain(others).collect()
}
/// What [`weapon`] draws after all the tiers of [`weapons`]. In the hand the
/// three tiers of a tool look the same: only the icon tells them apart.
pub const TOOLS: [&str; 3] = ["Axe", "Mallet", "Pickaxe"];
/// What [`weapon`] draws at the end: weapons without tiers.
pub const GIVEN: [&str; 1] = ["WoodenSword"];
/// Names in the game of who [`crafter`] draws.
pub const CRAFTERS: [&str; 10] = [
    "Crafter",
    "FreeCrafter",
    "DungeonGuide",
    "Merchant",
    "GateMerchant",
    "Smuggler",
    "Stableman",
    "RuneMerchant",
    "RuneKeeper",
    "Repairer",
];

pub fn body(c: &mut Canvas, who: usize, index: usize) {
    let name = BODIES[who];
    // Only the player has the movements of the arsenal, and who steals the
    // player's face along with the weapon.
    let has_all = matches!(name, "Player" | "Reflection");
    let index = if !has_all && index % VIEW >= SHARED {
        index - index % VIEW
    } else {
        index
    };
    match name {
        "Grub" => return dead_dragon::grub::paint(c, index),
        "Leech" => return dead_dragon::leech::paint(c, index),
        "Bloat" => return dead_dragon::bloat::paint(c, index),
        _ => {}
    }
    let mut p = Pose::new(index);
    if who < 4 {
        p.adapt(who);
    }
    match who {
        0 => figure(c, &p, 0),
        1 => goblin(c, &p),
        2 => archer(c, &p),
        3 => shaman(c, &p),
        _ => dungeons::body(c, &p, name),
    }
    p.fall(c);
}
pub fn weapon(c: &mut Canvas, row: usize, index: usize) {
    let p = Pose::new(index);
    let count = WEAPONS.len() + arsenal::weapons().count();
    let (kind, tier) = (row % count, row / count);
    // The tools, then what has no tiers.
    if let Some(other) = row.checked_sub(count * FITTINGS.len()) {
        equip(c, &p, CLASSIC_WEAPONS + other, 1);
    } else if (6..12).contains(&kind) {
        let body = [0, 0, 1, 1, 2, 4][kind - 6];
        equip(c, &p, body, tier);
        runic_socket(c, &p, tier);
        if kind == 7 {
            runic_flame_edge(c, &p);
        }
    } else if let Some(other) = kind.checked_sub(WEAPONS.len()) {
        arsenal::draw(c, &p, other, FITTINGS[tier]);
    } else {
        equip(c, &p, kind, tier);
    }
    c.outline(INK);
    hide(c, &p);
    p.fall(c);
}

/// A faceted rune setting at the weapon's grip, visible across every pose and
/// tier without changing the silhouette of the classic weapons.
fn runic_socket(c: &mut Canvas, p: &Pose, tier: usize) {
    let (x, y) = p.hands[0];
    let radius = 2 + i32::from(tier == 2);
    c.poly(
        &[
            (x, y - radius),
            (x + radius, y),
            (x, y + radius),
            (x - radius, y),
        ],
        VIOLET[0],
    );
    c.poly(
        &[(x, y - radius + 1), (x + radius - 1, y), (x, y + 1)],
        CRYSTAL[2],
    );
}

/// A separate ember-colored, undulating edge makes the flamberge read as more
/// than a jeweled copy of the sabre in the smallest in-hand frames.
fn runic_flame_edge(c: &mut Canvas, p: &Pose) {
    let (sin, cos) = (p.blade as f32).to_radians().sin_cos();
    let point = |u: i32, v: i32| {
        (
            p.hands[0].0 + (u as f32 * cos - v as f32 * sin).round() as i32,
            p.hands[0].1 + (u as f32 * sin + v as f32 * cos).round() as i32,
        )
    };
    let points = [
        point(11, -1),
        point(15, -3),
        point(18, 1),
        point(21, -2),
        point(25, 0),
        point(21, 2),
        point(18, -1),
        point(15, 3),
        point(11, 1),
    ];
    c.poly(&points, FIRE[0]);
    c.line(point(13, 0), point(23, 0), FIRE[2]);
}

/// Somebody who lives in the city, breathing. Each one looks at whoever comes to
/// the front of their shop: the first to the bottom left, the other to the
/// bottom right.
pub fn crafter(c: &mut Canvas, who: usize, index: usize) {
    let p = Pose::new(VIEW + index);
    match who {
        0 => bruna(c, &p),
        1 => return oreste(c, &p),
        2 => caronte(c, &p),
        3 => ezio(c, &p),
        4 => livia(c, &p),
        5 => corvo(c, &p),
        6 => tullio(c, &p),
        7 => townsfolk::agata(c, &p),
        8 => townsfolk::selce(c, &p),
        _ => townsfolk::martino(c, &p),
    }
    let (source, axis) = (c.image.clone(), 2 * c.anchor.0);
    for (x, y, pixel) in c.image.enumerate_pixels_mut() {
        *pixel = source
            .get_pixel_checked((axis - x as i32) as u32, y)
            .copied()
            .unwrap_or(image::Rgba([0; 4]));
    }
}

pub(crate) fn figure(c: &mut Canvas, p: &Pose, who: usize) {
    scarf(c, p);
    for i in [1, 0] {
        let (x, y) = p.feet[i];
        let toe = if p.d == 0 || p.d == 4 {
            if i == 0 { -1 } else { 1 }
        } else {
            1
        };
        let top = add(p.hip, (if i == 0 { -2 } else { 2 }, 0));
        link(c, top, (x, y - 3), 2, NIGHT[1]);
        c.oval((x + toe, y - 1), 3, 1, LEATHER[0]);
        c.rect((x - 2, y - 4), 5, 4, LEATHER[0]);
        c.rect((x - 2, y - 4), 5, 2, LEATHER[1]);
        c.rect((x - 2, y - 4), 2, 2, LEATHER[2]);
        c.rect((x + toe - 2, y - 2), 4, 2, LEATHER[1]);
    }
    arm(c, p, 1);
    if p.behind {
        arm(c, p, 0);
    }
    let (x, y) = p.hip;
    let (u, v) = p.neck;
    let cloth = TEAL;
    c.poly(
        &[
            (u - 4, v),
            (u + 4, v),
            (x + 5, y + 2),
            (x + 2, y + 3),
            (x - 5, y + 2),
        ],
        cloth[0],
    );
    c.poly(
        &[
            (u - 4, v + 1),
            (u + 2, v + 2),
            (x + 3, y + 1),
            (x - 1, y + 2),
            (x - 5, y + 1),
        ],
        cloth[1],
    );
    c.poly(
        &[(u - 3, v + 2), (u, v + 2), (x - 2, y), (x - 4, y)],
        cloth[2],
    );
    let side = [0, 2, 3, 2, 0][p.d];
    c.line((u + 3, v + 1), (x - 3, y), LEATHER[0]);
    c.line((u + 2, v + 1), (x - 4, y), LEATHER[2]);
    c.rect((x - 5, y - 1), 11, 2, LEATHER[0]);
    c.rect((x - 5, y - 1), 7, 1, LEATHER[1]);
    c.rect((x + side - 1, y - 1), 3, 2, GOLD[1]);
    c.rect((x + side - 1, y - 1), 2, 1, GOLD[2]);
    if !p.behind {
        arm(c, p, 0);
    }
    c.oval((u, v + 1), 6, 2, RED[0]);
    c.poly(
        &[
            (u - 6, v - 1),
            (u + 5, v - 1),
            (u + 3, v + 1),
            (u - 1, v + 3),
            (u - 5, v + 2),
        ],
        RED[1],
    );
    c.rect((u - 5, v), 5, 1, RED[2]);
    hair(c, p);
    if p.d >= 3 {
        scarf(c, p);
    }
    if !p.behind {
        fist(c, p.hands[0], who);
    }
    c.outline(INK);
}

/// Hip at the saddle; the far boot is hidden by the barrel in profile.
pub fn seated(c: &mut Canvas, d: usize, f: usize, seat: Point, lean: i32) {
    let mut p = Pose::new(d * VIEW + f);
    let forward = [0, 8, 10, 8, 0][d];
    let side = [10, 6, 0, -6, -10][d];
    let at = |s: i32, a: i32, h: i32| {
        add(
            seat,
            (
                (side * s + forward * a) / 10,
                (side * a - forward * s) / 20 - h,
            ),
        )
    };
    p.hip = at(0, 0, 3);
    p.neck = at(0, lean, 10);
    p.hands = [-1, 1].map(|s| at(s * 5, 9 + lean, 5));
    p.feet = [at(-9, 2, -8), if d == 2 { p.hip } else { at(9, 2, -8) }];
    p.behind = d >= 3;
    figure(c, &p, 0);
}

pub(crate) fn link(c: &mut Canvas, (x, y): Point, (u, v): Point, r: i32, color: Color) {
    let n = (x - u).abs().max((y - v).abs()).max(1);
    for t in 0..=n {
        c.oval((x + (u - x) * t / n, y + (v - y) * t / n), r, r, color);
    }
}

fn arm(c: &mut Canvas, p: &Pose, i: usize) {
    let s = if i == 0 { -1 } else { 1 };
    let shoulder = add(p.neck, (s * [5, 4, 0, -4, -5][p.d], 4));
    let hand = p.hands[i];
    link(c, shoulder, hand, 2, TEAL[0]);
    link(c, shoulder, hand, 1, TEAL[1]);
    c.oval(add(shoulder, (-1, -1)), 1, 1, TEAL[2]);
    fist(c, hand, 0);
}

fn fist(c: &mut Canvas, (x, y): Point, who: usize) {
    let [dark, mid, light] = [LEATHER, GOBLIN, BONE, BARK, SKIN][who];
    c.stamp(
        (x - 2, y - 2),
        &[".111.", "13321", "13221", "12221", ".1100"],
        &[INK, dark, mid, light],
    );
}

/// Paints a part with its own outline, so that it stands out from what is below.
pub(crate) fn layer(c: &mut Canvas, draw: impl FnOnce(&mut Canvas)) {
    let mut part = Canvas::new((112, 112), c.anchor);
    draw(&mut part);
    part.outline(INK);
    imageops::overlay(&mut c.image, &part.image, 0, 0);
}

/// Local coordinates of a held object, X along its length.
pub(crate) fn turned((x, y): Point, angle: i32) -> impl Fn(i32, i32) -> Point {
    let (s, k) = (angle as f32).to_radians().sin_cos();
    move |u, v| {
        (
            x + (u as f32 * k - v as f32 * s).round() as i32,
            y + (u as f32 * s + v as f32 * k).round() as i32,
        )
    }
}

pub fn legs(c: &mut Canvas, p: &Pose, leg: Color, radius: i32, boot: Ramp) {
    for i in [1, 0] {
        let (x, y) = p.feet[i];
        let toe = if p.d == 0 || p.d == 4 {
            2 * i as i32 - 1
        } else {
            1
        };
        link(
            c,
            add(p.hip, (4 * i as i32 - 2, 0)),
            (x, y - 3),
            radius,
            leg,
        );
        c.oval((x + toe, y - 1), 3, 1, boot[0]);
        c.rect((x - 2, y - 4), 5, 4, boot[0]);
        c.rect((x - 2, y - 4), 4, 3, boot[1]);
        c.rect((x + toe - 2, y - 2), 4, 2, boot[1]);
        c.rect((x - 2, y - 4), 2, 2, boot[2]);
    }
}

pub fn shoulder(p: &Pose, i: usize) -> Point {
    let side = if i == 0 { -1 } else { 1 };
    add(p.neck, (side * [5, 4, 0, -4, -5][p.d], 4))
}

/// Leaf shape between two points, split into a lit and a shaded half.
fn leaf(c: &mut Canvas, base: Point, tip: Point, width: i32, ramp: Ramp) {
    let middle = ((base.0 + 2 * tip.0) / 3, (base.1 + 2 * tip.1) / 3);
    let across = if (tip.0 - base.0).abs() > (tip.1 - base.1).abs() {
        (0, width)
    } else {
        (width, 0)
    };
    c.poly(
        &[
            base,
            add(middle, (-across.0, -across.1)),
            tip,
            add(middle, across),
        ],
        ramp[1],
    );
    c.poly(&[base, middle, tip, add(middle, across)], ramp[0]);
    c.line(add(middle, (-across.0, -across.1)), tip, ramp[2]);
}

fn goblin(c: &mut Canvas, p: &Pose) {
    let club = |c: &mut Canvas| layer(c, |c| club(c, p));
    goblin_arm(c, p, 1);
    if p.behind {
        club(c);
        goblin_arm(c, p, 0);
    }
    legs(c, p, GOBLIN[0], 2, GOBLIN);
    let (x, y) = p.hip;
    let (u, v) = p.neck;
    let back = p.d >= 3;
    c.poly(
        &[
            (u - 5, v),
            (u + 5, v),
            (x + 6, y),
            (x + 4, y + 3),
            (x - 4, y + 3),
            (x - 6, y),
        ],
        GOBLIN[0],
    );
    c.poly(
        &[
            (u - 5, v),
            (u + 3, v),
            (x + 4, y),
            (x + 2, y + 2),
            (x - 4, y + 2),
            (x - 6, y),
        ],
        GOBLIN[1],
    );
    if back {
        c.poly(
            &[(u - 5, v), (u + 5, v), (x + 6, y), (x - 6, y)],
            LEATHER[0],
        );
        c.poly(
            &[(u - 5, v), (u + 2, v), (x + 2, y), (x - 6, y)],
            LEATHER[1],
        );
        c.poly(
            &[(u - 5, v), (u - 3, v), (x - 4, y), (x - 6, y)],
            LEATHER[2],
        );
    } else {
        let turn = [0, 2, 4][p.d];
        c.oval((x + turn - 1, y - 2), 2, 2, GOBLIN[2]);
        c.poly(
            &[
                (u + 4 + turn / 2, v),
                (u + 6, v),
                (x + 7, y),
                (x + 4 + turn / 2, y),
            ],
            LEATHER[0],
        );
        c.poly(
            &[
                (u - 6, v),
                (u - 3 + turn / 2, v),
                (x - 4 + turn, y),
                (x - 7, y),
            ],
            LEATHER[1],
        );
        c.poly(
            &[(u - 6, v), (u - 4, v), (x - 6, y), (x - 7, y)],
            LEATHER[2],
        );
    }
    c.rect((x - 6, y), 13, 2, BARK[0]);
    c.rect((x - 6, y), 8, 1, BARK[2]);
    let sway = p.wind.clamp(-2, 3);
    let front = [0, 1, 2, 1, 0][p.d];
    c.poly(
        &[
            (x + front - 3, y + 2),
            (x + front + 3, y + 2),
            (x + front + 3 - sway, y + 5),
            (x + front - sway, y + 7),
            (x + front - 3 - sway, y + 5),
        ],
        RED[0],
    );
    c.poly(
        &[
            (x + front - 3, y + 2),
            (x + front + 1, y + 2),
            (x + front + 1 - sway, y + 5),
            (x + front - 3 - sway, y + 4),
        ],
        RED[1],
    );
    if !p.behind {
        goblin_arm(c, p, 0);
    }
    layer(c, |c| goblin_head(c, p));
    if !p.behind {
        club(c);
        layer(c, |c| goblin_hand(c, p.hands[0]));
    }
    c.outline(INK);
}

fn goblin_hand(c: &mut Canvas, (x, y): Point) {
    c.stamp(
        (x - 3, y - 3),
        &["..111.", ".13321", "133221", "132221", "122211", ".1111."],
        &[INK, GOBLIN[0], GOBLIN[1], GOBLIN[2]],
    );
}

fn goblin_arm(c: &mut Canvas, p: &Pose, i: usize) {
    let from = shoulder(p, i);
    let hand = p.hands[i];
    link(c, from, hand, 2, GOBLIN[0]);
    link(c, add(from, (-1, -1)), add(hand, (-1, -1)), 1, GOBLIN[1]);
    let wrist = ((from.0 + 2 * hand.0) / 3, (from.1 + 2 * hand.1) / 3);
    c.oval(wrist, 2, 2, LEATHER[0]);
    c.oval(add(wrist, (-1, -1)), 1, 1, LEATHER[1]);
    goblin_hand(c, hand);
}

fn club(c: &mut Canvas, p: &Pose) {
    if p.f == 17 {
        smear(c, p, p.hands[0], p.blade, 21, BONE);
    }
    let at = turned(p.hands[0], p.blade);
    if p.f == 24 {
        c.poly(&[at(2, -6), at(25, 0), at(2, 6)], BONE[2]);
    }
    let mut panel = |points: &[Point], color| {
        c.poly(
            &points.iter().map(|&(u, v)| at(u, v)).collect::<Vec<_>>(),
            color,
        );
    };
    panel(
        &[
            (-5, -1),
            (5, -2),
            (12, -5),
            (18, -5),
            (21, -2),
            (21, 2),
            (18, 5),
            (12, 5),
            (5, 2),
            (-5, 1),
        ],
        BARK[0],
    );
    panel(
        &[
            (-5, -1),
            (5, -2),
            (12, -5),
            (18, -5),
            (20, -2),
            (19, 1),
            (12, 2),
            (5, 0),
        ],
        BARK[1],
    );
    panel(&[(6, -2), (12, -5), (18, -5), (18, -3), (12, -3)], BARK[2]);
    panel(&[(9, -4), (11, -5), (11, 5), (9, 4)], STEEL[0]);
    panel(&[(9, -4), (11, -5), (11, 0), (9, 0)], STEEL[1]);
    for (u, v) in [(14, -6), (18, -5), (21, 0), (18, 5), (14, 6)] {
        let (x, y) = at(u, v);
        c.rect((x - 1, y - 1), 2, 2, BONE[1]);
        c.dot((x - 1, y - 1), BONE[2]);
    }
}

#[rustfmt::skip]
fn goblin_head(c:&mut Canvas,p:&Pose) {
    let (x,y)=p.neck;
    let flap=p.wind.clamp(-3,4);
    let stream=if p.running() {5} else {0};
    // Knotted ends of the bandana.
    let knot=add(p.neck,[(7,-9),(-7,-9),(-8,-9),(-4,-8),(0,-8)][p.d]);
    let side=if p.d==0 {1} else {-1};
    let tails=|c:&mut Canvas| {
        for (dx,dy) in [(7,2),(4,7)] {
            let tip=add(knot,(side*(dx+stream/2),dy-stream/2-flap/2));
            c.poly(&[knot,add(tip,(0,-2)),tip,add(knot,(0,2))],RED[0]);
            c.poly(&[knot,add(tip,(0,-2)),add(knot,(0,1))],RED[1]);
        }
        c.oval(knot,2,1,RED[1]);
        c.rect(add(knot,(-1,-1)),2,1,RED[2]);
    };
    if p.d<3 { tails(c); }
    let ear=|c:&mut Canvas,base:i32,tip:i32,rise:i32| {
        let end=(x+tip,y-rise+flap);
        c.poly(&[(x+base,y-9),end,(x+(base+tip)/2,y-4),(x+base,y-3)],GOBLIN[0]);
        c.poly(&[(x+base,y-9),end,(x+base,y-6)],GOBLIN[1]);
        c.line((x+base,y-9),end,GOBLIN[2]);
        if p.d<3 { c.line((x+base,y-6),(x+(base+2*tip)/3,y-7+flap/2),RED[0]); }
    };
    match p.d {
        0|4=>{ ear(c,-6,-18,10); ear(c,6,18,10); }
        1=>ear(c,6,15,12),
        3=>{ ear(c,-6,-17,9); ear(c,6,14,11); }
        _=>{}
    }
    let colors=&[INK,GOBLIN[0],GOBLIN[1],GOBLIN[2],RED[0],RED[1],RED[2],BONE[1],BONE[2],GOLD[2]];
    c.stamp((x-8,y-14),&[
        ".....5555555.....",
        "...55666665554...",
        "..5566666555544..",
        ".555666555555544.",
        ".555555555555444.",
        ".444444444444444.",
    ],colors);
    let face:&[&str]=match p.d {
        0=>&[
            ".220022222220011.",
            ".229900222009911.",
            ".229902333209911.",
            "..22223333122211.",
            "..28221331122811.",
            "..27000000000711.",
            "...222222222111..",
            ".....2221111.....",
        ],
        1=>&[
            ".122200222222001.",
            ".122299002220099.",
            ".122299022333099.",
            "..12222222333322.",
            "..11228222133128.",
            "..1122700000007..",
            "...11222222221...",
            ".....1112222.....",
        ],
        2=>&[
            ".112222222001221....",
            ".1122222229900233...",
            ".11222222299022333..",
            "..112222222222333321",
            "..1122222822221111..",
            "...1122227000007....",
            "....112222222221....",
            "......11122222......",
        ],
        _=>&[
            ".112222222222111.",
            ".112222222222111.",
            ".111222222221111.",
            "..1112222222111..",
            "..1111222211111..",
            "...11111111111...",
            ".....1111111.....",
        ],
    };
    c.stamp((x-8,y-8),face,colors);
    if p.blinking() {
        let eyes:&[Point]=match p.d {
            0=>&[(-5,3),(3,3)],1=>&[(-3,3),(5,3)],2=>&[(2,3)],_=>&[],
        };
        for &(a,w) in eyes {
            c.rect((x+a,y-7),w,2,GOBLIN[1]);
            c.rect((x+a,y-6),w,1,INK);
        }
    }
    match p.d {
        1=>ear(c,-5,-18,9),
        2=>ear(c,-1,-15,11),
        3=>{
            c.stamp((x+7,y-5),&["22.","232","11."],colors);
            tails(c);
        }
        4=>tails(c),
        _=>{}
    }
}

fn archer(c: &mut Canvas, p: &Pose) {
    let bow = |c: &mut Canvas| {
        layer(c, |c| {
            bow(c, p, bow_angle(p), [BARK, BLUE, GOLD]);
        })
    };
    if p.d < 3 {
        cape(c, p);
        quiver(c, p);
    }
    bone_arm(c, p, 1);
    if p.behind {
        bow(c);
        bone_arm(c, p, 0);
    }
    legs(c, p, BONE[1], 1, LEATHER);
    let (x, y) = p.hip;
    let (u, v) = p.neck;
    // Ribs over a dark hollow, then a ragged kilt.
    c.poly(&[(u - 4, v), (u + 4, v), (x + 3, y), (x - 3, y)], INK);
    let turn = [0, 1, 2, 0, 0][p.d];
    for j in 0..3 {
        let row = v + 2 + j * 2;
        c.line(
            (u + turn - 4 + j / 2, row),
            (u + turn + 3 - j / 2, row),
            BONE[1],
        );
        c.line((u + turn - 4 + j / 2, row), (u + turn - 2, row), BONE[2]);
    }
    c.line((u + turn, v + 1), (x + turn, y), BONE[1]);
    let sway = p.wind.clamp(-2, 3);
    c.poly(
        &[
            (x - 4, y),
            (x + 4, y),
            (x + 5 - sway, y + 4),
            (x + 2 - sway, y + 3),
            (x - sway, y + 5),
            (x - 3 - sway, y + 3),
            (x - 5 - sway, y + 4),
        ],
        BLUE[0],
    );
    c.poly(
        &[
            (x - 4, y),
            (x + 1, y),
            (x + 1 - sway, y + 3),
            (x - 3 - sway, y + 2),
            (x - 5 - sway, y + 3),
        ],
        BLUE[1],
    );
    c.rect((x - 4, y - 1), 9, 2, LEATHER[0]);
    c.rect((x - 4, y - 1), 6, 1, LEATHER[2]);
    if !p.behind {
        bone_arm(c, p, 0);
    }
    if p.d >= 3 {
        cape(c, p);
        quiver(c, p);
    }
    layer(c, |c| hood(c, p));
    if !p.behind {
        bow(c);
        layer(c, |c| fist(c, p.hands[0], 2));
        if (27..31).contains(&p.f) {
            layer(c, |c| fist(c, p.hands[1], 2));
        }
    }
    c.outline(INK);
}

fn bone_arm(c: &mut Canvas, p: &Pose, i: usize) {
    let from = shoulder(p, i);
    let hand = p.hands[i];
    link(c, from, hand, 1, BONE[1]);
    c.line(add(from, (0, 1)), add(hand, (0, 1)), BONE[0]);
    c.oval(from, 2, 2, BLUE[0]);
    c.oval(add(from, (-1, -1)), 1, 1, BLUE[1]);
    let wrist = ((from.0 + 2 * hand.0) / 3, (from.1 + 2 * hand.1) / 3);
    c.oval(wrist, 2, 2, BLUE[0]);
    c.oval(add(wrist, (-1, -1)), 1, 1, BLUE[1]);
    fist(c, hand, 2);
}

fn cape(c: &mut Canvas, p: &Pose) {
    let (x, y) = p.neck;
    let forward = [0, 8, 10, 8, 0][p.d];
    let trail = forward * if p.running() { 13 } else { 4 } / 10 + p.wind * forward / 10;
    let rise = if p.running() { 4 + p.wind } else { 0 };
    let flare = if p.d == 2 { 4 } else { 7 } + p.wind.abs() / 2;
    let hem = y + 15 - rise;
    c.poly(
        &[
            (x - 5, y),
            (x + 5, y),
            (x + flare - trail, hem - 1),
            (x + flare / 2 - trail, hem - 3),
            (x - trail, hem + 1),
            (x - flare / 2 - trail, hem - 2),
            (x - flare - trail, hem),
        ],
        BLUE[0],
    );
    if p.d > 0 {
        c.poly(
            &[
                (x - 5, y),
                (x + 1, y),
                (x - trail, hem - 1),
                (x - flare / 2 - trail, hem - 4),
                (x - flare - trail, hem - 2),
            ],
            BLUE[1],
        );
        c.poly(
            &[
                (x - 5, y),
                (x - 3, y),
                (x - flare + 2 - trail, hem - 5),
                (x - flare - trail, hem - 3),
            ],
            BLUE[2],
        );
    }
}

fn quiver(c: &mut Canvas, p: &Pose) {
    if p.d == 0 {
        return;
    }
    let (x, y) = add(p.neck, [(0, 0), (-8, 2), (-9, 3), (-3, 3), (2, 3)][p.d]);
    layer(c, |c| {
        link(c, (x, y), (x + 3, y + 8), 2, LEATHER[0]);
        link(c, (x - 1, y), (x + 2, y + 7), 1, LEATHER[1]);
        c.rect((x - 2, y - 1), 5, 2, GOLD[1]);
        c.rect((x - 2, y - 1), 3, 1, GOLD[2]);
        for (dx, ramp) in [(-3, RED), (1, BONE)] {
            c.rect((x + dx, y - 6), 3, 4, ramp[1]);
            c.rect((x + dx, y - 6), 1, 4, ramp[2]);
        }
    });
}

#[rustfmt::skip]
fn hood(c:&mut Canvas,p:&Pose) {
    let (x,y)=p.neck;
    let front=[
        "........33.......",
        "......23322......",
        "....2333222221...",
        "...233322222211..",
        "..23332222222211.",
        "..23322222222211.",
    ];
    let turned=[
        ".....33..........",
        "....23332........",
        "....233322222....",
        "...23332222221...",
        "..2333222222221..",
        ".23332222222221..",
    ];
    let face:&[&str]=match p.d {
        0=>&[
            ".2332211111222211",
            ".2210000000001211",
            ".2205666655540211",
            ".2205000500050211",
            ".2205870508750211",
            ".2205770507750211",
            ".2214555055541211",
            "..220455555401211",
            "..222050505002111",
            "...2221111122111.",
            ".....22222111....",
        ],
        1=>&[
            ".2332222111111211",
            ".2322211000000011",
            ".2322215666665501",
            ".2322215000500001",
            ".2222215087508701",
            ".2222215077507701",
            ".2222114555505501",
            "..222110455555411",
            "..22221105050501.",
            "...2222111111111.",
            ".....222221111...",
        ],
        2=>&[
            ".233222222221111.",
            ".232222222110000.",
            ".232222222156665.",
            ".232222222150005.",
            ".222222222150875.",
            ".222222222150775.",
            ".222222221145550.",
            "..22222221105555.",
            "..22222211100505.",
            "...22222211111...",
            ".....222221111...",
        ],
        _=>&[
            ".2333222212222111",
            ".2332222212222111",
            ".2332222211222111",
            ".2322222221221111",
            ".2322222221221111",
            ".2222222221221111",
            ".2222222222211111",
            "..22222222211111.",
            "..22222222111111.",
            "...222221111111..",
            ".....111111111...",
        ],
    };
    let colors=&[INK,BLUE[0],BLUE[1],BLUE[2],BONE[0],BONE[1],BONE[2],FROST[1],FROST[2]];
    // The empty point of the hood drags behind the head.
    if (1..4).contains(&p.d) {
        let tip=(x-10-if p.running() {4} else {0},y-13+p.wind.clamp(-3,4));
        c.poly(&[(x-3,y-17),tip,(x-7,y-9)],BLUE[1]);
        c.line((x-3,y-17),tip,BLUE[2]);
        c.line(tip,(x-7,y-9),BLUE[0]);
    }
    c.stamp((x-8,y-16),if matches!(p.d,0|4) {&front} else {&turned},colors);
    c.stamp((x-8,y-10),face,colors);
    if p.blinking() {
        let eyes:&[i32]=match p.d {0=>&[-3,1],1=>&[0,4],2=>&[4],_=>&[]};
        for &a in eyes {
            c.rect((x+a,y-6),3,1,INK);
            c.rect((x+a,y-5),3,1,FROST[0]);
        }
    }
}

fn shaman(c: &mut Canvas, p: &Pose) {
    let staff = |c: &mut Canvas| layer(c, |c| skull_staff(c, p));
    sleeve(c, p, 1);
    if p.behind {
        staff(c);
        sleeve(c, p, 0);
    }
    legs(c, p, NIGHT[1], 2, LEATHER);
    robe(c, p);
    if !p.behind {
        sleeve(c, p, 0);
    }
    plumes(c, p);
    layer(c, |c| mask(c, p));
    if !p.behind {
        staff(c);
        layer(c, |c| fist(c, p.hands[0], 3));
    }
    c.outline(INK);
}

fn robe(c: &mut Canvas, p: &Pose) {
    let (x, y) = p.neck;
    let forward = [0, 8, 10, 8, 0][p.d];
    let trail = forward * if p.running() { 5 } else { 1 } / 10 + p.wind / 2;
    let center = p.hip.0 - trail;
    let ground = p.feet[0].1.max(p.feet[1].1) - 1;
    let flare = if p.d == 2 { 8 } else { 9 } + i32::from(p.f == 37);
    // Five waves along the edge travel with the step.
    let cloth = |lift: i32, left: i32, right: i32| {
        let mut points = vec![(x - 4 * left / 9, y), (x + 4 * right / 9, y)];
        for j in (0..=4).rev() {
            let wave = [0, 1, 0, -1][(j as usize + p.f / 2) % 4];
            points.push((center - left + (left + right) * j / 4, ground - lift + wave));
        }
        points
    };
    c.poly(&cloth(0, flare, flare), GOLD[0]);
    c.poly(&cloth(0, flare, flare / 2), GOLD[1]);
    c.poly(&cloth(3, flare, flare), VIOLET[0]);
    c.poly(&cloth(3, flare, flare / 3), VIOLET[1]);
    c.poly(
        &[
            (x - 4, y + 1),
            (x - 2, y + 1),
            (center - flare + 3, ground - 5),
            (center - flare + 1, ground - 4),
        ],
        VIOLET[2],
    );
    c.line((x, y + 5), (center - 1, ground - 4), VIOLET[0]);
    let (u, v) = p.hip;
    c.rect((u - 5, v - 2), 11, 2, GOLD[0]);
    c.rect((u - 5, v - 2), 7, 1, GOLD[1]);
    if p.d < 3 {
        let side = [0, 2, 4][p.d];
        c.rect((u + side - 1, v - 3), 3, 3, BONE[1]);
        c.rect((u + side - 1, v - 3), 2, 1, BONE[2]);
        c.rect((u + side - 1, v), 2, 4, RED[1]);
    }
}

fn sleeve(c: &mut Canvas, p: &Pose, i: usize) {
    let from = shoulder(p, i);
    let hand = p.hands[i];
    let cuff = ((from.0 + 3 * hand.0) / 4, (from.1 + 3 * hand.1) / 4);
    let drop = add(cuff, (-p.wind.clamp(-2, 2), 5));
    c.poly(
        &[
            add(from, (-2, -2)),
            add(from, (2, -2)),
            add(cuff, (3, -2)),
            add(drop, (2, 0)),
            add(drop, (-2, 0)),
            add(cuff, (-3, -1)),
        ],
        VIOLET[0],
    );
    link(c, from, cuff, 2, VIOLET[1]);
    c.line(add(from, (-1, -2)), add(cuff, (-1, -2)), VIOLET[2]);
    c.line(add(drop, (-2, 0)), add(drop, (2, 0)), GOLD[1]);
    fist(c, hand, 3);
}

fn plumes(c: &mut Canvas, p: &Pose) {
    let (x, y) = p.neck;
    let lean =
        [0, -4, -7, -4, 0][p.d] - p.wind - if p.running() { [0, 3, 4, 3, 0][p.d] } else { 0 };
    for (base, dx, height, ramp) in [
        (-5, -12, 20, TEAL),
        (5, 12, 20, TEAL),
        (-3, -6, 25, GOLD),
        (3, 6, 25, GOLD),
        (0, 0, 28, RED),
    ] {
        let base = if p.d == 2 { base / 2 - 2 } else { base };
        let dx = if p.d == 2 { dx * 2 / 3 } else { dx };
        layer(c, |c| {
            leaf(
                c,
                (x + base, y - 12),
                (x + dx + lean, y - height + lean.abs() / 3),
                2,
                ramp,
            )
        });
    }
}

#[rustfmt::skip]
fn mask(c:&mut Canvas,p:&Pose) {
    let (x,y)=p.neck;
    let rows:&[&str]=match p.d {
        0=>&[
            "....222222222....",
            "..2233332222211..",
            ".223332222222211.",
            ".225666666655411.",
            ".226666666555511.",
            ".226666676655411.",
            ".226000070000511.",
            ".226033070330411.",
            ".226600066000411.",
            ".225666666655411.",
            ".225776666677411.",
            ".225566666654411.",
            ".221560606054111.",
            "..2155050504411..",
            "...22455554411...",
            "......44444......",
        ],
        1=>&[
            "....222222222....",
            "..2233332222211..",
            ".223332222222211.",
            ".222256666666551.",
            ".222266666666551.",
            ".222266666676551.",
            ".222260000700051.",
            ".222260330703351.",
            ".222266000660041.",
            ".222256666666541.",
            ".222257766667741.",
            ".222255666666541.",
            ".222115606060411.",
            "..2211550505041..",
            "...22114555541...",
            "........44444....",
        ],
        2=>&[
            "....222222222......",
            "..2233332222221....",
            ".223332222222221...",
            ".233222221566666...",
            ".232222221666675...",
            ".222222221666676...",
            ".222222221600006...",
            ".222222221603306...",
            ".2222222216600066..",
            ".22222221156666665.",
            ".22222221157766665.",
            "..2222221155666654.",
            "..222222115060605..",
            "...22221115050504..",
            "....22211145555....",
            "..........44444....",
        ],
        _=>&[
            "....222222222....",
            "..2233332222211..",
            ".223332222222211.",
            ".233322222222211.",
            ".233222222222211.",
            ".232222222222111.",
            ".888888888888888.",
            ".777777777777777.",
            ".222222222222111.",
            ".222222222222111.",
            ".222222222222111.",
            ".222222222221111.",
            "..2222222221111..",
            "..2222222221111..",
            "...22222211111...",
            ".....1111111.....",
        ],
    };
    let paint=if p.d<3 {RED[1]} else {GOLD[0]};
    c.stamp((x-8,y-15),rows,&[
        INK,VIOLET[0],VIOLET[1],VIOLET[2],BONE[0],BONE[1],BONE[2],paint,GOLD[1],
    ]);
    if p.d==3 { c.stamp((x+6,y-9),&["66.","665","655","654","55.","4.."],&[INK,INK,INK,INK,BONE[0],BONE[1],BONE[2]]); }
    if p.blinking() {
        let eyes:&[Point]=match p.d {0=>&[(-3,2),(2,2)],1=>&[(-1,2),(4,2)],2=>&[(4,2)],_=>&[]};
        for &(a,w) in eyes { c.rect((x+a,y-8),w,1,VIOLET[0]); }
    }
}

fn skull_staff(c: &mut Canvas, p: &Pose) {
    let angle = match p.f {
        14..=26 | 42.. => p.blade,
        27..=32 => [14, 17, 6, -34, -58][p.d],
        35..=36 => [-125, -130, -62, -60, -60][p.d],
        37..=38 => [-118, 12, -36, -48, -105][p.d],
        40..=41 if p.d < 2 => -132,
        _ => [-105, -112, -74, -74, -81][p.d] + p.wind,
    };
    if p.f == 17 {
        smear(c, p, p.hands[0], angle, 22, VIOLET);
    }
    let at = turned(p.hands[0], angle);
    let (x, y) = at(19, 0);
    if (35..=37).contains(&p.f) {
        let r = [6, 7, 9][p.f - 35];
        c.poly(
            &[
                (x, y - r),
                (x + r / 2, y - r / 2),
                (x + r, y),
                (x + r / 2, y + r / 2),
                (x, y + r),
                (x - r / 2, y + r / 2),
                (x - r, y),
                (x - r / 2, y - r / 2),
            ],
            VIOLET[1],
        );
        c.poly(
            &[
                (x, y + 1 - r),
                (x + r - 1, y),
                (x, y + r - 1),
                (x + 1 - r, y),
            ],
            VIOLET[2],
        );
    }
    c.poly(&[at(-10, -1), at(16, -1), at(16, 1), at(-10, 1)], BARK[0]);
    c.poly(&[at(-10, -1), at(16, -1), at(16, 0), at(-10, 0)], BARK[2]);
    c.oval(at(12, 0), 2, 1, GOLD[1]);
    // Two charms swing below the head of the staff.
    let string = at(12, 0);
    for (side, ramp) in [(-3, RED), (3, TEAL)] {
        leaf(
            c,
            string,
            add(string, (side - p.wind.clamp(-2, 2), 7)),
            1,
            ramp,
        );
    }
    c.stamp(
        (x - 5, y - 5),
        &[
            "3.........3",
            "33.22222.13",
            ".3222222113",
            "..32222211.",
            "..30020011.",
            "..34024011.",
            "..22202211.",
            "...222211..",
            "...20201...",
            "...20201...",
        ],
        &[INK, BONE[0], BONE[1], BONE[2], VIOLET[2]],
    );
}

fn scarf(c: &mut Canvas, p: &Pose) {
    let (x, y) = p.neck;
    let side = if p.d == 0 { 1 } else { -1 };
    let running = (6..14).contains(&p.f);
    let length = if running {
        23
    } else if p.falling() {
        9
    } else {
        16
    };
    let height = if running { 1 } else { 6 };
    let mut last = (x, y);
    for j in 1..=length {
        let t = j as f32 / length as f32;
        let wave = (t * 7. + p.f as f32 * 0.8).sin() * 2.2;
        let end = if p.falling() {
            (x + side * j, y + j + 2)
        } else {
            (
                x + side * j,
                y + ((height as f32 + wave - p.wind as f32) * t).round() as i32,
            )
        };
        let w = if j < length - 3 { 4 } else { length - j + 1 };
        c.line(add(last, (0, 3)), add(end, (0, w - 1)), RED[0]);
        c.rect(end, 1, w, RED[0]);
        c.rect(
            end,
            1,
            (w - 1).max(1),
            if j + 2 == length { RED[2] } else { RED[1] },
        );
        last = end;
    }
}

#[rustfmt::skip]
fn hair(c:&mut Canvas,p:&Pose) {
    let (x,y)=p.neck;
    let colors=&[INK,HAIR[0],HAIR[1],HAIR[2],SKIN[0],SKIN[1],SKIN[2]];
    let rows:&[&str]=match p.d {
        0=>&[
            ".....22222.......",
            "...233332222221..",
            "..233222233221...",
            ".232222222222221.",
            "2233222222222211.",
            ".2221222212222111",
            "22111221111222111",
            ".114121444411211.",
            ".114416666641111.",
            ".155666666665511.",
            "45150066666005454",
            "45150066666005454",
            ".415566666655514.",
            "...45555555554...",
            ".....4444444.....",
        ],
        1=>&[
            ".....222222......",
            "...2333322222221.",
            "..2332222332221..",
            ".2322222222222221",
            "2233222222222221.",
            ".2222221222212221",
            "22221111222111221",
            ".111211112144411.",
            "1111111414666651.",
            ".1145515566666651",
            ".1145515006666005",
            "..114415006666005",
            "...1114556666655.",
            ".....1455555554..",
            ".......444444....",
        ],
        2=>&[
            ".....22222.......",
            "...233332222221..",
            "..233222233221...",
            ".232222222222222.",
            "2233222222222221.",
            ".2222222212222221",
            "2222111221112221.",
            ".111221111111211.",
            "111111114511144..",
            ".111111455515665.",
            ".111111455510065.",
            "..11111144150066.",
            "...1111111455665.",
            ".....1111145555..",
            ".........44444...",
        ],
        _=>&[
            ".....222222......",
            "...233332222221..",
            "..233222233221...",
            ".232222222222222.",
            "2233222222222221.",
            ".2222221222222211",
            "2222111222221221.",
            ".1122212222111211",
            "1112211221112211.",
            ".1111111111122111",
            ".111211112111111.",
            "..11211112111111.",
            "...111111111111..",
            "....11.11111.1...",
        ],
    };
    c.stamp((x-8,y-15),rows,colors);
    if p.d==3 { c.stamp((x+4,y-6),&[".45","455","44."],colors); }
    c.stamp((x-8,y-18+p.hair),&[
        "....222..........",
        ".....2332..2222..",
        "..332223322221...",
        "...233332222221..",
        "..233222222......",
    ],colors);
    if p.d<3 {
        c.stamp((x-10,y-10),&["..22","1221",".11."],colors);
    }
    if p.d<=2 && (p.f==4 || p.f>=40) {
        let eyes:&[i32]=match p.d {0=>&[-4,3],1=>&[0,6],_=>&[4]};
        for a in eyes { c.rect((x+a,y-5),2,1,SKIN[2]); }
    }
}

/// Sleeve up to the elbow, then the bare arm.
fn rolled_sleeve(c: &mut Canvas, p: &Pose, i: usize, cloth: Ramp) {
    let from = shoulder(p, i);
    let hand = p.hands[i];
    let elbow = ((from.0 + hand.0) / 2, (from.1 + hand.1) / 2);
    link(c, from, hand, 2, SKIN[0]);
    link(c, add(from, (-1, 0)), add(hand, (-1, 0)), 1, SKIN[1]);
    link(c, from, elbow, 3, cloth[0]);
    link(c, add(from, (-1, -1)), add(elbow, (-1, -1)), 2, cloth[1]);
    c.oval(add(from, (-1, -2)), 1, 1, cloth[2]);
    fist(c, hand, 4);
}

/// Shirt down to the belt, as wide as asked at the bottom, and an apron over it.
fn work_clothes(c: &mut Canvas, p: &Pose, width: i32, shirt: Ramp, apron: Ramp) {
    let (x, y) = p.hip;
    let (u, v) = p.neck;
    let outline = |right: i32| {
        [
            (u - 5, v),
            (u + right - 1, v),
            (x + right * width / 5, y),
            (x + right * width / 5 - 1, y + 3),
            (x - width + 1, y + 3),
            (x - width, y),
        ]
    };
    c.poly(&outline(5), shirt[0]);
    c.poly(&outline(2), shirt[1]);
    c.line((u - 4, v + 2), (x - width + 1, y), shirt[2]);
    // The apron is turned to the right, with the body.
    c.poly(
        &[
            (u - 1, v + 3),
            (u + 5, v + 3),
            (x + width, y),
            (x + width - 1, y + 6),
            (x - 2, y + 6),
            (x - 3, y),
        ],
        apron[0],
    );
    c.poly(
        &[
            (u - 1, v + 3),
            (u + 3, v + 3),
            (x + width - 3, y),
            (x + width - 4, y + 5),
            (x - 2, y + 5),
            (x - 3, y),
        ],
        apron[1],
    );
    c.line((u - 1, v + 3), (u + 3, v + 3), apron[2]);
    c.line((x - width, y - 1), (x + width, y - 1), LEATHER[0]);
    c.rect((x, y + 1), width - 2, 1, apron[0]);
}

/// Asks for materials: a smith with a hammer on her shoulder, dark hair tied up
/// and a leather apron.
fn bruna(c: &mut Canvas, p: &Pose) {
    rolled_sleeve(c, p, 1, BONE);
    legs(c, p, NIGHT[1], 2, LEATHER);
    work_clothes(c, p, 5, BONE, BRONZE);
    tied_hair(c, p, [NIGHT[1], NIGHT[2], STEEL[0]], RED);
    let hand = p.hands[0];
    layer(c, |c| {
        let at = turned(hand, -118 + p.wind);
        let mut panel = |points: &[Point], color| {
            c.poly(
                &points.iter().map(|&(u, v)| at(u, v)).collect::<Vec<_>>(),
                color,
            );
        };
        panel(&[(-5, -1), (12, -1), (12, 1), (-5, 1)], BARK[1]);
        panel(&[(-5, -1), (12, -1)], BARK[2]);
        panel(&[(11, -6), (18, -6), (18, 6), (11, 6)], STEEL[0]);
        panel(&[(12, -6), (18, -6), (18, 5), (13, 5)], STEEL[1]);
        panel(&[(16, -6), (18, -6), (18, 5), (17, 5)], STEEL[2]);
    });
    layer(c, |c| rolled_sleeve(c, p, 0, BONE));
    c.outline(INK);
}

/// The head of a woman with a band around her hair.
fn tied_hair(c: &mut Canvas, p: &Pose, hair: Ramp, band: Ramp) {
    let (x, y) = p.neck;
    let colors = &[
        INK, hair[0], hair[1], hair[2], SKIN[0], SKIN[1], SKIN[2], band[0], band[1], band[2],
    ];
    layer(c, |c| {
        c.stamp(
            (x - 8, y - 19),
            &[
                "..12221..........",
                ".1233221.........",
                ".1222211.........",
                "..111118.........",
                "....888122211....",
                "...1122322221....",
                "..112332211221...",
                ".11223211122211..",
                ".122111122111111.",
                ".888899988888888.",
                "788888888888888877",
                ".1221111211121111",
                ".112111416611665.",
                ".112445666666665.",
                ".1122455006660055",
                "..111445006660055",
                "...1114556666655.",
                ".....1455558855..",
                ".......4455544...",
            ],
            colors,
        );
        // The knot of the band flies behind.
        c.stamp((x - 12, y - 10), &["..88", "9887", ".77.", "87.."], colors);
        if p.blinking() {
            c.rect((x, y - 5), 2, 1, SKIN[2]);
            c.rect((x + 5, y - 5), 2, 1, SKIN[2]);
        }
    });
}

/// The head of a man with a full beard and a soft cap.
fn bearded_head(c: &mut Canvas, p: &Pose, beard: Ramp, cap: Ramp) {
    let (x, y) = p.neck;
    let colors = &[
        INK, beard[0], beard[1], beard[2], SKIN[0], SKIN[1], SKIN[2], cap[0], cap[1], cap[2],
    ];
    layer(c, |c| {
        c.stamp(
            (x - 8, y - 16),
            &[
                "....8899888......",
                "..889998888888...",
                ".88999888888888..",
                ".899888888888887.",
                "8898888888888877.",
                "8888888888888777.",
                "77777777777777777",
                ".332211466666665.",
                ".332214633666336.",
                ".2322455666666655",
                ".2222455006660055",
                ".2322145006660055",
                ".23321336556655633",
                "..3333333333333332",
                "..2333323333323332",
                "...233333333333321",
                "...223333333333221",
                "....22333333332211",
                ".....2223333322211",
                "......12222222111.",
                "........122221....",
            ],
            colors,
        );
        // The soft point of the cap hangs behind.
        c.stamp(
            (x - 13, y - 14),
            &[
                "...99888", "..998887", ".998877.", ".3387...", "3332....", ".22.....",
            ],
            colors,
        );
        if p.blinking() {
            c.rect((x, y - 6), 2, 1, SKIN[2]);
            c.rect((x + 5, y - 6), 2, 1, SKIN[2]);
        }
    });
}

/// Asks for nothing: an old man with a white beard, dressed in the blue of his
/// roof, who holds out a gift.
fn oreste(c: &mut Canvas, p: &Pose) {
    legs(c, p, BARK[0], 2, LEATHER);
    work_clothes(c, p, 7, BLUE, BONE);
    bearded_head(c, p, WHITE_BARK, BLUE);
    let (x, y) = p.neck;
    let rise = p.wind.max(0) / 2;
    let gift = (x + 5, y + 8 - rise);
    let arms = Pose {
        hands: [add(gift, (-8, 4)), add(gift, (5, 3))],
        ..Pose::new(VIEW + p.f)
    };
    layer(c, |c| rolled_sleeve(c, &arms, 1, BLUE));
    layer(c, |c| {
        c.stamp(
            add(gift, (-6, -7)),
            &[
                "..33...33..",
                ".3..3.3..3.",
                "..33333.3..",
                "55555444555",
                "22222333111",
                "00000333000",
                "22221333111",
                "22221333111",
                "22221333111",
                "11111333000",
            ],
            &[RED[0], RED[1], RED[1], GOLD[1], GOLD[2], RED[2]],
        );
    });
    layer(c, |c| rolled_sleeve(c, &arms, 0, BLUE));
    c.outline(INK);
}

/// Brings into the dungeons: a hooded skeleton in a long robe, who lifts a
/// lantern to show the way.
fn caronte(c: &mut Canvas, p: &Pose) {
    let (x, y) = p.neck;
    let rise = p.wind.max(0) / 2;
    let ring = (x + 13, y - 6 - rise);
    let arms = Pose {
        hands: [p.hands[1], ring],
        ..Pose::new(49 + p.f)
    };
    sleeve(c, &arms, 0);
    legs(c, p, NIGHT[1], 2, LEATHER);
    robe(c, p);
    layer(c, |c| hood(c, p));
    layer(c, |c| sleeve(c, &arms, 1));
    layer(c, |c| {
        c.stamp(
            (ring.0 - 4, ring.1 + 1),
            &[
                "...11....",
                "..0..1...",
                ".0011100.",
                "001222110",
                ".0344430.",
                ".0344530.",
                ".0345530.",
                ".0344430.",
                "001111110",
                ".0000000.",
            ],
            &[GOLD[0], GOLD[1], GOLD[2], FROST[0], FROST[1], FROST[2]],
        );
    });
    c.outline(INK);
}

/// The counter in front of who sells, with a striped cloth and something on it.
fn stall(c: &mut Canvas, cloth: [Ramp; 2], goods: &[&str], colors: &[Color]) {
    let (x, y) = c.anchor;
    layer(c, |c| {
        c.rect((x - 16, y - 9), 33, 13, BARK[0]);
        c.rect((x - 16, y - 9), 31, 12, BARK[1]);
        for stripe in 0..4 {
            let ramp = cloth[stripe as usize % 2];
            let left = x - 16 + 8 * stripe;
            c.rect((left, y - 9), 8, 6, ramp[1]);
            c.rect((left, y - 4), 8, 1, ramp[0]);
        }
        let top = [
            (x - 16, y - 9),
            (x + 16, y - 9),
            (x + 13, y - 14),
            (x - 13, y - 14),
        ];
        c.poly(&top, BARK[2]);
    });
    layer(c, |c| c.stamp((x - 11, y - 19), goods, colors));
}

/// Opens the market in the middle of the city: a stout man with a red cap, and
/// his scales.
fn ezio(c: &mut Canvas, p: &Pose) {
    rolled_sleeve(c, p, 1, BONE);
    legs(c, p, NIGHT[1], 2, LEATHER);
    work_clothes(c, p, 7, BONE, RED);
    bearded_head(c, p, HAIR, RED);
    layer(c, |c| rolled_sleeve(c, p, 0, BONE));
    stall(
        c,
        [RED, BONE],
        &[
            ".....2................",
            "..2222222.......444...",
            "..1..1..1......45554..",
            ".111.1.111....4555554.",
            "..1..1..1.....3444443.",
            "....111......333333333",
        ],
        &[INK, GOLD[0], GOLD[1], LEATHER[0], LEATHER[1], LEATHER[2]],
    );
    c.outline(INK);
}

/// Opens the same market near the south gate: a woman in green, with bread and
/// apples for who leaves.
fn livia(c: &mut Canvas, p: &Pose) {
    rolled_sleeve(c, p, 1, LEAF);
    legs(c, p, NIGHT[1], 2, LEATHER);
    work_clothes(c, p, 5, LEAF, BONE);
    tied_hair(c, p, CHESTNUT, GOLD);
    layer(c, |c| rolled_sleeve(c, p, 0, LEAF));
    stall(
        c,
        [LEAF, BONE],
        &[
            "...............22.....",
            "..5555........2112....",
            ".566665....22.111122..",
            "56565665..2112.12112..",
            "45555554..1111111111..",
            ".444444...33333333333.",
        ],
        &[INK, RED[0], RED[1], BARK[0], GOLD[0], GOLD[1], GOLD[2]],
    );
    c.outline(INK);
}

/// Sells horses near the east gate: a red beard, a leather apron, and a
/// horseshoe, a carrot and some hay in front of him.
fn tullio(c: &mut Canvas, p: &Pose) {
    rolled_sleeve(c, p, 1, TEAL);
    legs(c, p, NIGHT[1], 2, LEATHER);
    work_clothes(c, p, 6, TEAL, LEATHER);
    bearded_head(c, p, CHESTNUT, BARK);
    layer(c, |c| rolled_sleeve(c, p, 0, TEAL));
    stall(
        c,
        [CHESTNUT, BONE],
        &[
            "...............55.....",
            ".22..22......554455...",
            ".11..22.3...54455545..",
            ".11..22.3377.45554454.",
            ".112.22.77777544554455",
            "..1222..7777.455445544",
        ],
        &[
            INK, STEEL[0], STEEL[1], LEAF[1], GOLD[1], GOLD[2], INK, FIRE[1],
        ],
    );
    c.outline(INK);
}

/// Opens the black market: a wide hat, the face covered up to the eyes, and
/// goods that are better not looked at twice.
fn corvo(c: &mut Canvas, p: &Pose) {
    rolled_sleeve(c, p, 1, DAMASK);
    legs(c, p, NIGHT[0], 2, LEATHER);
    work_clothes(c, p, 5, DAMASK, NIGHT);
    let (x, y) = p.neck;
    let hat = DARK_BARK;
    layer(c, |c| {
        c.stamp(
            (x - 8, y - 16),
            &[
                "......11111......",
                "....112222111....",
                "...11223222111...",
                "...11222222111...",
                "...44444444441...",
                "11222222222222111",
                ".111111111111111.",
                "...155666666651..",
                "...155006660055..",
                "...155006660055..",
                "...8899999999988.",
                "..88999999999988.",
                "...889999999988..",
                "....88899999988..",
                ".....7788888877..",
                "......77777777...",
            ],
            &[
                INK, hat[0], hat[1], hat[2], GOLD[1], SKIN[0], SKIN[1], VIOLET[0], DAMASK[2],
                VIOLET[1],
            ],
        );
        if p.blinking() {
            c.rect((x - 2, y - 8), 2, 1, SKIN[1]);
            c.rect((x + 3, y - 8), 2, 1, SKIN[1]);
        }
    });
    layer(c, |c| rolled_sleeve(c, p, 0, DAMASK));
    stall(
        c,
        [DAMASK, NIGHT],
        &[
            "....33................",
            "....11...........55...",
            "...3113.........5665..",
            "..311223.....2..5665..",
            "..312223...22222.55...",
            "...3333..1111111.44...",
        ],
        &[
            INK, VIOLET[1], VIOLET[2], STEEL[0], GOLD[0], GOLD[1], GOLD[2],
        ],
    );
    c.outline(INK);
}

/// Trail of a swing that ends at the given angle.
pub(crate) fn smear(c: &mut Canvas, p: &Pose, (x, y): Point, angle: i32, reach: i32, ramp: Ramp) {
    let (s, k) = (angle as f32).to_radians().sin_cos();
    let turn = if p.d == 0 { 1. } else { -1. };
    for (width, shade) in [(9, 1), (3, 2)] {
        let arc = |j: i32, inner: bool| {
            let a = j as f32 * 0.18;
            let r = (reach + 3) as f32
                - 0.6 * j as f32
                - if inner {
                    width as f32 * (6 - j) as f32 / 6.
                } else {
                    0.
                };
            (
                x + (r * (k * a.cos() - s * turn * a.sin())).round() as i32,
                y + (r * (s * a.cos() + k * turn * a.sin())).round() as i32,
            )
        };
        let sweep: Vec<_> = (0..=6)
            .map(|j| arc(j, false))
            .chain((0..6).rev().map(|j| arc(j, true)))
            .collect();
        c.poly(&sweep, ramp[shade]);
    }
}

fn bow_angle(p: &Pose) -> i32 {
    if (27..33).contains(&p.f) {
        [80, 28, 0, -28, -52][p.d]
    } else {
        [-199, -213, -19, -22, -25][p.d]
    }
}

fn bow(c: &mut Canvas, p: &Pose, angle: i32, [wood, grip, metal]: [Ramp; 3]) {
    let shooting = (27..33).contains(&p.f);
    let point = turned(p.hands[0], angle);
    let mut panel = |points: &[Point], color| {
        c.poly(
            &points.iter().map(|&(u, v)| point(u, v)).collect::<Vec<_>>(),
            color,
        )
    };
    for side in [-1, 1] {
        panel(
            &[
                (0, 0),
                (-1, side * 5),
                (-5, side * 9),
                (-5, side * 12),
                (-3, side * 9),
                (1, side * 6),
                (1, 0),
            ],
            wood[1],
        );
        panel(
            &[(1, 0), (1, side * 6), (-3, side * 9), (0, side * 5)],
            if wood == LEATHER { metal[1] } else { wood[2] },
        );
    }
    let draw = if shooting && p.f < 31 {
        p.hands[1]
    } else {
        point(-5, 0)
    };
    for side in [-1, 1] {
        c.line(point(-5, side * 11), draw, BONE[1]);
        c.oval(point(-5, side * 11), 1, 1, metal[2]);
        c.oval(point(0, side * 4), 1, 1, grip[2]);
    }
    if shooting && p.f < 31 {
        let n = 13 - (p.f as i32 - 27) * 2;
        let tip = point(n, 0);
        c.line(draw, tip, BONE[2]);
        c.poly(&[tip, point(n - 4, -2), point(n - 4, 2)], STEEL[2]);
    }
}

fn equip(c: &mut Canvas, p: &Pose, kind: usize, tier: usize) {
    let metal = FITTINGS[tier];
    let (x, y) = p.hands[0];
    let shooting = (27..33).contains(&p.f);
    let angle = match kind {
        1 => bow_angle(p),
        _ if shooting => [14, 17, 6, -34, -58][p.d],
        3 if p.f == 21 => [48, -4, -27, -50, -65][p.d],
        2 | 4 if p.f < 14 || (33..40).contains(&p.f) => [-105, -112, -74, -74, -81][p.d] + p.wind,
        _ => p.blade,
    };
    let (s, k) = (angle as f32).to_radians().sin_cos();
    let point = |u: i32, v: i32| {
        (
            x + (u as f32 * k - v as f32 * s).round() as i32,
            y + (u as f32 * s + v as f32 * k).round() as i32,
        )
    };
    if p.f == 17 && kind != 1 {
        smear(
            c,
            p,
            (x, y),
            angle,
            [22, 0, 20, 30, 22, 18, 20, 19, 20, 21][kind],
            if matches!(kind, 3 | 4) { FIRE } else { STEEL },
        );
    }
    if p.f == 24 && matches!(kind, 0 | 3 | 9) {
        let reach = if kind == 3 { 35 } else { 26 };
        c.poly(
            &[point(1, -2), point(reach, 0), point(1, 2)],
            if kind == 3 { FIRE[2] } else { STEEL[2] },
        );
    }
    let mut panel = |points: &[Point], color| {
        c.poly(
            &points.iter().map(|&(u, v)| point(u, v)).collect::<Vec<_>>(),
            color,
        )
    };
    match kind {
        0 => {
            panel(&[(-4, -1), (5, -1), (5, 1), (-4, 1)], LEATHER[1]);
            panel(&[(4, -2), (17, -2), (21, 0), (17, 2), (4, 2)], STEEL[0]);
            panel(&[(5, -2), (17, -2), (21, 0), (6, 0)], STEEL[2]);
            panel(&[(5, 0), (18, 0), (16, 1), (5, 1)], STEEL[1]);
            panel(
                &[
                    (5, -5),
                    (4, -4),
                    (2, 0),
                    (4, 4),
                    (5, 5),
                    (5, 3),
                    (4, 0),
                    (5, -3),
                ],
                metal[0],
            );
            panel(&[(5, -5), (3, 0), (5, 5), (4, 0)], metal[1]);
            c.oval(point(4, 0), 1, 1, metal[2]);
            c.oval(point(-4, 0), 1, 1, metal[1]);
        }
        1 => bow(c, p, angle, [LEATHER, TEAL, metal]),
        2..=4 => {
            let pole = kind == 3;
            let end = if pole { 21 } else { 13 };
            panel(
                &[(-9, -1), (end, -1), (end, 1), (-9, 1)],
                if pole { NIGHT[1] } else { LEATHER[0] },
            );
            panel(
                &[(-8, -1), (end, -1), (end, 0), (-8, 0)],
                if pole { SCALE[1] } else { metal[1] },
            );
            if pole {
                panel(&[(18, -2), (24, -3), (31, 0), (24, 3), (18, 2)], SCALE[0]);
                panel(&[(21, 0), (24, -3), (31, 0), (25, 1)], FIRE[1]);
                panel(&[(20, 0), (24, -1), (31, 0), (24, 1)], FIRE[2]);
                for side in [-1, 1] {
                    panel(
                        &[(20, 0), (19, side * 4), (15, side * 6), (17, side * 3)],
                        FIRE[1],
                    );
                }
                c.oval(point(18, 0), 2, 2, metal[1]);
                c.oval(point(18, 0), 1, 1, RED[1]);
            } else if kind == 4 {
                panel(&[(11, 0), (16, -5), (15, 0), (16, 5)], metal[2]);
                panel(
                    &[(13, 0), (18, -4), (17, -2), (23, 0), (18, 1), (19, 4)],
                    FIRE[0],
                );
                panel(&[(14, 0), (17, -2), (21, 0), (17, 2)], FIRE[1]);
                panel(&[(14, 0), (16, -1), (19, 0), (16, 1)], FIRE[2]);
            } else {
                for side in [-1, 1] {
                    panel(
                        &[
                            (11, 0),
                            (13, side * 4),
                            (18, side * 6),
                            (16, side * 3),
                            (15, 0),
                        ],
                        metal[0],
                    );
                    panel(
                        &[(12, 0), (14, side * 4), (18, side * 6), (16, side * 3)],
                        metal[1],
                    );
                    panel(&[(14, side * 3), (18, side * 6), (17, side * 4)], metal[2]);
                }
                panel(&[(12, 0), (17, -3), (21, 0), (17, 3)], metal[1]);
                panel(&[(14, 0), (17, -2), (20, 0), (17, 2)], HOLY[2]);
                c.oval(point(9, 0), 1, 1, TEAL[2]);
            }
            c.oval(point(-9, 0), 1, 1, metal[1]);
            c.oval(point(3, 0), 1, 1, metal[2]);
        }
        5 => {
            panel(&[(-5, -1), (11, -1), (11, 1), (-5, 1)], LEATHER[1]);
            panel(&[(9, -3), (16, -5), (19, 0), (16, 5), (9, 3)], STEEL[0]);
            panel(&[(9, -3), (15, -5), (18, -2), (10, -1)], STEEL[2]);
            panel(&[(10, 0), (18, -1), (17, 2), (10, 2)], STEEL[1]);
            panel(&[(9, -3), (11, -3), (11, 3), (9, 3)], metal[1]);
            c.oval(point(18, 0), 1, 1, metal[2]);
            c.oval(point(-5, 0), 1, 1, metal[1]);
        }
        6..=8 => {
            // The side of the edge goes first in a swing.
            let side = if p.d == 0 { -1 } else { 1 };
            let end = if kind == 7 { 12 } else { 18 };
            panel(&[(-6, -1), (end, -1), (end, 1), (-6, 1)], BARK[1]);
            panel(&[(-6, -1), (end, -1)], BARK[2]);
            match kind {
                6 => {
                    panel(
                        &[
                            (11, -2 * side),
                            (17, -2 * side),
                            (17, 3 * side),
                            (21, 8 * side),
                            (15, 10 * side),
                            (8, 8 * side),
                            (11, 3 * side),
                        ],
                        metal[1],
                    );
                    panel(
                        &[
                            (11, -2 * side),
                            (13, -2 * side),
                            (13, 3 * side),
                            (9, 7 * side),
                        ],
                        metal[0],
                    );
                    panel(
                        &[
                            (21, 8 * side),
                            (15, 10 * side),
                            (8, 8 * side),
                            (15, 8 * side),
                        ],
                        metal[2],
                    );
                }
                7 => {
                    panel(&[(9, -7), (18, -7), (18, 7), (9, 7)], metal[0]);
                    panel(&[(11, -7), (18, -7), (18, 6), (11, 6)], metal[1]);
                    panel(&[(16, -7), (18, -7), (18, 6), (16, 6)], metal[2]);
                    for edge in [-5, 4] {
                        panel(&[(9, edge), (18, edge)], LEATHER[1]);
                    }
                }
                _ => {
                    for (way, tone) in [(-side, 1), (side, 2)] {
                        panel(
                            &[
                                (19, 0),
                                (18, 5 * way),
                                (12, 11 * way),
                                (14, 5 * way),
                                (14, 0),
                            ],
                            metal[0],
                        );
                        panel(
                            &[(19, 0), (18, 5 * way), (12, 11 * way), (17, 4 * way)],
                            metal[tone],
                        );
                    }
                    panel(&[(13, -2), (20, -2), (20, 2), (13, 2)], LEATHER[1]);
                    panel(&[(18, -2), (20, -2), (20, 1)], LEATHER[2]);
                }
            }
            c.oval(point(-6, 0), 1, 1, LEATHER[1]);
        }
        // The wooden sword: two boards tied together, with a round tip.
        9 => {
            panel(&[(-4, -1), (5, -1), (5, 1), (-4, 1)], DARK_BARK[1]);
            panel(&[(4, -2), (18, -2), (19, 0), (18, 2), (4, 2)], BARK[0]);
            panel(&[(5, -2), (18, -2), (19, 0), (6, 0)], BARK[2]);
            panel(&[(5, 0), (18, 0), (17, 1), (5, 1)], BARK[1]);
            panel(&[(3, -4), (5, -4), (5, 4), (3, 4)], BARK[0]);
            panel(&[(4, -4), (5, -4), (5, 3), (4, 3)], BARK[1]);
            c.oval(point(4, 0), 1, 1, BONE[1]);
        }
        _ => unreachable!(),
    }
}

/// Cuts from a weapon what the body or the fist covers.
fn hide(c: &mut Canvas, p: &Pose) {
    let mut mask = Canvas::new((112, 112), c.anchor);
    if p.behind {
        figure(&mut mask, p, 0);
    } else {
        fist(&mut mask, p.hands[0], 0);
    }
    for (px, cover) in c.image.pixels_mut().zip(mask.image.pixels()) {
        if cover[3] > 0 {
            *px = image::Rgba([0; 4]);
        }
    }
}
