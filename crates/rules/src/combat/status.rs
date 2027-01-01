//! Buffs and debuffs: levels, effects over time, shields and resistance to
//! control. What they do to a character is in [`super::effects`].

use bevy::prelude::*;
use serde::{Deserialize, Serialize};

use super::{
    control::Resistance,
    definition::{ArrowBurst, Control, Dose, EffectKind, School, StatusDef},
    effects::Field,
    spells::{SpellId, StatusId},
    stats::Stat,
};
use drago_content::Rune;

/// Limits of the sum of the changes, so that nobody becomes invulnerable.
const LOWEST_CHANGE: f32 = -0.75;
const HIGHEST_CHANGE: f32 = 2.0;
/// Slows never stop a character: only control does.
const LOWEST_SPEED: f32 = 0.2;
/// A tick this close happens now. Without it the last one, which comes together
/// with the end, would sometimes be lost to rounding.
const ALMOST: f32 = 0.001;
const LIMITED_SLOW_SECONDS: f32 = 6.0;
const LIMITED_SLOW_WINDOW: f32 = 10.0;

/// Sends a status as its place in the list of all of them.
pub(super) mod by_number {
    use serde::{Deserialize, Deserializer, Serialize, Serializer, ser::Error};

    use super::super::{definition::StatusDef, spells::StatusId};

    pub fn serialize<S: Serializer>(
        def: &&'static StatusDef,
        serializer: S,
    ) -> Result<S::Ok, S::Error> {
        super::id_of(def)
            .ok_or_else(|| S::Error::custom("a status not in the list"))?
            .serialize(serializer)
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(
        deserializer: D,
    ) -> Result<&'static StatusDef, D::Error> {
        StatusId::deserialize(deserializer).map(StatusId::def)
    }
}

pub fn id_of(def: &StatusDef) -> Option<StatusId> {
    StatusId::ALL
        .into_iter()
        // By the whole definition: two can share a name, and then their levels.
        .find(|id| id.def() == def)
}

/// An area that follows someone. Two equal ones do not add up on a person.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Zone {
    Toggle(SpellId, Option<Rune>),
    Aura(StatusId),
}

/// Who an area of a kind is being received from.
#[derive(Clone, Copy, Debug)]
struct Claim {
    zone: Zone,
    source: Entity,
    left: f32,
}

/// The part of its time that a control of one cast got from the resistance.
#[derive(Clone, Copy, Debug)]
struct Share {
    author: Entity,
    cast: u32,
    control: Control,
    share: f32,
    left: f32,
}

/// Who gives a status, and how strong it is at that moment.
#[derive(Clone, Copy, Debug)]
pub struct Giver {
    pub author: Entity,
    /// Number of the cast. One cast adds at most one level to each character.
    pub cast: u32,
    /// They multiply what the status deals and heals, as long as it lasts.
    pub damage: f32,
    pub healing: f32,
}

/// One level of a status. It keeps the values it was born with.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Level {
    /// Unknown to the clients.
    #[serde(skip)]
    author: Option<Entity>,
    #[serde(skip)]
    cast: u32,
    /// Damage and healing of each tick, before what the target does to them.
    pub damage: f32,
    pub healing: f32,
    #[serde(default = "one")]
    damage_multiplier: f32,
    #[serde(default = "one")]
    healing_multiplier: f32,
    /// Seconds left of this level alone, for the statuses with `stacks_apart`.
    #[serde(default)]
    left: f32,
}

fn one() -> f32 {
    1.0
}

impl Level {
    fn new(dose: &Dose, giver: &Giver) -> Self {
        let sum = |read: fn(&EffectKind) -> Option<f32>| -> f32 {
            let effects = dose.def.tick.iter();
            effects.filter_map(|effect| read(&effect.kind)).sum()
        };
        let damage = dose.damage.unwrap_or_else(|| {
            sum(|kind| match kind {
                EffectKind::Damage(amount) => Some(*amount),
                _ => None,
            })
        });
        let healing = dose.healing.unwrap_or_else(|| {
            sum(|kind| match kind {
                EffectKind::Heal(amount) => Some(*amount),
                _ => None,
            })
        });
        Self {
            author: Some(giver.author),
            cast: giver.cast,
            damage: damage * giver.damage,
            healing: healing * giver.healing,
            damage_multiplier: giver.damage,
            healing_multiplier: giver.healing,
            left: dose.duration,
        }
    }

