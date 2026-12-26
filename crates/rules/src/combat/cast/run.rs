//! The steps of a released spell, and what they do to who is hit.

use bevy::prelude::*;

use super::{ActiveSpell, CombatEvent, is_walled, step_area};
use crate::{
    combat::{
        action,
        definition::{Motion, Shape, Side, Targeting},
        effects::Field,
        projectile::Missile,
    },
    world::grid::Map,
};

pub(in crate::combat) fn run_spells(
    time: Res<Time>,
    map: Res<Map>,
    mut spells: Query<(Entity, &mut ActiveSpell), Without<Missile>>,
    mut field: Field,
) {
    for (entity, mut active) in &mut spells {
        let active = active.bypass_change_detection();
        let caster = active.caster;
        let spell = active.spell;
        let def = spell.def();
        let Some(own) = field.stance(caster) else {
            field.commands().entity(entity).despawn();
            continue;
        };
        let single = match def.targeting {
            Targeting::Unit(_) => active.aim.unit,
            _ => Some(caster),
        };
        while let Some(step) = def.steps.get(active.next_step)
            && step.at <= active.elapsed
        {
            active.next_step += 1;
            if step.shape == Shape::Contact {
                continue;
            }
            // Buffs can start or end between steps.
            let Some(strike) = field.spell_strike(caster, spell, active.cast) else {
                break;
            };
            let at = single
                .and_then(|unit| field.position(unit))
                .unwrap_or(active.aim.point);
            let area = step_area(def, step, &active.aim, strike.from, at);
            let mut touched = field.touched(own, &area, single);
            touched.retain(|&(who, side)| {
                let at = field.position(who).unwrap_or(strike.from);
                side == Side::Allied || !is_walled(&map, def, strike.from, at)
            });
            field.tell(CombatEvent::Step {
                caster,
                spell,
                area,
                from: strike.from,
                at: if step.shape == Shape::Unit {
                    at
                } else {
                    area.origin
                },
            });
            let reached = field.hit(&strike, &area, &touched, step.effects);
            action::hit(&mut field, &strike, spell, &reached);
        }
        // Movement still needs the cast for contact on the last tick of a dash.
        let contact = matches!(def.motion, Some(Motion::Dash { time, .. }) if active.elapsed < time)
            && def.steps.iter().any(|step| step.shape == Shape::Contact);
        active.elapsed += time.delta_secs();
        if active.next_step == def.steps.len() && active.elapsed >= def.channel && !contact {
            field.commands().entity(entity).despawn();
        }
    }
}
