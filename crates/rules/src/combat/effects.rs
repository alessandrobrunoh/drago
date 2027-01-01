//! What a blow does to who receives it. Spells, projectiles, auto attacks and
//! statuses all end here, so there is one formula for everything.

use bevy::{ecs::query::QueryData, ecs::system::SystemParam, prelude::*};
use bevy_replicon::prelude::Replicated;
use serde::{Deserialize, Serialize};

use super::{
    cast::{ActiveSpell, CombatEvent, LockedAim},
    crowd::{Assailants, escalation_multiplier, focus_multiplier},
    damage::{Dead, Health, Shielded},
    definition::{
        ArrowBurst, AttackDef, Control, Dose, Effect, EffectKind, Escalation, School, Shape, Side,
        StatusDef,
    },
    fight::Blow,
    mana::Mana,
    recap::Tally,
    shapes::Area,
    shove::{LONGEST_SHOVE, Shove},
    spells::{SpellId, StatusId},
    stats::{Sheet, Stat, defence_multiplier},
    status::{Given, Giver, Statuses, Tick, Zone, id_of},
};
use crate::{
    actors::{Allegiance, Body, Facing, Faction, Position, Stance, side_of},
    items::{catalog::Slot, inventory::source_of},
    mounts::Riding,
    state::AppState,
    world::grid::Map,
};

/// Seconds in which a wall throws back who walks into it.
const REPEL_TIME: f32 = 0.1;

/// Margin for which an area is still received after its pulse was due.
pub(super) const ZONE_MARGIN: f32 = 0.05;

/// Added to the number of a cast for what it opens on the ground. An interrupted
/// channel ends everything that has its own number, and these must stay.
const RAISED: u32 = 1 << 31;

/// Where a damage comes from.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Cause {
    Spell(SpellId),
    Attack,
    Status(StatusId),
    /// Damage that goes back to who dealt it.
    Reflection,
}

/// Who strikes, how, and how hard at this moment.
#[derive(Clone, Debug)]
pub struct Strike {
    pub author: Entity,
    pub cause: Cause,
    /// Number of the cast: see [`Giver::cast`].
    pub cast: u32,
    /// Recast turn for effects that trigger on a particular repeat.
    pub recast: u8,
    /// Rune selected when the spell was released.
    rune: Option<drago_content::Rune>,
    /// Position of the author.
    pub from: Vec2,
    /// Missing when the author is no longer there.
    own: Option<Stance>,
    /// Nobody fights from inside their own base, or from the city.
    is_harmless: bool,
    /// From the city one can help only who is there too: nobody can hit a healer
    /// who stands inside.
    is_from_city: bool,
    school: School,
    damage: f32,
    healing: f32,
    /// Flat health restored to the attacker after a successful auto attack.
    pub attack_heal: f32,
    lifesteal: f32,
    /// Share of the defence of who is hit that does not count.
    penetration: f32,
    burst: Option<ArrowBurst>,
    /// How much a blow that takes many people hurts more, between players.
    escalation: f32,
    /// Multiplies damage and healing on the one target, against anyone.
    scale: f32,
    /// People a projectile went through before this blow.
    pub(super) passed: usize,
}

impl Strike {
    /// Only hits by hand count for lifesteal, reflection and Focus Fire.
    fn is_direct(&self) -> bool {
        matches!(self.cause, Cause::Spell(_) | Cause::Attack)
    }
}

/// Health taken away and given back, and the threat of the spell.
#[derive(Clone, Copy, Debug, Default)]
struct Toll {
    lost: f32,
    restored: f32,
    /// Only for the enemies hit by a step: what comes after it, such as a burst
    /// or a status, has none.
    threat: f32,
}

#[derive(QueryData)]
#[query_data(mutable)]
struct Character {
    stance: Allegiance,
    position: &'static Position,
    facing: &'static mut Facing,
    body: &'static Body,
    sheet: &'static Sheet,
    health: &'static mut Health,
    mana: Option<&'static mut Mana>,
    statuses: &'static mut Statuses,
    assailants: Option<&'static mut Assailants>,
    shove: Option<&'static Shove>,
    is_shielded: Has<Shielded>,
    riding: Option<&'static mut Riding>,
}

/// The living characters, and everything that can be done to them. A system
/// that has it cannot ask for the same components in another query.
#[derive(SystemParam)]
pub struct Field<'w, 's> {
    characters: Query<'w, 's, Character, Without<Dead>>,
    commands: Commands<'w, 's>,
    events: MessageWriter<'w, CombatEvent>,
    blows: MessageWriter<'w, Blow>,
    tallies: MessageWriter<'w, Tally>,
    map: Res<'w, Map>,
    /// Of the dead too: what a person left burning is still theirs.
    factions: Query<'w, 's, &'static Faction>,
}

impl Field<'_, '_> {
    pub fn stance(&self, who: Entity) -> Option<Stance> {
        Some(self.characters.get(who).ok()?.stance.into())
    }

    pub fn position(&self, who: Entity) -> Option<Vec2> {
        Some(self.characters.get(who).ok()?.position.0)
    }

    pub fn facing(&self, who: Entity) -> Option<Vec2> {
        Some(self.characters.get(who).ok()?.facing.0)
    }

