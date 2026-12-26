//! From the request to the end of the cast.

use bevy::{platform::collections::HashSet, prelude::*};
use bevy_replicon::prelude::Replicated;

use super::{
    ActiveSpell, Aim, CastCount, CastRequest, Casting, Channeling, CombatEvent, Cooldowns,
    LockedAim, Standing, check,
};
use crate::{
    actors::Mover,
    combat::{
        action,
        control::Freedom,
        damage::Dead,
        definition::{Delivery, SpellDef, Step, Targeting, Walk},
        effects::Field,
        mana::Mana,
        projectile,
        shapes::Area,
        shove::{self, Shove},
    },
    state::AppState,
    world::grid::Map,
};

/// Area hit by a step. `caster` is the current position of the caster, `unit`
/// the current position of the aimed character.
pub fn step_area(def: &SpellDef, step: &Step, aim: &LockedAim, caster: Vec2, unit: Vec2) -> Area {
    let origin = match def.targeting {
        Targeting::Direction if def.follows_caster() => caster,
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
        &'static mut Cooldowns,
        &'static mut Mover,
        Has<Casting>,
        Has<Channeling>,
        Option<&'static Shove>,
    ),
    Without<Dead>,
>;

pub(in crate::combat) fn start_casts(
    mut requests: MessageReader<CastRequest>,
    mut casters: Caster,
    map: Res<Map>,
    mut count: ResMut<CastCount>,
    mut set: ParamSet<(Field, Query<&mut Mana>)>,
) {
    // Component inserts are deferred until all requests have been read.
    let mut started = HashSet::new();
    for &CastRequest {
        caster,
        spell,
        mut aim,
    } in requests.read()
    {
        let def = spell.def();
        let Ok((mut cooldowns, mut mover, casting, channeling, shove)) = casters.get_mut(caster)
        else {
            continue;
        };
        if !def.is_effortless() && (casting || channeling || started.contains(&caster)) {
            continue;
        }
        let mana = set.p1().get(caster).ok().copied();
        let mut field = set.p0();
        let (Some(own), Some(from), Some(facing), Some(statuses)) = (
            field.stance(caster),
            field.position(caster),
            field.facing(caster),
            field.statuses(caster),
        ) else {
            continue;
        };
        if (own.is_in_battle() && field.is_shielded(caster))
            || check(spell, &cooldowns, mana.as_ref(), statuses, shove).is_err()
        {
            continue;
        }
        if let Targeting::Unit(side) = def.targeting {
            let Some(unit) = aim.unit else {
                continue;
            };
            let (Some(target), Some(radius)) = (field.position(unit), field.radius(unit)) else {
                continue;
            };
            let in_range =
                from.distance(target) <= def.range + radius && !is_walled(&map, def, from, target);
            if field.side(own, unit) != Some(side) || !in_range {
                continue;
            }
            aim.point = target;
        }
        let aim = lock_aim(def, from, facing, aim);
        if !def.is_effortless() {
            started.insert(caster);
            if def.targeting != Targeting::Caster {
                field.face(caster, aim.direction);
            }
            if def.walk() == Walk::Still {
                mover.stop();
            }
        }
        let casting = Casting {
            spell,
            aim,
            elapsed: 0.0,
        };
        if def.is_instant() {
            cooldowns.start(spell);
            release(&mut set, &map, &mut count, caster, casting);
        } else {
            field.commands().entity(caster).insert(casting);
        }
    }
}

/// Only a spell that actually leaves the caster costs mana.
fn release(
    set: &mut ParamSet<(Field, Query<&mut Mana>)>,
    map: &Map,
    count: &mut CastCount,
    caster: Entity,
    casting: Casting,
) {
    let Casting { spell, aim, .. } = casting;
    let def = spell.def();
    if def.mana > 0.0
        && let Ok(mut mana) = set.p1().get_mut(caster)
    {
        mana.pay(spell);
    }
    let cast = count.next();
    let mut field = set.p0();
    let Some(strike) = field.spell_strike(caster, spell, cast) else {
        return;
    };
    let mut commands = field.commands();
    match def.delivery {
        Delivery::Area => {
            commands.spawn((
                ActiveSpell {
                    spell,
                    cast,
                    caster,
                    aim,
                    elapsed: 0.0,
                    next_step: 0,
                },
                Replicated,
                DespawnOnExit(AppState::Playing),
            ));
        }
        Delivery::Projectile { .. } => {
            projectile::launch(&mut commands, spell, cast, caster, &aim);
        }
        Delivery::Wave { .. } => {
            projectile::spread(&mut commands, spell, cast, caster, &aim);
        }
    }
    if let Some(motion) = def.motion {
        shove::leap(
            &mut commands,
            map,
            caster,
            strike.from,
            aim.direction,
            motion,
            cast,
        );
    }
    if def.is_channelled() {
        commands.entity(caster).insert(Channeling {
            spell,
            cast,
            elapsed: 0.0,
        });
    }
    if def.stand > 0.0 {
        commands.entity(caster).insert(Standing(def.stand));
    }
    field.tell(CombatEvent::Released { caster, spell });
    action::release(&mut field, &strike, spell);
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
pub(crate) fn follow_casts(
    time: Res<Time>,
    mut casters: Query<&mut Casting>,
    mut channels: Query<&mut Channeling>,
    mut standing: Query<&mut Standing>,
) {
    for mut casting in &mut casters {
        casting.bypass_change_detection().elapsed += time.delta_secs();
    }
    for mut channel in &mut channels {
        channel.bypass_change_detection().elapsed += time.delta_secs();
    }
    for mut stand in &mut standing {
        stand.bypass_change_detection().0 -= time.delta_secs();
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
    time: Res<Time>,
    map: Res<Map>,
    mut count: ResMut<CastCount>,
    mut set: ParamSet<(Field, Query<&mut Mana>)>,
    mut casters: Query<(
        Entity,
        &mut Casting,
        &mut Cooldowns,
        Option<&Shove>,
        Has<Dead>,
    )>,
) {
    for (caster, mut casting, mut cooldowns, shove, dead) in &mut casters {
        casting.bypass_change_detection().elapsed += time.delta_secs();
        let mut field = set.p0();
        let spell = casting.spell;
        let def = spell.def();
        let interrupted = def.interruptible
            && field
                .statuses(caster)
                .is_some_and(|statuses| !Freedom::of(statuses, shove).keeps_casting());
        if !dead && !interrupted && casting.elapsed < def.cast_time {
            continue;
        }
        field.commands().entity(caster).remove::<Casting>();
        if dead {
            continue;
        }
        cooldowns.start(spell);
        if interrupted {
            field.tell(CombatEvent::Interrupted { caster, spell });
        } else {
            release(&mut set, &map, &mut count, caster, *casting);
        }
    }
}
