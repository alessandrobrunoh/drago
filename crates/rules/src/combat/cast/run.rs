//! The steps of a released spell, and what they do to who is hit.

use bevy::prelude::*;

use super::{ActiveSpell, CombatEvent, TrailProgress, is_walled, step_area};
use crate::{
    combat::{
        action,
        definition::{EffectKind, Motion, Shape, Side, Targeting, TrailOrigin, Trigger},
        effects::Field,
        projectile::Missile,
        spells::SpellId,
    },
    world::grid::Map,
};

pub(in crate::combat) fn run_spells(
    time: Res<Time>,
    map: Res<Map>,
    mut spells: Query<
        (
            Entity,
            &mut ActiveSpell,
            Option<&mut super::super::runic::RunicArea>,
        ),
        Without<Missile>,
    >,
    mut field: Field,
) {
    for (entity, mut active, mut runic_area) in &mut spells {
        let active = active.bypass_change_detection();
        let caster = active.caster;
        let spell = active.spell;
        let def = spell.runic_def(active.rune);
        let Some(own) = field.stance(caster) else {
            field.commands().entity(entity).despawn();
            continue;
        };
        // Switched on spells pulse on their own.
        if def.toggle.is_some() {
            continue;
        }
        let single = match def.targeting {
            Targeting::Unit(_) => active.aim.unit,
            _ => Some(caster),
        };
        if let Trigger::FirstEligible { side, timeout } = def.trigger {
            active.elapsed += time.delta_secs();
            if active.elapsed >= timeout {
                field.commands().entity(entity).despawn();
                continue;
            }
            let Some(step) = def.steps.first() else {
                field.commands().entity(entity).despawn();
                continue;
            };
            let Some(strike) =
                field.spell_strike(caster, spell, active.rune, active.recast, active.cast)
            else {
                field.commands().entity(entity).despawn();
                continue;
            };
            let at = single
                .and_then(|unit| field.position(unit))
                .unwrap_or(active.aim.point);
            let area = step_area(def, step, &active.aim, strike.from, at);
            let mut touched = field.touched(own, &area, single);
            touched.retain(|(who, target_side)| {
                let target_at = field.position(*who).unwrap_or(strike.from);
                (*target_side == Side::Allied || !is_walled(&map, def, strike.from, target_at))
                    && !(*target_side == Side::Hostile
                        && (field.is_shielded(*who) || field.is_untouchable(*who)))
            });
            if !touched.iter().any(|(who, target_side)| {
                *target_side == side && field.health(*who).unwrap_or(0.0) > 0.0
            }) {
                continue;
            }
            let touched = super::super::runic::cap_targets(
                spell,
                step.shape,
                area.origin,
                strike.from,
                touched,
                |who| field.position(who),
                |who| field.health(who),
            );
            field.tell(CombatEvent::Step {
                caster,
                spell,
                rune: active.rune,
                area,
                from: strike.from,
                at: area.origin,
            });
            let reached = field.hit(&strike, &area, &touched, step.effects);
            action::hit(&mut field, &strike, spell, &reached);
            field.commands().entity(entity).despawn();
            continue;
        }
        let mut trail_started = false;
        if let Some(trail) = def.trail
            && active.trail.is_none()
        {
            active.trail = match trail.origin {
                TrailOrigin::Caster => {
                    trail_started = true;
                    Some(TrailProgress {
                        origin: active.aim.origin,
                        direction: active.aim.direction,
                        elapsed: 0.0,
                        next: trail.every,
                    })
                }
                TrailOrigin::Target => {
                    trail_started = true;
                    Some(TrailProgress {
                        origin: active
                            .aim
                            .unit
                            .and_then(|unit| field.position(unit))
                            .unwrap_or(active.aim.point),
                        direction: active.aim.direction,
                        elapsed: 0.0,
                        next: trail.every,
                    })
                }
                TrailOrigin::Step(_) => None,
            };
        }
        while let Some(step) = def.steps.get(active.next_step)
            && step.at <= active.elapsed
        {
            let step_index = active.next_step;
            active.next_step += 1;
            if step.shape == Shape::Contact {
                continue;
            }
            // Buffs can start or end between steps.
            let Some(strike) =
                field.spell_strike(caster, spell, active.rune, active.recast, active.cast)
            else {
                break;
            };
            let at = single
                .and_then(|unit| field.position(unit))
                .unwrap_or(active.aim.point);
            let area = step_area(def, step, &active.aim, strike.from, at);
            if let Some(trail) = def.trail
                && trail.origin == TrailOrigin::Step(step_index)
                && active.trail.is_none()
            {
                active.trail = Some(TrailProgress {
                    origin: area.origin,
                    direction: area.direction,
                    elapsed: 0.0,
                    next: trail.every,
                });
                trail_started = true;
            }
            let mut touched = field.touched(own, &area, single);
            // Who the step does nothing to must not take a place under the limit.
            if spell.is_runic() || def.max_targets > 0 {
                touched.retain(|&(_, side)| step.effects.iter().any(|effect| effect.side == side));
            }
            touched.retain(|&(who, side)| {
                let at = field.position(who).unwrap_or(strike.from);
                side == Side::Allied || !is_walled(&map, def, strike.from, at)
            });
            let touched = super::super::runic::cap_targets(
                spell,
                step.shape,
                area.origin,
                strike.from,
                touched,
                |who| field.position(who),
                |who| field.health(who),
            );
            if let Some((_, side)) = step.effects.iter().find_map(|effect| {
                matches!(effect.kind, EffectKind::DenyPassage).then_some((area, effect.side))
            }) && let Some(area_state) = runic_area.as_deref_mut()
            {
                area_state.deny_passage(area, side);
            }
            field.tell(CombatEvent::Step {
                caster,
                spell,
                rune: active.rune,
                area,
                from: strike.from,
                at: if step.shape == Shape::Unit {
                    at
                } else {
                    area.origin
                },
            });
            let reached = field.hit(&strike, &area, &touched, step.effects);
            if let Some(area_state) = runic_area.as_deref_mut() {
                area_state.remember(reached.iter().copied());
            }
            action::hit(&mut field, &strike, spell, &reached);
        }
        if let Some(trail) = def.trail
            && let Some(mut progress) = active.trail
        {
            if !trail_started {
                progress.elapsed += time.delta_secs();
            }
            while progress.next <= trail.duration && progress.elapsed >= progress.next {
                let origin = if trail.follows_caster {
                    field.position(caster).unwrap_or(progress.origin)
                } else {
                    progress.origin
                };
                let direction = if trail.follows_caster {
                    field.facing(caster).unwrap_or(progress.direction)
                } else {
                    progress.direction
                };
                let area = super::super::shapes::Area {
                    shape: trail.shape,
                    origin: origin + Vec2::from(trail.offset),
                    direction,
                };
                let mut touched = field.touched(own, &area, None);
                // As for a step: allies in a trail that only harms enemies must
                // not take their places under the limit.
                touched.retain(|&(_, side)| trail.effects.iter().any(|effect| effect.side == side));
                let touched = super::super::runic::cap_targets(
                    spell,
                    trail.shape,
                    area.origin,
                    field.position(caster).unwrap_or(origin),
                    touched,
                    |who| field.position(who),
                    |who| field.health(who),
                );
                let Some(strike) =
                    field.spell_strike(caster, spell, active.rune, active.recast, active.cast)
                else {
                    break;
                };
                field.tell(CombatEvent::Step {
                    caster,
                    spell,
                    rune: active.rune,
                    area,
                    from: strike.from,
                    at: area.origin,
                });
                let reached = field.hit(&strike, &area, &touched, trail.effects);
                action::hit(&mut field, &strike, spell, &reached);
                progress.next += trail.every;
            }
            if progress.next > trail.duration {
                active.trail = None;
            } else {
                active.trail = Some(progress);
            }
        }
        if spell == SpellId::RunicBarrier && active.elapsed < def.area_duration {
            if let Some(area_state) = runic_area.as_deref_mut()
                && let Some(step) = def.steps.first()
                && let Some(strike) =
                    field.spell_strike(caster, spell, active.rune, active.recast, active.cast)
            {
                let at = active
                    .aim
                    .unit
                    .and_then(|unit| field.position(unit))
                    .unwrap_or(active.aim.point);
                let area = step_area(def, step, &active.aim, strike.from, at);
                let mut touched = field.touched(own, &area, None);
                touched.retain(|(who, side)| {
                    !area_state.has_struck(*who)
                        && (*side == Side::Allied
                            || !is_walled(
                                &map,
                                def,
                                strike.from,
                                field.position(*who).unwrap_or(strike.from),
                            ))
                        && !(*side == Side::Hostile
                            && (field.is_shielded(*who) || field.is_untouchable(*who)))
                });
                touched.retain(|&(_, side)| step.effects.iter().any(|e| e.side == side));
                let mut touched = super::super::runic::cap_targets(
                    spell,
                    step.shape,
                    area.origin,
                    strike.from,
                    touched,
                    |who| field.position(who),
                    |who| field.health(who),
                );
                // The limit is for all who cross it while it stands.
                if def.max_targets > 0 {
                    touched.truncate(def.max_targets.saturating_sub(area_state.count()));
                }
                if !touched.is_empty() {
                    field.tell(CombatEvent::Step {
                        caster,
                        spell,
                        rune: active.rune,
                        area,
                        from: strike.from,
                        at: area.origin,
                    });
                    let reached = field.hit(&strike, &area, &touched, step.effects);
                    area_state.remember(reached.iter().copied());
                    action::hit(&mut field, &strike, spell, &reached);
                }
            }
        }
        // Movement still needs the cast for contact on the last tick of a dash.
        let contact = matches!(def.motion, Some(Motion::Dash { time, .. }) if active.elapsed < time)
            && def.steps.iter().any(|step| step.shape == Shape::Contact);
        active.elapsed += time.delta_secs();
        if active.next_step == def.steps.len()
            && active.elapsed >= def.channel
            && active.elapsed >= def.area_duration
            && !contact
            && active.trail.is_none()
        {
            field.commands().entity(entity).despawn();
        }
    }
}