    pub fn radius(&self, who: Entity) -> Option<f32> {
        Some(self.characters.get(who).ok()?.body.0)
    }

    pub fn health(&self, who: Entity) -> Option<f32> {
        Some(self.characters.get(who).ok()?.health.fraction())
    }

    pub fn statuses(&self, who: Entity) -> Option<&Statuses> {
        Some(self.characters.get(who).ok()?.statuses)
    }

    /// One of the values of a character right now.
    pub fn stat(&self, who: Entity, stat: Stat) -> Option<f32> {
        let character = self.characters.get(who).ok()?;
        Some(stat.now(character.sheet, character.statuses))
    }

    /// Spends a fixed amount of mana, for effects that drain while active.
    pub(super) fn spend_mana(&mut self, who: Entity, amount: f32) -> bool {
        let Ok(mut character) = self.characters.get_mut(who) else {
            return false;
        };
        let Some(mana) = character.mana.as_mut() else {
            return false;
        };
        if mana.current < amount {
            return false;
        }
        mana.current -= amount;
        true
    }

    pub fn side(&self, from: Stance, who: Entity) -> Option<Side> {
        Some(side_of(from, self.stance(who)?))
    }

    /// Whether the character ignores what enemies do.
    pub fn is_shielded(&self, who: Entity) -> bool {
        self.characters.get(who).is_ok_and(|it| it.is_shielded) || self.is_in_city(who)
    }

    /// Whether what enemies do goes past the character: shielded, or rolling.
    pub fn is_out_of_reach(&self, who: Entity) -> bool {
        self.is_shielded(who) || self.statuses(who).is_some_and(Statuses::is_evasive)
    }

    /// Where the character stands at this moment. [`Shielded`] would come one
    /// step late for who crosses the border with a dash or a push.
    fn is_in_city(&self, who: Entity) -> bool {
        self.position(who).is_some_and(|at| self.map.is_safe(at))
    }

    /// Whether nothing from outside reaches the character, as in a block of ice.
    pub fn is_untouchable(&self, who: Entity) -> bool {
        self.statuses(who).is_some_and(Statuses::is_untouchable)
    }

    /// Whether a blow can do something to a character.
    fn reaches(&self, strike: &Strike, who: Entity, side: Side) -> bool {
        if self.is_untouchable(who) {
            return false;
        }
        match side {
            Side::Hostile => !strike.is_harmless && !self.is_out_of_reach(who),
            Side::Allied => !strike.is_from_city || self.is_in_city(who),
        }
    }

    pub fn face(&mut self, who: Entity, direction: Vec2) {
        if let Ok(mut character) = self.characters.get_mut(who) {
            character.facing.set_if_neq(Facing(direction));
        }
    }

    pub fn tell(&mut self, event: CombatEvent) {
        self.events.write(event);
    }

    pub fn commands(&mut self) -> Commands<'_, '_> {
        self.commands.reborrow()
    }

    pub(super) fn statuses_mut(&mut self) -> impl Iterator<Item = (Entity, Mut<'_, Statuses>)> {
        self.characters
            .iter_mut()
            .map(|character| (character.stance.0, character.statuses))
    }

    /// How a character strikes right now with a spell. `None` for the dead.
    pub fn spell_strike(
        &self,
        author: Entity,
        spell: SpellId,
        rune: Option<drago_content::Rune>,
        recast: u8,
        cast: u32,
    ) -> Option<Strike> {
        let def = spell.runic_def(rune);
        let mut strike =
            self.strike(author, Cause::Spell(spell), def.school, def.is_arrow, cast)?;
        strike.rune = rune;
        strike.recast = recast;
        Some(strike)
    }

    /// How a character strikes right now with its weapon. `None` for the dead.
    pub fn attack_strike(&self, author: Entity, attack: &AttackDef) -> Option<Strike> {
        let school = Some(attack.school);
        self.strike(author, Cause::Attack, school, attack.is_arrow, 0)
    }

    fn strike(
        &self,
        author: Entity,
        cause: Cause,
        school: Option<School>,
        is_arrow: bool,
        cast: u32,
    ) -> Option<Strike> {
        let character = self.characters.get(author).ok()?;
        let own = Stance::from(character.stance);
        let (sheet, statuses) = (character.sheet, character.statuses);
        let is_from_city = self.map.is_safe(character.position.0);
        let is_attack = matches!(cause, Cause::Attack);
        let is_primary =
            matches!(cause, Cause::Spell(spell) if super::runic::is_primary_spell(spell));
        let damage = Stat::Damage.now(sheet, statuses)
            * if is_attack {
                1.0 + statuses.attack_dealt()
            } else if is_primary {
                1.0 + statuses.primary_dealt()
            } else {
                1.0
            };
        let healing = Stat::Healing.now(sheet, statuses)
            * if is_primary {
                1.0 + statuses.primary_heal()
            } else {
                1.0
            };
        Some(Strike {
            author,
            cause,
            cast,
            recast: 0,
            rune: None,
            from: character.position.0,
            own: Some(own),
            is_harmless: is_from_city || (character.is_shielded && own.is_in_battle()),
            is_from_city,
            school: school.unwrap_or(School::Physical),
            damage,
            healing,
            attack_heal: if is_attack {
                statuses.attack_heal()
            } else {
                0.0
            },
            lifesteal: statuses.lifesteal(),
            penetration: sheet.0.penetration,
            burst: statuses.arrow_burst(cast).filter(|_| is_arrow),
            escalation: 1.0,
            scale: 1.0,
            passed: 0,
        })
    }