    fn strength(&self) -> f32 {
        self.damage + self.healing
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ActiveStatus {
    #[serde(with = "by_number")]
    pub def: &'static StatusDef,
    pub remaining: f32,
    /// Seconds it lasts in all, to show how much is left.
    pub duration: f32,
    levels: Vec<Level>,
    /// Damage that it can still absorb.
    pub shield: f32,
    /// Shots that still burst, for the statuses that count them.
    #[serde(default)]
    pub arrows: u8,
    /// Cast of the last shot that was counted: all it hits belongs to one shot.
    #[serde(skip)]
    last_shot: u32,
    /// Seconds before the next tick.
    #[serde(skip)]
    wait: f32,
    #[serde(skip)]
    aura_wait: f32,
    /// Seconds in which a purge cannot take it: what a toggle gives to who
    /// keeps it on.
    #[serde(skip)]
    kept: f32,
    /// Seconds it has been there in a row, renewals included.
    #[serde(skip)]
    age: f32,
}

impl ActiveStatus {
    pub fn level(&self) -> u8 {
        self.levels.len() as u8
    }

    /// Damage of a tick, all levels together.
    pub fn damage(&self) -> f32 {
        self.levels.iter().map(|level| level.damage).sum()
    }

    /// Healing of a tick, all levels together.
    pub fn healing(&self) -> f32 {
        self.levels.iter().map(|level| level.healing).sum()
    }

    /// The burst of the arrows of a cast, if there are still some.
    fn burst_of(&self, cast: u32) -> Option<ArrowBurst> {
        let burst = self.def.arrow_burst?;
        let is_same_shot = cast != 0 && cast == self.last_shot;
        (burst.shots == 0 || self.arrows > 0 || is_same_shot).then_some(burst)
    }

    /// What it does right now, for the player.
    pub fn describe(&self) -> String {
        self.def.describe_with(
            Some(self.damage()).filter(|damage| *damage > 0.0),
            Some(self.healing()).filter(|healing| *healing > 0.0),
            self.shield,
        )
    }
}

/// What happened to a status that was given.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Given {
    /// It is new, or it has one more level.
    Added,
    /// It lasts longer.
    Renewed,
    /// The character is immune.
    Refused,
}

/// What a status does by itself at some moment.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tick {
    pub def: &'static StatusDef,
    pub author: Entity,
    pub damage: f32,
    pub healing: f32,
    pub aura: bool,
    pub damage_multiplier: f32,
    pub healing_multiplier: f32,
    /// Cast that gave the status, to reduce what comes from a parried one.
    pub cast: u32,
}

/// Seconds left to the last arrow that bursts, to go through everybody on its way.
const LAST_SHOT: f32 = 0.6;

/// Shots that burst with a status that has just been given.
fn arrows_of(def: &StatusDef) -> u8 {
    def.arrow_burst.map_or(0, |burst| burst.shots)
}

/// Seconds for which an enemy cast that has touched a character is remembered:
/// longer than the parts of a spell go on.
const CAST_MEMORY: f32 = 12.0;

/// An enemy cast that has already touched the character.
#[derive(Clone, Copy, Debug)]
struct Met {
    author: Entity,
    cast: u32,
    left: f32,
    /// Share cut from its damage.
    parried: f32,
}

