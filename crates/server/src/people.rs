//! Who enters the world, who leaves it, and who lost the connection.

use std::time::Duration;

use bevy::{platform::collections::HashMap, prelude::*};
use bevy_replicon::{prelude::*, shared::backend::connected_client::NetworkId};
use drago_rules::{
    actors::{
        Mover, Player, Position,
        player::{NewPlayer, Order},
    },
    combat::{
        cast::CombatEvent,
        damage::{Dead, Health},
    },
    items::{chest::AtChest, inventory::Inventory},
    net::Controller,
    world::grid::{Map, tile_of},
};

use crate::{
    Ticket,
    door::{Door, TICKET_LIFE},
};

/// Closing the game in the middle of a fight is not a way to escape: the
/// character stays in the world this long.
const LINGER: Duration = Duration::from_secs(20);
/// A fight is over after this long without giving or taking blows.
const PEACE: Duration = Duration::from_secs(10);

/// What remains of a character when nobody plays it.
#[derive(Clone, Debug, PartialEq)]
pub struct Character {
    pub id: u64,
    pub name: String,
    /// The starting point of the map when missing.
    pub position: Option<Vec2>,
    /// Full when missing.
    pub health: Option<f32>,
    pub inventory: Inventory,
}

/// A character left the world: this is how it was.
#[derive(Message)]
pub struct Left(pub Character);

impl Character {
    /// What to keep of a player in the world.
    pub fn of(
        player: &Player,
        position: &Position,
        health: &Health,
        inventory: &Inventory,
    ) -> Self {
        // The dead come back at the starting point, even after a restart.
        let is_alive = health.current > 0.0;
        Self {
            id: player.id,
            name: player.name.clone(),
            position: is_alive.then_some(position.0),
            health: is_alive.then_some(health.current),
            inventory: inventory.clone(),
        }
    }

    fn into_player(self, map: &Map, controller: Controller) -> impl Bundle {
        // The map may have changed since the last visit.
        let position = self
            .position
            .filter(|position| map.is_walkable(tile_of(*position)))
            .unwrap_or(map.start);
        NewPlayer {
            player: Player {
                id: self.id,
                name: self.name,
            },
            controller,
            position,
            health: self.health,
            inventory: self.inventory,
        }
        .into_bundle()
    }
}

/// Characters with a ticket that have not entered yet, and until when they can.
#[derive(Resource, Default)]
pub(crate) struct Expected(HashMap<u64, (Character, Duration)>);

/// Time left in the world without anybody giving orders.
#[derive(Component, Debug)]
pub struct Leaving(Duration);

/// When the character gave or took the last blow.
#[derive(Component, Debug)]
pub(crate) struct Fought(Duration);

/// Whether the character is in the world, with or without its person.
pub fn is_present(world: &mut World, id: u64) -> bool {
    find_player(world, id).is_some()
}

fn find_player(world: &mut World, id: u64) -> Option<Entity> {
    world
        .query::<(Entity, &Player)>()
        .iter(world)
        .find(|(_, player)| player.id == id)
        .map(|(entity, _)| entity)
}

/// Prepares the entrance of a character and returns the ticket for its person.
/// The previous connection to the same character is closed. When the character
/// is still in the world it goes on from there and `saved` is ignored.
pub fn admit(world: &mut World, id: u64, saved: Option<Character>) -> Result<Ticket, BevyError> {
    let ticket = world.resource::<Door>().ticket(id)?;
    let old: Vec<Entity> = world
        .query_filtered::<(Entity, &NetworkId), With<ConnectedClient>>()
        .iter(world)
        .filter(|(_, network)| network.get() == id)
        .map(|(entity, _)| entity)
        .collect();
    for client in old {
        world.despawn(client);
    }
    let now = world.resource::<Time<Real>>().elapsed();
    if let Some(player) = find_player(world, id) {
        set_aside(&mut world.commands(), player, TICKET_LIFE);
        world.flush();
    } else {
        let character = saved.ok_or("the character is neither in the world nor saved")?;
        let mut expected = world.resource_mut::<Expected>();
        expected.0.retain(|_, (_, end)| *end > now);
        expected.0.insert(id, (character, now + TICKET_LIFE));
    }
    Ok(ticket)
}

/// Nobody gives orders to this character any more.
fn set_aside(commands: &mut Commands, player: Entity, time: Duration) {
    commands
        .entity(player)
        .insert((
            Controller(None),
            Leaving(time),
            Mover::default(),
            Order::None,
        ))
        .remove::<AtChest>();
}

pub(crate) fn welcome(
    mut commands: Commands,
    map: Res<Map>,
    newcomers: Query<(Entity, &NetworkId), Added<AuthorizedClient>>,
    players: Query<(Entity, &Player)>,
    mut expected: ResMut<Expected>,
    mut refused: MessageWriter<DisconnectRequest>,
) {
    for (client, network) in &newcomers {
        let id = network.get();
        let controller = Controller(Some(ClientId::Client(client)));
        if let Some((entity, player)) = players.iter().find(|(_, player)| player.id == id) {
            info!("{} torna a giocare", player.name);
            commands
                .entity(entity)
                .insert(controller)
                .remove::<Leaving>();
        } else if let Some((character, _)) = expected.0.remove(&id) {
            info!("{} entra", character.name);
            commands.spawn(character.into_player(&map, controller));
        } else {
            // The ticket was used when the character had already gone.
            refused.write(DisconnectRequest { client });
        }
    }
}

pub(crate) fn remember_fights(
    mut commands: Commands,
    time: Res<Time<Real>>,
    mut events: MessageReader<CombatEvent>,
    players: Query<(), With<Player>>,
) {
    for event in events.read() {
        if let CombatEvent::Released { caster: unit, .. }
        | CombatEvent::Damaged { target: unit, .. } = *event
            && players.contains(unit)
        {
            commands.entity(unit).insert(Fought(time.elapsed()));
        }
    }
}

pub(crate) fn notice_lost(
    mut commands: Commands,
    time: Res<Time<Real>>,
    clients: Query<(), With<ConnectedClient>>,
    players: Query<(Entity, &Player, &Controller, Option<&Fought>)>,
) {
    for (entity, player, controller, fought) in &players {
        let Some(ClientId::Client(client)) = controller.0 else {
            continue;
        };
        if clients.contains(client) {
            continue;
        }
        let is_fighting = fought.is_some_and(|fought| time.elapsed() < fought.0 + PEACE);
        let left = if is_fighting { LINGER } else { Duration::ZERO };
        info!("{} ha perso la connessione", player.name);
        set_aside(&mut commands, entity, left);
    }
}

/// The dead wait until they are back at the starting point.
pub(crate) fn leave(
    mut commands: Commands,
    time: Res<Time<Real>>,
    mut players: Query<
        (
            Entity,
            &Player,
            &Position,
            &Health,
            &Inventory,
            &mut Leaving,
        ),
        Without<Dead>,
    >,
    mut left: MessageWriter<Left>,
) {
    for (entity, player, position, health, inventory, mut leaving) in &mut players {
        leaving.0 = leaving.0.saturating_sub(time.delta());
        if leaving.0.is_zero() {
            info!("{} esce", player.name);
            left.write(Left(Character::of(player, position, health, inventory)));
            commands.entity(entity).despawn();
        }
    }
}
