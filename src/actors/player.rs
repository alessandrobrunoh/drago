//! The player's character: orders, death and return.

use bevy::prelude::*;

use super::{Actor, ActorKind, Body, Facing, Mover, Position};
use crate::{
    combat::{
        cast::{Aim, CastRequest, Casting, Cooldowns},
        damage::{Dead, Health},
        definition::{SpellDef, Targeting},
        spells::SpellId,
        status::Statuses,
    },
    config::{CAST_BUFFER, PLAYER_RESPAWN, REACH},
    items::{
        chest::Chest,
        drops::GroundItem,
        inventory::{Inventory, SpellKey},
    },
    state::AppState,
    world::grid::Map,
};

/// A click does not cancel a cast with less than this left: it waits for it.
const COMMITTED: f32 = 0.25;
/// Orders to walk closer than this are ignored, or the character would tremble.
const HERE: f32 = 0.3;
/// Attacks in a direction start well inside their area.
const SAFE_REACH: f32 = 0.85;

#[derive(Component, Debug, Default)]
#[require(Queue)]
pub struct Player;

/// What the person playing asks for, already translated from clicks and keys.
#[derive(Message, Clone, Copy, Debug)]
pub enum PlayerCommand {
    /// A new click on the ground.
    MoveTo(Vec2),
    /// The button is still held down. It never interrupts a spell.
    KeepMoving(Vec2),
    Cast {
        spell: SpellId,
        aim: Aim,
    },
    /// Chases an enemy and repeats the primary spell of the weapon.
    Attack(Entity),
    /// Drops whatever the character is doing, spells included.
    Stop,
    OpenChest,
    PickUp(Entity),
}

/// Something to do after walking close enough.
#[derive(Component, Clone, Copy, Debug, Default, PartialEq)]
pub enum Order {
    #[default]
    None,
    Cast {
        spell: SpellId,
        unit: Entity,
        /// Enemy to go back to after the spell.
        then: Option<Entity>,
    },
    Attack(Entity),
    OpenChest,
    PickUp(Entity),
}

/// Commands given a little too early. They run as soon as they can, instead of
/// being lost.
#[derive(Component, Clone, Copy, Debug, Default)]
pub struct Queue {
    walk: Option<Vec2>,
    /// Spell, aim and seconds before it is forgotten.
    cast: Option<(SpellId, Aim, f32)>,
}

/// Seconds left before the player comes back.
#[derive(Component, Debug)]
pub struct Respawning(pub f32);

pub(super) fn spawn_player(mut commands: Commands, map: Res<Map>) {
    commands.spawn((
        Actor::new(ActorKind::Player, map.start),
        Player,
        Order::None,
        DespawnOnExit(AppState::Playing),
    ));
}

type PlayerData<'w, 's> = Single<
    'w,
    's,
    (
        Entity,
        &'static Position,
        &'static mut Facing,
        &'static mut Mover,
        &'static mut Order,
        &'static mut Queue,
        &'static Cooldowns,
        &'static Statuses,
        Option<&'static Casting>,
    ),
    (With<Player>, Without<Dead>),
>;

pub(super) fn handle_commands(
    mut commands: Commands,
    time: Res<Time>,
    mut inbox: MessageReader<PlayerCommand>,
    map: Res<Map>,
    player: PlayerData,
    mut requests: MessageWriter<CastRequest>,
) {
    let (entity, position, _, mut mover, mut order, mut queue, cooldowns, statuses, casting) =
        player.into_inner();
    let mut casting = casting;

    for command in inbox.read() {
        match *command {
            PlayerCommand::MoveTo(target) => {
                *order = Order::None;
                queue.cast = None;
                if casting.is_some_and(|casting| casting.remaining() <= COMMITTED) {
                    queue.walk = Some(target);
                    continue;
                }
                // Cancels the cast before its cooldown starts.
                if casting.take().is_some() {
                    commands.entity(entity).remove::<Casting>();
                }
                queue.walk = None;
                mover.go_to(&map, position.0, target);
            }
            PlayerCommand::KeepMoving(target) => {
                if casting.is_some() {
                    queue.walk = Some(target);
                } else if !matches!(*order, Order::Cast { .. })
                    && position.0.distance(target) > HERE
                {
                    *order = Order::None;
                    mover.go_to(&map, position.0, target);
                }
            }
            PlayerCommand::Cast { spell, aim } => {
                if cooldowns.remaining(spell) <= CAST_BUFFER {
                    queue.cast = Some((spell, aim, CAST_BUFFER));
                }
            }
            PlayerCommand::Attack(unit) => {
                queue.walk = None;
                *order = Order::Attack(unit);
            }
            PlayerCommand::Stop => {
                commands.entity(entity).remove::<Casting>();
                casting = None;
                *queue = Queue::default();
                *order = Order::None;
                mover.stop();
            }
            PlayerCommand::OpenChest => *order = Order::OpenChest,
            PlayerCommand::PickUp(item) => *order = Order::PickUp(item),
        }
    }

    if let Some((spell, aim, left)) = &mut queue.cast {
        let (spell, aim) = (*spell, *aim);
        let is_free = casting.is_none() || spell.def().is_instant();
        if is_free && cooldowns.is_ready(spell) && !statuses.is_stunned() {
            queue.cast = None;
            start(entity, spell, aim, &mut order, &mut requests);
        } else if casting.is_none() {
            *left -= time.delta_secs();
            if *left <= 0.0 {
                queue.cast = None;
            }
        }
    }
    if casting.is_none()
        && let Some(target) = queue.walk.take()
    {
        mover.go_to(&map, position.0, target);
    }
}