    /// Characters in an area, or only `single` for the shapes that take one.
    pub fn touched(&self, own: Stance, area: &Area, single: Option<Entity>) -> Vec<(Entity, Side)> {
        self.characters
            .iter()
            .filter(|character| match area.shape {
                Shape::Unit | Shape::Contact => Some(character.stance.0) == single,
                _ => area.touches(character.position.0, character.body.0),
            })
            .map(|character| {
                let other = Stance::from(character.stance);
                (other.entity(), side_of(own, other))
            })
            // Who can receive nothing takes no place among the allies of a
            // spell with a limit. Enemies stay, to see that nothing happens.
            .filter(|&(who, side)| side == Side::Hostile || !self.is_untouchable(who))
            .collect()
    }

    /// Living characters of a side around a point, the nearest first.
    pub fn around(&self, own: Stance, center: Vec2, radius: f32, side: Side) -> Vec<Entity> {
        let area = Area {
            shape: Shape::Circle { radius },
            origin: center,
            direction: Vec2::X,
        };
        let gap = |who: &Entity| {
            let position = self.position(*who).unwrap_or(center);
            position.distance_squared(center)
        };
        let mut found: Vec<Entity> = self
            .touched(own, &area, None)
            .into_iter()
            .filter(|(_, other)| *other == side)
            .map(|(who, _)| who)
            .collect();
        found.sort_by(|a, b| gap(a).total_cmp(&gap(b)));
        found
    }

    /// All the effects of a blow on all those it touches. Returns who received
    /// at least one, for the [`super::action`] of the spell.
    pub fn hit(
        &mut self,
        strike: &Strike,
        area: &Area,
        touched: &[(Entity, Side)],
        effects: &[Effect],
    ) -> Vec<Entity> {
        // The blow breaks on the ice: whoever struck sees that it did nothing.
        for &(who, side) in touched {
            if side == Side::Hostile
                && !strike.is_harmless
                && effects.iter().any(|effect| effect.side == side)
                && self.is_untouchable(who)
            {
                self.events.write(CombatEvent::Absorbed {
                    target: who,
                    amount: 0.0,
                });
            }
        }
        let reached: Vec<(Entity, Side)> = touched
            .iter()
            .copied()
            .filter(|(who, side)| {
                self.health(*who).is_some_and(|health| health > 0.0)
                    && self.reaches(strike, *who, *side)
                    && effects.iter().any(|effect| effect.side == *side)
            })
            .collect();
        let foes: Vec<Entity> = reached
            .iter()
            .filter(|(_, side)| *side == Side::Hostile)
            .map(|(who, _)| *who)
            .collect();
        let people = foes.iter().filter(|who| self.is_player(**who)).count();
        let allies = reached
            .iter()
            .filter(|(who, side)| *side == Side::Allied && self.is_player(*who))
            .count();
        // A runic spell scales only as it says, the others with the crowd.
        let (runic, scaling) = match strike.cause {
            Cause::Spell(spell) => (spell.is_runic(), spell.runic_def(strike.rune).escalation),
            _ => (false, None),
        };
        let (mut crowd, mut help) = if runic {
            (1.0, 1.0)
        } else {
            (escalation_multiplier(people), 1.0)
        };
        if let Some(Escalation::Area { .. }) = scaling {
            let of = |count| super::runic::escalation_multiplier(scaling, 0, count).unwrap_or(1.0);
            (crowd, help) = (of(people), of(allies));
        }
        // Who keeps a spell on keeps what it gives to itself.
        let has_caster_heal = effects
            .iter()
            .any(|effect| matches!(effect.kind, EffectKind::HealCaster(_)));
        for (order, (who, side)) in reached.iter().enumerate() {
            let scale = match scaling {
                Some(Escalation::Ordered { .. }) => super::runic::escalation_multiplier(
                    scaling,
                    strike.passed + order,
                    reached.len(),
                )
                .unwrap_or(1.0),
                _ if *side == Side::Allied => help,
                _ => 1.0,
            };
            let target_strike = Strike {
                escalation: crowd,
                scale,
                ..strike.clone()
            };
            let mut toll = Toll::default();
            if *side == Side::Hostile
                && let Cause::Spell(spell) = target_strike.cause
            {
                self.meet(&target_strike, *who);
                toll.threat = spell.runic_def(target_strike.rune).threat;
            }
            for effect in effects {
                if effect.side == *side
                    && !effect.on_caster
                    && let EffectKind::ConditionalDamage { status, amount } = effect.kind
                    && self
                        .statuses(*who)
                        .is_some_and(|statuses| statuses.level_of(status.def()) > 0)
                {
                    let part =
                        self.apply(&target_strike, *who, EffectKind::Damage(amount), Some(area));
                    toll.lost += part.lost;
                    toll.restored += part.restored;
                }
            }
            for effect in effects {
                if effect.side == *side
                    && !effect.on_caster
                    && !matches!(effect.kind, EffectKind::ConditionalDamage { .. })
                    // The caster gets its own amount, not that of the others too.
                    && !(has_caster_heal
                        && *who == strike.author
                        && matches!(effect.kind, EffectKind::Heal(_)))
                {
                    let part = self.apply(&target_strike, *who, effect.kind, Some(area));
                    toll.lost += part.lost;
                    toll.restored += part.restored;
                }
            }
            self.blow(&target_strike, *who, *side, toll);
        }
        let caster_strike = Strike {
            escalation: crowd,
            ..strike.clone()
        };
        for effect in effects.iter().filter(|effect| effect.on_caster) {
            match effect.kind {
                EffectKind::HealCaster(amount) => {
                    self.apply(
                        &caster_strike,
                        caster_strike.author,
                        EffectKind::Heal(amount),
                        None,
                    );
                }
                EffectKind::ShieldPerTarget { amount, duration } if !foes.is_empty() => {
                    let dose = Dose::new(StatusId::Warded.def())
                        .lasting(duration)
                        .shielding(amount * foes.len() as f32);
                    self.give(&caster_strike, caster_strike.author, dose);
                }
                _ if !foes.is_empty() => {
                    self.apply(&caster_strike, caster_strike.author, effect.kind, None);
                }
                _ => {}
            }
        }
        if !foes.is_empty() {
            let strike = caster_strike;
            self.burst(&strike, &foes, effects);
            if strike.burst.is_some()
                && let Ok(mut author) = self.characters.get_mut(strike.author)
                && author
                    .statuses
                    .bypass_change_detection()
                    .spend_arrow(strike.cast)
            {
                author.statuses.set_changed();
            }
        }
        reached.into_iter().map(|(who, _)| who).collect()
    }

