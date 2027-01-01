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
    definition::{Control, School, StatusDef, Walk},
    effects::Cause,
    mana::Mana,
    shapes::Area,
    shove::Shove,
    spells::SpellId,
    status::{self, Statuses},
};
use crate::items::{
    catalog::{ItemId, Slot},
    inventory::source_of,
};
use drago_content::Rune;

/// Where a spell is aimed. Spells read only the part they need.
#[derive(Clone, Copy, Debug, PartialEq, MapEntities, Serialize, Deserialize)]
pub struct Aim {
    /// Main point. For [`Targeting::TwoPoints`], this anchors the area.
    pub point: Vec2,
    /// Optional second point. [`Targeting::TwoPoints`] uses only its direction.
    pub second_point: Option<Vec2>,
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

/// Remaining cooldowns. Those of a player belong to the keys: a spell that takes
/// the place of another waits for what was left of it. Enemies have no keys, so
/// each of their spells waits on its own.
#[derive(Component, Clone, Debug, Default, Serialize, Deserialize)]
pub struct Cooldowns {
    has_keys: bool,
    clocks: HashMap<Owner, Clock>,
    /// The sequence of a spell with `recast` that is still open.
    #[serde(default)]
    pub(super) recast: Option<OpenRecast>,
    /// The spells with `toggle` that are switched on: a helmet and a weapon can
    /// each have one.
    #[serde(default)]
    on: Vec<SwitchedOn>,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
struct SwitchedOn {
    spell: SpellId,
    left: f32,
    total: f32,
}

/// What is left of a toggle that is on, for the interface.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ToggleLeft {
    /// Seconds before it switches itself off.
    pub seconds: f32,
    /// Share of its duration left, from 1 to 0.
    pub share: f32,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub(super) struct OpenRecast {
    pub(super) spell: SpellId,
    pub(super) casts: u8,
    pub(super) left: f32,
    pub(super) source: Option<ItemId>,
}

/// What is left of a recast sequence, for the interface.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RecastLeft {
    /// Casts still available.
    pub casts: u8,
    /// Seconds left in the window.
    pub seconds: f32,
    /// Share of the window left, from 1 to 0.
    pub share: f32,
}

/// What a cooldown belongs to.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
enum Owner {
    Spell(SpellId),
    /// The item that gives the spell, and the group of its spells.
    Key(Slot, u8),
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
struct Clock {
    left: f32,
    total: f32,
}

impl Cooldowns {
    /// For who casts with the keys.
    pub fn of_keys() -> Self {
        Self {
            has_keys: true,
            ..Self::default()
        }
    }

    pub fn remaining(&self, spell: SpellId) -> f32 {
        self.clock(spell).map_or(0.0, |clock| clock.left)
    }

    /// Part of the cooldown still to come, from 1 to 0. It may have been started
    /// by another spell, with another duration.
    pub fn share_left(&self, spell: SpellId) -> f32 {
        self.clock(spell)
            .map_or(0.0, |clock| clock.left / clock.total)
    }

    pub fn is_ready(&self, spell: SpellId) -> bool {
        self.remaining(spell) <= 0.0
    }

    /// Whether a spell with `toggle` is switched on. Clients know it too.
    pub fn is_on(&self, spell: SpellId) -> bool {
        self.on.iter().any(|on| on.spell == spell)
    }

    /// Missing when this spell is not switched on.
    pub fn toggle_left(&self, spell: SpellId) -> Option<ToggleLeft> {
        let on = self.on.iter().find(|on| on.spell == spell)?;
        Some(ToggleLeft {
            seconds: on.left.max(0.0),
            share: (on.left / on.total).clamp(0.0, 1.0),
        })
    }

    pub(super) fn switched_on(&self) -> impl Iterator<Item = SpellId> {
        self.on.iter().map(|on| on.spell)
    }

    pub(super) fn switch_on(&mut self, spell: SpellId, duration: f32) {
        self.on.retain(|on| on.spell != spell);
        self.on.push(SwitchedOn {
            spell,
            left: duration,
            total: duration,
        });
    }

