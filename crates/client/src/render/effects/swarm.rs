//! What is born with a blow and lives for a moment: sparks, stones that fall,
//! and drawings with a beginning and an end. They are plain numbers in three
//! lists, not entities: a battle makes thousands of them.

use std::f32::consts::TAU;

use bevy::{platform::collections::HashMap, prelude::*};

use super::brush::Brush;
use crate::{
    combat::{definition::Look, spells::SpellId},
    render::{
        Drawn,
        scene::{
            effects::{Canvas, Dab, across, forms::Form, strokes::Stroke, upwards},
            stand,
        },
    },
    world::grid::Map,
};

/// Enough for twenty against twenty: with more, nobody would see the fight.
const MOST_MOTES: usize = 900;
const MOST_CHUNKS: usize = 160;
const MOST_ACTS: usize = 320;

/// How a mote is turned.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Way {
    /// Towards the camera, with a turn of its own.
    Facing,
    /// Along its movement.
    Along,
}

/// A stroke that moves.
#[derive(Clone, Copy, Debug)]
pub(super) struct Mote {
    pub(super) dab: Dab,
    pub(super) at: Vec3,
    pub(super) velocity: Vec3,
    /// Change of the vertical speed, negative to fall.
    pub(super) pull: f32,
    /// How fast the air stops it.
    pub(super) drag: f32,
    /// Negative until it is born.
    pub(super) age: f32,
    pub(super) life: f32,
    /// Half of its size, when it is born and when it dies.
    pub(super) size: [f32; 2],
    /// Width of what goes along its movement, for a length of one.
    pub(super) slim: f32,
    pub(super) turn: f32,
    pub(super) spin: f32,
    pub(super) way: Way,
}

impl Mote {
    pub(super) fn new(stroke: Stroke, look: Look, at: Vec3, life: f32) -> Self {
        Self {
            dab: Dab::new(stroke, look),
            at,
            velocity: Vec3::ZERO,
            pull: 0.0,
            drag: 0.0,
            age: 0.0,
            life,
            size: [0.2, 0.2],
            slim: 1.0,
            turn: 0.0,
            spin: 0.0,
            way: Way::Facing,
        }
    }

    fn paint(&self, canvas: &mut Canvas) {
        let part = self.age / self.life;
        let half = self.size[0] + (self.size[1] - self.size[0]) * (1.0 - (1.0 - part).powi(2));
        // It gets thinner only at the end, and smoke goes out by itself.
        let left = if self.dab.stroke == Stroke::Smoke {
            1.0
        } else {
            ((1.0 - part) * 3.0).min(1.0)
        };
        let dab = self
            .dab
            .age(part)
            .alpha(self.dab.alpha * left)
            .pull(self.dab.pull.max(half * 0.9));
        match self.way {
            Way::Facing => canvas.face(dab, self.at, Vec2::splat(half), self.turn),
            Way::Along => {
                let seen = Vec2::new(self.velocity.dot(across()), self.velocity.dot(upwards()));
                let size = Vec2::new(half, half * self.slim);
                canvas.face(dab, self.at, size, seen.to_angle());
            }
        }
    }
}

/// A solid piece that is thrown and falls.
#[derive(Clone, Copy, Debug)]
pub(super) struct Chunk {
    pub(super) form: Form,
    pub(super) look: Look,
    pub(super) at: Vec3,
    pub(super) velocity: Vec3,
    pub(super) pull: f32,
    pub(super) age: f32,
    pub(super) life: f32,
    pub(super) size: f32,
    pub(super) shine: f32,
    pub(super) turn: Quat,
    /// Turns in a second, around an axis.
    pub(super) spin: Vec3,
}

/// Paints a drawing at a point of the ground, at a moment from 0 to 1.
type Drawing = Box<dyn Fn(&mut Brush, Vec2, f32) + Send + Sync>;

/// A drawing that lasts for a while. It can follow somebody.
pub(super) struct Act {
    pub(super) at: Vec2,
    pub(super) owner: Option<Entity>,
    pub(super) age: f32,
    pub(super) life: f32,
    pub(super) draw: Drawing,
}

#[derive(Resource, Default)]
pub(super) struct Swarm {
    motes: Vec<Mote>,
    chunks: Vec<Chunk>,
    acts: Vec<Act>,
    /// When somebody did something last, and how many times in a row.
    beats: HashMap<(Entity, SpellId), (f32, usize)>,
    now: f32,
}

impl Swarm {
    pub(super) fn add_mote(&mut self, mote: Mote) {
        if self.motes.len() < MOST_MOTES {
            self.motes.push(mote);
        }
    }

    pub(super) fn add_chunk(&mut self, chunk: Chunk) {
        if self.chunks.len() < MOST_CHUNKS {
            self.chunks.push(chunk);
        }
    }

    pub(super) fn add_act(&mut self, act: Act) {
        if self.acts.len() < MOST_ACTS {
            self.acts.push(act);
        }
    }