    /// One effect, without a step around it.
    pub fn affect(&mut self, strike: &Strike, who: Entity, effect: EffectKind) {
        let Some(side) = strike.own.and_then(|own| self.side(own, who)) else {
            return;
        };
        if !self.reaches(strike, who, side) {
            return;
        }
        if side == Side::Hostile && matches!(strike.cause, Cause::Spell(_)) {
            self.meet(strike, who);
        }
        let toll = self.apply(strike, who, effect, None);
        self.blow(strike, who, side, toll);
    }

    /// An enemy cast arrives on a character, who may be waiting to parry it.
    fn meet(&mut self, strike: &Strike, who: Entity) {
        // What does not come from a cast cannot be told apart from the next.
        if strike.cast == 0 {
            return;
        }
        let Ok(mut target) = self.characters.get_mut(who) else {
            return;
        };
        let parried = target
            .statuses
            .bypass_change_detection()
            .meet(strike.author, strike.cast);
        if !parried {
            return;
        }
        target.statuses.set_changed();
        let tailwind = Dose::new(StatusId::Tailwind.def()).lasting(2.0);
        let own = Giver {
            author: who,
            cast: 0,
            damage: 1.0,
            healing: 1.0,
        };
        if target.statuses.apply(tailwind, own) == Given::Added {
            self.events.write(CombatEvent::StatusApplied {
                target: who,
                status: tailwind.def,
            });
        }
    }

    /// Arrows that burst on each enemy they hit. Whoever is near several of them
    /// is caught by one burst only.
    fn burst(&mut self, strike: &Strike, foes: &[Entity], effects: &[Effect]) {
        let (Some(burst), Some(own)) = (strike.burst, strike.own) else {
            return;
        };
        let damage: f32 = effects
            .iter()
            .filter_map(|effect| match effect.kind {
                EffectKind::Damage(amount) => Some(amount),
                _ => None,
            })
            .sum();
        if damage <= 0.0 && burst.damage <= 0.0 && burst.healing <= 0.0 && burst.status.is_none() {
            return;
        }
        let mut victims = Vec::new();
        for at in foes
            .iter()
            .filter_map(|who| self.position(*who))
            .collect::<Vec<_>>()
        {
            for side in [Side::Hostile, Side::Allied] {
                if (side == Side::Hostile
                    && damage <= 0.0
                    && burst.damage <= 0.0
                    && burst.status.is_none())
                    || (side == Side::Allied && burst.healing <= 0.0)
                {
                    continue;
                }
                for victim in self.around(own, at, burst.radius, side) {
                    if self.health(victim).is_some_and(|health| health > 0.0)
                        && !victims.contains(&(victim, side))
                    {
                        victims.push((victim, side));
                    }
                }
            }
            self.events.write(CombatEvent::Burst {
                caster: strike.author,
                at,
                radius: burst.radius,
            });
        }
        // The burst is not bound to the targets of the spell: an arrow that
        // stops on the first one still bursts around it.
        let people = victims
            .iter()
            .filter(|(who, side)| *side == Side::Hostile && self.is_player(*who))
            .count();
        let runic = matches!(strike.cause, Cause::Spell(spell) if spell.is_runic());
        let strike = Strike {
            burst: None,
            escalation: if runic {
                1.0
            } else {
                escalation_multiplier(people)
            },
            ..strike.clone()
        };
        for (victim, side) in victims {
            if side == Side::Hostile {
                let arrow = if burst.boosted {
                    damage * (1.0 + burst.bonus)
                } else {
                    damage
                };
                let burst_damage = arrow * burst.share + burst.damage;
                if burst_damage > 0.0 {
                    self.affect(&strike, victim, EffectKind::Damage(burst_damage));
                }
                if let Some(status) = burst.status {
                    self.affect(&strike, victim, EffectKind::Apply(status));
                }
            } else if burst.healing > 0.0 {
                self.affect(&strike, victim, EffectKind::Heal(burst.healing));
            }
        }
    }

