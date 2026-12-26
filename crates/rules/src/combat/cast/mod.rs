//! The single road every spell takes, from the request to its last step.
//! Nothing here knows whether the caster is the player, an enemy or the dragon.

mod run;
mod start;

pub(super) use run::run_spells;
pub(crate) use start::{follow_casts, follow_spells, tick_cooldowns};
pub use start::{is_walled, lock_aim, step_area};
pub(super) use start::{progress_casts, start_casts};

use bevy::{ecs::entity::MapEntities, platform::collections::HashMap, prelude::*};
use serde::{Deserialize, Serialize};

use super::{definition::StatusDef, shapes::Area, spells::SpellId, status};

/// Where a spell is aimed. Spells read only the part they need.
#[derive(Clone, Copy, Debug, PartialEq, MapEntities, Serialize, Deserialize)]
pub struct Aim {
    pub point: Vec2,
    #[entities]
    pub unit: Option<Entity>,
}

/// Asks to cast a spell. Player input and enemy AI both end up here.
#[derive(Message, Clone, Copy, Debug)]
pub struct CastRequest {
    pub caster: Entity,
    pub spell: SpellId,
    pub aim: Aim,
}

/// Remaining cooldowns, by spell: swapping equipment does not reset them.
#[derive(Component, Clone, Debug, Default, Serialize, Deserialize)]
pub struct Cooldowns(HashMap<SpellId, f32>);

impl Cooldowns {
    pub fn remaining(&self, spell: SpellId) -> f32 {
        self.0.get(&spell).copied().unwrap_or(0.0)
    }

    pub fn is_ready(&self, spell: SpellId) -> bool {
        self.remaining(spell) <= 0.0
    }

    pub fn start(&mut self, spell: SpellId) {
        self.0.insert(spell, spell.def().cooldown);
    }

    pub fn clear(&mut self) {
        self.0.clear();
    }

    fn tick(&mut self, seconds: f32) {
        self.0.retain(|_, remaining| {
            *remaining -= seconds;
            *remaining > 0.0
        });
    }
}

/// Aim fixed when the cast starts, so that the warning on the ground is reliable.
#[derive(Clone, Copy, Debug, MapEntities, Serialize, Deserialize)]
pub struct LockedAim {
    pub origin: Vec2,
    pub direction: Vec2,
    pub point: Vec2,
    #[entities]
    pub unit: Option<Entity>,
}

/// The character is preparing a spell.
#[derive(Component, Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Casting {
    pub spell: SpellId,
    #[entities]
    pub aim: LockedAim,
    pub elapsed: f32,
}

impl Casting {
    pub fn progress(&self) -> f32 {
        (self.elapsed / self.spell.def().cast_time).clamp(0.0, 1.0)
    }

    /// Seconds before the spell starts.
    pub fn remaining(&self) -> f32 {
        (self.spell.def().cast_time - self.elapsed).max(0.0)
    }
}

/// A spell that has been cast and still has steps to run.
#[derive(Component, Clone, Copy, Debug, Serialize, Deserialize)]
pub struct ActiveSpell {
    pub spell: SpellId,
    #[entities]
    pub caster: Entity,
    #[entities]
    pub aim: LockedAim,
    pub elapsed: f32,
    pub next_step: usize,
}

/// What happened, for animations and effects.
#[derive(Message, Clone, Copy, Debug, MapEntities, Serialize, Deserialize)]
pub enum CombatEvent {
    /// The cast ended and the spell starts.
    Released {
        #[entities]
        caster: Entity,
        spell: SpellId,
    },
    /// A step hit its area. `at` is its center, `from` the caster's position.
    Step {
        #[entities]
        caster: Entity,
        spell: SpellId,
        area: Area,
        from: Vec2,
        at: Vec2,
    },
    Damaged {
        #[entities]
        source: Entity,
        spell: SpellId,
        #[entities]
        target: Entity,
        amount: f32,
    },
    Healed {
        #[entities]
        target: Entity,
        amount: f32,
    },
    StatusApplied {
        #[entities]
        target: Entity,
        #[serde(with = "status::by_number")]
        status: &'static StatusDef,
    },
    Cleansed {
        #[entities]
        target: Entity,
    },
}
