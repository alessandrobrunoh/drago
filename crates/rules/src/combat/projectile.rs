//! Spells that fly. The clients know only where they start and when: from there
//! they compute the position on their own.

use bevy::prelude::*;

use super::{
    cast::{ActiveSpell, LockedAim},
    definition::{Delivery, SpellDef},
    spells::SpellId,
};

/// Something that flies. Each one is an [`ActiveSpell`] of its own, and those
/// that leave together have the same number of cast. Only the server has this.
#[derive(Component, Clone, Debug, Default)]
pub struct Missile {
    /// Who it already hit, for those that go through.
    pub struck: Vec<Entity>,
}

/// Speed and width of what a spell throws. `None` for the others.
pub fn flight(def: &SpellDef) -> Option<(f32, f32)> {
    match def.delivery {
        Delivery::Projectile { speed, width, .. } => Some((speed, width)),
        Delivery::Area => None,
    }
}

/// Where a projectile is, some seconds after it left.
pub fn position_at(active: &ActiveSpell, elapsed: f32) -> Vec2 {
    let def = active.spell.def();
    let speed = flight(def).map_or(0.0, |(speed, _)| speed);
    active.aim.origin + active.aim.direction * (speed * elapsed).min(def.range)
}

/// Throws the projectiles of a spell. They leave together, with the number of
/// their cast.
pub(super) fn launch(
    _commands: &mut Commands,
    _spell: SpellId,
    _cast: u32,
    _caster: Entity,
    _aim: &LockedAim,
) {
}

/// Moves what flies, and strikes who is on its way.
pub(super) fn fly() {}

/// Directions of the projectiles that leave together, spread around the aim.
pub fn directions(def: &SpellDef, aim: Vec2) -> impl Iterator<Item = Vec2> {
    let (count, angle) = match def.delivery {
        Delivery::Projectile { count, angle, .. } => (count, angle.to_radians()),
        Delivery::Area => (0, 0.0),
    };
    (0..count).map(move |index| {
        let share = if count > 1 {
            f32::from(index) / f32::from(count - 1) - 0.5
        } else {
            0.0
        };
        Vec2::from_angle(angle * share).rotate(aim)
    })
}