    /// What a status does by itself.
    pub(super) fn tick(&mut self, who: Entity, tick: &Tick) {
        // Death is marked later. A second level must not take the kill.
        if self.health(who).is_none_or(|health| health <= 0.0) {
            return;
        }
        let Some(id) = id_of(tick.def) else {
            return;
        };
        let strike = Strike {
            author: tick.author,
            cause: Cause::Status(id),
            cast: tick.cast,
            recast: 0,
            rune: None,
            from: Vec2::ZERO,
            own: self.stance(tick.author),
            // A base does not stop what its people did before entering it.
            is_harmless: self.is_in_city(tick.author),
            // Who received a buff keeps it, wherever both of them go.
            is_from_city: false,
            school: tick.def.school.unwrap_or(School::Magic),
            // The levels already have the strength of their author.
            damage: 1.0,
            healing: 1.0,
            attack_heal: 0.0,
            lifesteal: 0.0,
            penetration: self
                .characters
                .get(tick.author)
                .map_or(0.0, |author| author.sheet.0.penetration),
            burst: None,
            escalation: 1.0,
            scale: 1.0,
            passed: 0,
        };
        // The one who carries an aura counts as reached by it.
        if !tick.def.aura_tick.is_empty()
            && !self.claim_zone(who, Zone::Aura(id), who, tick.def.every + ZONE_MARGIN)
        {
            return;
        }
        if tick.damage > 0.0 && self.reaches(&strike, who, Side::Hostile) {
            let lost = self.damage(&strike, who, tick.damage);
            let toll = Toll {
                lost,
                ..Toll::default()
            };
            self.blow(&strike, who, Side::Hostile, toll);
        }
        if tick.healing > 0.0 {
            let restored = self.heal(&strike, who, tick.healing);
            let toll = Toll {
                restored,
                ..Toll::default()
            };
            self.blow(&strike, who, Side::Allied, toll);
        }
    }

    /// Whether nobody else is giving `who` an area of this kind.
    pub(super) fn is_zone_free(&self, who: Entity, zone: Zone, source: Entity) -> bool {
        self.statuses(who)
            .is_none_or(|statuses| statuses.is_zone_free(zone, source))
    }

    pub(super) fn claim_zone(
        &mut self,
        who: Entity,
        zone: Zone,
        source: Entity,
        seconds: f32,
    ) -> bool {
        self.characters.get_mut(who).is_ok_and(|mut target| {
            target
                .statuses
                .bypass_change_detection()
                .claim_zone(zone, source, seconds)
        })
    }

    /// Protects a status from a purge for some seconds.
    pub(super) fn keep(&mut self, who: Entity, status: &StatusDef, seconds: f32) {
        if let Ok(mut target) = self.characters.get_mut(who) {
            target
                .statuses
                .bypass_change_detection()
                .keep(status, seconds);
        }
    }

    pub(super) fn aura_tick(&mut self, bearer: Entity, tick: &Tick) {
        let Some(own) = self.stance(tick.author) else {
            return;
        };
        let Some(center) = self.position(bearer) else {
            return;
        };
        let Some(id) = id_of(tick.def) else {
            return;
        };
        let area = Area {
            shape: Shape::Circle {
                radius: tick.def.aura_radius,
            },
            origin: center,
            direction: Vec2::X,
        };
        let touched = self.touched(own, &area, None);
        for (target, side) in touched {
            if target == bearer
                || !tick
                    .def
                    .aura_tick
                    .iter()
                    .any(|effect| effect.side == side && !effect.on_caster)
            {
                continue;
            }
            let every = tick.def.aura_every + ZONE_MARGIN;
            if !self.claim_zone(target, Zone::Aura(id), bearer, every) {
                continue;
            }
            let Some(mut strike) = self.strike(
                tick.author,
                Cause::Status(id),
                tick.def.school,
                false,
                tick.cast,
            ) else {
                continue;
            };
            strike.damage = tick.damage_multiplier;
            strike.healing = tick.healing_multiplier;
            for effect in tick
                .def
                .aura_tick
                .iter()
                .filter(|effect| effect.side == side && !effect.on_caster)
            {
                self.affect(&strike, target, effect.kind);
            }
        }
    }

    fn is_player(&self, who: Entity) -> bool {
        self.stance(who)
            .is_some_and(|stance| stance.faction() == Faction::Player)
    }

    fn blow(&mut self, strike: &Strike, target: Entity, side: Side, toll: Toll) {
        self.blows.write(Blow {
            author: strike.author,
            target,
            side,
            lost: toll.lost,
            restored: toll.restored,
            threat: toll.threat,
        });
    }

