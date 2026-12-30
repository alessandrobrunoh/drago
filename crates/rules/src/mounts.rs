//! Animals to ride: how they are called, what they protect from, and when they
//! go away.
//!
//! An animal is an item. While somebody rides it, it is [`Riding`] on its
//! player. Left on the ground it is a [`Parked`] entity without health, so that
//! nothing can hit it.

use bevy::{
    platform::collections::{HashMap, HashSet},
    prelude::*,
};
use bevy_replicon::prelude::*;
use serde::{Deserialize, Serialize};

use crate::{
    GameSet,
    actors::{
        Facing, Mover, Position,
        player::{self, Order, PlayerCommand, Queue},
    },
    battle::Queued,
    combat::{
        self,
        cast::{Casting, Channeling},
        damage::{Dead, Health},
        fight::InCombat,
        knocked_out::KnockedOut,
        status::Statuses,
    },
    config::{MOUNT_RANGE, REMOUNT_TIME},
    dungeons::Slot,
    items::{
        catalog::{ItemId, MountDef},
        inventory::{Inventory, apply_equipment},
    },
    net::Controller,
    state::AppState,
};

/// The player is in the saddle: the animal takes the blows.
#[derive(Component, Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Riding {
    pub animal: ItemId,
    pub health: Health,
}

/// The player stands still and waits for an animal.
#[derive(Component, Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Calling {
    pub animal: ItemId,
    elapsed: f32,
    time: f32,
}

impl Calling {
    pub fn progress(&self) -> f32 {
        (self.elapsed / self.time).clamp(0.0, 1.0)
    }

    pub fn remaining(&self) -> f32 {
        (self.time - self.elapsed).max(0.0)
    }
}

/// Where the player left the animal, while it is still there. Only for its
/// player, to draw the circle around it.
#[derive(Component, Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Near(pub Vec2);

/// An animal on the ground.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Parked(pub ItemId);

/// Who left this animal on the ground.
#[derive(Component, Clone, Copy, Debug)]
struct Master(Entity);

/// Health left to the animals that nobody is riding, by kind: exchanging two of
/// them heals neither. Who is missing is in good health.
#[derive(Component, Clone, Debug, Default)]
pub struct Wounds(HashMap<ItemId, Health>);

impl Wounds {
    /// Moves the health of every animal towards the full one.
    pub(crate) fn heal(&mut self, share: f32) {
        self.0.retain(|_, health| {
            health.heal(health.max * share);
            health.current < health.max
        });
    }
}

/// Values of the animal, for an item that is one.
fn def_of(animal: ItemId) -> &'static MountDef {
    let def = animal.def().mount.as_ref();
    def.expect("only animals go in the slot of the mounts")
}

pub(crate) struct MountsPlugin;

impl Plugin for MountsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            FixedUpdate,
            (
                follow_equipment
                    .before(apply_equipment)
                    .in_set(GameSet::World),
                obey.after(player::handle_commands)
                    .before(player::run_queues)
                    .in_set(GameSet::Decide),
                // A blow of this very step comes before the end of the wait.
                (lose_dead, call, send_away)
                    .chain()
                    .after(combat::fight::remember_blows)
                    .before(combat::damage::mark_dead)
                    .in_set(GameSet::Combat),
            ),
        );
    }
}

/// Who changes animal stays without the old one.
fn follow_equipment(
    mut commands: Commands,
    mut players: Query<
        (
            Entity,
            &Inventory,
            &mut Wounds,
            Option<&Riding>,
            Option<&Calling>,
        ),
        Changed<Inventory>,
    >,
) {
    for (entity, inventory, mut wounds, riding, calling) in &mut players {
        let animal = inventory.mount();
        if let Some(riding) = riding.filter(|riding| Some(riding.animal) != animal) {
            wounds.0.insert(riding.animal, riding.health);
            commands
                .entity(entity)
                .remove::<(Riding, Casting, Channeling)>();
        }
        if calling.is_some_and(|calling| Some(calling.animal) != animal) {
            commands.entity(entity).remove::<Calling>();
        }
    }
}

type Riders<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        &'static Controller,
        &'static Position,
        &'static Facing,
        &'static Inventory,
        &'static Statuses,
        &'static mut Mover,
        &'static mut Order,
        &'static mut Queue,
        &'static mut Wounds,
        Option<&'static Riding>,
        Has<Near>,
        Has<Calling>,
        (Has<Casting>, Has<Channeling>),
        Has<InCombat>,
    ),
    (Without<Dead>, Without<Queued>),
>;

