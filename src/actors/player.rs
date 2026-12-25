//! The player's character: orders, death and return.

use bevy::prelude::*;

use super::{Actor, ActorKind, Body, Mover, Position};
use crate::{
    combat::{
        cast::{Aim, CastRequest, Casting, Cooldowns},
        damage::{Dead, Health},
        definition::Targeting,
        spells::SpellId,
        status::Statuses,
    },
    config::{PLAYER_RESPAWN, REACH},
    items::{chest::Chest, drops::GroundItem, inventory::Inventory},
    state::AppState,
    world::grid::Map,
};

#[derive(Component, Debug, Default)]
pub struct Player;

/// What the person playing asks for, already translated from clicks and keys.
#[derive(Message, Clone, Copy, Debug)]
pub enum PlayerCommand {
    MoveTo(Vec2),
    Cast { spell: SpellId, aim: Aim },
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
    },
    OpenChest,
    PickUp(Entity),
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
        &'static mut Mover,
        &'static mut Order,
        Has<Casting>,
    ),
    (With<Player>, Without<Dead>),
>;

pub(super) fn handle_commands(
    mut commands: Commands,
    mut inbox: MessageReader<PlayerCommand>,
    map: Res<Map>,
    player: PlayerData,
    mut requests: MessageWriter<CastRequest>,
) {
    let (entity, position, mut mover, mut order, is_casting) = player.into_inner();
    for command in inbox.read() {
        match *command {
            PlayerCommand::MoveTo(target) => {
                // Moving cancels the cast before its cooldown starts.
                if is_casting {
                    commands.entity(entity).remove::<Casting>();
                }
                *order = Order::None;
                mover.go_to(&map, position.0, target);
            }
            PlayerCommand::Cast { spell, aim } => match (spell.def().targeting, aim.unit) {
                // Units out of range are approached first.
                (Targeting::Unit(_), Some(unit)) => *order = Order::Cast { spell, unit },
                (Targeting::Unit(_), None) => {}
                _ => {
                    *order = Order::None;
                    requests.write(CastRequest {
                        caster: entity,
                        spell,
                        aim,
                    });
                }
            },
            PlayerCommand::OpenChest => *order = Order::OpenChest,
            PlayerCommand::PickUp(item) => *order = Order::PickUp(item),
        }
    }
}

pub(super) fn follow_order(
    mut commands: Commands,
    map: Res<Map>,
    player: PlayerData,
    cooldowns: Single<&Cooldowns, With<Player>>,
    characters: Query<(&Position, &Body), Without<Dead>>,
    items: Query<(&Position, &GroundItem)>,
    mut chest: ResMut<Chest>,
    mut inventory: ResMut<Inventory>,
    mut requests: MessageWriter<CastRequest>,
) {
    let (entity, position, mut mover, mut order, is_casting) = player.into_inner();
    if is_casting {
        return;
    }
    let (target, reach) = match *order {
        Order::None => return,
        Order::Cast { spell, unit } => {
            // The target died, or the spell was used in the meantime.
            let Ok((target, body)) = characters.get(unit) else {
                *order = Order::None;
                return;
            };
            if !cooldowns.is_ready(spell) {
                *order = Order::None;
                return;
            }
            (target.0, spell.def().range + body.0)
        }
        Order::OpenChest => (map.arena.chest, REACH),
        Order::PickUp(item) => {
            let Ok((target, _)) = items.get(item) else {
                *order = Order::None;
                return;
            };
            (target.0, REACH)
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
    match *order {
        Order::None => {}
        Order::Cast { spell, unit } => {
            requests.write(CastRequest {
                caster: entity,
                spell,
                aim: Aim {
                    point: target,
                    unit: Some(unit),
                },
            });
        }
        Order::OpenChest => {
            chest.open_window();
        }
        Order::PickUp(item) => {
            if let Ok((_, ground)) = items.get(item)
                && inventory.add(ground.0)
            {
                commands.entity(item).despawn();
            }
        }
    }
    *order = Order::None;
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
        waiting,
    ) = player.into_inner();
    let Some(mut waiting) = waiting else {
        mover.stop();
        *order = Order::None;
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