    fn apply(
        &mut self,
        strike: &Strike,
        who: Entity,
        effect: EffectKind,
        area: Option<&Area>,
    ) -> Toll {
        let mut toll = Toll::default();
        // A character killed by the same blow receives nothing more, and one
        // in the ice nothing at all.
        if self.health(who).is_none_or(|health| health <= 0.0) || self.is_untouchable(who) {
            return toll;
        }
        match effect {
            EffectKind::Damage(base) => {
                let bonus = strike.burst.map_or(0.0, |burst| burst.bonus);
                toll.lost = self.damage(strike, who, base * strike.scale * (1.0 + bonus));
            }
            EffectKind::Heal(base) => toll.restored = self.heal(strike, who, base * strike.scale),
            EffectKind::RestoreMana(amount) => self.restore_mana(who, amount),
            EffectKind::Apply(dose) => toll = self.give(strike, who, dose),
            EffectKind::Cleanse => {
                if self.change_statuses(who, Statuses::cleanse) {
                    self.events.write(CombatEvent::Cleansed { target: who });
                }
            }
            EffectKind::CleanseOne => {
                if self.change_statuses(who, Statuses::cleanse_one) {
                    self.events.write(CombatEvent::Cleansed { target: who });
                }
            }
            EffectKind::Purge => {
                if self.change_statuses(who, Statuses::purge) {
                    self.events.write(CombatEvent::Purged { target: who });
                }
            }
            EffectKind::Push(tiles) => self.push(strike, who, tiles),
            EffectKind::Pull(tiles) => self.pull(strike, who, tiles),
            EffectKind::PullToPoint(distance) => {
                if let Some(area) = area {
                    self.pull_to_point(strike, who, area, distance);
                }
            }
            EffectKind::PullToCenter(tiles) => {
                if let Some(area) = area {
                    self.pull_to_center(who, area, tiles);
                }
            }
            EffectKind::ConditionalDamage { .. } => {}
            EffectKind::ApplyAfterHits { dose, hits, within } => {
                let reached = self
                    .characters
                    .get_mut(who)
                    .is_ok_and(|mut target| target.statuses.record_hit(dose, hits, within));
                if reached {
                    toll = self.give(strike, who, dose);
                }
            }
            EffectKind::ApplyOnRecast { dose, cast } => {
                if strike.recast == cast {
                    toll = self.give(strike, who, dose);
                }
            }
            EffectKind::Raise(spell) => self.raise(strike, who, spell),
            EffectKind::DenyPassage => {}
            EffectKind::ShieldPerTarget { .. } => {}
            EffectKind::HealCaster(_) => {}
            EffectKind::Repel(tiles) => {
                if let Some(area) = area {
                    self.repel(who, tiles, area);
                }
            }
        }
        toll
    }

    /// Another spell starts where a character stands, as if its author had aimed
    /// it there. It goes on by itself, even if the one that opened it stops.
    fn raise(&mut self, strike: &Strike, who: Entity, spell: SpellId) {
        let Some(at) = self.position(who) else {
            return;
        };
        self.commands.spawn((
            ActiveSpell {
                spell,
                rune: strike.rune,
                recast: 0,
                cast: strike.cast | RAISED,
                caster: strike.author,
                aim: LockedAim {
                    origin: at,
                    direction: (at - strike.from).try_normalize().unwrap_or(Vec2::X),
                    point: at,
                    unit: None,
                },
                elapsed: 0.0,
                next_step: 0,
                trail: None,
            },
            Replicated,
            DespawnOnExit(AppState::Playing),
        ));
    }

    /// The only place where health goes down. Returns how much really did.
    fn damage(&mut self, strike: &Strike, who: Entity, base: f32) -> f32 {
        let is_between_players = self.is_player(who)
            && strike
                .own
                .is_some_and(|own| own.faction() == Faction::Player);
        let is_direct = strike.is_direct();
        let author = strike.own.map(|own| own.faction());
        let author = author.or_else(|| self.factions.get(strike.author).ok().copied());
        let is_from_another_player = strike.author != who && author == Some(Faction::Player);
        let Ok(mut target) = self.characters.get_mut(who) else {
            return 0.0;
        };
        let mut amount = base * strike.damage;
        if is_between_players {
            if let Some(assailants) = &mut target.assailants {
                if is_direct {
                    assailants.remember(strike.author);
                }
                amount *= focus_multiplier(assailants.count());
            }
            amount *= strike.escalation;
        }
        // The shield takes the whole blow: what protects the body works only on
        // what gets past it.
        let shield = absorb(&mut target, amount);
        let defence = match strike.school {
            School::Physical => target.sheet.0.physical_defence,
            School::Magic => target.sheet.0.magic_defence,
        };
        let defence = defence
            * target.statuses.defence_multiplier(strike.school)
            * (1.0 - strike.penetration);
        let from_players = if is_from_another_player {
            target.statuses.taken_from_players_multiplier()
        } else {
            1.0
        };
        let blow = (amount - shield)
            * (1.0 - target.statuses.parried(strike.author, strike.cast))
            * target.statuses.taken_multiplier()
            * from_players
            * defence_multiplier(defence);
        let lost = wound(&mut target, shield, blow);
        let reflected = if is_direct {
            target.statuses.reflect() * lost.health
        } else {
            0.0
        };
        self.tallies.write(Tally::Damage {
            author: strike.author,
            target: who,
            cause: strike.cause,
            shielded: shield,
            stopped: (amount - shield - blow).max(0.0),
            taken: lost.health,
            is_fatal: is_fatal(&target, &lost),
        });
        let source = is_direct.then_some(strike.author);
        self.tell_damage(source, strike.cause, strike.school, who, &lost);

        if is_direct && strike.lifesteal > 0.0 && lost.health > 0.0 {
            self.recover(strike.author, lost.health * strike.lifesteal);
        }
        if reflected > 0.0 && strike.author != who && !self.is_out_of_reach(strike.author) {
            self.reflect(who, strike.author, strike.school, reflected);
        }
        lost.health
    }

