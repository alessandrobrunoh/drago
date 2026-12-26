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

/// The same for an animal, alone and with its rider.
pub(super) const MOUNT_VIEW: usize = 45;

/// Who has the same movements.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Body {
    OnFoot,
    /// A player and an animal, drawn together.
    Rider,
    Dragon,
}

impl Body {
    pub(super) fn of(kind: ActorKind, is_riding: bool) -> Self {
        match kind {
            ActorKind::Dragon => Self::Dragon,
            _ if is_riding => Self::Rider,
            _ => Self::OnFoot,
        }
    }
}

pub(super) fn clips(body: Body) -> Clips {
    match body {
        Body::Rider => Clips {
            idle: 6..12,
            walk: 12..20,
            hurt: 20..22,
            // Who dies has already lost the animal.
            death: 20..22,
            stride: 2.8,
            death_time: 0.55,
        },
        Body::Dragon => Clips {
            idle: 0..6,
            walk: 6..14,
            hurt: 0..0,
            death: 45..55,
            stride: 2.6,
            death_time: 1.3,
        },
        Body::OnFoot => Clips {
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

pub(super) fn strike(body: Body, spell: SpellId) -> Strike {
    let strike = |frames, windup, looped| Strike {
        frames,
        windup,
        looped,
    };
    match (body, spell) {
        (Body::Rider, SpellId::CubClaw) => strike(22..29, 3, 1),
        (Body::Rider, SpellId::WingBeat) => strike(29..36, 3, 1),
        (Body::Rider, SpellId::Flame) => strike(36..45, 5, 3),
        // The other spells cannot be cast from the saddle.
        (Body::Rider, _) => strike(6..12, 1, 1),
        (Body::Dragon, SpellId::Claw) => strike(14..21, 4, 1),
        (Body::Dragon, SpellId::FireBreath) => strike(21..30, 5, 3),
        (Body::Dragon, SpellId::TailSweep) => strike(30..38, 4, 1),
        (Body::Dragon, _) => strike(38..45, 3, 1),
        // The spear is pointed forward to breathe fire.
        (_, SpellId::FireBreath) => strike(21..27, 3, 2),
        (_, SpellId::Whirlwind) => strike(14..21, 3, 4),
        _ => match spell.def().look {
            Look::Slash => strike(14..21, 3, 1),
            Look::Arrow => strike(27..33, 4, 1),
            _ => strike(33..40, 4, 1),
        },
    }
}

impl Strike {
    /// Frame at some seconds from the start of the cast. The blow falls together
    /// with the first step of the spell.
    pub(super) fn frame(&self, spell: SpellId, seconds: f32) -> usize {
        let def = spell.def();
        let blow = def.cast_time + def.steps.first().map_or(0.0, |step| step.at);
        if seconds < blow {
            let index = (seconds / blow * self.windup as f32) as usize;
            return self.frames.start + index.min(self.windup - 1);
        }
        let count = self.frames.len();
        let index = self.windup + ((seconds - blow) / STRIKE_FRAME) as usize;
        if index < count {
            return self.frames.start + index;
        }
        let shift = ((seconds - blow) / BREATH_FRAME) as usize % self.looped;
        self.frames.end - self.looped + shift
    }
}
