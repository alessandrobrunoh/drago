//! The single road every spell takes, from the request to its last step.
//! Nothing here knows whether the caster is the player, an enemy or the dragon.

use bevy::{ecs::entity::MapEntities, platform::collections::HashMap, prelude::*};
use bevy_replicon::prelude::Replicated;
use serde::{Deserialize, Serialize};

use super::{
    damage::{Dead, Health, Power, Shielded, damage_amount},
    definition::{Effect, EffectKind, Shape, Side, SpellDef, StatusDef, Step, Targeting},
    fight::Blow,
    shapes::Area,
    spells::SpellId,
    status::{self, Statuses},
};
use crate::{
    actors::{Allegiance, Body, Facing, Mover, Position, Stance, side_of},
    state::AppState,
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

/// Area hit by a step. `caster` is the current position of the caster, `unit`
/// the current position of the aimed character.
pub fn step_area(def: &SpellDef, step: &Step, aim: &LockedAim, caster: Vec2, unit: Vec2) -> Area {
    let origin = match def.targeting {
        Targeting::Caster => caster,
        Targeting::Direction => aim.origin,
        Targeting::Ground => aim.point,
        Targeting::Unit(_) => unit,
    };
    Area {
        shape: step.shape,
        origin: origin + Vec2::from(step.offset),
        direction: aim.direction,
    }
}

/// Fixes the aim: points beyond the range are brought back to its edge.
pub fn lock_aim(def: &SpellDef, from: Vec2, facing: Vec2, aim: Aim) -> LockedAim {
    let offset = aim.point - from;
    LockedAim {
        origin: from,
        direction: offset.try_normalize().unwrap_or(facing),
        point: from + offset.clamp_length_max(def.range),
        unit: aim.unit,
    }
}

type Caster<'w, 's> = Query<
    'w,
    's,
    (
        &'static Position,
        &'static mut Facing,
        Allegiance,
        &'static Statuses,
        &'static mut Cooldowns,
        &'static mut Mover,
        Has<Casting>,
        Has<Shielded>,
    ),
    Without<Dead>,
>;

pub(super) fn start_casts(
    mut commands: Commands,
    mut requests: MessageReader<CastRequest>,
    mut casters: Caster,
    targets: Query<(Allegiance, &Position, &Body), Without<Dead>>,
    mut events: MessageWriter<CombatEvent>,
) {
    for request in requests.read() {
        let def = request.spell.def();
        let Ok((position, mut facing, own, statuses, mut cooldowns, mut mover, busy, shielded)) =
            casters.get_mut(request.caster)
        else {
            continue;
        };
        let own = Stance::from(own);
        // Nobody fights from inside their own base.
        let is_guarded = shielded && own.is_in_battle();
        let is_busy = busy && !def.is_instant();
        if is_busy || is_guarded || statuses.is_stunned() || !cooldowns.is_ready(request.spell) {
            continue;
        }
        let mut aim = request.aim;
        if let Targeting::Unit(side) = def.targeting {
            let Some((other, target, body)) = aim.unit.and_then(|unit| targets.get(unit).ok())
            else {
                continue;
            };
            let in_range = position.0.distance(target.0) <= def.range + body.0;
            if side_of(own, other.into()) != side || !in_range {
                continue;
            }
            aim.point = target.0;
        }
        let aim = lock_aim(def, position.0, facing.0, aim);
        if def.is_instant() {
            // The character goes on with whatever it was doing.
            cooldowns.start(request.spell);
            release(
                &mut commands,
                &mut events,
                request.caster,
                request.spell,
                aim,
            );
            continue;
        }
        if def.targeting != Targeting::Caster {
            facing.0 = aim.direction;
        }
        mover.stop();
        // Replaces the component only in the same tick, when requests are doubled.
        commands.entity(request.caster).insert(Casting {
            spell: request.spell,
            aim,
            elapsed: 0.0,
        });
    }
}

/// The spell leaves its caster: from now on its steps run on their own.
fn release(
    commands: &mut Commands,
    events: &mut MessageWriter<CombatEvent>,
    caster: Entity,
    spell: SpellId,
    aim: LockedAim,
) {
    commands.spawn((
        ActiveSpell {
            spell,
            caster,
            aim,
            elapsed: 0.0,
            next_step: 0,
        },
        Replicated,
        DespawnOnExit(AppState::Playing),
    ));
    events.write(CombatEvent::Released { caster, spell });
}

/// Clocks run without marking a change: see [`crate::net`].
pub(crate) fn tick_cooldowns(time: Res<Time>, mut cooldowns: Query<&mut Cooldowns>) {
    for mut cooldowns in &mut cooldowns {
        if !cooldowns.0.is_empty() {
            cooldowns.bypass_change_detection().tick(time.delta_secs());
        }
    }
}

/// On a client only the clock of a cast runs: the server says how it ends.
pub(crate) fn follow_casts(time: Res<Time>, mut casters: Query<&mut Casting>) {
    for mut casting in &mut casters {
        casting.bypass_change_detection().elapsed += time.delta_secs();
    }
}

/// On a client only the clock of a spell runs, to draw what is still to come.
pub(crate) fn follow_spells(time: Res<Time>, mut spells: Query<&mut ActiveSpell>) {
    for mut active in &mut spells {
        let active = active.bypass_change_detection();
        active.elapsed += time.delta_secs();
        let steps = active.spell.def().steps;
        while steps
            .get(active.next_step)
            .is_some_and(|step| step.at <= active.elapsed)
        {
            active.next_step += 1;
        }
    }
}

pub(super) fn progress_casts(
    mut commands: Commands,
    time: Res<Time>,
    mut casters: Query<(Entity, &mut Casting, &mut Cooldowns, &Statuses, Has<Dead>)>,
    mut events: MessageWriter<CombatEvent>,
) {
    for (entity, mut casting, mut cooldowns, statuses, dead) in &mut casters {
        casting.bypass_change_detection().elapsed += time.delta_secs();
        let interrupted = dead || statuses.is_stunned();
        let done = casting.elapsed >= casting.spell.def().cast_time;
        if !interrupted && !done {
            continue;
        }
        commands.entity(entity).remove::<Casting>();
        cooldowns.start(casting.spell);
        if !interrupted {
            release(
                &mut commands,
                &mut events,
                entity,
                casting.spell,
                casting.aim,
            );
        }
    }
}

type Character<'w, 's> = Query<
    'w,
    's,
    (
        Allegiance,
        &'static Position,
        &'static Body,
        &'static Power,
        &'static mut Health,
        &'static mut Statuses,
        Has<Shielded>,
    ),
    Without<Dead>,
>;

pub(super) fn run_spells(
    mut commands: Commands,
    time: Res<Time>,
    mut spells: Query<(Entity, &mut ActiveSpell)>,
    mut characters: Character,
    mut events: MessageWriter<CombatEvent>,
    mut blows: MessageWriter<Blow>,
) {
    for (entity, mut active) in &mut spells {
        let active = active.bypass_change_detection();
        let def = active.spell.def();
        // A spell ends with its caster.
        let Ok((own, position, _, power, _, _, shielded)) = characters.get(active.caster) else {
            commands.entity(entity).despawn();
            continue;
        };
        let (own, from, power) = (Stance::from(own), position.0, power.0);
        // Spells that follow their caster do nothing from inside the base.
        let is_harmless = shielded && own.is_in_battle();
        while let Some(step) = def.steps.get(active.next_step)
            && step.at <= active.elapsed
        {
            active.next_step += 1;
            // Read again at every step: buffs can start or end in between.
            let Ok((_, _, _, _, _, statuses, _)) = characters.get(active.caster) else {
                break;
            };
            let strike = Strike {
                source: active.caster,
                spell: active.spell,
                statuses: statuses.clone(),
                power,
            };
            let single = match def.targeting {
                Targeting::Unit(_) => active.aim.unit,
                _ => Some(active.caster),
            };
            let unit = single.and_then(|unit| characters.get(unit).ok());
            let at = unit.map_or(active.aim.point, |(_, position, ..)| position.0);
            let area = step_area(def, step, &active.aim, from, at);
            let hits: Vec<(Entity, Side)> = characters
                .iter()
                .filter(|((target, ..), position, body, ..)| match step.shape {
                    Shape::Unit => Some(*target) == single,
                    _ => area.touches(position.0, body.0),
                })
                .map(|(other, ..)| (other.0, side_of(own, other.into())))
                .collect();
            events.write(CombatEvent::Step {
                caster: active.caster,
                spell: active.spell,
                area,
                from,
                at: if step.shape == Shape::Unit {
                    at
                } else {
                    area.origin
                },
            });
            for (target, side) in hits {
                let Ok((_, _, _, _, mut health, mut statuses, shielded)) =
                    characters.get_mut(target)
                else {
                    continue;
                };
                if side == Side::Hostile && (shielded || is_harmless) {
                    continue;
                }
                let mut effects = step
                    .effects
                    .iter()
                    .filter(|effect| effect.side == side)
                    .peekable();
                if effects.peek().is_none() {
                    continue;
                }
                let mut blow = Blow {
                    author: active.caster,
                    target,
                    side,
                    lost: 0.0,
                    restored: 0.0,
                };
                for effect in effects {
                    let before = health.current;
                    apply_effect(
                        effect,
                        &strike,
                        target,
                        &mut health,
                        &mut statuses,
                        &mut events,
                    );
                    blow.lost += (before - health.current).max(0.0);
                    blow.restored += (health.current - before).max(0.0);
                }
                blows.write(blow);
            }
        }
        active.elapsed += time.delta_secs();
        if active.next_step >= def.steps.len() {
            commands.entity(entity).despawn();
        }
    }
}

/// Who strikes, how, and how hard at this moment.
struct Strike {
    source: Entity,
    spell: SpellId,
    statuses: Statuses,
    power: f32,
}

fn apply_effect(
    effect: &Effect,
    strike: &Strike,
    target: Entity,
    health: &mut Health,
    statuses: &mut Statuses,
    events: &mut MessageWriter<CombatEvent>,
) {
    match effect.kind {
        EffectKind::Damage(base) => {
            let amount = damage_amount(base, strike.power, &strike.statuses, statuses);
            health.current = (health.current - amount).max(0.0);
            events.write(CombatEvent::Damaged {
                source: strike.source,
                spell: strike.spell,
                target,
                amount,
            });
        }
        EffectKind::Heal(base) => {
            // A character killed by the same step stays dead.
            if health.current > 0.0 {
                let amount = base * strike.power;
                health.heal(amount);
                events.write(CombatEvent::Healed { target, amount });
            }
        }
        EffectKind::Apply(def) => {
            if statuses.apply(def) {
                events.write(CombatEvent::StatusApplied {
                    target,
                    status: def,
                });
            }
        }
        EffectKind::Cleanse => {
            statuses.cleanse();
            events.write(CombatEvent::Cleansed { target });
        }
    }
}
