//! The single road every spell takes, from the request to its last step.
//! Nothing here knows whether the caster is the player, an enemy or the dragon.

mod channel;
mod run;
mod start;

pub(crate) use channel::cancel_channel;
pub(super) use channel::progress_channels;
pub(super) use run::run_spells;
pub(crate) use start::{follow_casts, follow_spells, tick_cooldowns};
pub use start::{is_walled, lock_aim, step_area};
pub(super) use start::{progress_casts, start_casts};

use bevy::{ecs::entity::MapEntities, platform::collections::HashMap, prelude::*};
use serde::{Deserialize, Serialize};

use super::{
    control::Freedom,
    definition::{School, StatusDef, Walk},
    effects::Cause,
    mana::Mana,
    shapes::Area,
    shove::Shove,
    spells::SpellId,
    status::{self, Statuses},
};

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

/// The character keeps a spell going. Its [`ActiveSpell`] ends together with
/// this, so whoever stops the character stops the steps that are left.
#[derive(Component, Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Channeling {
    pub spell: SpellId,
    /// Number of the cast, the same as that of the [`ActiveSpell`].
    pub cast: u32,
    pub elapsed: f32,
}

impl Channeling {
    /// Part of the time that is left, from 1 to 0.
    pub fn left(&self) -> f32 {
        (1.0 - self.elapsed / self.spell.def().channel).clamp(0.0, 1.0)
    }
}

/// Seconds in which the character cannot walk, after a spell that asks for it.
#[derive(Component, Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Standing(pub f32);

/// Number of the last cast. Everything born from one cast has the same.
#[derive(Resource, Clone, Copy, Debug, Default)]
pub struct CastCount(u32);

impl CastCount {
    /// Never zero, which is for what does not come from a cast.
    pub(super) fn next(&mut self) -> u32 {
        self.0 = self.0.wrapping_add(1).max(1);
        self.0
    }
}

/// Why a spell does not start. Client and server use the same check.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    Cooldown,
    Mana,
    Stunned,
    Silenced,
    /// Only for the spells that move who casts them.
    Rooted,
    /// The character is being pushed.
    Shoved,
}

impl Refusal {
    pub fn text(self) -> &'static str {
        match self {
            Self::Cooldown => "Non è ancora pronta",
            Self::Mana => "Mana insufficiente",
            Self::Stunned => "Sei stordito",
            Self::Silenced => "Sei silenziato",
            Self::Rooted => "Le radici ti bloccano",
            Self::Shoved => "Ti stanno spostando",
        }
    }
}

/// Whether a character could start a spell now. Aim and distance are apart.
pub fn check(
    spell: SpellId,
    cooldowns: &Cooldowns,
    mana: Option<&Mana>,
    statuses: &Statuses,
    shove: Option<&Shove>,
) -> Result<(), Refusal> {
    let freedom = Freedom::of(statuses, shove);
    let leaps = spell.def().motion.is_some();
    if statuses.is_stunned() {
        Err(Refusal::Stunned)
    } else if statuses.is_silenced() {
        Err(Refusal::Silenced)
    } else if !freedom.cast {
        Err(Refusal::Shoved)
    } else if leaps && !freedom.leap {
        Err(if statuses.is_rooted() {
            Refusal::Rooted
        } else {
            Refusal::Shoved
        })
    } else if !cooldowns.is_ready(spell) {
        Err(Refusal::Cooldown)
    } else if mana.is_some_and(|mana| !mana.affords(spell)) {
        Err(Refusal::Mana)
    } else {
        Ok(())
    }
}

/// How fast a character can walk while it casts: from 0, still, to 1, as usual.
pub fn pace(
    casting: Option<&Casting>,
    channeling: Option<&Channeling>,
    standing: Option<&Standing>,
) -> f32 {
    if standing.is_some() {
        return 0.0;
    }
    let casts = casting.map(|casting| casting.spell);
    let channels = channeling.map(|channeling| channeling.spell);
    casts
        .into_iter()
        .chain(channels)
        .map(|spell| match spell.def().walk() {
            Walk::Still => 0.0,
            Walk::Slowed(share) => 1.0 - share,
            Walk::Free => 1.0,
        })
        .fold(1.0, f32::min)
}

/// A spell that has been cast and still has steps to run. Each projectile is
/// one of these, with a [`super::projectile::Missile`].
#[derive(Component, Clone, Copy, Debug, Serialize, Deserialize)]
pub struct ActiveSpell {
    pub spell: SpellId,
    /// Number of the cast, the same for the projectiles that leave together.
    pub cast: u32,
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
    /// Interrupted by someone, during cast or channel.
    Interrupted {
        #[entities]
        caster: Entity,
        spell: SpellId,
    },
    /// An auto attack leaves for its target.
    Attacked {
        #[entities]
        source: Entity,
        #[entities]
        target: Entity,
    },
    Damaged {
        /// Missing for what a status does by itself.
        #[entities]
        source: Option<Entity>,
        cause: Cause,
        school: School,
        #[entities]
        target: Entity,
        amount: f32,
    },
    /// Damage stopped by a shield.
    Absorbed {
        #[entities]
        target: Entity,
        amount: f32,
    },
    Healed {
        #[entities]
        target: Entity,
        amount: f32,
    },
    /// Mana given by a spell.
    Restored {
        #[entities]
        target: Entity,
        amount: f32,
    },
    /// An arrow bursts on who it hit.
    Burst {
        #[entities]
        caster: Entity,
        at: Vec2,
        radius: f32,
    },
    /// Someone is pushed or pulled.
    Shoved {
        #[entities]
        target: Entity,
    },
    StatusApplied {
        #[entities]
        target: Entity,
        #[serde(with = "status::by_number")]
        status: &'static StatusDef,
    },
    /// Lost its debuffs.
    Cleansed {
        #[entities]
        target: Entity,
    },
    /// Lost its buffs.
    Purged {
        #[entities]
        target: Entity,
    },
}
