//! Who enters the world, who leaves it, and who lost the connection.

use std::time::Duration;

use bevy::{platform::collections::HashMap, prelude::*};
use bevy_replicon::{prelude::*, shared::backend::connected_client::NetworkId};
use drago_rules::{
    actors::{
        Mover, Player, Position,
        player::{Executing, NewPlayer, Order, Queue, Respawning},
    },
    battle::{ReturnPoint, Team},
    combat::{
        damage::{Dead, Health},
        fight::InCombat,
        knocked_out::KnockedOut,
        spells::StatusId,
        status::Statuses,
    },
    config::REVIVE_HEALTH,
    dungeons::{Inside, Using},
    fame::Fame,
    gathering::Gathering,
    gold::Gold,
    items::{
        chest::AtChest, crafting::AtCrafter, inventory::Inventory, sack::AtSack, tabs::OwnTabs,
        vault::AtVault,
    },
    mounts::Calling,
    net::Controller,
    world::grid::{Map, tile_of},
};

use crate::{
    Ticket,
    door::{Door, TICKET_LIFE},
};

/// Closing the game in the middle of a fight, or anywhere in a dungeon, is not a
/// way to escape: the character stays in the world this long. In a battle it is
/// also the time to come back.
const LINGER: Duration = Duration::from_secs(20);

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
    /// The tabs of the vault that they bought, and the look of the first one.
    pub tabs: OwnTabs,
    pub gold: Gold,
    pub fame: Fame,
    /// Buffs that stay from a visit to the next, with the seconds left.
    pub lasting: Vec<(StatusId, f32)>,
}

/// A character left the world: this is how it was.
#[derive(Message)]
pub struct Left(pub Character);

/// What says that a player is not really where it stands, or not as it looks: in
/// a battle, in a dungeon, or knocked out.
pub type Away<'a> = (
    Option<&'a ReturnPoint>,
    Option<&'a Inside>,
    Option<&'a KnockedOut>,
);

/// What a player has, wherever it is.
pub type Belongings<'a> = (
    &'a Inventory,
    &'a OwnTabs,
    &'a Gold,
    &'a Fame,
    &'a Statuses,
);

impl Character {
    /// What to keep of a player in the world.
    pub fn of(
        player: &Player,
        position: &Position,
        health: &Health,
        (inventory, tabs, gold, fame, statuses): Belongings,
        (battle, dungeon, knocked_out): Away,
    ) -> Self {
        let is_alive = health.current > 0.0 || knocked_out.is_some();
        // Nothing of the ground is kept: after a restart one has got up.
        let health = match knocked_out {
            Some(_) => health.max * REVIVE_HEALTH,
            None => health.current,
        };
        let (position, health) = match battle {
            // A battle leaves no trace, whatever happened in it.
            Some(home) => (Some(home.0), None),
            None if is_alive => {
                // The copy of a dungeon may be gone at the next visit.
                let place = dungeon.map_or(position.0, |inside| inside.way_back);
                (Some(place), Some(health))
            }
            // The dead come back at the starting point, even after a restart.
            None => (None, None),
        };
        Self {
            id: player.id,
            name: player.name.clone(),
            position,
            health,
            inventory: inventory.clone(),
            tabs: tabs.clone(),
            gold: *gold,
            fame: *fame,
            // A food does not survive a death, even of who leaves before coming back.
            lasting: statuses
                .lasting()
                .filter(|(status, _)| is_alive || status.def().persist_death)
                .collect(),
        }
    }

    fn into_player(mut self, map: &Map, controller: Controller) -> impl Bundle {
        // Who left while dead never came back to take it.
        self.inventory.arm();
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
            tabs: self.tabs,
            gold: self.gold,
            fame: self.fame,
            lasting: self.lasting,
        }
        .into_bundle()
    }
}

/// Characters with a ticket that have not entered yet, and until when they can.
#[derive(Resource, Default)]
pub(crate) struct Expected(HashMap<u64, (Character, Duration)>);

impl Expected {
    /// Something of theirs was sold in the meantime.
    pub fn pay(&mut self, id: u64, gold: u64) {
        if let Some((character, _)) = self.0.get_mut(&id) {
            character.gold.add(gold);
        }
    }
}

/// Time left in the world without anybody giving orders.
#[derive(Component, Debug)]
pub struct Leaving(Duration);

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
            Queue::default(),
        ))
        .remove::<(
            AtChest,
            AtCrafter,
            AtSack,
            AtVault,
            Calling,
            Gathering,
            Using,
            Executing,
        )>();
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

pub(crate) fn notice_lost(
    mut commands: Commands,
    clients: Query<(), With<ConnectedClient>>,
    players: Query<(
        Entity,
        &Player,
        &Controller,
        Has<InCombat>,
        Has<Team>,
        Has<Inside>,
    )>,
) {
    for (entity, player, controller, is_fighting, is_in_battle, is_in_dungeon) in &players {
        let Some(ClientId::Client(client)) = controller.0 else {
            continue;
        };
        if clients.contains(client) {
            continue;
        }
        let left = if is_fighting || is_in_battle || is_in_dungeon {
            LINGER
        } else {
            Duration::ZERO
        };
        info!("{} ha perso la connessione", player.name);
        set_aside(&mut commands, entity, left);
    }
}

type Departing<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        &'static Player,
        &'static Position,
        &'static Health,
        Belongings<'static>,
        Away<'static>,
        &'static mut Leaving,
    ),
    // Who just died goes only after everything fell, in the step that handles it.
    Or<(Without<Dead>, With<Respawning>, With<KnockedOut>)>,
>;

/// Who is knocked out stays until they get up or are finished, or leaving would
/// be a way to escape.
pub(crate) fn leave(
    mut commands: Commands,
    time: Res<Time<Real>>,
    mut players: Departing,
    mut left: MessageWriter<Left>,
) {
    for (entity, player, position, health, belongings, away, mut leaving) in &mut players {
        // Then they go at once.
        if away.2.is_some() {
            leaving.0 = Duration::ZERO;
            continue;
        }
        leaving.0 = leaving.0.saturating_sub(time.delta());
        if leaving.0.is_zero() {
            info!("{} esce", player.name);
            let character = Character::of(player, position, health, belongings, away);
            left.write(Left(character));
            commands.entity(entity).despawn();
        }
    }
}
