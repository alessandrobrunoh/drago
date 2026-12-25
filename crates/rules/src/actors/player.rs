//! The characters of the people playing: orders, death and return.

use bevy::{
    ecs::entity::MapEntities,
    platform::collections::{HashMap, HashSet},
    prelude::*,
};
use bevy_replicon::prelude::*;
use serde::{Deserialize, Serialize};

use super::{Actor, ActorKind, Body, Facing, Mover, Position};
use crate::{
    battle::Team,
    combat::{
        cast::{Aim, CastRequest, Casting, Cooldowns},
        damage::{Dead, Health},
        definition::{SpellDef, Targeting},
        fight::{Fight, InCombat},
        spells::SpellId,
        status::Statuses,
    },
    config::{BATTLE_RESPAWN, CAST_BUFFER, MAP_SIZE, PLAYER_RESPAWN, REACH},
    items::{
        chest::{AtChest, Chest},
        drops::GroundItem,
        inventory::{Held, Inventory, Place, SpellKey},
    },
    net::Controller,
    state::AppState,
    world::grid::Map,
};

/// Commands accepted from each person in a single step. A person cannot give
/// this many: the rest comes from someone trying to slow the server down.
const MOST_COMMANDS: usize = 16;
/// A click does not cancel a cast with less than this left: it waits for it.
const COMMITTED: f32 = 0.25;
/// Orders to walk closer than this are ignored, or the character would tremble.
const HERE: f32 = 0.3;
/// Attacks in a direction start well inside their area.
const SAFE_REACH: f32 = 0.85;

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
    /// A new click on the ground.
    MoveTo(Vec2),
    /// The button is still held down. It never interrupts a spell.
    KeepMoving(Vec2),
    Cast {
        spell: SpellId,
        #[entities]
        aim: Aim,
    },
    /// Chases an enemy and repeats the primary spell of the weapon.
    Attack(#[entities] Entity),
    /// Drops whatever the character is doing, spells included.
    Stop,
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

/// Something to do after walking close enough. Its player sees it too, to draw
/// a ring under the enemy.
#[derive(Component, Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub enum Order {
    #[default]
    None,
    Cast {
        spell: SpellId,
        #[entities]
        unit: Entity,
        /// Enemy to go back to after the spell.
        #[entities]
        then: Option<Entity>,
    },
    Attack(#[entities] Entity),
    OpenChest,
    PickUp(#[entities] Entity),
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
            Queue::default(),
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
        &'static mut Queue,
        &'static mut Inventory,
        &'static Cooldowns,
        Option<&'static Casting>,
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
            let is_walk = matches!(
                command.message,
                PlayerCommand::MoveTo(_) | PlayerCommand::KeepMoving(_)
            );
            is_walk && walking.insert(command.client_id)
        })
        .collect();

    // Casts cancelled in this step: their component is still there.
    let mut cancelled = HashSet::new();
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
            mut queue,
            mut inventory,
            cooldowns,
            casting,
            is_at_chest,
            is_dead,
            is_fighting,
        )) = players.get_mut(owner)
        else {
            continue;
        };
        let casting = casting.filter(|_| !cancelled.contains(&entity));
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
                order.set_if_neq(Order::None);
                queue.cast = None;
                if casting.is_some_and(|casting| casting.remaining() <= COMMITTED) {
                    queue.walk = Some(target);
                    continue;
                }
                // Cancels the cast before its cooldown starts.
                if casting.is_some() {
                    commands.entity(entity).remove::<Casting>();
                    cancelled.insert(entity);
                }
                queue.walk = None;
                if is_last_walk {
                    mover.go_to(&map, position.0, target);
                }
            }
            PlayerCommand::KeepMoving(target) => {
                let Some(target) = on_map(target) else {
                    continue;
                };
                if casting.is_some() {
                    queue.walk = Some(target);
                } else if !matches!(*order, Order::Cast { .. })
                    && position.0.distance(target) > HERE
                {
                    order.set_if_neq(Order::None);
                    if is_last_walk {
                        mover.go_to(&map, position.0, target);
                    }
                }
            }
            PlayerCommand::Cast { spell, aim } => {
                let Some(point) = on_map(aim.point) else {
                    continue;
                };
                if inventory.knows(spell) && cooldowns.remaining(spell) <= CAST_BUFFER {
                    queue.cast = Some((spell, Aim { point, ..aim }, CAST_BUFFER));
                }
            }
            PlayerCommand::Attack(unit) => {
                if unit != entity {
                    queue.walk = None;
                    order.set_if_neq(Order::Attack(unit));
                }
            }
            PlayerCommand::Stop => {
                commands.entity(entity).remove::<Casting>();
                cancelled.insert(entity);
                *queue = Queue::default();
                order.set_if_neq(Order::None);
                mover.stop();
            }
            PlayerCommand::OpenChest => {
                order.set_if_neq(Order::OpenChest);
            }
            PlayerCommand::PickUp(item) => {
                order.set_if_neq(Order::PickUp(item));
            }
        }
    }
}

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
    ),
    (With<Player>, Without<Dead>),
>;

/// Starts what was asked too early, as soon as it can start.
pub(super) fn run_queues(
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
    ) in &mut players
    {
        if let Some((spell, aim, left)) = queue.cast {
            let is_free = !is_casting || spell.def().is_instant();
            // The weapon can change while its spell waits.
            if !inventory.knows(spell) {
                queue.cast = None;
            } else if is_free && cooldowns.is_ready(spell) && !statuses.is_stunned() {
                queue.cast = None;
                start(entity, spell, aim, &mut order, &mut requests);
            } else if !is_casting {
                let left = left - time.delta_secs();
                queue.cast = (left > 0.0).then_some((spell, aim, left));
            }
        }
        if !is_casting && let Some(target) = queue.walk.take() {
            mover.go_to(&map, position.0, target);
        }
    }
}

/// Asks for a spell. Units out of range are approached first.
fn start(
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
    for (entity, position, mut facing, mut mover, mut order, mut inventory, cooldowns) in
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
                strike(spell, unit).filter(|_| cooldowns.is_ready(spell) && inventory.knows(spell))
            }
            Order::Attack(unit) => inventory
                .spell(SpellKey::Q)
                .and_then(|spell| strike(spell, unit)),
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
        &'static mut Queue,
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
        mut queue,
        mut fight,
        team,
        waiting,
    ) in &mut players
    {
        let Some(mut waiting) = waiting else {
            mover.stop();
            *order = Order::None;
            *queue = Queue::default();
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
