//! The steps of a released spell, and what they do to who is hit.

use bevy::prelude::*;

use super::{
    ActiveSpell, CombatEvent,
    start::{is_walled, step_area},
};
use crate::{
    actors::{Allegiance, Body, Position, Stance, side_of},
    combat::{
        damage::{Dead, Health, Power, Shielded, damage_amount},
        definition::{Effect, EffectKind, Shape, Side, Targeting},
        fight::Blow,
        spells::SpellId,
        status::Statuses,
    },
    mounts::Riding,
    world::grid::Map,
};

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
        Option<&'static mut Riding>,
    ),
    Without<Dead>,
>;

pub(in crate::combat) fn run_spells(
    mut commands: Commands,
    time: Res<Time>,
    map: Res<Map>,
    mut spells: Query<(Entity, &mut ActiveSpell)>,
    mut characters: Character,
    mut events: MessageWriter<CombatEvent>,
    mut blows: MessageWriter<Blow>,
) {
    for (entity, mut active) in &mut spells {
        let active = active.bypass_change_detection();
        let def = active.spell.def();
        // A spell ends with its caster.
        let Ok((own, position, _, power, _, _, shielded, _)) = characters.get(active.caster) else {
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
            let Ok((_, _, _, _, _, statuses, ..)) = characters.get(active.caster) else {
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
                .map(|(other, position, ..)| (other.0, position.0, side_of(own, other.into())))
                .filter(|&(_, at, side)| side == Side::Allied || !is_walled(&map, def, from, at))
                .map(|(target, _, side)| (target, side))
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
                let Ok((_, _, _, _, mut health, mut statuses, shielded, mut riding)) =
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
                    // An animal takes the wounds of its rider, not the healing.
                    let is_wound = matches!(effect.kind, EffectKind::Damage(_));
                    let health = match &mut riding {
                        Some(riding) if is_wound => &mut riding.health,
                        _ => &mut *health,
                    };
                    let before = health.current;
                    apply_effect(effect, &strike, target, health, &mut statuses, &mut events);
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
pub(super) struct Strike {
    source: Entity,
    pub(super) spell: SpellId,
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