/// Asks for a spell. Units out of range are approached first.
fn start(
    caster: Entity,
    spell: SpellId,
    aim: Aim,
    order: &mut Order,
    requests: &mut MessageWriter<CastRequest>,
) {
    let enemy = match *order {
        Order::Attack(unit) => Some(unit),
        _ => None,
    };
    if let Targeting::Unit(_) = spell.def().targeting {
        if let Some(unit) = aim.unit {
            *order = Order::Cast {
                spell,
                unit,
                then: enemy,
            };
        }
        return;
    }
    // Attacks go on after the spell; any other errand is dropped, unless the
    // spell does not even slow the character down.
    if enemy.is_none() && !spell.def().is_instant() {
        *order = Order::None;
    }
    requests.write(CastRequest { caster, spell, aim });
}

/// Distance from the target at which a spell is worth casting.
fn striking_distance(def: &SpellDef) -> f32 {
    match def.targeting {
        Targeting::Unit(_) => def.range,
        _ => def.reach() * SAFE_REACH,
    }
}

pub(super) fn follow_order(
    mut commands: Commands,
    map: Res<Map>,
    player: PlayerData,
    characters: Query<(&Position, &Body), Without<Dead>>,
    items: Query<(&Position, &GroundItem)>,
    mut chest: ResMut<Chest>,
    mut inventory: ResMut<Inventory>,
    mut requests: MessageWriter<CastRequest>,
) {
    let (entity, position, mut facing, mut mover, mut order, _, cooldowns, _, casting) =
        player.into_inner();
    if casting.is_some() {
        return;
    }
    // What to reach, how close, and the spell that waits for it.
    let (target, reach, attack) = match *order {
        Order::None => return,
        Order::Cast { spell, unit, .. } => {
            // The target died, or the spell was used in the meantime.
            let Ok((target, body)) = characters.get(unit) else {
                *order = Order::None;
                return;
            };
            if !cooldowns.is_ready(spell) {
                *order = Order::None;
                return;
            }
            let reach = striking_distance(spell.def()) + body.0;
            (target.0, reach, Some((spell, unit)))
        }
        Order::Attack(unit) => {
            let (Ok((target, body)), Some(spell)) =
                (characters.get(unit), inventory.spell(SpellKey::Q))
            else {
                *order = Order::None;
                mover.stop();
                return;
            };
            let reach = striking_distance(spell.def()) + body.0;
            (target.0, reach, Some((spell, unit)))
        }
        Order::OpenChest => (map.arena.chest, REACH, None),
        Order::PickUp(item) => {
            let Ok((target, _)) = items.get(item) else {
                *order = Order::None;
                return;
            };
            (target.0, REACH, None)
        }
    };

    if position.0.distance(target) > reach {
        let is_going = mover
            .destination()
            .is_some_and(|end| end.distance(target) < reach.min(1.6));
        if !is_going {
            mover.go_to(&map, position.0, target);
            if !mover.is_moving() {
                *order = Order::None;
            }
        }
        return;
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
            facing.0 = direction;
        }
    }
    *order = match *order {
        Order::Attack(unit) => Order::Attack(unit),
        Order::Cast { then, .. } => then.map_or(Order::None, Order::Attack),
        Order::OpenChest => {
            chest.open_window();
            Order::None
        }
        Order::PickUp(item) => {
            if let Ok((_, ground)) = items.get(item)
                && inventory.add(ground.0)
            {
                commands.entity(item).despawn();
            }
            Order::None
        }
        Order::None => Order::None,
    };
}

pub(super) fn respawn(
    mut commands: Commands,
    time: Res<Time>,
    map: Res<Map>,
    player: Single<
        (
            Entity,
            &mut Position,
            &mut Health,
            &mut Statuses,
            &mut Cooldowns,
            &mut Mover,
            &mut Order,
            &mut Queue,
            Option<&mut Respawning>,
        ),
        (With<Player>, With<Dead>),
    >,
) {
    let (
        entity,
        mut position,
        mut health,
        mut statuses,
        mut cooldowns,
        mut mover,
        mut order,
        mut queue,
        waiting,
    ) = player.into_inner();
    let Some(mut waiting) = waiting else {
        mover.stop();
        *order = Order::None;
        *queue = Queue::default();
        commands
            .entity(entity)
            .remove::<Casting>()
            .insert(Respawning(PLAYER_RESPAWN));
        return;
    };
    waiting.0 -= time.delta_secs();
    if waiting.0 <= 0.0 {
        position.0 = map.start;
        health.current = health.max;
        statuses.clear();
        cooldowns.clear();
        commands.entity(entity).remove::<(Dead, Respawning)>();
    }
}
