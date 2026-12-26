//! Which frames show each movement of a character.

use std::ops::Range;

use crate::{
    actors::ActorKind,
    combat::{definition::Look, spells::SpellId},
};

/// Seconds for each frame after the spell has been released.
pub(super) const STRIKE_FRAME: f32 = 0.06;

/// Shortest time a character holds the final pose of a spell.
pub(super) const STRIKE_HOLD: f32 = 0.26;

const BREATH_FRAME: f32 = 0.09;

/// Frames of each animation inside the strip of a character, for one direction.
pub(super) struct Clips {
    pub(super) idle: Range<usize>,
    pub(super) walk: Range<usize>,
    pub(super) hurt: Range<usize>,
    pub(super) death: Range<usize>,
    /// Tiles walked in one cycle of steps.
    pub(super) stride: f32,
    pub(super) death_time: f32,
}

/// Frames of a character in each of the five directions of its strip.
pub(super) const VIEW: usize = 49;

pub(super) fn clips(kind: ActorKind) -> Clips {
    match kind {
        ActorKind::Dragon => Clips {
            idle: 0..6,
            walk: 6..14,
            hurt: 0..0,
            death: 45..55,
            stride: 2.6,
            death_time: 1.3,
        },
        _ => Clips {
            idle: 0..6,
            walk: 6..14,
            hurt: 40..42,
            death: 42..49,
            stride: 1.8,
            death_time: 0.55,
        },
    }
}

/// How a character moves while it casts a spell.
pub(super) struct Strike {
    pub(super) frames: Range<usize>,
    /// Frames before the blow.
    pub(super) windup: usize,
    /// Last frames, repeated until the spell ends.
    looped: usize,
}

pub(super) fn strike(kind: ActorKind, spell: SpellId) -> Strike {
    match (kind, spell) {
        (ActorKind::Dragon, SpellId::FireBreath) => Strike::new(21..30, 5, 3),
        (ActorKind::Dragon, SpellId::TailSweep) => Strike::new(30..38, 4, 1),
        (ActorKind::Dragon, _) => attack(kind, spell.def().look),
        (_, SpellId::FireBreath | SpellId::FireTongue) => Strike::new(21..27, 3, 2),
        (_, SpellId::Whirlwind) => Strike::new(14..21, 3, 4),
        (_, SpellId::Charge | SpellId::Thrust) => Strike::new(21..27, 3, 1),
        (_, SpellId::Dodge) => Strike::new(6..14, 1, 7),
        (_, SpellId::HeavyBlow | SpellId::Stomp) => Strike::new(14..21, 3, 1),
        _ => attack(kind, spell.def().look),
    }
}

pub(super) fn attack(kind: ActorKind, look: Look) -> Strike {
    match (kind, look) {
        (ActorKind::Dragon, Look::Slash) => Strike::new(14..21, 4, 1),
        (ActorKind::Dragon, _) => Strike::new(38..45, 3, 1),
        (_, Look::Slash) => Strike::new(14..21, 3, 1),
        (_, Look::Arrow) => Strike::new(27..33, 4, 1),
        _ => Strike::new(33..40, 4, 1),
    }
}

impl Strike {
    fn new(frames: Range<usize>, windup: usize, looped: usize) -> Self {
        Self {
            frames,
            windup,
            looped,
        }
    }

    /// Delayed impacts do not delay the caster's release.
    pub(super) fn frame(&self, spell: SpellId, seconds: f32) -> usize {
        let blow = spell.def().cast_time;
        if seconds < blow {
            let index = (seconds / blow * self.windup as f32) as usize;
            return self.frames.start + index.min(self.windup - 1);
        }
        self.released(seconds - blow)
    }

    pub(super) fn released(&self, since: f32) -> usize {
        let count = self.frames.len();
        let index = self.windup + (since / STRIKE_FRAME) as usize;
        if index < count {
            return self.frames.start + index;
        }
        let extra = since - (count - self.windup) as f32 * STRIKE_FRAME;
        let shift = (extra / BREATH_FRAME) as usize % self.looped;
        self.frames.end - self.looped + shift
    }
}
