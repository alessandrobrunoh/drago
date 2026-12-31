//! Which frames show each movement of a character.

use std::ops::Range;

use drago_rules::gathering::Gathering;

use super::is_big;
use crate::{
    actors::ActorKind,
    combat::{definition::Look, spells::SpellId},
    siege::{BLOW_EVERY, Striking},
};

/// Seconds for each frame after the spell has been released.
pub(super) const STRIKE_FRAME: f32 = 0.06;

/// Shortest time a character holds the final pose of a spell.
pub(super) const STRIKE_HOLD: f32 = 0.26;

/// The same for who does not walk away.
pub(super) const FULL_HOLD: f32 = 0.42;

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
pub(super) const VIEW: usize = 63;

/// The same for an animal, alone and with its rider.
pub(super) const MOUNT_VIEW: usize = 45;

/// Who has the same movements.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Body {
    OnFoot,
    /// A player and an animal, drawn together.
    Rider,
    /// The dragon, and the bosses as big as it.
    Dragon,
}

impl Body {
    pub(super) fn of(kind: ActorKind, is_riding: bool) -> Self {
        match kind {
            _ if is_big(kind) => Self::Dragon,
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
    match (body, spell) {
        (Body::Rider, SpellId::WingBeat) => Strike::new(29..36, 3, 1),
        (Body::Rider, SpellId::Flame) => Strike::new(36..45, 5, 3),
        (Body::Rider, _) => attack(body, spell.def().look),
        (Body::Dragon, SpellId::FireBreath) => Strike::new(21..30, 5, 3),
        // The heart swells, then gives everything back at once.
        (Body::Dragon, SpellId::Heartbeat) => Strike::new(21..30, 5, 1),
        (Body::Dragon, SpellId::TailSweep) => Strike::new(30..38, 4, 1),
        // The wings of the Moth: folded to dive, wide to blow, up and then down
        // to put the fires out.
        (Body::Dragon, SpellId::Swoop) => Strike::new(14..21, 3, 1),
        (Body::Dragon, SpellId::WingDust | SpellId::Gale) => Strike::new(21..30, 5, 4),
        (Body::Dragon, SpellId::SnuffingWings) => Strike::new(30..38, 4, 1),
        (Body::Dragon, _) => attack(body, spell.def().look),
        // Fire comes out in front.
        (_, SpellId::FireBreath | SpellId::FireTongue) => Strike::new(21..27, 3, 2),
        (_, SpellId::Whirlwind) => Strike::new(14..21, 3, 4),
        (_, SpellId::Charge | SpellId::Thrust) => Strike::new(21..27, 3, 1),
        (_, SpellId::Dodge) => Strike::new(6..14, 1, 7),
        (_, SpellId::HeavyBlow | SpellId::Stomp) => Strike::new(14..21, 3, 1),
        // Tailor.
        (_, SpellId::Whistle) => Strike::new(33..40, 4, 1),
        // Thrown low, or swept around.
        (_, SpellId::Caltrops | SpellId::SmokeScreen | SpellId::Gust) => Strike::new(14..21, 3, 1),
        (_, SpellId::Trip) => Strike::new(21..27, 3, 1),
        // Curled up, as after a blow.
        (_, SpellId::Chrysalis) => Strike::new(40..42, 1, 1),
        // Armorer.
        (_, SpellId::Headbutt) => Strike::new(21..27, 3, 1),
        (_, SpellId::Rally) => Strike::new(56..63, 4, 1),
        (_, SpellId::PlateBurst) => Strike::new(14..21, 3, 1),
        (_, SpellId::Furrow) => Strike::new(49..56, 4, 1),
        // Raised in flight, down on landing.
        (_, SpellId::QuakeLeap) => Strike::new(49..56, 1, 1),
        _ => attack(body, spell.def().look),
    }
}

pub(super) fn attack(body: Body, look: Look) -> Strike {
    match (body, look) {
        (Body::Rider, Look::Slash) => Strike::new(22..29, 3, 1),
        // Nothing else can be done from the saddle.
        (Body::Rider, _) => Strike::new(6..12, 1, 1),
        (Body::Dragon, Look::Slash) => Strike::new(14..21, 4, 1),
        (Body::Dragon, _) => Strike::new(38..45, 3, 1),
        (_, Look::Slash) => Strike::new(14..21, 3, 1),
        (_, Look::Arrow) => Strike::new(27..33, 4, 1),
        _ => Strike::new(33..40, 4, 1),
    }
}

/// What a body in three dimensions does, at its own pace.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Act {
    /// Seconds spent like this.
    Idle(f32),
    /// Part of two steps.
    Run(f32),
    /// Part of the time before a blow.
    Ready { kind: Gesture, part: f32 },
    /// Seconds from the blow.
    Released { kind: Gesture, since: f32 },
    /// A spell that goes on for as long as it is held.
    Held { kind: Gesture, since: f32 },
    /// Part of the time to feel a blow.
    Hurt(f32),
    /// Seconds from the death.
    Dead(f32),
}

/// What gives a blow.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gesture {
    Weapon,
    Spell,
    /// Fire from the mouth. Who has none of these makes a spell or a blow.
    Breath,
    Tail,
    Stomp,
    Wings,
}

