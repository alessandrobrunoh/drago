//! What every effect needs to appear on the ground.

use std::f32::consts::TAU;

use bevy::{ecs::system::SystemParam, prelude::*};

use super::{
    Animation, FLIGHT_HEIGHT, FLIGHT_SPEED, Particle, Projectile, RuneMark, VisualRng, WAVE_FRAMES,
};
use crate::{
    combat::{
        definition::{Delivery, Look, Shape, Side, Targeting},
        shapes::Area,
        spells::SpellId,
    },
    items::catalog::Rune,
    render::{
        atlas::{Atlas, Frame, Sheet, rune_icon},
        frames,
    },
    state::AppState,
    world::{
        grid::Map,
        iso::{LAYER_EFFECT, LAYER_GROUND_SIGNAL},
    },
};

/// Only instant unit hits need a cosmetic delay. Real missiles already flew.
pub fn flight_time(spell: SpellId, from: Vec2, to: Vec2) -> f32 {
    let def = spell.def();
    let flies = def.delivery == Delivery::Area
        && matches!(
            def.look,
            Look::Arrow | Look::Light | Look::Dark | Look::Leaf
        )
        && def.targeting == Targeting::Unit(Side::Hostile);
    if flies {
        from.distance(to) / FLIGHT_SPEED
    } else {
        0.0
    }
}

/// Creates particles and animations.
#[derive(SystemParam)]
pub(super) struct Stage<'w, 's> {
    pub(super) commands: Commands<'w, 's>,
    pub(super) atlas: Res<'w, Atlas>,
    pub(super) map: Res<'w, Map>,
    pub(super) rng: Local<'s, VisualRng>,
    budget: ResMut<'w, Budget>,
}

#[derive(Resource, Default)]
pub(super) struct Budget {
    particles: usize,
    animations: usize,
}

pub(super) fn count_effects(
    particles: Query<(), With<Particle>>,
    animations: Query<(), With<Animation>>,
    mut budget: ResMut<Budget>,
) {
    budget.particles = particles.iter().len();
    budget.animations = animations.iter().len();
}

impl Stage<'_, '_> {
    /// Random value between two limits.
    pub(super) fn between(&mut self, low: f32, high: f32) -> f32 {
        low + (high - low) * self.rng.0.unit()
    }

    pub(super) fn direction(&mut self) -> Vec2 {
        Vec2::from_angle(self.rng.0.unit() * TAU)
    }

    /// Plays an animation after a delay, in seconds.
    pub(super) fn play(
        &mut self,
        frames: &'static [Frame],
        at: Vec2,
        layer: f32,
        life: f32,
        delay: f32,
    ) {
        let transform = Transform::from_translation(at.round().extend(layer));
        self.animate(frames, transform, life, delay);
    }

    /// Like [`Self::play`], for pictures that are not in their own size.
    pub(super) fn animate(
        &mut self,
        frames: &'static [Frame],
        transform: Transform,
        life: f32,
        delay: f32,
    ) {
        if self.budget.animations >= 256 {
            return;
        }
        self.budget.animations += 1;
        self.commands.spawn((
            Animation {
                frames,
                age: -delay,
                life,
            },
            self.atlas.sprite(Sheet::Effects, &frames[0]),
            transform,
            Visibility::Hidden,
            DespawnOnExit(AppState::Playing),
        ));
    }

    /// A ring that opens on the ground up to the radius of the spell.
    pub(super) fn wave(&mut self, look: Look, at: Vec2, radius: f32) {
        let row = match look {
            Look::Rage => 1,
            Look::Frost => 2,
            Look::Light | Look::Leaf => 3,
            _ => 0,
        };
        let transform = Transform::from_translation(at.round().extend(LAYER_GROUND_SIGNAL + 2.0))
            .with_scale(Vec3::splat(radius / WAVE_FRAMES));
        self.animate(&frames::SHOCKWAVES[row], transform, 0.42, 0.0);
    }

    pub(super) fn emit(&mut self, look: Look, at: Vec2, velocity: Vec2, pull: f32, life: f32) {
        // Not all born at the same moment, or they would look like one object.
        let wait = self.between(0.0, 0.08);
        self.spawn(Particle {
            at,
            velocity,
            pull,
            age: -wait,
            life,
            frames: &frames::SPARKS[effect_row(look)],
        });
    }

    pub(super) fn spawn(&mut self, particle: Particle) {
        if self.budget.particles >= 512 {
            return;
        }
        self.budget.particles += 1;
        self.commands.spawn((
            self.atlas.sprite(Sheet::Effects, &particle.frames[0]),
            Transform::from_translation(particle.at.round().extend(LAYER_EFFECT)),
            particle,
            Visibility::Hidden,
            DespawnOnExit(AppState::Playing),
        ));
    }

