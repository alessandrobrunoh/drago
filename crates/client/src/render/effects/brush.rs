//! What the effects are made of, painted at once on the canvas of the scene:
//! flames, beams, slabs, cuts. All that is here is told by numbers only, so the
//! same moment always looks the same.

use std::f32::consts::{PI, TAU};

use bevy::prelude::*;

use crate::{
    combat::definition::Look,
    items::catalog::Rune,
    render::scene::{
        effects::{Canvas, Dab, forms::Form, sign, strokes::Stroke},
        stand, turned,
    },
    world::grid::Map,
};

/// Metres from the ground to the chest of a person.
pub(super) const CHEST: f32 = 0.95;
/// Towards the top of the screen, on the ground.
pub(super) const AWAY: Vec2 = Vec2::splat(-std::f32::consts::FRAC_1_SQRT_2);

/// A number from 0 to 1 that depends only on another one.
pub(super) fn chance(index: usize, salt: f32) -> f32 {
    ((index as f32 * 12.9898 + salt * 78.233 + 1.37).sin() * 43_758.547)
        .rem_euclid(1.0)
        .clamp(0.0, 1.0)
}

/// Grows from 0 to 1 in the first part of a life and goes back in the last one.
pub(super) fn swell(part: f32, up: f32, down: f32) -> f32 {
    let grown = (part / up).clamp(0.0, 1.0);
    let left = ((1.0 - part) / down).clamp(0.0, 1.0);
    // It comes out fast and stops softly.
    (1.0 - (1.0 - grown).powi(3)) * left * left * (3.0 - 2.0 * left)
}

/// Points that fill a circle of radius one evenly, always the same.
pub(super) fn scattered(count: usize) -> impl Iterator<Item = (usize, Vec2)> {
    const SCATTER: f32 = 2.4;
    (0..count).map(move |index| {
        let away = ((index as f32 + 0.5) / count as f32).sqrt();
        (index, Vec2::from_angle(index as f32 * SCATTER) * away)
    })
}

/// Directions around a point, with their number.
pub(super) fn around(count: usize, turn: f32) -> impl Iterator<Item = (usize, Vec2)> {
    (0..count).map(move |index| {
        let angle = index as f32 / count as f32 * TAU + turn;
        (index, Vec2::from_angle(angle))
    })
}

/// A direction of the ground in the scene.
pub(super) fn level(way: Vec2) -> Vec3 {
    Vec3::new(way.x, 0.0, way.y)
}

/// How much its solid pieces shine.
pub(super) fn shine_of(look: Look) -> f32 {
    match look {
        Look::Fire | Look::Light => 1.0,
        Look::Arcane => 0.75,
        Look::Frost => 0.45,
        Look::Leaf | Look::Rage | Look::Dark => 0.4,
        Look::Slash => 0.15,
        Look::Stone | Look::Arrow => 0.0,
    }
}

pub(super) fn look_of(rune: Rune) -> Look {
    match rune {
        Rune::Fire => Look::Fire,
        Rune::Stone => Look::Stone,
        Rune::Holy => Look::Light,
        Rune::Arcane => Look::Arcane,
    }
}

/// Where to paint, and when.
pub(super) struct Brush<'a> {
    pub(super) canvas: &'a mut Canvas,
    pub(super) map: &'a Map,
    /// Seconds of the game.
    pub(super) now: f32,
}