impl Gesture {
    pub(super) fn of(spell: SpellId) -> Self {
        match spell {
            SpellId::FireBreath | SpellId::FireTongue | SpellId::Flame => Self::Breath,
            SpellId::TailSweep => Self::Tail,
            SpellId::Roar => Self::Stomp,
            SpellId::MeteorRain
            | SpellId::WingBeat
            | SpellId::WingDust
            | SpellId::Gale
            | SpellId::SnuffingWings => Self::Wings,
            _ => match spell.def().look {
                Look::Slash | Look::Arrow => Self::Weapon,
                _ => Self::Spell,
            },
        }
    }
}

/// Part of the time of a blow on a tree or a rock in which the arms go up.
const LIFT: f32 = 0.6;

/// Blows landed on a piece, the part of the next one and the seconds it takes.
fn blows(gathering: &Gathering) -> (f32, f32, f32) {
    /// Seconds from a blow to the next one, more or less.
    const PACE: f32 = 0.7;
    let blows = (gathering.time / PACE).round().max(1.0);
    let pace = gathering.time / blows;
    let turns = gathering.elapsed / pace;
    (turns.floor(), turns.fract(), pace)
}

/// The same as [`gather`], for a body in three dimensions.
pub(super) fn gather_act(gathering: &Gathering) -> Act {
    let (_, part, pace) = blows(gathering);
    let kind = Gesture::Weapon;
    if part < LIFT {
        Act::Ready {
            kind,
            part: part / LIFT,
        }
    } else {
        let since = (part - LIFT) * pace;
        Act::Released { kind, since }
    }
}

/// The same as [`strike_structure`], for a body in three dimensions.
pub(super) fn strike_act(striking: &Striking) -> Act {
    let kind = Gesture::Weapon;
    let since = BLOW_EVERY - striking.wait;
    if since < AFTER {
        Act::Released {
            kind,
            since: since.max(0.0),
        }
    } else {
        Act::Ready {
            kind,
            part: 1.0 - (striking.wait / RISE).min(1.0),
        }
    }
}

/// Frame of who gathers, and blows landed on this piece so far. They are repeated
/// for as long as the piece takes, always a whole number of times.
pub(super) fn gather(gathering: &Gathering) -> (usize, usize) {
    let (landed, part, pace) = blows(gathering);
    let strike = attack(Body::OnFoot, Look::Slash);
    if part < LIFT {
        let index = (part / LIFT * strike.windup as f32) as usize;
        let frame = strike.frames.start + index.min(strike.windup - 1);
        return (frame, landed as usize);
    }
    let frame = strike.released((part - LIFT) * pace);
    (frame, landed as usize + 1)
}

/// Seconds with the arms going up against a wall, and of the blow that follows.
const RISE: f32 = 0.5;
const AFTER: f32 = 0.4;

/// Frame of who strikes a wall or the core with a tool. The blow is seen when
/// the wait for it begins again, and the arms go up just before the next one.
pub(super) fn strike_structure(striking: &Striking) -> usize {
    let strike = attack(Body::OnFoot, Look::Slash);
    let since = BLOW_EVERY - striking.wait;
    if striking.wait <= RISE {
        let part = 1.0 - striking.wait / RISE;
        let index = (part * strike.windup as f32) as usize;
        strike.frames.start + index.min(strike.windup - 1)
    } else if since < AFTER {
        strike.released(since.max(0.0))
    } else {
        strike.frames.start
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