/// The same key gets on, gets off and changes idea.
fn obey(
    mut commands: Commands,
    mut inbox: MessageReader<FromClient<PlayerCommand>>,
    mut riders: Riders,
) {
    if inbox.is_empty() {
        return;
    }
    let owners: HashMap<ClientId, Entity> = riders
        .iter()
        .filter_map(|(entity, controller, ..)| Some((controller.0?, entity)))
        .collect();
    // What happens here is seen by the queries only in the next step.
    let mut pressed = HashSet::new();
    for command in inbox.read() {
        let Some(&owner) = owners.get(&command.client_id) else {
            continue;
        };
        if command.message.interrupts_a_call() {
            commands.entity(owner).remove::<Calling>();
            continue;
        }
        if !matches!(command.message, PlayerCommand::Mount) || !pressed.insert(owner) {
            continue;
        }
        let Ok((
            entity,
            _,
            position,
            facing,
            inventory,
            statuses,
            mut mover,
            mut order,
            mut queue,
            mut wounds,
            riding,
            is_near,
            is_calling,
            (is_casting, is_channeling),
            is_fighting,
        )) = riders.get_mut(owner)
        else {
            continue;
        };
        if let Some(riding) = riding {
            let place = (*position, *facing);
            get_off(&mut commands, entity, riding, &mut wounds, place);
        } else if is_calling {
            commands.entity(entity).remove::<Calling>();
        } else if let Some(animal) = inventory.mount()
            && !is_fighting
            && !is_casting
            && !is_channeling
            && !statuses.is_stunned()
            // Dungeons are for who walks.
            && Slot::at(position.0).is_none()
        {
            mover.stop();
            order.set_if_neq(Order::None);
            *queue = Queue::default();
            let time = if is_near {
                REMOUNT_TIME
            } else {
                def_of(animal).call
            };
            commands.entity(entity).insert(Calling {
                animal,
                elapsed: 0.0,
                time,
            });
        }
    }
}

/// The player goes on foot and the animal stays where it is.
pub(crate) fn get_off(
    commands: &mut Commands,
    player: Entity,
    riding: &Riding,
    wounds: &mut Wounds,
    place: (Position, Facing),
) {
    wounds.0.insert(riding.animal, riding.health);
    commands
        .entity(player)
        .remove::<(Riding, Casting, Channeling)>()
        .insert(Near(place.0.0));
    commands.spawn((
        Parked(riding.animal),
        Master(player),
        place,
        Replicated,
        DespawnOnExit(AppState::Playing),
    ));
}

/// Without health the animal goes away, and its player is on foot.
fn lose_dead(mut commands: Commands, mut riders: Query<(Entity, &Riding, &mut Wounds)>) {
    for (entity, riding, mut wounds) in &mut riders {
        if riding.health.current <= 0.0 {
            // The next one that comes is in good health.
            wounds.0.remove(&riding.animal);
            commands
                .entity(entity)
                .remove::<(Riding, Casting, Channeling)>();
        }
    }
}

type Callers<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        &'static mut Calling,
        &'static mut Wounds,
        &'static Statuses,
        Has<InCombat>,
        Has<Dead>,
    ),
>;

fn call(mut commands: Commands, time: Res<Time>, mut callers: Callers) {
    for (entity, mut calling, mut wounds, statuses, is_fighting, is_dead) in &mut callers {
        if is_fighting || is_dead || statuses.is_stunned() {
            commands.entity(entity).remove::<Calling>();
            continue;
        }
        let calling = calling.bypass_change_detection();
        calling.elapsed += time.delta_secs();
        if calling.elapsed < calling.time {
            continue;
        }
        let animal = calling.animal;
        let health = wounds.0.remove(&animal);
        commands
            .entity(entity)
            .remove::<(Calling, Near)>()
            .insert(Riding {
                animal,
                health: health.unwrap_or_else(|| Health::full(def_of(animal).health)),
            });
    }
}

/// An animal on the ground waits only for a player who can come back to it: not
/// for who went away, by walking or by any other means. Who is only knocked out
/// will get up.
fn send_away(
    mut commands: Commands,
    animals: Query<(Entity, &Parked, &Master, &Position)>,
    players: Query<(
        &Position,
        &Inventory,
        Has<Riding>,
        Has<Dead>,
        Has<KnockedOut>,
    )>,
) {
    for (entity, parked, master, spot) in &animals {
        let is_awaited = players.get(master.0).is_ok_and(
            |(position, inventory, is_riding, is_dead, is_down)| {
                !is_riding
                    && (!is_dead || is_down)
                    && inventory.mount() == Some(parked.0)
                    && position.0.distance(spot.0) <= MOUNT_RANGE
            },
        );
        if !is_awaited {
            commands.entity(entity).despawn();
            // The player may have left the world.
            commands.entity(master.0).try_remove::<Near>();
        }
    }
}

/// On a client only the clock of a call runs: the server says how it ends.
pub(crate) fn follow_calls(time: Res<Time>, mut callers: Query<&mut Calling>) {
    for mut calling in &mut callers {
        calling.bypass_change_detection().elapsed += time.delta_secs();
    }
}

/// Nothing is left of the animals of a player who dies or goes elsewhere: the
/// next one that comes is in good health.
pub(crate) fn forget(player: &mut EntityCommands) {
    player
        .remove::<(Riding, Calling)>()
        .insert(Wounds::default());
}

impl PlayerCommand {
    /// Whether it makes a player who is waiting for an animal do something else.
    /// Holding the button down does not, as for the spells.
    fn interrupts_a_call(&self) -> bool {
        matches!(
            self,
            Self::MoveTo(_)
                | Self::Cast { .. }
                | Self::Attack(_)
                | Self::Stop
                | Self::OpenChest
                | Self::OpenSack(_)
                | Self::Talk(_)
                | Self::Gather(_)
                | Self::Use(_)
                | Self::Finish(_)
                | Self::Strike(_)
                | Self::PassGate(_)
                | Self::Claim
        )
    }
}
