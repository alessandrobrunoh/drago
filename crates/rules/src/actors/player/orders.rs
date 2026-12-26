//! What a player does on its own until told otherwise: walk, chase, attack.

use bevy::{platform::collections::HashSet, prelude::*};

use super::{Order, Player};
use crate::{
    actors::{Body, Facing, Mover, Position},
    combat::{
        cast::{Aim, CastRequest, Casting, Cooldowns, is_walled},
        damage::Dead,
        definition::{SpellDef, Targeting},
        spells::SpellId,
    },
    config::REACH,
    items::{
        chest::{AtChest, Chest},
        drops::GroundItem,
        inventory::{Inventory, SpellKey},
    },
    mounts::Riding,
    world::grid::Map,
};

/// Orders to walk closer than this are ignored, or the character would tremble.
pub(super) const HERE: f32 = 0.3;

/// Attacks in a direction start well inside their area.
const SAFE_REACH: f32 = 0.85;

/// Distance from the target at which a spell is worth casting.
fn striking_distance(def: &SpellDef) -> f32 {
    match def.targeting {
        Targeting::Unit(_) => def.range,
        _ => def.reach() * SAFE_REACH,
    }
}

type Ordered<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        &'static Position,
        &'static mut Facing,
        &'static mut Mover,
        &'static mut Order,
        &'static mut Inventory,
        &'static Cooldowns,
        Has<Riding>,
    ),
    (With<Player>, Without<Dead>, Without<Casting>),
>;

pub(in crate::actors) fn follow_orders(
    mut commands: Commands,
    map: Res<Map>,
    chest: Res<Chest>,
    mut players: Ordered,
    characters: Query<(&Position, &Body), Without<Dead>>,
    items: Query<(&Position, &GroundItem)>,
    mut requests: MessageWriter<CastRequest>,
) {
    // Two players can reach the same item in the same step.
    let mut taken = HashSet::new();
    for (entity, position, mut facing, mut mover, mut order, mut inventory, cooldowns, is_riding) in
        &mut players
    {
        let strike = |spell: SpellId, unit: Entity| {
            let (target, body) = characters.get(unit).ok()?;
            let reach = striking_distance(spell.def()) + body.0;
            Some((target.0, reach, Some((spell, unit))))
        };
        // What to reach, how close, and the spell that waits for it.
        let errand = match *order {
            Order::None => continue,
            Order::Cast { spell, unit, .. } => {
                let can_cast = cooldowns.is_ready(spell) && inventory.knows(spell, is_riding);
                strike(spell, unit).filter(|_| can_cast)
            }
            Order::Attack(unit) => match inventory.spell(SpellKey::Q, is_riding) {
                Some(spell) => strike(spell, unit),
                // From an animal that only runs the enemy is just followed.
                None if is_riding => characters
                    .get(unit)
                    .ok()
                    .map(|(target, body)| (target.0, REACH + body.0, None)),
                None => None,
            },
            Order::OpenChest => Some((map.arena.chest, REACH, None)),
            Order::PickUp(item) => items
                .get(item)
                .ok()
                .filter(|_| !taken.contains(&item))
                .map(|(target, _)| (target.0, REACH, None)),
        };
        // The target died, or was taken, or the spell was used in the meantime.
        let Some((target, reach, attack)) = errand else {
            if matches!(*order, Order::Attack(_)) {
                mover.stop();
            }
            *order = Order::None;
            continue;
        };

        // Hands do not go up or down a cliff either.
        let is_out_of_reach = position.0.distance(target) > reach
            || match attack {
                Some((spell, _)) => is_walled(&map, spell.def(), position.0, target),
                None => map.has_barrier(position.0, target),
            };
        if is_out_of_reach {
            let is_going = mover
                .destination()
                .is_some_and(|end| end.distance(target) < reach.min(1.6));
            if !is_going {
                mover.go_to(&map, position.0, target);
                if !mover.is_moving() {
                    *order = Order::None;
                }
            }
            continue;
        }

        mover.stop();
        if let Some((spell, unit)) = attack {
            if cooldowns.is_ready(spell) {
                requests.write(CastRequest {
                    caster: entity,
                    spell,
                    aim: Aim {
                        point: target,
                        unit: Some(unit),
                    },
                });
            }
            // Never looks away from the enemy between two blows.
            if let Some(direction) = (target - position.0).try_normalize() {
                facing.set_if_neq(Facing(direction));
            }
        }
        let next = match *order {
            Order::Attack(unit) => Order::Attack(unit),
            Order::Cast { then, .. } => then.map_or(Order::None, Order::Attack),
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