    /// Ends a toggle, with its cooldown on the key. Zero for none.
    pub(super) fn switch_off(&mut self, spell: SpellId, cooldown: f32) {
        if self.is_on(spell) {
            self.on.retain(|on| on.spell != spell);
            self.start_for(spell, cooldown);
        }
    }

    /// Missing when no sequence of this spell is open.
    pub fn recast_left(&self, spell: SpellId) -> Option<RecastLeft> {
        let open = self.recast.filter(|open| open.spell == spell)?;
        let recast = spell.def().recast?;
        Some(RecastLeft {
            casts: recast.count.saturating_sub(open.casts),
            seconds: open.left.max(0.0),
            share: (open.left / recast.within).clamp(0.0, 1.0),
        })
    }

    pub fn start(&mut self, spell: SpellId, rune: Option<Rune>) {
        // Its cooldown waits for the end of the sequence.
        if spell.def().recast.is_some() {
            return;
        }
        self.start_for(spell, spell.runic_def(rune).cooldown);
    }

    pub(super) fn start_for(&mut self, spell: SpellId, total: f32) {
        // Never shorter than what another spell already left on the same key.
        if total > self.remaining(spell) {
            let clock = Clock { left: total, total };
            self.clocks.insert(self.owner(spell), clock);
        }
    }

    pub(super) fn record_recast(&mut self, spell: SpellId, source: Option<ItemId>) -> u8 {
        let Some(recast) = spell.def().recast else {
            return 0;
        };
        // Another sequence is over once this one starts.
        if self.recast.is_some_and(|open| open.spell != spell) {
            self.end_recast();
        }
        let open = self.recast.get_or_insert(OpenRecast {
            spell,
            casts: 0,
            left: recast.within,
            source,
        });
        open.casts += 1;
        let casts = open.casts;
        if casts >= recast.count {
            self.end_recast();
        }
        casts
    }

    pub fn clear(&mut self) {
        self.clocks.clear();
        self.recast = None;
        self.on.clear();
    }

    pub(super) fn end_recast(&mut self) {
        let Some(open) = self.recast.take() else {
            return;
        };
        let used = usize::from(open.casts.saturating_sub(1));
        if let Some(recast) = open.spell.def().recast
            && let Some(&cooldown) = recast.cooldowns.get(used)
        {
            self.start_for(open.spell, cooldown);
        }
    }

    fn clock(&self, spell: SpellId) -> Option<&Clock> {
        self.clocks.get(&self.owner(spell))
    }

    fn owner(&self, spell: SpellId) -> Owner {
        source_of(spell)
            .filter(|_| self.has_keys)
            .map_or(Owner::Spell(spell), |(slot, group)| Owner::Key(slot, group))
    }

    /// Time passes, `rate` times as fast for the cooldowns alone.
    pub(super) fn tick(&mut self, seconds: f32, rate: f32) {
        self.clocks.retain(|_, clock| {
            clock.left -= seconds * rate;
            clock.left > 0.0
        });
        // Who switches them off decides it, not the clock.
        for on in &mut self.on {
            on.left -= seconds;
        }
        if let Some(recast) = &mut self.recast {
            recast.left -= seconds;
            if recast.left <= 0.0 {
                self.end_recast();
            }
        }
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
    /// Rune chosen from the weapon when the cast began.
    pub rune: Option<Rune>,
    /// Recast turn for effects that trigger on a particular repeat.
    pub recast: u8,
    #[entities]
    pub aim: LockedAim,
    pub elapsed: f32,
}

impl Casting {
    pub fn progress(&self) -> f32 {
        (self.elapsed / self.spell.runic_def(self.rune).cast_time).clamp(0.0, 1.0)
    }

