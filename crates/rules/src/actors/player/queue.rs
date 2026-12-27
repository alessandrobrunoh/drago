//! Spells asked a little before they are ready.

use bevy::prelude::*;

use super::{Order, Player, Queue};
use crate::{
    actors::{Mover, Position},
    combat::{
        cast::{Aim, CastRequest, Casting, Channeling, Cooldowns, Refusal, check, pace},
        control::Freedom,
        damage::Dead,
        definition::{SpellDef, Targeting},
        mana::Mana,
        shove::Shove,
        spells::SpellId,
        status::Statuses,
    },
    items::inventory::Inventory,
    mounts::{Calling, Riding},
    world::grid::Map,
};

/// A click does not cancel a cast with less than this left: it waits for it.
pub(super) const COMMITTED: f32 = 0.25;

type Waiting<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        &'static Position,
        &'static mut Mover,
        &'static mut Order,
        &'static mut Queue,
        &'static Inventory,
        &'static Cooldowns,
        &'static Statuses,
        &'static Mana,
        Option<&'static Shove>,
        Option<&'static Casting>,
        Option<&'static Channeling>,
        Has<Riding>,
        Has<Calling>,
    ),
    (With<Player>, Without<Dead>),
>;

/// Starts what was asked too early, as soon as it can start.
pub(crate) fn run_queues(
    time: Res<Time>,
    map: Res<Map>,
    mut players: Waiting,
    mut requests: MessageWriter<CastRequest>,
) {
    for (
        entity,
        position,
        mut mover,
        mut order,
        mut queue,
        inventory,
        cooldowns,
        statuses,
        mana,
        shove,
        casting,
        channel,
        is_riding,
        is_calling,
    ) in &mut players
    {
        if !Freedom::of(statuses, shove).walk {
            queue.walk = None;
        }
        if let Some((spell, aim, left)) = queue.cast {
            let busy = casting.is_some() || channel.is_some();
            let rune = inventory.weapon_rune(is_riding);
            let def = spell.runic_def(rune);
            let ready = check(spell, rune, cooldowns, Some(mana), statuses, shove);
            // The weapon can change while its spell waits, or give way to an animal.
            let is_known = inventory.knows(spell, is_riding);
            if !is_known || !matches!(ready, Ok(()) | Err(Refusal::Cooldown)) {
                queue.cast = None;
            } else if ready.is_ok() && (!busy || def.is_effortless()) {
                queue.cast = None;
                start(entity, (spell, def), aim, &mut order, &mut requests);
            } else if !busy {
                let left = left - time.delta_secs();
                queue.cast = (left > 0.0).then_some((spell, aim, left));
            }
        }
        if !is_calling
            && pace(casting, channel, None) > 0.0
            && let Some(target) = queue.walk.take()
        {
            mover.head_to(&map, position.0, target);
        }
    }
}

/// Asks for a spell. Units out of range are approached first.
pub(super) fn start(
    caster: Entity,
    (spell, def): (SpellId, &SpellDef),
    aim: Aim,
    order: &mut Mut<Order>,
    requests: &mut MessageWriter<CastRequest>,
) {
    let enemy = match **order {
        Order::Attack(unit) => Some(unit),
        _ => None,
    };
    if let Targeting::Unit(_) = def.targeting {
        if let Some(unit) = aim.unit {
            order.set_if_neq(Order::Cast {
                spell,
                unit,
                then: enemy,
            });
        }
        return;
    }
    // Attacks go on after the spell; any other errand is dropped, unless the
    // spell does not even slow the character down.
    if enemy.is_none() && !def.is_effortless() {
        order.set_if_neq(Order::None);
    }
    requests.write(CastRequest { caster, spell, aim });
}
