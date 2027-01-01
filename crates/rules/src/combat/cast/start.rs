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
        definition::{
            Delivery, DodgeDirection, Motion, Shape, SpellDef, Step, Targeting, Trigger, Walk,
        },
        effects::Field,
        mana::Mana,
        projectile, runic,
        shapes::Area,
        shove::{self, Shove},
        spells::SpellId,
        status::Statuses,
    },
    items::{
        catalog::Slot,
        inventory::{Inventory, source_of},
    },
    mounts::Riding,
    state::AppState,
    world::grid::Map,
};

/// Area hit by a step. `caster` is the current position of the caster, `unit`
/// the current position of the aimed character.
pub fn step_area(def: &SpellDef, step: &Step, aim: &LockedAim, caster: Vec2, unit: Vec2) -> Area {
    let origin = match def.targeting {
        // A path covers the ground walked over, so it stays where the move began.
        Targeting::Direction if matches!(step.shape, Shape::Path { .. }) => aim.origin,
        Targeting::Direction if def.follows_caster() => caster,
        Targeting::Caster if def.anchored => aim.origin,
        Targeting::Caster => caster,
        Targeting::Direction => aim.origin,
        Targeting::Ground => aim.point,
        Targeting::Unit(_) => unit,
        Targeting::TwoPoints => aim.point,
    };
    Area {
        shape: step.shape,
        origin: origin + Vec2::from(step.offset) + aim.direction * step.aim_offset,
        direction: aim.direction,
    }
}

/// Fixes the aim: points beyond the range are brought back to its edge.
pub fn lock_aim(def: &SpellDef, from: Vec2, facing: Vec2, aim: Aim) -> LockedAim {
    let offset = aim.point - from;
    let point = from + offset.clamp_length_max(def.range);
    let jumps_back = matches!(
        def.motion,
        Some(Motion::Dodge {
            direction: DodgeDirection::Back,
            ..
        })
    );
    let direction = if jumps_back {
        // Straight back, so what strikes forward reaches the starting point.
        facing
    } else if def.targeting == Targeting::TwoPoints {
        aim.second_point
            .map(|second| second - aim.point)
            .and_then(Vec2::try_normalize)
            .or_else(|| offset.try_normalize())
            .unwrap_or(facing)
    } else {
        offset.try_normalize().unwrap_or(facing)
    };
    LockedAim {
        origin: from,
        direction,
        point,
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
        Option<&'static Inventory>,
        Has<Riding>,
    ),
    Without<Dead>,
>;

pub(in crate::combat) fn start_casts(
    mut requests: MessageReader<CastRequest>,
    mut casters: Caster,
    active_spells: Query<(Entity, &ActiveSpell)>,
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
        let Ok((mut cooldowns, mut mover, casting, channeling, shove, inventory, riding)) =
            casters.get_mut(caster)
        else {
            continue;
        };
        // Switching off asks for nothing: no control, base or cast stops it.
        // Only the ice, which takes no orders, does.
        if cooldowns.is_on(spell)
            && !set
                .p0()
                .statuses(caster)
                .is_some_and(Statuses::is_untouchable)
        {
            let cooldown = spell.def().toggle.map_or(0.0, |toggle| toggle.cooldown);
            cooldowns.switch_off(spell, cooldown);
            runic::switch_off(&mut set.p0().commands(), caster, spell, &active_spells);
            continue;
        }
        let rune = if spell.is_runic() {
            inventory.and_then(|inventory| inventory.weapon_rune(riding))
        } else {
            None
        };
        let def = spell.runic_def(rune);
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
            || check(spell, rune, &cooldowns, mana.as_ref(), statuses, shove).is_err()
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
        if let Some(toggle) = def.toggle {
            let weapon = inventory.and_then(|inventory| inventory.weapon_item());
            // A player needs the weapon in hand for the spells of a weapon.
            if !riding && (inventory.is_none() || weapon.is_some() || !spell.is_runic()) {
                let cast = count.next();
                cooldowns.switch_on(spell, toggle.duration);
                field.commands().spawn((
                    runic::Toggled {
                        weapon: weapon.map(|item| item.id),
                        // The first pulse is due at once.
                        elapsed: toggle.every,
                    },
                    ActiveSpell {
                        spell,
                        rune,
                        recast: 0,
                        cast,
                        caster,
                        aim,
                        elapsed: 0.0,
                        next_step: 0,
                        trail: None,
                    },
                    Replicated,
                    DespawnOnExit(AppState::Playing),
                ));
                field.tell(CombatEvent::Released {
                    caster,
                    spell,
                    rune,
                });
            }
            continue;
        }
        if !def.is_effortless() {
            started.insert(caster);
            if def.targeting != Targeting::Caster
                && !matches!(def.motion, Some(Motion::Dodge { .. }))
            {
                field.face(caster, aim.direction);
            }
            if def.walk() == Walk::Still {
                mover.stop();
            }
        }
        let mut casting = Casting {
            spell,
            rune,
            recast: 0,
            aim,
            elapsed: 0.0,
        };
        if def.is_instant() {
            cooldowns.start(spell, rune);
            let source = if riding {
                None
            } else {
                inventory
                    .and_then(|inventory| inventory.weapon_item())
                    .map(|item| item.id)
            };
            casting.recast = cooldowns.record_recast(spell, source);
            release(&mut set, &map, &mut count, caster, casting);
        } else {
            field.commands().entity(caster).insert(casting);
        }
    }
}