#[derive(Component, Clone, Debug, Default, Serialize, Deserialize)]
pub struct Statuses {
    #[serde(skip)]
    met: Vec<Met>,
    #[serde(skip)]
    zones: Vec<Claim>,
    #[serde(skip)]
    shares: Vec<Share>,
    active: Vec<ActiveStatus>,
    /// Statuses that cannot come back yet, with the seconds left.
    #[serde(skip)]
    refused: Vec<(&'static StatusDef, f32)>,
    resistance: Resistance,
    /// Hit counters for effects such as the stone orb's delayed root.
    #[serde(default)]
    pending_hits: Vec<PendingHits>,
    /// Duration of limited slows applied during the last ten seconds.
    #[serde(default)]
    slow_uses: Vec<SlowUse>,
    /// What never works on this character.
    #[serde(skip)]
    innate: &'static [Control],
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
struct PendingHits {
    status: StatusId,
    count: u8,
    left: f32,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
struct SlowUse {
    left: f32,
    seconds: f32,
}

impl Statuses {
    /// For a character that is always immune to something.
    pub fn immune_to(innate: &'static [Control]) -> Self {
        Self {
            innate,
            ..Self::default()
        }
    }

    /// Whether nothing from outside reaches the character, as in a block of ice.
    pub fn is_untouchable(&self) -> bool {
        self.active.iter().any(|status| status.def.untouchable)
    }

    pub fn is_immune_to(&self, control: Control) -> bool {
        self.is_untouchable()
            || self.innate.contains(&control)
            || self
                .active
                .iter()
                .any(|status| status.def.immune_to.contains(&control))
    }

    /// Part of its time for which this control works, or `None` for someone who
    /// is immune. Each time it is less: see [`Resistance`].
    pub fn resist(&mut self, control: Control, seconds: f32) -> Option<f32> {
        if self.is_immune_to(control) {
            return None;
        }
        self.resistance.resist(control, seconds)
    }

    pub fn resistance(&self) -> &Resistance {
        &self.resistance
    }

    /// Adds a status or a level of it, and starts its time again.
    pub fn apply(&mut self, dose: Dose, giver: Giver) -> Given {
        self.apply_limited(dose, giver, false)
    }

    pub(super) fn apply_limited(&mut self, dose: Dose, giver: Giver, limit_slow: bool) -> Given {
        let def = dose.def;
        if self.refused.iter().any(|(other, _)| other.name == def.name)
            || (!def.untouchable && self.is_untouchable())
        {
            return Given::Refused;
        }
        let mut duration = dose.duration;
        let already_counted_slow = self.active.iter().any(|status| {
            status
                .levels
                .iter()
                .any(|level| level.author == Some(giver.author) && level.cast == giver.cast)
                && status
                    .def
                    .controls()
                    .any(|control| control == Control::Slow)
        });
        let limited_slow = limit_slow
            && !already_counted_slow
            && def.controls().any(|control| control == Control::Slow);
        if limited_slow {
            let used: f32 = self.slow_uses.iter().map(|use_| use_.seconds).sum();
            let available = (LIMITED_SLOW_SECONDS - used).max(0.0);
            if available <= ALMOST {
                return Given::Refused;
            }
            duration = duration.min(available);
        }
        // A refused combination must not spend any of the other counts.
        let mut resistance = self.resistance;
        let mut shares = Vec::new();
        for control in def.controls().filter(|control| *control != Control::Slow) {
            if self.is_immune_to(control) {
                return Given::Refused;
            }
            // While a control of a cast lasts, unreduced, its next parts count
            // no more and get the same share.
            let known = self.shares.iter().find(|share| {
                share.author == giver.author && share.cast == giver.cast && share.control == control
            });
            if let Some(known) = known {
                duration = duration.min(dose.duration * known.share);
                continue;
            }
            let counted_for_cast = self.active.iter().any(|status| {
                status
                    .levels
                    .iter()
                    .any(|level| level.author == Some(giver.author) && level.cast == giver.cast)
                    && status.def.controls().any(|other| other == control)
            });
            if !counted_for_cast {
                let Some(share) = resistance.resist(control, dose.duration) else {
                    return Given::Refused;
                };
                duration = duration.min(dose.duration * share);
                if giver.cast != 0 {
                    shares.push(Share {
                        author: giver.author,
                        cast: giver.cast,
                        control,
                        share,
                        left: dose.duration,
                    });
                }
            }
        }
        self.resistance = resistance;
        self.shares.extend(shares);
        if limited_slow {
            self.slow_uses.push(SlowUse {
                left: LIMITED_SLOW_WINDOW,
                seconds: duration,
            });
        }
        // Only one food at a time.
        if def.meal {
            self.remove(|other| other.def.meal && other.def.name != def.name);
        }
        let new = Level::new(&dose, &giver);
        let Some(status) = self.active.iter_mut().find(|it| it.def.name == def.name) else {
            self.active.push(ActiveStatus {
                def,
                remaining: duration,
                duration,
                levels: vec![new],
                shield: dose.shield * giver.healing,
                arrows: arrows_of(def),
                last_shot: 0,
                wait: def.every,
                aura_wait: def.aura_every,
                kept: 0.0,
                age: 0.0,
            });
            return Given::Added;
        };
        // Each author keeps their own level: who finds no place gets nothing.
        if def.stacks_apart {
            let mine = status
                .levels
                .iter_mut()
                .find(|level| level.author == Some(giver.author));
            if let Some(mine) = mine {
                *mine = new;
                status.remaining = status.remaining.max(duration);
                return Given::Renewed;
            }
            if status.levels.len() >= usize::from(def.max_stacks) {
                return Given::Refused;
            }
            status.levels.push(new);
            status.remaining = status.remaining.max(duration);
            return Given::Added;
        }
        if duration > status.remaining {
            status.remaining = duration;
            status.duration = duration;
        }
        status.shield = status.shield.max(dose.shield * giver.healing);
        status.arrows = status.arrows.max(arrows_of(def));
        let is_known = status
            .levels
            .iter()
            .any(|level| level.cast == giver.cast && level.author == Some(giver.author));
        if is_known {
            return Given::Renewed;
        }
        if status.levels.len() < usize::from(def.max_stacks) {
            status.levels.push(new);
            return Given::Added;
        }
        let weakest = status
            .levels
            .iter_mut()
            .min_by(|a, b| a.strength().total_cmp(&b.strength()));
        if let Some(weakest) = weakest
            // With equal strength the last author takes the place, for taunts.
            && (def.taunt || weakest.strength() < new.strength())
        {
            *weakest = new;
        }
        Given::Renewed
    }

    /// Sets a status to exactly so many levels, none included, for what depends
    /// on where the character is and not on who cast what. A change starts its
    /// time again. Returns whether anything changed.
    pub fn set_levels(&mut self, def: &'static StatusDef, levels: u8, author: Entity) -> bool {
        let levels = levels.min(def.max_stacks);
        if self.level_of(def) == levels {
            return false;
        }
        self.remove(|status| status.def.name == def.name);
        let giver = Giver {
            author,
            cast: 0,
            damage: 1.0,
            healing: 1.0,
        };
        let level = Level::new(&Dose::new(def), &giver);
        if levels > 0 {
            self.active.push(ActiveStatus {
                def,
                remaining: def.duration,
                duration: def.duration,
                levels: vec![level; usize::from(levels)],
                shield: 0.0,
                arrows: arrows_of(def),
                last_shot: 0,
                wait: def.every,
                aura_wait: def.aura_every,
                kept: 0.0,
                age: 0.0,
            });
        }
        true
    }

    /// An enemy cast touches the character. The first one that arrives while
    /// it waits for a blow is parried, and so is all the rest of that cast.
    /// Returns whether it was parried just now.
    pub(super) fn meet(&mut self, author: Entity, cast: u32) -> bool {
        if self
            .met
            .iter()
            .any(|met| met.author == author && met.cast == cast)
        {
            return false;
        }
        let parried = self
            .active
            .iter()
            .map(|status| status.def.parries)
            .fold(0.0, f32::max);
        self.met.push(Met {
            author,
            cast,
            left: CAST_MEMORY,
            parried,
        });
        if parried <= 0.0 {
            return false;
        }
        self.remove(|status| status.def.parries > 0.0);
        true
    }

    /// Share cut from the damage of a cast.
    pub(super) fn parried(&self, author: Entity, cast: u32) -> f32 {
        self.met
            .iter()
            .find(|met| met.author == author && met.cast == cast)
            .map_or(0.0, |met| met.parried)
    }

    pub(super) fn record_hit(&mut self, dose: Dose, hits: u8, within: f32) -> bool {
        let Some(status) = id_of(dose.def) else {
            return false;
        };
        let Some(pending) = self
            .pending_hits
            .iter_mut()
            .find(|pending| pending.status == status)
        else {
            if hits <= 1 {
                return true;
            }
            self.pending_hits.push(PendingHits {
                status,
                count: 1,
                left: within,
            });
            return false;
        };

        pending.count = pending.count.saturating_add(1);
        pending.left = within;
        if pending.count >= hits {
            self.pending_hits.retain(|pending| pending.status != status);
            true
        } else {
            false
        }
    }

    /// Whether nobody else is giving an area of this kind.
    pub(super) fn is_zone_free(&self, zone: Zone, source: Entity) -> bool {
        !self
            .zones
            .iter()
            .any(|claim| claim.zone == zone && claim.source != source)
    }

    /// Receives an area from a source for some seconds. Returns false when it
    /// already comes from another.
    pub(super) fn claim_zone(&mut self, zone: Zone, source: Entity, seconds: f32) -> bool {
        if !self.is_zone_free(zone, source) {
            return false;
        }
        self.zones.retain(|claim| claim.zone != zone);
        self.zones.push(Claim {
            zone,
            source,
            left: seconds,
        });
        true
    }

    /// Protects a status from a purge for some seconds.
    pub(super) fn keep(&mut self, def: &StatusDef, seconds: f32) {
        for status in &mut self.active {
            if status.def.name == def.name {
                status.kept = seconds;
            }
        }
    }

    /// Removes the debuffs that can be removed. Returns whether there were any.
    pub fn cleanse(&mut self) -> bool {
        self.cleanse_where(|_| true)
    }

    /// Removes the first debuff that can be removed.
    pub fn cleanse_one(&mut self) -> bool {
        let first = self
            .active
            .iter()
            .find(|status| status.def.is_debuff && status.def.cleansable)
            .map(|status| status.def.name);
        first.is_some_and(|name| self.cleanse_where(|status| status.def.name == name))
    }

    fn cleanse_where(&mut self, chosen: impl Fn(&ActiveStatus) -> bool) -> bool {
        let removed =
            self.remove(|status| status.def.is_debuff && status.def.cleansable && chosen(status));
        if removed {
            for control in [Control::Stun, Control::Root, Control::Silence] {
                if !self
                    .active
                    .iter()
                    .any(|s| s.def.controls().any(|c| c == control))
                {
                    self.resistance.cleansed(control);
                }
            }
        }
        removed
    }

    /// Removes the buffs that can be removed. Returns whether there were any.
    pub fn purge(&mut self) -> bool {
        self.remove(|status| !status.def.is_debuff && status.def.cleansable && status.kept <= 0.0)
    }

    /// Everything goes away but what stays after a death.
    pub fn clear(&mut self) {
        let mut active = std::mem::take(&mut self.active);
        active.retain(|status| status.def.persist_death);
        *self = Self {
            active,
            ..Self::immune_to(self.innate)
        };
    }

    /// What to save, with the seconds left.
    pub fn lasting(&self) -> impl Iterator<Item = (StatusId, f32)> {
        self.active
            .iter()
            .filter(|status| status.def.is_saved())
            .filter_map(|status| Some((id_of(status.def)?, status.remaining)))
    }

    /// Puts back something that was saved. Nobody gave it.
    pub fn restore(&mut self, status: StatusId, seconds: f32) {
        let def = status.def();
        if !def.is_saved() || seconds.is_nan() || seconds <= ALMOST {
            return;
        }
        let remaining = seconds.min(def.duration);
        self.active.push(ActiveStatus {
            def,
            remaining,
            duration: def.duration,
            levels: vec![Level {
                author: None,
                cast: 0,
                damage: 0.0,
                healing: 0.0,
                damage_multiplier: 1.0,
                healing_multiplier: 1.0,
                left: remaining,
            }],
            shield: 0.0,
            arrows: arrows_of(def),
            last_shot: 0,
            wait: def.every,
            aura_wait: def.aura_every,
            kept: 0.0,
            age: 0.0,
        });
    }

    /// Time passes. Returns what the statuses do in the meantime.
    pub fn tick(&mut self, seconds: f32) -> Vec<Tick> {
        self.resistance.tick(seconds);
        self.refused.retain_mut(|(_, left)| {
            *left -= seconds;
            *left > ALMOST
        });
        self.slow_uses.retain_mut(|use_| {
            use_.left -= seconds;
            use_.left > ALMOST
        });
        self.pending_hits.retain_mut(|pending| {
            pending.left -= seconds;
            pending.left > ALMOST
        });
        self.zones.retain_mut(|claim| {
            claim.left -= seconds;
            claim.left > ALMOST
        });
        self.shares.retain_mut(|share| {
            share.left -= seconds;
            share.left > ALMOST
        });
        self.met.retain_mut(|met| {
            met.left -= seconds;
            met.left > ALMOST
        });
        let mut ticks = Vec::new();
        for status in &mut self.active {
            let elapsed = seconds.min(status.remaining);
            status.remaining -= seconds;
            status.kept -= seconds;
            status.age += elapsed;
            if status.def.longest > 0.0 && status.age >= status.def.longest - ALMOST {
                status.remaining = 0.0;
            }
            if !status.def.tick.is_empty() {
                status.wait -= elapsed;
                while status.wait <= ALMOST {
                    status.wait += status.def.every;
                    ticks.extend(status.levels.iter().filter_map(|level| {
                        Some(Tick {
                            def: status.def,
                            author: level.author?,
                            damage: level.damage,
                            healing: level.healing,
                            aura: false,
                            damage_multiplier: level.damage_multiplier,
                            healing_multiplier: level.healing_multiplier,
                            cast: level.cast,
                        })
                    }));
                }
            }
            if !status.def.aura_tick.is_empty() && status.def.aura_every > 0.0 {
                status.aura_wait -= elapsed;
                while status.aura_wait <= ALMOST {
                    status.aura_wait += status.def.aura_every;
                    ticks.extend(status.levels.iter().filter_map(|level| {
                        Some(Tick {
                            def: status.def,
                            author: level.author?,
                            damage: level.damage,
                            healing: level.healing,
                            aura: true,
                            damage_multiplier: level.damage_multiplier,
                            healing_multiplier: level.healing_multiplier,
                            cast: level.cast,
                        })
                    }));
                }
            }
        }
        for status in &mut self.active {
            if status.def.stacks_apart {
                status.levels.retain_mut(|level| {
                    level.left -= seconds;
                    level.left > ALMOST
                });
            }
        }
        self.remove(|status| status.remaining <= ALMOST || status.levels.is_empty());
        ticks
    }

    /// However a status ends, its immunity starts.
    fn remove(&mut self, should_go: impl Fn(&ActiveStatus) -> bool) -> bool {
        let count = self.active.len();
        let refused = &mut self.refused;
        self.active.retain(|status| {
            let goes = should_go(status);
            // With a longest time, only who has had all of it must rest.
            let is_due = status.def.longest <= 0.0 || status.age >= status.def.longest - ALMOST;
            if goes && is_due && status.def.immunity > 0.0 {
                refused.push((status.def, status.def.immunity));
            }
            !goes
        });
        self.active.len() < count
    }

    fn is_idle(&self) -> bool {
        self.active.is_empty()
            && self.refused.is_empty()
            && self.resistance.is_empty()
            && self.pending_hits.is_empty()
            && self.slow_uses.is_empty()
            && self.met.is_empty()
            && self.zones.is_empty()
            && self.shares.is_empty()
    }

    pub fn iter(&self) -> impl Iterator<Item = &ActiveStatus> {
        self.active.iter()
    }

    /// How many levels of a status there are. Zero without it.
    pub fn level_of(&self, def: &StatusDef) -> u8 {
        self.active
            .iter()
            .find(|status| status.def.name == def.name)
            .map_or(0, ActiveStatus::level)
    }

    pub fn is_stunned(&self) -> bool {
        self.active.iter().any(|status| status.def.stun)
    }

    pub fn is_rooted(&self) -> bool {
        self.active.iter().any(|status| status.def.root)
    }

    pub fn is_silenced(&self) -> bool {
        self.active.iter().any(|status| status.def.silence)
    }

    /// Who this character is forced to attack.
    pub fn taunted_by(&self) -> Option<Entity> {
        let status = self.active.iter().find(|status| status.def.taunt)?;
        status.levels.last()?.author
    }

    /// Sum of a change, all levels together.
    fn sum(&self, change: impl Fn(&StatusDef) -> f32) -> f32 {
        self.active
            .iter()
            .map(|status| change(status.def) * f32::from(status.level()))
            .sum()
    }

    fn limited(&self, change: impl Fn(&StatusDef) -> f32) -> f32 {
        1.0 + self.sum(change).clamp(LOWEST_CHANGE, HIGHEST_CHANGE)
    }

    /// How the statuses change a value of the character.
    pub fn multiplier(&self, stat: Stat) -> f32 {
        if stat != Stat::Speed {
            return self.limited(|def| stat.change(def));
        }
        let ignores_slows = self.is_immune_to(Control::Slow);
        let change = self.sum(|def| {
            if ignores_slows {
                def.speed.max(0.0)
            } else {
                def.speed
            }
        });
        (1.0 + change).max(LOWEST_SPEED)
    }

    pub fn taken_multiplier(&self) -> f32 {
        self.limited(|def| def.taken)
    }

    /// What changes only the damage that comes from a person.
    pub fn taken_from_players_multiplier(&self) -> f32 {
        self.limited(|def| def.taken_from_players)
    }

    pub fn heal_taken_multiplier(&self) -> f32 {
        self.limited(|def| def.heal_taken)
    }

    pub fn fame_multiplier(&self) -> f32 {
        self.limited(|def| def.fame)
    }

    /// How the statuses change the defence against a kind of damage.
    pub fn defence_multiplier(&self, school: School) -> f32 {
        self.multiplier(match school {
            School::Physical => Stat::PhysicalDefence,
            School::Magic => Stat::MagicDefence,
        })
    }

    pub fn lifesteal(&self) -> f32 {
        self.sum(|def| def.lifesteal)
    }

    pub fn reflect(&self) -> f32 {
        self.sum(|def| def.reflect)
    }

    pub fn attack_dealt(&self) -> f32 {
        self.sum(|def| def.attack_dealt)
    }

    pub fn primary_dealt(&self) -> f32 {
        self.sum(|def| def.primary_dealt)
    }

    pub fn primary_heal(&self) -> f32 {
        self.sum(|def| def.primary_heal)
    }

    pub fn attack_heal(&self) -> f32 {
        self.sum(|def| def.attack_heal)
    }

    /// How the arrows of a cast burst right now. Zero for an auto attack.
    pub fn arrow_burst(&self, cast: u32) -> Option<ArrowBurst> {
        self.active.iter().find_map(|status| status.burst_of(cast))
    }

    /// An arrow has burst on someone. A cast counts once, however many people it
    /// hits. The status ends with its last shot. Returns whether it counted.
    pub(super) fn spend_arrow(&mut self, cast: u32) -> bool {
        let Some(status) = self
            .active
            .iter_mut()
            .find(|status| status.burst_of(cast).is_some())
        else {
            return false;
        };
        let is_same_shot = cast != 0 && cast == status.last_shot;
        if status.arrows == 0 || is_same_shot {
            return false;
        }
        status.last_shot = cast;
        status.arrows -= 1;
        if status.arrows == 0 {
            status.remaining = status.remaining.min(LAST_SHOT);
        }
        true
    }

    /// Whether the character slips away from all that enemies do.
    pub fn is_evasive(&self) -> bool {
        self.active.iter().any(|status| status.def.evasive)
    }

    /// How fast the cooldowns run: 1 as usual, 5 when they last 80% less.
    pub fn cooldown_rate(&self) -> f32 {
        self.active
            .iter()
            .map(|status| 1.0 / (1.0 + status.def.cooldowns))
            .product()
    }

    /// Damage that all the shields can still absorb.
    pub fn shield(&self) -> f32 {
        self.active.iter().map(|status| status.shield).sum()
    }

    /// Takes damage away from the shields, starting from the one that ends
    /// first. Returns how much they absorbed.
    pub(super) fn absorb(&mut self, damage: f32) -> f32 {
        let mut shields: Vec<_> = self
            .active
            .iter_mut()
            .filter(|status| status.shield > 0.0)
            .collect();
        if shields.is_empty() {
            return 0.0;
        }
        shields.sort_by(|a, b| a.remaining.total_cmp(&b.remaining));
        let mut left = damage;
        for status in shields {
            let part = status.shield.min(left);
            status.shield -= part;
            left -= part;
        }
        self.remove(|status| status.def.is_shield() && status.shield <= 0.0);
        damage - left
    }
}

/// On a client only the clocks run: the server says what the statuses do.
/// Clocks run without marking a change: see [`crate::net`].
pub(crate) fn follow_statuses(time: Res<Time>, mut statuses: Query<&mut Statuses>) {
    for mut statuses in &mut statuses {
        if !statuses.is_idle() {
            statuses.bypass_change_detection().tick(time.delta_secs());
        }
    }
}

/// Time passes for all the statuses, and those with an effect over time do it.
pub(super) fn run_statuses(time: Res<Time>, mut field: Field, mut due: Local<Vec<(Entity, Tick)>>) {
    due.clear();
    for (entity, mut statuses) in field.statuses_mut() {
        if statuses.is_idle() {
            continue;
        }
        let ticks = statuses.bypass_change_detection().tick(time.delta_secs());
        due.extend(ticks.into_iter().map(|tick| (entity, tick)));
    }
    for (target, tick) in due.drain(..) {
        if tick.aura {
            field.aura_tick(target, &tick);
        } else {
            field.tick(target, &tick);
        }
    }
}