    /// Part of the damage goes back, as it is: it does not start another
    /// reflection or give health back, or two people would hit each other
    /// forever.
    fn reflect(&mut self, from: Entity, to: Entity, school: School, amount: f32) {
        let Ok(mut author) = self.characters.get_mut(to) else {
            return;
        };
        if author.statuses.is_untouchable() {
            return;
        }
        let shield = absorb(&mut author, amount);
        let lost = wound(&mut author, shield, amount - shield);
        self.tallies.write(Tally::Damage {
            author: from,
            target: to,
            cause: Cause::Reflection,
            shielded: shield,
            stopped: 0.0,
            taken: lost.health,
            is_fatal: is_fatal(&author, &lost),
        });
        self.tell_damage(Some(from), Cause::Reflection, school, to, &lost);
        self.blows.write(Blow {
            author: from,
            target: to,
            side: Side::Hostile,
            lost: lost.health,
            restored: 0.0,
            threat: 0.0,
        });
    }

    fn tell_damage(
        &mut self,
        source: Option<Entity>,
        cause: Cause,
        school: School,
        target: Entity,
        lost: &Lost,
    ) {
        if lost.shield > 0.0 {
            self.events.write(CombatEvent::Absorbed {
                target,
                amount: lost.shield,
            });
        }
        if lost.blow > 0.0 {
            self.events.write(CombatEvent::Damaged {
                source,
                cause,
                school,
                target,
                amount: lost.blow,
            });
        }
    }

    fn heal(&mut self, strike: &Strike, who: Entity, base: f32) -> f32 {
        let Some(statuses) = self.statuses(who) else {
            return 0.0;
        };
        let amount = base * strike.healing * statuses.heal_taken_multiplier();
        self.recover(who, amount)
    }

    /// Gives health to who is still alive. Returns how much really came back.
    fn recover(&mut self, who: Entity, amount: f32) -> f32 {
        let Ok(mut target) = self.characters.get_mut(who) else {
            return 0.0;
        };
        let before = target.health.current;
        // Neither a healer nor its own lifesteal gets through the ice.
        if before <= 0.0 || target.statuses.is_untouchable() {
            return 0.0;
        }
        target.health.heal(amount);
        let restored = target.health.current - before;
        self.tallies.write(Tally::Heal {
            target: who,
            amount: restored,
        });
        self.events.write(CombatEvent::Healed {
            target: who,
            amount,
        });
        restored
    }

    fn restore_mana(&mut self, who: Entity, amount: f32) {
        if let Ok(mut target) = self.characters.get_mut(who)
            && let Some(mana) = &mut target.mana
        {
            mana.restore(amount);
            self.events.write(CombatEvent::Restored {
                target: who,
                amount,
            });
        }
    }

    /// Gives a status, with what it does as soon as it is there.
    fn give(&mut self, strike: &Strike, who: Entity, dose: Dose) -> Toll {
        let mut toll = Toll::default();
        let giver = Giver {
            author: strike.author,
            cast: strike.cast,
            damage: strike.damage,
            healing: strike.healing,
        };
        let limited_slow = match strike.cause {
            Cause::Spell(spell) => {
                spell.is_runic()
                    || source_of(spell).is_some_and(|(slot, _)| {
                        matches!(slot, Slot::Helmet | Slot::Armor | Slot::Shoes)
                    })
            }
            _ => false,
        };
        let Ok(mut target) = self.characters.get_mut(who) else {
            return toll;
        };
        let mut dose = dose;
        if dose.def.health_shield > 0.0 {
            // It follows the health of the bearer, not the strength of the giver,
            // which the status multiplies it by.
            let share = dose.def.health_shield / giver.healing.max(f32::EPSILON);
            dose.shield = target.health.max * share;
        }
        let given =
            target
                .statuses
                .bypass_change_detection()
                .apply_limited(dose, giver, limited_slow);
        if given == Given::Refused {
            return toll;
        }
        target.statuses.set_changed();
        if given == Given::Renewed {
            return toll;
        }
        self.events.write(CombatEvent::StatusApplied {
            target: who,
            status: dose.def,
        });
        let own = Strike {
            cause: id_of(dose.def).map_or(strike.cause, Cause::Status),
            school: dose.def.school.unwrap_or(strike.school),
            lifesteal: 0.0,
            burst: None,
            escalation: 1.0,
            scale: 1.0,
            ..strike.clone()
        };
        for effect in dose.def.on_apply {
            let part = self.apply(&own, who, effect.kind, None);
            toll.lost += part.lost;
            toll.restored += part.restored;
        }
        toll
    }