/// Whether a potion casts it.
fn is_potion(spell: SpellId) -> bool {
    source_of(spell).is_some_and(|(slot, _)| slot == Slot::Potion)
}

/// Only a spell that actually leaves the caster costs mana.
fn release(
    set: &mut ParamSet<(Field, Query<&mut Mana>)>,
    map: &Map,
    count: &mut CastCount,
    caster: Entity,
    casting: Casting,
) {
    let Casting {
        spell,
        rune,
        recast,
        aim,
        ..
    } = casting;
    let def = spell.runic_def(rune);
    if def.mana > 0.0
        && let Ok(mut mana) = set.p1().get_mut(caster)
    {
        mana.pay(def);
    }
    let cast = count.next();
    let mut field = set.p0();
    let Some(strike) = field.spell_strike(caster, spell, rune, recast, cast) else {
        return;
    };
    // Before the commands borrow the field.
    let facing = field.facing(caster).unwrap_or(aim.direction);
    let mut commands = field.commands();
    // The spell leaves: the piece of the potion is gone.
    if is_potion(spell) {
        commands.queue(move |world: &mut World| {
            if let Some(mut inventory) = world.get_mut::<Inventory>(caster) {
                inventory.drink();
            }
        });
    }
    match def.delivery {
        Delivery::Area => {
            let active = ActiveSpell {
                spell,
                rune,
                recast,
                cast,
                caster,
                aim,
                elapsed: 0.0,
                next_step: 0,
                trail: None,
            };
            if spell == SpellId::RunicBarrier {
                commands.spawn((
                    active,
                    runic::RunicArea::default(),
                    Replicated,
                    DespawnOnExit(AppState::Playing),
                ));
            } else {
                commands.spawn((active, Replicated, DespawnOnExit(AppState::Playing)));
            }
        }
        Delivery::Projectile { .. } => {
            projectile::launch(&mut commands, spell, rune, recast, cast, caster, &aim);
        }
        Delivery::Wave { .. } => {
            projectile::spread(&mut commands, spell, rune, recast, cast, caster, &aim);
        }
    }
    if let Some(motion) = def.motion {
        shove::leap(
            &mut commands,
            map,
            caster,
            strike.from,
            aim.direction,
            facing,
            motion,
            cast,
        );
    }
    if def.is_channelled() {
        commands.entity(caster).insert(Channeling {
            spell,
            rune,
            cast,
            elapsed: 0.0,
        });
    }
    if def.stand > 0.0 {
        commands.entity(caster).insert(Standing(def.stand));
    }
    field.tell(CombatEvent::Released {
        caster,
        spell,
        rune,
    });
    action::release(&mut field, &strike, spell);
}

/// Clocks run without marking a change: see [`crate::net`].
pub(crate) fn tick_cooldowns(
    time: Res<Time>,
    mut cooldowns: Query<(
        &mut Cooldowns,
        Option<&Statuses>,
        Option<&Inventory>,
        Has<Riding>,
        Has<Dead>,
    )>,
) {
    for (mut cooldowns, statuses, inventory, riding, dead) in &mut cooldowns {
        let source = if riding {
            None
        } else {
            inventory
                .and_then(|inventory| inventory.weapon_item())
                .map(|item| item.id)
        };
        if dead
            || cooldowns.recast.is_some_and(|recast| {
                recast.source != source
                    || inventory.is_some_and(|inventory| !inventory.knows(recast.spell, riding))
            })
        {
            cooldowns.end_recast();
        }
        if !cooldowns.clocks.is_empty() || cooldowns.recast.is_some() || !cooldowns.on.is_empty() {
            let rate = statuses.map_or(1.0, Statuses::cooldown_rate);
            cooldowns
                .bypass_change_detection()
                .tick(time.delta_secs(), rate);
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
        let def = active.spell.runic_def(active.rune);
        if matches!(def.trigger, Trigger::FirstEligible { .. }) {
            continue;
        }
        let steps = def.steps;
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
        Option<&Inventory>,
        Has<Riding>,
    )>,
) {
    for (caster, mut casting, mut cooldowns, shove, dead, inventory, riding) in &mut casters {
        casting.bypass_change_detection().elapsed += time.delta_secs();
        let mut field = set.p0();
        let spell = casting.spell;
        let rune = casting.rune;
        let def = spell.runic_def(rune);
        let interrupted = def.interruptible
            && field
                .statuses(caster)
                .is_some_and(|statuses| !Freedom::of(statuses, shove).keeps_casting());
        if !dead && !interrupted && casting.elapsed < def.cast_time {
            continue;
        }
        field.commands().entity(caster).remove::<Casting>();
        // A potion taken off while it was being thrown casts nothing.
        let is_gone =
            is_potion(spell) && inventory.is_some_and(|inventory| !inventory.knows(spell, riding));
        if dead || is_gone {
            continue;
        }
        cooldowns.start(spell, rune);
        if interrupted {
            field.tell(CombatEvent::Interrupted {
                caster,
                spell,
                rune,
            });
        } else {
            let source = if riding {
                None
            } else {
                inventory
                    .and_then(|inventory| inventory.weapon_item())
                    .map(|item| item.id)
            };
            casting.recast = cooldowns.record_recast(spell, source);
            release(&mut set, &map, &mut count, caster, *casting);
        }
    }
}