impl Brush<'_> {
    pub(super) fn stand(&self, ground: Vec2) -> Vec3 {
        stand(self.map, ground)
    }

    /// Where something that flies over a point is. It takes the average height of
    /// the ground along its way, or it would jump over every cliff.
    pub(super) fn aloft(&self, ground: Vec2, way: Vec2) -> Vec3 {
        let steps = [-1.0, -0.5, 0.0, 0.5, 1.0];
        let height = steps
            .map(|step| self.stand(ground + way * step).y)
            .iter()
            .sum::<f32>()
            / steps.len() as f32;
        Vec3::new(ground.x, height + CHEST, ground.y)
    }

    /// A picture that looks at the camera, in front of the ground it touches.
    pub(super) fn face(&mut self, dab: Dab, at: Vec3, half: f32, turn: f32) {
        self.canvas
            .face(dab.pull(half * 0.9), at, Vec2::splat(half), turn);
    }

    /// Lies on the ground and looks towards the top of the screen.
    pub(super) fn lay(&mut self, dab: Dab, ground: Vec2, half: f32, turn: f32) {
        let way = Vec2::from_angle(turn).rotate(AWAY);
        self.canvas.carpet(
            dab.pull(dab.pull.max(0.1)),
            self.map,
            ground,
            Vec2::splat(half),
            way,
        );
    }

    /// The sign of a rune, written on the ground.
    pub(super) fn sigil(&mut self, rune: Rune, ground: Vec2, half: f32, turn: f32, dab: Dab) {
        let dab = Dab {
            stroke: Stroke::Sigil,
            look: look_of(rune),
            measure: sign(rune),
            ..dab
        };
        self.lay(dab, ground, half, turn);
    }

    /// What covers the ground of an area: burnt earth, light or mist.
    pub(super) fn pool(&mut self, look: Look, ground: Vec2, radius: f32, alpha: f32) {
        self.canvas.pool(look, self.map, ground, radius, alpha);
    }

    /// The light that something throws on the ground around it. Dust throws none.
    pub(super) fn shine(&mut self, look: Look, ground: Vec2, radius: f32, alpha: f32) {
        if shine_of(look) > 0.0 && alpha > 0.0 {
            let dab = Dab::new(Stroke::Light, look).seed(radius).alpha(alpha);
            self.lay(dab, ground, radius, 0.0);
        }
    }

    /// A ball of fire, or of light, in the air.
    pub(super) fn blaze(&mut self, look: Look, at: Vec3, half: f32, seed: f32) {
        let dab = Dab::new(Stroke::Blaze, look).seed(seed);
        self.canvas.face(dab.pull(half), at, Vec2::splat(half), 0.0);
    }

    /// A flame that starts from its foot.
    pub(super) fn flame(&mut self, look: Look, foot: Vec3, tall: f32, seed: f32, age: f32) {
        let dab = Dab::new(Stroke::Flame, look).seed(seed).age(age).pull(0.12);
        self.canvas.upright(dab, foot, tall * 0.4, tall);
    }

    pub(super) fn beam(&mut self, look: Look, foot: Vec3, half: f32, tall: f32, alpha: f32) {
        let dab = Dab::new(Stroke::Beam, look).alpha(alpha).pull(0.05);
        self.canvas.upright(dab, foot, half, tall);
    }

    /// The tail of what comes from `from` and is now at `to`.
    pub(super) fn tail(&mut self, look: Look, from: Vec3, to: Vec3, half: f32, alpha: f32) {
        let dab = Dab::new(Stroke::Wisp, look).seed(half * 3.7).alpha(alpha);
        self.canvas
            .ribbon(dab, &[from, from.lerp(to, 0.5), to], |_| half);
    }

    pub(super) fn solid(&mut self, form: Form, look: Look, place: Transform, gone: f32) {
        self.canvas.solid(form, look, place, shine_of(look), gone);
    }

    /// A piece that comes out of the ground, all out when `up` is 1. It leans
    /// towards `lean`, by as many radians as that is long.
    pub(super) fn sprout(
        &mut self,
        (form, look): (Form, Look),
        ground: Vec2,
        lean: Vec2,
        size: Vec3,
        up: f32,
    ) {
        if up <= 0.0 {
            return;
        }
        let foot = self.stand(ground) - Vec3::Y * size.y * 1.05 * (1.0 - up);
        let heading = if lean == Vec2::ZERO {
            chance((ground.x * 31.0) as usize, ground.y) * TAU
        } else {
            lean.to_angle()
        };
        let place = Transform::from_translation(foot)
            .with_rotation(turned(heading) * Quat::from_rotation_x(lean.length()))
            .with_scale(size);
        self.solid(form, look, place, 0.0);
    }

    /// The matter of a look that breaks out of the ground at a point and goes
    /// back: a flame, a spike of stone, a ray, some crystals.
    pub(super) fn eruption(
        &mut self,
        look: Look,
        ground: Vec2,
        lean: Vec2,
        size: f32,
        (seed, part): (f32, f32),
    ) {
        if !(0.0..1.0).contains(&part) {
            return;
        }
        match look {
            Look::Fire | Look::Rage | Look::Dark => {
                let up = swell(part, 0.18, 0.6);
                let foot = self.stand(ground);
                let tall = size * (0.6 + 1.1 * up);
                self.flame(look, foot, tall, seed, part * 0.85);
            }
            // Plain steel only breaks the ground.
            Look::Stone | Look::Slash | Look::Arrow => {
                let look = Look::Stone;
                let up = swell(part, 0.13, 0.3);
                let form = if seed > 0.62 { Form::Slab } else { Form::Spike };
                let wide = size * (0.75 + 0.35 * seed);
                // Low enough to leave the heads of who is behind.
                let tall = size * (0.6 + 0.4 * (seed * 7.0).fract());
                self.sprout((form, look), ground, lean, Vec3::new(wide, tall, wide), up);
            }
            Look::Arcane | Look::Frost => {
                let up = swell(part, 0.2, 0.22);
                let tall = size * (0.7 + 0.5 * seed);
                let size = Vec3::new(size * 0.85, tall, size * 0.85);
                self.sprout((Form::Cluster, look), ground, lean, size, up);
            }
            Look::Light | Look::Leaf => {
                let alpha = swell(part, 0.15, 0.7);
                let foot = self.stand(ground);
                let tall = size * (1.8 + 0.9 * seed) * (0.5 + 0.5 * alpha);
                self.beam(look, foot, size * 0.24, tall, alpha * 0.9);
            }
        }
    }

    /// The way of a blade that opens in front of somebody. `side` says from which
    /// side it comes, and `tilt` how much it goes up while it passes.
    pub(super) fn cut(&mut self, look: Look, middle: Vec3, blade: Blade, age: f32) {
        let Blade {
            way,
            reach,
            angle,
            side,
            tilt,
        } = blade;
        let ahead = level(way);
        let aside = level(way.perp()) * side * tilt.cos() + Vec3::Y * tilt.sin();
        self.shine(
            look,
            middle.xz() + way * reach * 0.55,
            reach * 0.85,
            0.6 * (1.0 - age),
        );
        let dab = Dab::new(Stroke::Cut, look)
            .seed(reach * 0.37 + side * 0.21)
            .age(age)
            .pull(0.35);
        self.canvas.sweep(
            dab,
            middle,
            [ahead, aside],
            [-angle / 2.0, angle / 2.0],
            [reach * 0.28, reach],
        );
    }

    /// A blade that comes down in front, from over the head to the ground.
    pub(super) fn chop(&mut self, look: Look, middle: Vec3, way: Vec2, reach: f32, age: f32) {
        let ahead = level(way);
        // Not quite upright, or from some sides it would only be a line.
        let up = (Vec3::Y + level(way.perp()) * 0.35).normalize();
        self.shine(
            look,
            middle.xz() + way * reach * 0.8,
            reach * 0.6,
            0.7 * (1.0 - age),
        );
        let dab = Dab::new(Stroke::Cut, look).seed(reach).age(age).pull(0.35);
        self.canvas.sweep(
            dab,
            middle,
            [ahead, up],
            [PI * 0.72, -0.28],
            [reach * 0.3, reach],
        );
    }
}

/// How a blade goes.
#[derive(Clone, Copy, Debug)]
pub(super) struct Blade {
    pub(super) way: Vec2,
    pub(super) reach: f32,
    pub(super) angle: f32,
    pub(super) side: f32,
    pub(super) tilt: f32,
}

impl Blade {
    pub(super) fn new(way: Vec2, reach: f32, angle: f32) -> Self {
        Self {
            way,
            reach,
            angle,
            side: 1.0,
            tilt: 0.0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_swells_starts_and_ends_at_nothing() {
        assert_eq!(swell(0.0, 0.2, 0.3), 0.0);
        assert_eq!(swell(1.0, 0.2, 0.3), 0.0);
        assert_eq!(swell(0.5, 0.2, 0.3), 1.0);
    }

    #[test]
    fn chances_are_spread_over_the_whole_scale() {
        let all: Vec<f32> = (0..200).map(|index| chance(index, 0.4)).collect();
        assert!(all.iter().all(|it| (0.0..=1.0).contains(it)));
        let middle = all.iter().sum::<f32>() / 200.0;
        assert!((0.4..0.6).contains(&middle), "{middle}");
    }
}