    /// Seconds before the spell starts.
    pub fn remaining(&self) -> f32 {
        (self.spell.runic_def(self.rune).cast_time - self.elapsed).max(0.0)
    }
}

/// The character keeps a spell going. Its [`ActiveSpell`] ends together with
/// this, so whoever stops the character stops the steps that are left.
#[derive(Component, Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Channeling {
    pub spell: SpellId,
    /// Rune chosen at the start; equipment may have changed since then.
    pub rune: Option<Rune>,
    /// Number of the cast, the same as that of the [`ActiveSpell`].
    pub cast: u32,
    pub elapsed: f32,
}

impl Channeling {
    /// Part of the time that is left, from 1 to 0.
    pub fn left(&self) -> f32 {
        (1.0 - self.elapsed / self.spell.runic_def(self.rune).channel).clamp(0.0, 1.0)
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
    /// Nothing gets in or out, as in a block of ice.
    Frozen,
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
            Self::Frozen => "Sei chiuso nel ghiaccio",
        }
    }
}

/// Whether a character could start a spell now. Aim and distance are apart.
pub fn check(
    spell: SpellId,
    rune: Option<Rune>,
    cooldowns: &Cooldowns,
    mana: Option<&Mana>,
    statuses: &Statuses,
    shove: Option<&Shove>,
) -> Result<(), Refusal> {
    let freedom = Freedom::of(statuses, shove);
    let def = spell.runic_def(rune);
    let leaps = def.motion.is_some();
    let despite = |control| def.even_while.contains(&control);
    if statuses.is_untouchable() {
        return Err(Refusal::Frozen);
    }
    // Otherwise switching off always works.
    if cooldowns.is_on(spell) {
        return Ok(());
    }
    // A toggle starts only if its first pulse can be paid.
    let price = def.toggle.map_or(0.0, |toggle| toggle.price());
    if statuses.is_stunned() && !despite(Control::Stun) {
        Err(Refusal::Stunned)
    } else if statuses.is_silenced() {
        Err(Refusal::Silenced)
    } else if shove.is_some_and(Shove::is_forced) && !despite(Control::Shove) {
        Err(Refusal::Shoved)
    } else if leaps && !freedom.leap {
        Err(if statuses.is_rooted() {
            Refusal::Rooted
        } else {
            Refusal::Shoved
        })
    } else if !cooldowns.is_ready(spell) {
        Err(Refusal::Cooldown)
    } else if mana.is_some_and(|mana| !mana.affords(def) || mana.current < price) {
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
    let casts = casting.map(|casting| (casting.spell, casting.rune));
    let channels = channeling.map(|channeling| (channeling.spell, channeling.rune));
    casts
        .into_iter()
        .chain(channels)
        .map(|(spell, rune)| match spell.runic_def(rune).walk() {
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
    /// Rune chosen at the start of this cast.
    pub rune: Option<Rune>,
    /// Recast turn for effects that trigger on a particular repeat.
    pub recast: u8,
    /// Number of the cast, the same for the projectiles that leave together.
    pub cast: u32,
    #[entities]
    pub caster: Entity,
    #[entities]
    pub aim: LockedAim,
    pub elapsed: f32,
    pub next_step: usize,
    pub trail: Option<TrailProgress>,
}

/// Where a trail left by a spell has got to.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct TrailProgress {
    pub(super) origin: Vec2,
    pub(super) direction: Vec2,
    pub(super) elapsed: f32,
    pub(super) next: f32,
}

/// What happened, for animations and effects.
#[derive(Message, Clone, Copy, Debug, MapEntities, Serialize, Deserialize)]
pub enum CombatEvent {
    /// The cast ended and the spell starts.
    Released {
        #[entities]
        caster: Entity,
        spell: SpellId,
        rune: Option<Rune>,
    },
    /// A step hit its area. `at` is its center, `from` the caster's position.
    Step {
        #[entities]
        caster: Entity,
        spell: SpellId,
        rune: Option<Rune>,
        area: Area,
        from: Vec2,
        at: Vec2,
    },
    /// Interrupted by someone, during cast or channel.
    Interrupted {
        #[entities]
        caster: Entity,
        spell: SpellId,
        rune: Option<Rune>,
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
