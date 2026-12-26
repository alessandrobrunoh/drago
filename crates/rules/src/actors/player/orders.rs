//! What a player does on its own until told otherwise: walk, chase, attack.

use bevy::{platform::collections::HashSet, prelude::*};

use super::{Order, Player};
use crate::{
    actors::{Allegiance, Body, Mover, Position, side_of},
    combat::{
        attack::{Arms, AutoAttack},
        cast::{Aim, CastRequest, Casting, Channeling, Cooldowns, is_walled},
        damage::Dead,
        definition::Side,
    },
    config::REACH,
    items::{
        chest::{AtChest, Chest},
        drops::GroundItem,
        inventory::Inventory,
    },
    mounts::Riding,
    world::grid::Map,
};

/// Orders to walk closer than this are ignored, or the character would tremble.
pub(super) const HERE: f32 = 0.3;

type Ordered<'w, 's> = Query<
    'w,
    's,
    (
        Allegiance,
        &'static Position,
        &'static Arms,
        &'static mut AutoAttack,
        &'static mut Mover,
        &'static mut Order,
        &'static mut Inventory,
        &'static Cooldowns,
        Has<Casting>,
        Has<Channeling>,
        Has<Riding>,
    ),
    (With<Player>, Without<Dead>),
>;

pub(in crate::actors) fn follow_orders(
    mut commands: Commands,
    map: Res<Map>,
    chest: Res<Chest>,
    mut players: Ordered,
    characters: Query<(Allegiance, &Position, &Body), Without<Dead>>,
    items: Query<(&Position, &GroundItem)>,
    mut requests: MessageWriter<CastRequest>,
) {
    // Two players can reach the same item in the same step.
    let mut taken = HashSet::new();
    for (
        own,
        position,
        arms,
        mut auto,
        mut mover,
        mut order,
        mut inventory,
        cooldowns,
        casting,
        channeling,
        is_riding,
    ) in &mut players
    {
        let entity = own.0;
        auto.target = match *order {
            Order::Attack(unit) if arms.0.is_some() => Some(unit),
            _ => None,
        };
        if casting || channeling {
            continue;
        }
        let errand = match *order {
            Order::None => continue,
            Order::Cast { spell, unit, .. } => characters
                .get(unit)
                .ok()
                .filter(|_| cooldowns.is_ready(spell) && inventory.knows(spell, is_riding))
                .map(|(_, target, body)| (target.0, spell.def().range + body.0)),
            Order::Attack(unit) => characters
                .get(unit)
                .ok()
                .filter(|(other, ..)| side_of(own.into(), (*other).into()) == Side::Hostile)
                // Without a way to strike, as on a horse, the enemy is just followed.
                .map(|(_, target, body)| (target.0, arms.0.map_or(REACH, |a| a.range) + body.0)),
            Order::OpenChest => Some((map.arena.chest, REACH)),
            Order::PickUp(item) => items
                .get(item)
                .ok()
                .filter(|_| !taken.contains(&item))
                .map(|(target, _)| (target.0, REACH)),
        };
        // The target died, or was taken, or the spell was used in the meantime.
        let Some((target, reach)) = errand else {
            mover.stop();
            auto.target = None;
            *order = match *order {
                Order::Cast {
                    then: Some(unit), ..
                } => Order::Attack(unit),
                _ => Order::None,
            };
            continue;
        };

        // Hands do not go up or down a cliff either.
        let is_out_of_reach = position.0.distance(target) > reach
            || match *order {
                Order::Cast { spell, .. } => is_walled(&map, spell.def(), position.0, target),
                Order::Attack(_) if arms.0.is_some_and(|attack| !attack.is_close()) => false,
                _ => map.has_barrier(position.0, target),
            };
        if is_out_of_reach {
            let is_going = mover
                .destination()
                .is_some_and(|end| end.distance(target) < reach.min(1.6));
            if !is_going {
                mover.go_to(&map, position.0, target);
                if !mover.is_moving() {
                    *order = Order::None;
                    auto.target = None;
                }
            }
            continue;
        }

        mover.stop();
        let next = match *order {
            Order::Attack(unit) => Order::Attack(unit),
            Order::Cast { spell, unit, then } => {
                requests.write(CastRequest {
                    caster: entity,
                    spell,
                    aim: Aim {
                        point: target,
                        unit: Some(unit),
                    },
                });
                then.map_or(Order::None, Order::Attack)
            }
            Order::OpenChest => {
                if chest.is_unlocked {
                    commands.entity(entity).insert(AtChest);
                }
                Order::None
            }
            Order::PickUp(item) => {
                if let Ok((_, ground)) = items.get(item)
                    && inventory.add(ground.0)
                {
                    taken.insert(item);
                    commands.entity(item).despawn();
                }
                Order::None
            }
            Order::None => Order::None,
        };
        order.set_if_neq(next);
    }
}