    fn change_statuses(&mut self, who: Entity, change: fn(&mut Statuses) -> bool) -> bool {
        self.characters.get_mut(who).is_ok_and(|mut target| {
            let has_changed = change(target.statuses.bypass_change_detection());
            if has_changed {
                target.statuses.set_changed();
            }
            has_changed
        })
    }

    fn push(&mut self, strike: &Strike, who: Entity, tiles: f32) {
        let Some(offset) = self.position(who).map(|position| position - strike.from) else {
            return;
        };
        let direction = offset
            .try_normalize()
            .or_else(|| self.facing(strike.author))
            .unwrap_or(Vec2::X);
        self.shove(who, direction, tiles);
    }

    /// Up to right in front of who pulls, never through it.
    fn pull(&mut self, strike: &Strike, who: Entity, tiles: f32) {
        let (Some(position), Some(radius)) = (self.position(who), self.radius(who)) else {
            return;
        };
        let offset = strike.from - position;
        let bodies = radius + self.radius(strike.author).unwrap_or(0.0);
        let gap = offset.length() - bodies;
        if gap > 0.0 {
            self.shove(who, offset.normalize_or_zero(), tiles.min(gap));
        }
    }

    /// Pulls to a point a fixed distance ahead of the caster, along the cast.
    fn pull_to_point(&mut self, strike: &Strike, who: Entity, area: &Area, distance: f32) {
        let Some(position) = self.position(who) else {
            return;
        };
        let destination = strike.from + area.direction * distance;
        if let Some((direction, tiles)) = pull_vector(position, destination, None) {
            self.shove(who, direction, tiles);
        }
    }

    /// Pulls towards the center of the area, without moving beyond it.
    fn pull_to_center(&mut self, who: Entity, area: &Area, tiles: f32) {
        let Some(position) = self.position(who) else {
            return;
        };
        if let Some((direction, tiles)) = pull_vector(position, area.origin, Some(tiles)) {
            self.shove(who, direction, tiles);
        }
    }

    /// A push or a pull. The more often it happens, the shorter it is.
    fn shove(&mut self, who: Entity, direction: Vec2, tiles: f32) {
        let Ok(mut target) = self.characters.get_mut(who) else {
            return;
        };
        let Some(share) = target.statuses.resist(Control::Shove, LONGEST_SHOVE) else {
            return;
        };
        let shove = Shove::forced(direction, tiles * share, LONGEST_SHOVE * share);
        self.start_shove(who, shove);
    }

    /// Out of a wall, on the side from which one came. It is not counted as a
    /// push, or after a few tries one would walk through the wall. Who dashes
    /// gets past.
    fn repel(&mut self, who: Entity, tiles: f32, area: &Area) {
        let Ok(target) = self.characters.get(who) else {
            return;
        };
        let is_dashing = target.shove.is_some_and(|shove| !shove.is_forced());
        if is_dashing || target.statuses.is_immune_to(Control::Shove) {
            return;
        }
        // Where it was a moment ago: a fast one may already be past the middle.
        let before = target.position.0 - target.facing.0 * 0.4;
        let side = (before - area.origin).dot(area.direction);
        let direction = if side < 0.0 {
            -area.direction
        } else {
            area.direction
        };
        self.start_shove(who, Shove::forced(direction, tiles, REPEL_TIME));
    }

    fn start_shove(&mut self, who: Entity, shove: Shove) {
        self.commands.entity(who).insert(shove);
        self.events.write(CombatEvent::Shoved { target: who });
    }
}

pub(super) fn pull_vector(
    from: Vec2,
    destination: Vec2,
    max_tiles: Option<f32>,
) -> Option<(Vec2, f32)> {
    let offset = destination - from;
    let distance = offset.length();
    if distance <= f32::EPSILON {
        return None;
    }
    Some((
        offset / distance,
        max_tiles.map_or(distance, |max_tiles| distance.min(max_tiles)),
    ))
}

/// Whether a blow took the last health. The animal takes those of who rides.
fn is_fatal(target: &CharacterItem<'_, '_>, lost: &Lost) -> bool {
    target.riding.is_none() && lost.health > 0.0 && target.health.current <= 0.0
}

/// What a blow took away.
struct Lost {
    /// Absorbed by the shields.
    shield: f32,
    /// What was left of the blow after them.
    blow: f32,
    /// Health that was really there to lose.
    health: f32,
}

/// What the shields stop of a blow. Statuses are not marked as changed when
/// there is no shield.
fn absorb(target: &mut CharacterItem<'_, '_>, amount: f32) -> f32 {
    if target.statuses.shield() > 0.0 {
        target.statuses.absorb(amount)
    } else {
        0.0
    }
}

/// Takes health away, from the animal for who is riding. `shield` is what was
/// already absorbed and `blow` what is left.
fn wound(target: &mut CharacterItem<'_, '_>, shield: f32, blow: f32) -> Lost {
    let left = match &target.riding {
        Some(riding) => riding.health.current,
        None => target.health.current,
    };
    let lost = blow.min(left);
    if lost > 0.0 {
        match &mut target.riding {
            Some(riding) => riding.health.current -= lost,
            None => target.health.current -= lost,
        }
    }
    Lost {
        shield,
        blow,
        health: lost,
    }
}
