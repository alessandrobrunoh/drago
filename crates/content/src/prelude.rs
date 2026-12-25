//! Names that every attribute knows without importing them.

use crate::{
    StatusId,
    definition::{Effect, EffectKind, MountDef, Side, Step},
};
pub use crate::{
    StatusId::*,
    definition::{Look::*, Shape, Side::*, Slot::*, Targeting::*},
};

/// Buffs on oneself start at once and do not even slow down the caster.
pub const INSTANT: f32 = 0.0;
/// Primary spells, repeated all the time.
pub const QUICK: f32 = 0.2;
pub const NORMAL: f32 = 0.35;
/// Blows of the dragon that must be seen coming.
pub const HEAVY: f32 = 0.5;
/// Devastating spells.
pub const SLOW: f32 = 1.0;

/// Cooldown of the primary spells of the weapons.
pub const RHYTHM: f32 = 1.2;

/// An animal: share of the walking speed added, health, and seconds to call it.
pub const fn steed(speed: f32, health: f32, call: f32) -> Option<MountDef> {
    Some(MountDef {
        speed,
        health,
        call,
    })
}

pub const fn damage(amount: f32) -> Effect {
    Effect {
        side: Side::Hostile,
        kind: EffectKind::Damage(amount),
    }
}

pub const fn heal(amount: f32) -> Effect {
    Effect {
        side: Side::Allied,
        kind: EffectKind::Heal(amount),
    }
}

/// Gives a status to the enemies.
pub const fn inflict(status: StatusId) -> Effect {
    Effect {
        side: Side::Hostile,
        kind: EffectKind::Apply(status.def()),
    }
}

/// Gives a status to the allies.
pub const fn grant(status: StatusId) -> Effect {
    Effect {
        side: Side::Allied,
        kind: EffectKind::Apply(status.def()),
    }
}

/// Removes every debuff from the allies.
pub const fn cleanse() -> Effect {
    Effect {
        side: Side::Allied,
        kind: EffectKind::Cleanse,
    }
}

pub const fn circle(radius: f32) -> Shape {
    Shape::Circle { radius }
}

/// `angle` is the full opening, in degrees.
pub const fn cone(length: f32, angle: f32) -> Shape {
    Shape::Cone { length, angle }
}

pub const fn line(length: f32, width: f32) -> Shape {
    Shape::Line { length, width }
}

/// A step as soon as the cast ends. [`Step::after`] and [`Step::moved`] change it.
pub const fn hit(shape: Shape, effects: &'static [Effect]) -> Step {
    Step {
        at: 0.0,
        shape,
        offset: (0.0, 0.0),
        effects,
    }
}

/// The same step repeated at regular intervals, starting right away.
pub const fn repeat<const COUNT: usize>(
    every: f32,
    shape: Shape,
    effects: &'static [Effect],
) -> [Step; COUNT] {
    let mut steps = [hit(shape, effects); COUNT];
    let mut index = 0;
    while index < COUNT {
        steps[index].at = every * index as f32;
        index += 1;
    }
    steps
}