    /// Rune identity is an accent, not a second telegraph: the fixed geometry
    /// stays in the spell's `Area`, with this sigil layered at its center.
    pub(super) fn rune_mark(&mut self, rune: Rune, at: Vec2, life: f32) {
        self.commands.spawn((
            RuneMark {
                rune,
                age: 0.0,
                life,
            },
            self.atlas.sprite(Sheet::Runes, rune_icon(rune)),
            Transform::from_translation(at.round().extend(LAYER_GROUND_SIGNAL + 3.0))
                .with_scale(Vec3::splat(0.45)),
            DespawnOnExit(AppState::Playing),
        ));
    }

    /// Particles going up around a character.
    pub(super) fn rise(&mut self, look: Look, feet: Vec2, count: usize) {
        for _ in 0..count {
            let shift = Vec2::new(self.between(-10.0, 10.0), self.between(-2.0, 17.0));
            let speed = Vec2::new(self.between(-4.0, 4.0), self.between(14.0, 42.0));
            let life = self.between(0.4, 0.8);
            self.emit(look, feet + shift, speed, 0.0, life);
        }
    }

    /// Particles thrown out of a point, flattened by the point of view.
    pub(super) fn burst(&mut self, look: Look, at: Vec2, count: usize, force: f32) {
        for _ in 0..count {
            let speed = self.direction() * self.between(0.3, 1.0) * force * Vec2::new(1.0, 0.6);
            let lift = Vec2::new(0.0, self.between(0.1, 0.6) * force);
            let life = self.between(0.25, 0.55);
            self.emit(look, at, speed + lift, -force * 2.2, life);
        }
    }

    /// The flash of a blow on someone.
    pub(super) fn hit(&mut self, look: Look, at: Vec2, delay: f32) {
        let frames = &frames::IMPACTS[effect_row(look)];
        self.play(frames, at, LAYER_EFFECT + 1.0, 0.25, delay);
    }

    /// Random point of an area on the ground.
    pub(super) fn point_in(&mut self, area: &Area) -> Vec2 {
        let part = self.rng.0.unit();
        match area.shape {
            Shape::Unit | Shape::Contact => area.origin,
            Shape::Wall { length, width } => {
                area.origin
                    + area.direction.perp() * length * (part - 0.5)
                    + area.direction * width * (self.rng.0.unit() - 0.5)
            }
            Shape::Circle { radius } => area.origin + self.direction() * radius * part.sqrt(),
            Shape::Cone { length, angle } => {
                let turn = (self.rng.0.unit() - 0.5) * angle.to_radians();
                area.origin + Vec2::from_angle(turn).rotate(area.direction) * length * part.sqrt()
            }
            Shape::Line { length, width } | Shape::Path { length, width } => {
                let aside = (self.rng.0.unit() - 0.5) * width;
                area.origin + area.direction * length * part + area.direction.perp() * aside
            }
        }
    }

    pub(super) fn fly(&mut self, look: Look, from: Vec2, to: Vec2, limit: f32) {
        let lift = Vec2::new(0.0, FLIGHT_HEIGHT);
        let (from, to) = (from + lift, to + lift);
        let way = to - from;
        let frame = &flight_frames(look, way)[0];
        self.commands.spawn((
            Projectile {
                from,
                to,
                age: 0.0,
                life: (way.length() / FLIGHT_SPEED).max(0.03).min(limit),
                look,
            },
            self.atlas.sprite(Sheet::Effects, frame),
            Transform::from_translation(from.round().extend(LAYER_EFFECT + 1.0)),
            DespawnOnExit(AppState::Playing),
        ));
    }
}

pub(super) fn flight_frames(look: Look, way: Vec2) -> &'static [Frame] {
    if look == Look::Arrow {
        let index = arrow_frame(way);
        &frames::ARROWS[0][index..=index]
    } else {
        orb(look)
    }
}

// Leaf borrows the golden pollen of Light on the eight-row sheet.
pub(super) fn effect_row(look: Look) -> usize {
    match look {
        Look::Leaf => Look::Light as usize,
        _ => look as usize,
    }
}

pub(super) fn orb(look: Look) -> &'static [Frame] {
    if look == Look::Frost {
        return &frames::SPARKS[Look::Frost as usize];
    }
    &frames::ORBS[match look {
        Look::Dark => 1,
        Look::Fire => 2,
        Look::Leaf | Look::Light => 0,
        _ => 0,
    }]
}

/// Frames go clockwise from the right; on the screen Y points up.
pub(super) fn arrow_frame(way: Vec2) -> usize {
    let turns = -way.to_angle() / TAU;
    (turns * 16.0).round().rem_euclid(16.0) as usize
}

/// The six frames of a swing towards a direction on the ground.
pub(super) fn swing(spell: SpellId, direction: Vec2) -> &'static [Frame] {
    let row = usize::from(matches!(spell, SpellId::Claw | SpellId::CubClaw));
    let turn = (direction.to_angle() / TAU * 16.0).round().rem_euclid(16.0) as usize;
    &frames::SWINGS[row][turn * 6..][..6]
}
