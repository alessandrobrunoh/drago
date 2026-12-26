//! From the request to the end of the cast.

use bevy::prelude::*;
use bevy_replicon::prelude::Replicated;

use super::{ActiveSpell, Aim, CastRequest, Casting, CombatEvent, Cooldowns, LockedAim};
use crate::{
    actors::{Allegiance, Body, Facing, Mover, Position, Stance, side_of},
    combat::{
        damage::{Dead, Shielded},
        definition::{SpellDef, Step, Targeting},
        mana::Mana,
        shapes::Area,
        spells::SpellId,
        status::Statuses,
    },
    state::AppState,
    world::grid::Map,
};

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

/// Whether a cliff or a wall keeps the spell away from who stands on the other
/// side.
pub fn is_walled(map: &Map, def: &SpellDef, from: Vec2, to: Vec2) -> bool {
    def.is_close() && map.has_barrier(from, to)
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
        Option<&'static mut Mana>,
        &'static mut Mover,
        Has<Casting>,
        Has<Shielded>,
    ),
    Without<Dead>,
>;

pub(in crate::combat) fn start_casts(
    mut commands: Commands,
    map: Res<Map>,
    mut requests: MessageReader<CastRequest>,
    mut casters: Caster,
    targets: Query<(Allegiance, &Position, &Body), Without<Dead>>,
    mut events: MessageWriter<CombatEvent>,
) {
    for request in requests.read() {
        let def = request.spell.def();
        let Ok((
            position,
            mut facing,
            own,
            statuses,
            mut cooldowns,
            mana,
            mut mover,
            busy,
            shielded,
        )) = casters.get_mut(request.caster)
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
        if mana.as_ref().is_some_and(|it| !it.affords(request.spell)) {
            continue;
        }
        let mut aim = request.aim;
        if let Targeting::Unit(side) = def.targeting {
            let Some((other, target, body)) = aim.unit.and_then(|unit| targets.get(unit).ok())
            else {
                continue;
            };
            let in_range = position.0.distance(target.0) <= def.range + body.0
                && !is_walled(&map, def, position.0, target.0);
            if side_of(own, other.into()) != side || !in_range {
                continue;
            }
            aim.point = target.0;
        }
        let aim = lock_aim(def, position.0, facing.0, aim);
        if def.is_instant() {
            // The character goes on with whatever it was doing.
            pay(request.spell, &mut cooldowns, mana);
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

/// What a spell takes from its caster when the cast ends, even if interrupted.
fn pay(spell: SpellId, cooldowns: &mut Cooldowns, mana: Option<Mut<Mana>>) {
    cooldowns.start(spell);
    if let Some(mut mana) = mana
        && spell.def().mana > 0.0
    {
        mana.pay(spell);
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

pub(in crate::combat) fn progress_casts(
    mut commands: Commands,
    time: Res<Time>,
    mut casters: Query<(
        Entity,
        &mut Casting,
        &mut Cooldowns,
        Option<&mut Mana>,
        &Statuses,
        Has<Dead>,
    )>,
    mut events: MessageWriter<CombatEvent>,
) {
    for (entity, mut casting, mut cooldowns, mana, statuses, dead) in &mut casters {
        casting.bypass_change_detection().elapsed += time.delta_secs();
        let interrupted = dead || statuses.is_stunned();
        let done = casting.elapsed >= casting.spell.def().cast_time;
        if !interrupted && !done {
            continue;
        }
        commands.entity(entity).remove::<Casting>();
        pay(casting.spell, &mut cooldowns, mana);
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
