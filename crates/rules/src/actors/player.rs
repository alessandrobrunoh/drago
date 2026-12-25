//! The characters of the people playing: orders, death and return.

use bevy::{
    ecs::entity::MapEntities,
    platform::collections::{HashMap, HashSet},
    prelude::*,
};
use bevy_replicon::prelude::*;
use serde::{Deserialize, Serialize};

use super::{Actor, ActorKind, Body, Mover, Position};
use crate::{
    battle::Team,
    combat::{
        cast::{Aim, CastRequest, Casting, Cooldowns},
        damage::{Dead, Health},
        definition::Targeting,
        fight::{Fight, InCombat},
        spells::SpellId,
        status::Statuses,
    },
    config::{BATTLE_RESPAWN, MAP_SIZE, PLAYER_RESPAWN, REACH},
    items::{
        chest::{AtChest, Chest},
        drops::GroundItem,
        inventory::{Held, Inventory, Place},
    },
    net::Controller,
    state::AppState,
    world::grid::Map,
};

/// Commands accepted from each person in a single step. A person cannot give
/// this many: the rest comes from someone trying to slow the server down.
const MOST_COMMANDS: usize = 16;

#[derive(Component, Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Player {
    /// Number of the character. Zero in single player.
    pub id: u64,
    pub name: String,
}

/// What the person playing asks for, already translated from clicks and keys.
/// On a server it can contain anything, so every value is checked.
#[derive(Message, Clone, Copy, Debug, MapEntities, Serialize, Deserialize)]
pub enum PlayerCommand {
    MoveTo(Vec2),
    Cast {
        spell: SpellId,
        #[entities]
        aim: Aim,
    },
    OpenChest,
    CloseChest,
    PickUp(#[entities] Entity),
    MoveItem {
        from: Place,
        to: Place,
    },
    ChooseSpell {
        place: Place,
        choice: usize,
    },
}

impl PlayerCommand {
    /// Whether it touches what is worn or its spells: not allowed in combat.
    pub fn changes_equipment(&self) -> bool {
        match self {
            Self::ChooseSpell { .. } => true,
            Self::MoveItem { from, to } => [from, to]
                .iter()
                .any(|place| matches!(place, Place::Equipped(_))),
            _ => false,
        }
    }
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
#[derive(Component, Debug, Serialize, Deserialize)]
pub struct Respawning(pub f32);

/// A player about to enter the world.
#[derive(Clone, Debug)]
pub struct NewPlayer {
    pub player: Player,
    pub controller: Controller,
    pub position: Vec2,
    /// Full health when missing.
    pub health: Option<f32>,
    pub inventory: Inventory,
}

impl NewPlayer {
    pub fn into_bundle(self) -> impl Bundle {
        let mut actor = Actor::new(ActorKind::Player, self.position);
        let stats = self.inventory.stats();
        actor.health = Health::full(stats.health);
        actor.power.0 = stats.power;
        actor.speed.0 = stats.speed;
        if let Some(health) = self.health {
            actor.health.current = health.clamp(1.0, stats.health);
        }
        (
            actor,
            self.player,
            self.controller,
            Held(self.inventory.weapon()),
            self.inventory,
            Order::None,
            Fight::default(),
            DespawnOnExit(AppState::Playing),
        )
    }
}

pub(crate) fn spawn_solo(mut commands: Commands, map: Res<Map>) {
    let player = NewPlayer {
        player: Player::default(),
        controller: Controller(Some(ClientId::Server)),
        position: map.start,
        health: None,
        inventory: Inventory::default(),
    };
    commands.spawn(player.into_bundle());
}

/// Points come from outside: far ones are brought back to the edge of the map.
fn on_map(point: Vec2) -> Option<Vec2> {
    let edge = Vec2::splat(MAP_SIZE as f32);
    point.is_finite().then(|| point.clamp(Vec2::ZERO, edge))
}

type Commanded<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        &'static Controller,
        &'static Position,
        &'static mut Mover,
        &'static mut Order,
        &'static mut Inventory,
        Has<Casting>,
        Has<AtChest>,
        Has<Dead>,
        Has<InCombat>,
    ),
>;

pub(super) fn handle_commands(
    mut commands: Commands,
    mut inbox: MessageReader<FromClient<PlayerCommand>>,
    map: Res<Map>,
    mut players: Commanded,
    mut chest: ResMut<Chest>,
    mut requests: MessageWriter<CastRequest>,
) {
    if inbox.is_empty() {
        return;
    }
    let owners: HashMap<ClientId, Entity> = players
        .iter()
        .filter_map(|(entity, controller, ..)| Some((controller.0?, entity)))
        .collect();
    let mut counts: HashMap<ClientId, usize> = HashMap::default();
    let accepted: Vec<_> = inbox
        .read()
        .filter(|command| {
            let count = counts.entry(command.client_id).or_default();
            *count += 1;
            *count <= MOST_COMMANDS
        })
        .collect();
    // Only the last destination counts: looking for a path is the slowest part.
    let mut walking = HashSet::new();
    let last_walk: Vec<bool> = accepted
        .iter()
        .rev()
        .map(|command| {
            matches!(command.message, PlayerCommand::MoveTo(_)) && walking.insert(command.client_id)
        })
        .collect();

    for (command, is_last_walk) in accepted.iter().zip(last_walk.into_iter().rev()) {
        let Some(&owner) = owners.get(&command.client_id) else {
            continue;
        };
        let Ok((
            entity,
            _,
            position,
            mut mover,
            mut order,
            mut inventory,
            is_casting,
            is_at_chest,
            is_dead,
            is_fighting,
        )) = players.get_mut(owner)
        else {
            continue;
        };
        match command.message {
            // Changing weapon would be another way to change spells.
            message if is_fighting && message.changes_equipment() => {}
            PlayerCommand::MoveItem { from, to } => {
                let uses_chest = [from, to].iter().any(|place| place.is_in_chest());
                if inventory.can_swap(from, to, is_at_chest.then_some(&*chest)) {
                    inventory.swap(from, to, uses_chest.then_some(&mut *chest));
                }
            }
            PlayerCommand::ChooseSpell { place, choice } => inventory.choose_spell(place, choice),
            PlayerCommand::CloseChest => {
                commands.entity(entity).remove::<AtChest>();
            }
            // The rest is not for the dead.
            _ if is_dead => {}
            PlayerCommand::MoveTo(target) => {
                let Some(target) = on_map(target) else {
                    continue;
                };
                // Moving cancels the cast before its cooldown starts.
                if is_casting {
                    commands.entity(entity).remove::<Casting>();
                }
                *order = Order::None;
                if is_last_walk {
                    mover.go_to(&map, position.0, target);
                }
            }
            PlayerCommand::Cast { spell, aim } => {
                let Some(point) = on_map(aim.point) else {
                    continue;
                };
                if !inventory.knows(spell) {
                    continue;
                }
                match (spell.def().targeting, aim.unit) {
                    // Units out of range are approached first.
                    (Targeting::Unit(_), Some(unit)) => *order = Order::Cast { spell, unit },
                    (Targeting::Unit(_), None) => {}
                    _ => {
                        *order = Order::None;
                        requests.write(CastRequest {
                            caster: entity,
                            spell,
                            aim: Aim { point, ..aim },
                        });
                    }
                }
            }
            PlayerCommand::OpenChest => *order = Order::OpenChest,
            PlayerCommand::PickUp(item) => *order = Order::PickUp(item),
        }
    }
}

type Ordered<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        &'static Position,
        &'static mut Mover,
        &'static mut Order,
        &'static mut Inventory,
        &'static Cooldowns,
    ),
    (With<Player>, Without<Dead>, Without<Casting>),
