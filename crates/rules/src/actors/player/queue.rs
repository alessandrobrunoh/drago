//! Spells asked a little before they are ready.

use bevy::prelude::*;

use super::{Order, Player, Queue};
use crate::{
    actors::{Mover, Position},
    combat::{
        cast::{Aim, CastRequest, Casting, Cooldowns},
        damage::Dead,
        definition::Targeting,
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
        Has<Casting>,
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
        is_casting,
        is_riding,
        is_calling,
    ) in &mut players
    {
        if let Some((spell, aim, left)) = queue.cast {
            let is_free = !is_casting || spell.def().is_instant();
            // The weapon can change while its spell waits, or give way to an animal.
            if !inventory.knows(spell, is_riding) {
                queue.cast = None;
            } else if is_free && cooldowns.is_ready(spell) && !statuses.is_stunned() {
                queue.cast = None;
                start(entity, spell, aim, &mut order, &mut requests);
            } else if !is_casting {
                let left = left - time.delta_secs();
                queue.cast = (left > 0.0).then_some((spell, aim, left));
            }
        }
        let is_still = is_casting || is_calling;
        if !is_still && let Some(target) = queue.walk.take() {
            mover.go_to(&map, position.0, target);
        }
    }
}

/// Asks for a spell. Units out of range are approached first.
pub(super) fn start(
    caster: Entity,
    spell: SpellId,
    aim: Aim,
    order: &mut Mut<Order>,
    requests: &mut MessageWriter<CastRequest>,
) {
    let enemy = match **order {
        Order::Attack(unit) => Some(unit),
        _ => None,
    };
    if let Targeting::Unit(_) = spell.def().targeting {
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
    if enemy.is_none() && !spell.def().is_instant() {
        order.set_if_neq(Order::None);
    }
    requests.write(CastRequest { caster, spell, aim });
}