    /// Fewer pieces for each spell when there are many: in a crowd the shapes
    /// matter, not the sparks.
    pub(super) fn share(&self) -> f32 {
        let part = |count: usize, most: usize| count as f32 / most as f32;
        let crowd = part(self.motes.len(), MOST_MOTES).max(part(self.chunks.len(), MOST_CHUNKS));
        (1.15 - crowd * 1.4).clamp(0.25, 1.0)
    }

    /// Counts the steps of the same spell that come one after the other, from 0.
    pub(super) fn beat(&mut self, caster: Entity, spell: SpellId, within: f32) -> usize {
        let now = self.now;
        let beat = self
            .beats
            .entry((caster, spell))
            .and_modify(|(last, count)| {
                *count = if now - *last < within { *count + 1 } else { 0 };
                *last = now;
            })
            .or_insert((now, 0));
        beat.1
    }

    #[cfg(test)]
    pub(super) fn len(&self) -> usize {
        self.motes.len() + self.chunks.len() + self.acts.len()
    }
}

/// Moves everything and paints it.
pub(super) fn stir(
    time: Res<Time>,
    map: Res<Map>,
    people: Query<&Drawn>,
    mut swarm: ResMut<Swarm>,
    mut canvas: ResMut<Canvas>,
) {
    let seconds = time.delta_secs();
    let now = time.elapsed_secs();
    let swarm = &mut *swarm;
    swarm.now = now;
    // Spells are never kept for longer than a few seconds in a row.
    swarm.beats.retain(|_, (last, _)| now - *last < 10.0);

    let mut brush = Brush {
        canvas: &mut canvas,
        map: &map,
        now,
    };
    swarm.acts.retain_mut(|act| {
        act.age += seconds;
        if act.age < 0.0 {
            return true;
        }
        if act.age >= act.life {
            return false;
        }
        if let Some(drawn) = act.owner.and_then(|owner| people.get(owner).ok()) {
            act.at = drawn.0;
        }
        (act.draw)(&mut brush, act.at, act.age / act.life);
        true
    });
    swarm.motes.retain_mut(|mote| {
        mote.age += seconds;
        if mote.age < 0.0 {
            return true;
        }
        if mote.age >= mote.life {
            return false;
        }
        mote.velocity *= (-mote.drag * seconds).exp();
        mote.velocity.y += mote.pull * seconds;
        mote.at += mote.velocity * seconds;
        mote.turn += mote.spin * seconds;
        mote.paint(&mut canvas);
        true
    });
    swarm.chunks.retain_mut(|chunk| {
        chunk.age += seconds;
        if chunk.age < 0.0 {
            return true;
        }
        if chunk.age >= chunk.life {
            return false;
        }
        chunk.velocity.y += chunk.pull * seconds;
        chunk.at += chunk.velocity * seconds;
        let floor = stand(&map, Vec2::new(chunk.at.x, chunk.at.z)).y + chunk.size * 0.25;
        if chunk.at.y < floor {
            // It bounces a little and stops.
            chunk.at.y = floor;
            chunk.velocity *= Vec3::new(0.45, -0.32, 0.45);
            chunk.spin *= 0.4;
        }
        let turn = Quat::from_scaled_axis(chunk.spin * TAU * seconds);
        chunk.turn = (turn * chunk.turn).normalize();
        let part = chunk.age / chunk.life;
        let place = Transform {
            translation: chunk.at,
            rotation: chunk.turn,
            scale: Vec3::splat(chunk.size),
        };
        let gone = ((part - 0.7) / 0.3).max(0.0);
        canvas.solid(chunk.form, chunk.look, place, chunk.shine, gone);
        true
    });
}

pub(super) fn sweep_away(mut swarm: ResMut<Swarm>) {
    *swarm = Swarm::default();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn steps_in_a_row_are_counted() {
        let mut swarm = Swarm::default();
        let (one, other) = (Entity::from_raw_u32(1).unwrap(), Entity::PLACEHOLDER);
        assert_eq!(swarm.beat(one, SpellId::RunicGrip, 0.6), 0);
        swarm.now = 0.3;
        assert_eq!(swarm.beat(one, SpellId::RunicGrip, 0.6), 1);
        assert_eq!(swarm.beat(other, SpellId::RunicGrip, 0.6), 0, "another one");
        assert_eq!(swarm.beat(one, SpellId::RunicDance, 0.6), 0);
        swarm.now = 1.2;
        assert_eq!(swarm.beat(one, SpellId::RunicGrip, 0.6), 0, "too late");
    }

    #[test]
    fn a_crowd_has_a_limit_and_fewer_sparks() {
        let mut swarm = Swarm::default();
        assert_eq!(swarm.share(), 1.0);
        for _ in 0..MOST_MOTES + 10 {
            swarm.add_mote(Mote::new(Stroke::Star, Look::Light, Vec3::ZERO, 1.0));
        }
        assert_eq!(swarm.len(), MOST_MOTES);
        assert_eq!(swarm.share(), 0.25);
    }
}
