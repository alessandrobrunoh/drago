//! What every effect needs to appear in the scene. Lengths are in metres, and one
//! metre is one tile.

use std::f32::consts::TAU;

use bevy::{ecs::system::SystemParam, prelude::*};

use super::{
    brush::{Blade, Brush, CHEST},
    live,
    swarm::{Act, Chunk, Mote, Swarm},
};
use crate::{
    combat::{
        definition::{Delivery, Look, Shape, Side, Targeting},
        shapes::Area,
        spells::SpellId,
    },
    render::scene::{effects::Canvas, stand},
    world::{grid::Map, random::Rng},
};

/// Metres in a second of what flies only to be seen.
const FLIGHT_SPEED: f32 = 26.0;
/// Seconds a blade takes to pass, with the light it leaves behind.
const CUT_TIME: f32 = 0.3;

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

pub(super) struct VisualRng(Rng);

impl Default for VisualRng {
    fn default() -> Self {
        Self(Rng::new(0x51AE))
    }
}

/// Gives birth to sparks, stones and drawings.
#[derive(SystemParam)]
pub(super) struct Stage<'w, 's> {
    pub(super) swarm: ResMut<'w, Swarm>,
    pub(super) map: Res<'w, Map>,
    canvas: Res<'w, Canvas>,
    rng: Local<'s, VisualRng>,
    /// Seconds before what is added now is seen.
    wait: Local<'s, f32>,
}

impl Stage<'_, '_> {
    /// Random value between two limits.
    pub(super) fn between(&mut self, low: f32, high: f32) -> f32 {
        low + (high - low) * self.rng.0.unit()
    }

    pub(super) fn direction(&mut self) -> Vec2 {
        Vec2::from_angle(self.rng.0.unit() * TAU)
    }

    pub(super) fn stand(&self, ground: Vec2) -> Vec3 {
        stand(&self.map, ground)
    }

    pub(super) fn chest(&self, ground: Vec2) -> Vec3 {
        self.stand(ground) + Vec3::Y * CHEST
    }

    pub(super) fn sees(&self, ground: Vec2, reach: f32) -> bool {
        self.canvas.sees(self.stand(ground), reach)
    }

    /// How many of some pieces there is room for.
    pub(super) fn room(&self, count: usize) -> usize {
        (count as f32 * self.swarm.share()).ceil() as usize
    }

    /// Does something that will be seen only after some seconds.
    pub(super) fn after(&mut self, seconds: f32, act: impl FnOnce(&mut Self)) {
        *self.wait += seconds;
        act(self);
        *self.wait -= seconds;
    }

    pub(super) fn add_mote(&mut self, mote: Mote) {
        if self.canvas.sees(mote.at, 2.0) {
            let age = mote.age - *self.wait;
            self.swarm.add_mote(Mote { age, ..mote });
        }
    }

    pub(super) fn add_chunk(&mut self, chunk: Chunk) {
        if self.canvas.sees(chunk.at, 2.0) {
            let age = chunk.age - *self.wait;
            self.swarm.add_chunk(Chunk { age, ..chunk });
        }
    }

    /// A drawing that stays where it is.
    pub(super) fn act(
        &mut self,
        at: Vec2,
        life: f32,
        draw: impl Fn(&mut Brush, Vec2, f32) + Send + Sync + 'static,
    ) {
        self.swarm.add_act(Act {
            at,
            owner: None,
            age: -*self.wait,
            life,
            draw: Box::new(draw),
        });
    }

    /// A drawing that follows somebody.
    pub(super) fn act_on(
        &mut self,
        owner: Entity,
        at: Vec2,
        life: f32,
        draw: impl Fn(&mut Brush, Vec2, f32) + Send + Sync + 'static,
    ) {
        self.swarm.add_act(Act {
            at,
            owner: Some(owner),
            age: -*self.wait,
            life,
            draw: Box::new(draw),
        });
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

    /// The way of the blade of somebody, that goes with them.
    pub(super) fn cut(&mut self, look: Look, owner: Entity, at: Vec2, blade: Blade) {
        self.shed(look, at, blade);
        self.act_on(owner, at, CUT_TIME, move |brush, at, part| {
            let middle = brush.stand(at) + Vec3::Y * CHEST * 0.85;
            brush.cut(look, middle, blade, part);
        });
    }

    /// Something thrown at somebody, that bursts when it arrives.
    pub(super) fn fly(&mut self, look: Look, from: Vec2, to: Vec2, limit: f32) {
        let life = (from.distance(to) / FLIGHT_SPEED).max(0.03).min(limit);
        let way = (to - from).normalize_or(Vec2::X);
        let (from, to) = (self.chest(from), self.chest(to));
        self.act(Vec2::ZERO, life, move |brush, _, part| {
            let at = from.lerp(to, part);
            if look == Look::Arrow {
                live::arrow(brush, None, at, way, 1.0);
            } else {
                live::orb(brush, look, at, way, 0.8, part * life);
            }
        });
        self.after(life, |stage| stage.hit(look, to));
    }
}