>;

pub(super) fn follow_orders(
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
    for (entity, position, mut mover, mut order, mut inventory, cooldowns) in &mut players {
        let target = match *order {
            Order::None => continue,
            Order::Cast { spell, unit } => characters
                .get(unit)
                .ok()
                .filter(|_| cooldowns.is_ready(spell) && inventory.knows(spell))
                .map(|(target, body)| (target.0, spell.def().range + body.0)),
            Order::OpenChest => Some((map.arena.chest, REACH)),
            Order::PickUp(item) => items
                .get(item)
                .ok()
                .filter(|_| !taken.contains(&item))
                .map(|(target, _)| (target.0, REACH)),
        };
        // The target died, or was taken, or the spell was used in the meantime.
        let Some((target, reach)) = target else {
            *order = Order::None;
            continue;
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
            continue;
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
                if chest.is_unlocked {
                    commands.entity(entity).insert(AtChest);
                }
            }
            Order::PickUp(item) => {
                if let Ok((_, ground)) = items.get(item)
                    && inventory.add(ground.0)
                {
                    taken.insert(item);
                    commands.entity(item).despawn();
                }
            }
        }
        *order = Order::None;
    }
}

type Fallen<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        &'static mut Position,
        &'static mut Health,
        &'static mut Statuses,
        &'static mut Cooldowns,
        &'static mut Mover,
        &'static mut Order,
        &'static mut Fight,
        Option<&'static Team>,
        Option<&'static mut Respawning>,
    ),
    (With<Player>, With<Dead>),
>;

pub(crate) fn respawn(mut commands: Commands, time: Res<Time>, map: Res<Map>, mut players: Fallen) {
    for (
        entity,
        mut position,
        mut health,
        mut statuses,
        mut cooldowns,
        mut mover,
        mut order,
        mut fight,
        team,
        waiting,
    ) in &mut players
    {
        let Some(mut waiting) = waiting else {
            mover.stop();
            *order = Order::None;
            *fight = Fight::default();
            let wait = team.map_or(PLAYER_RESPAWN, |_| BATTLE_RESPAWN);
            commands
                .entity(entity)
                .remove::<(Casting, InCombat)>()
                .insert(Respawning(wait));
            continue;
        };
        // The passing of time is not worth telling the clients.
        let left = &mut waiting.bypass_change_detection().0;
        *left -= time.delta_secs();
        if *left <= 0.0 {
            position.0 = team.map_or(map.start, |team| team.base());
            health.current = health.max;
            statuses.clear();
            cooldowns.clear();
            commands.entity(entity).remove::<(Dead, Respawning)>();
        }
    }
}
