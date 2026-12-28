//! Weapons of `docs/designs/arsenal.md`: in the hand, their icons and those of
//! their spells. Each file has two branches; the last two have the spells of the
//! armor.
use crate::{
    Point,
    characters::Pose,
    icons::Icon,
    paint::Canvas,
    palette::{Color, Ramp},
};

mod ambush;
mod armorer;
mod dawn;
mod forge;
mod runic;
mod steel;
mod tailor;
mod weight;
mod wild;

type Draw = fn(&mut Canvas);

pub struct Weapon {
    /// Name in the game, materials and dots. The second material becomes the
    /// metal of the tier.
    pub icon: Icon,
    /// Degrees of the weapon in this pose, clockwise from the right. Most use
    /// `pose.blade`.
    pub angle: fn(&Pose) -> i32,
    /// The last value is the metal of the tier.
    pub draw: fn(&mut Grip, &Pose, Ramp),
}

pub struct Group {
    pub weapons: &'static [Weapon],
    /// Name in the game, and a painter that fills the cell from 1 to 16.
    pub spells: &'static [(&'static str, Draw)],
}

const GROUPS: [Group; 9] = [
    steel::GROUP,
    weight::GROUP,
    ambush::GROUP,
    forge::GROUP,
    dawn::GROUP,
    wild::GROUP,
    tailor::GROUP,
    armorer::GROUP,
    runic::GROUP,
];

pub fn weapons() -> impl Iterator<Item = &'static Weapon> {
    GROUPS.iter().flat_map(|group| group.weapons)
}

pub fn spells() -> impl Iterator<Item = &'static (&'static str, Draw)> {
    GROUPS.iter().flat_map(|group| group.spells)
}

/// Canvas seen from the hand: `u` goes from the fist to the tip, `v` across.
pub struct Grip<'a> {
    pub c: &'a mut Canvas,
    pub at: Point,
    pub angle: i32,
}

impl Grip<'_> {
    pub fn point(&self, (u, v): Point) -> Point {
        let (s, k) = (self.angle as f32).to_radians().sin_cos();
        (
            self.at.0 + (u as f32 * k - v as f32 * s).round() as i32,
            self.at.1 + (u as f32 * s + v as f32 * k).round() as i32,
        )
    }

    pub fn panel(&mut self, points: &[Point], color: Color) {
        let points: Vec<_> = points.iter().map(|&point| self.point(point)).collect();
        self.c.poly(&points, color);
    }

    pub fn dot(&mut self, at: Point, radius: i32, color: Color) {
        let at = self.point(at);
        self.c.oval(at, radius, radius, color);
    }

    pub fn line(&mut self, from: Point, to: Point, color: Color) {
        let (from, to) = (self.point(from), self.point(to));
        self.c.line(from, to, color);
    }
}

pub fn draw(c: &mut Canvas, pose: &Pose, index: usize, metal: Ramp) {
    let weapon = weapons().nth(index).expect("one for each name");
    let mut grip = Grip {
        c,
        at: pose.hands[0],
        angle: (weapon.angle)(pose),
    };
    (weapon.draw)(&mut grip, pose, metal);
}
