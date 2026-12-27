//! What players use by clicking it: portals, the way back and the chests. Going
//! through a portal takes a wait, and then a short loading.

use bevy::{platform::collections::HashSet, prelude::*};
use drago_content::DungeonId;
use serde::{Deserialize, Serialize};

use super::{Slot, Storey, Way, copies, floors};
use crate::{
    actors::{Mover, Position, player::Order},
    battle::{Queued, Team, halt},
    combat::{
        cast::CastRequest,
        damage::{Dead, Shielded},
        fight::InCombat,
        knocked_out::KnockedOut,
        shove::Shove,
        status::Statuses,
    },
    config::{LIGHT_TIME, LOADING_TIME, PORTAL_TIME, SHELTER_TIME, SNUFF_TIME, STAIRS_TIME},
    items::{
        chest::{AtChest, DungeonChest},
        sack::AtSack,
    },
    mounts::{Calling, Riding},
    social::{Party, tell},
    world::grid::Map,
};

/// Something that a player walks to and uses.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Fixture {
    /// Leads from the open world into a copy.
    Portal(Slot),
    /// Leads out of it, to where each one came from.
    Exit(Slot),
    /// Leads to another place of the same copy: see [`floors`].
    Passage {
        /// For its look.
        dungeon: DungeonId,
        way: Way,
        is_open: bool,
    },
    /// Opens for everybody when the boss falls.
    Chest,
    /// Opens when the enemies around it are dead, and holds little.
    SmallChest,
    /// Gives light, and whoever uses it changes its state: see
    /// [`super::lighthouse`].
    Brazier { is_lit: bool },
}

impl Fixture {
    /// Seconds to stand still before it works.
    pub fn time(self) -> f32 {
        match self {
            Self::Portal(_) | Self::Exit(_) => PORTAL_TIME,
            Self::Passage { .. } => STAIRS_TIME,
            Self::Chest | Self::SmallChest => 0.0,
            Self::Brazier { is_lit: false } => LIGHT_TIME,
            Self::Brazier { is_lit: true } => SNUFF_TIME,
        }
    }

    /// Whether it leads somewhere else: not a way out of a fight.
    pub fn is_passage(self) -> bool {
        matches!(self, Self::Portal(_) | Self::Exit(_) | Self::Passage { .. })
    }
}

/// The player stands still in front of a [`Fixture`], until it works.
#[derive(Component, Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Using {
    /// Only for the rules: clients find it by its place.
    #[serde(skip)]
    what: Option<Entity>,
    pub at: Vec2,
    elapsed: f32,
    time: f32,
}

impl Using {
    pub(crate) fn new(what: Entity, fixture: Fixture, at: Vec2) -> Self {
        Self {
            what: Some(what),
            at,
            elapsed: 0.0,
            time: fixture.time(),
        }
    }

    pub fn progress(&self) -> f32 {
        (self.elapsed / self.time.max(f32::EPSILON)).clamp(0.0, 1.0)
    }

    /// What the player is using. Never known on a client.
    pub(super) fn what(&self) -> Option<Entity> {
        self.what
    }
}

/// Sent when a player has used something, after the wait.
#[derive(Message, Clone, Copy, Debug)]
pub struct Used {
    pub by: Entity,
    pub what: Entity,
}

/// The player is in a copy.
#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct Inside {
    pub slot: Slot,
    /// Where the player was in the open world: the only place worth saving.
    pub way_back: Vec2,
}

/// The player has just gone through a portal: first the loading, then some time
/// to look around, in which nobody can hurt them.
#[derive(Component, Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Arriving {
    /// The floor of a copy, or the open world when missing.
    pub place: Option<Storey>,
    elapsed: f32,
}

impl Arriving {
    fn at(place: Option<Storey>) -> Self {
        Self {
            place,
            elapsed: 0.0,
        }
    }

    pub fn is_loading(&self) -> bool {
        self.elapsed < LOADING_TIME
    }

    /// Of the loading, from 0 to 1.
    pub fn progress(&self) -> f32 {
        (self.elapsed / LOADING_TIME).clamp(0.0, 1.0)
    }

    fn is_over(&self) -> bool {
        self.elapsed >= LOADING_TIME + SHELTER_TIME
    }
}

type Users<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        &'static Using,
        &'static Mover,
        &'static Order,
        &'static Statuses,
        Has<Shove>,
        Has<Dead>,
        Has<Calling>,
        Has<Riding>,
        Has<InCombat>,
    ),
>;

/// Whoever does something else stops waiting. A fight closes the portals, for
/// who gives the blows and for who takes them.
pub(super) fn interrupt(
    mut commands: Commands,
    mut requests: MessageReader<CastRequest>,
    fixtures: Query<&Fixture>,
    users: Users,
) {
    let casters: HashSet<Entity> = requests.read().map(|request| request.caster).collect();
    for (
        entity,
        using,
        mover,
        order,
        statuses,
        is_shoved,
        is_dead,
        is_calling,
        is_riding,
        is_fighting,
    ) in &users
    {
        // It may be gone in the meantime.
        let fixture = using.what.and_then(|what| fixtures.get(what).ok());
        let is_busy = mover.is_moving()
            || *order != Order::None
            || casters.contains(&entity)
            || statuses.is_stunned()
            || is_shoved
            || is_dead
            || is_calling
            || is_riding
            || fixture.is_none_or(|fixture| fixture.is_passage() && is_fighting);
        if is_busy {
            commands.entity(entity).remove::<Using>();
        }
    }
}

pub(super) fn finish(
    mut commands: Commands,
    time: Res<Time>,
    mut users: Query<(Entity, &mut Using)>,
    mut used: MessageWriter<Used>,
) {
    for (entity, mut using) in &mut users {
        // The passing of time is not worth telling the clients.
        let clock = using.bypass_change_detection();
        clock.elapsed += time.delta_secs();
        if clock.elapsed < clock.time {
            continue;
        }
        commands.entity(entity).remove::<Using>();
        if let Some(what) = clock.what {
            used.write(Used { by: entity, what });
        }
    }
}

/// What the fixtures of every dungeon do.
pub(super) fn go_through(
    mut commands: Commands,
    mut used: MessageReader<Used>,
    fixtures: Query<(&Fixture, &Position, Option<&DungeonChest>)>,
) {
    for &Used { by, what } in used.read() {
        let Ok((fixture, position, chest)) = fixtures.get(what) else {
            continue;
        };
        match *fixture {
            Fixture::Portal(slot) => commands.queue(move |world: &mut World| {
                enter(world, by, slot.first());
            }),
            Fixture::Exit(_) => commands.queue(move |world: &mut World| bring_back(world, by)),
            Fixture::Chest | Fixture::SmallChest => {
                if chest.is_some_and(|chest| chest.0.is_unlocked) {
                    commands
                        .entity(by)
                        .insert(AtChest(position.0))
                        .remove::<AtSack>();
                }
            }
            // The floors, or their dungeon, take care of them.
            Fixture::Passage { .. } | Fixture::Brazier { .. } => {}
        }
    }
}

fn enter(world: &mut World, player: Entity, storey: Storey) {
    let Some(from) = world.get::<Position>(player).copied() else {
        return;
    };
    if world.get::<Dead>(player).is_some() || world.get::<Team>(player).is_some() {
        return;
    }
    if !copies::admit(world, storey.slot, storey.level) {
        tell(world, player, "Il portale si è appena chiuso");
        return;
    }
    world.entity_mut(player).insert(Inside {
        slot: storey.slot,
        way_back: from.0,
    });
    carry(world, player, storey.layout().arrival, Some(storey));
}

/// Straight to a floor of a dungeon, without a portal: the guide of the city does
/// it. Whoever is in a party finds the others, everybody else is alone.
pub(crate) fn explore(world: &mut World, player: Entity, dungeon: DungeonId, level: u8) {
    // The number comes from a client.
    if !floors::has_floor(dungeon, level)
        || world.get::<Inside>(player).is_some()
        || world.get::<Queued>(player).is_some()
    {
        return;
    }
    let storey = match copy_of_the_party(world, player, dungeon) {
        // Not beyond the others: the floors in between are full of enemies.
        Some(slot) => slot.storey(level.min(copies::reached(world, slot))),
        None => copies::prepare(world, dungeon).and_then(|slot| slot.storey(level)),
    };
    match storey {
        Some(storey) => enter(world, player, storey),
        None => tell(
            world,
            player,
            "Tutte le copie di questo dungeon sono occupate: riprova tra poco",
        ),
    }
}

/// The copy of a dungeon where the party of a player already is. It takes nobody
/// else once its portal is gone, as for who comes from the open world.
fn copy_of_the_party(world: &mut World, player: Entity, dungeon: DungeonId) -> Option<Slot> {
    let party = *world.get::<Party>(player)?;
    let mut fixtures = world.query::<&Fixture>();
    let open: Vec<Slot> = fixtures
        .iter(world)
        .filter_map(|fixture| match fixture {
            Fixture::Portal(slot) if slot.dungeon() == dungeon => Some(*slot),
            _ => None,
        })
        .collect();
    let mut people = world.query::<(&Party, &Inside)>();
    people
        .iter(world)
        .find(|(other, inside)| **other == party && open.contains(&inside.slot))
        .map(|(_, inside)| inside.slot)
}

/// Takes a player out of a copy.
pub(super) fn bring_back(world: &mut World, player: Entity) {
    let Some(inside) = world.get::<Inside>(player).copied() else {
        return;
    };
    world.entity_mut(player).remove::<Inside>();
    // The dead come back at the starting point, as everywhere. Who is only
    // knocked out will get up, so not inside a copy that is going away.
    if world.get::<Dead>(player).is_none() || world.get::<KnockedOut>(player).is_some() {
        carry(world, player, inside.way_back, None);
    }
}

/// Health, mana and spells stay as they are.
pub(super) fn carry(world: &mut World, player: Entity, to: Vec2, place: Option<Storey>) {
    halt(world, player);
    world
        .entity_mut(player)
        .insert((Position(to), Arriving::at(place), Shielded));
}

/// The protection ends on its own, or as soon as the player does something to
/// somebody.
pub(super) fn settle(
    mut commands: Commands,
    time: Res<Time>,
    map: Res<Map>,
    mut requests: MessageReader<CastRequest>,
    mut players: Query<(Entity, &Position, &Order, &mut Arriving)>,
) {
    let casters: HashSet<Entity> = requests.read().map(|request| request.caster).collect();
    for (entity, position, order, mut arriving) in &mut players {
        let clock = arriving.bypass_change_detection();
        clock.elapsed += time.delta_secs();
        let is_acting =
            matches!(order, Order::Attack(_) | Order::Cast { .. }) || casters.contains(&entity);
        if !clock.is_over() && !is_acting {
            continue;
        }
        let mut player = commands.entity(entity);
        player.remove::<Arriving>();
        if !map.is_safe(position.0) {
            player.remove::<Shielded>();
        }
    }
}

/// On a client only the clocks run: the server says how it ends.
pub(crate) fn follow_doors(
    time: Res<Time>,
    mut users: Query<&mut Using>,
    mut arriving: Query<&mut Arriving>,
) {
    for mut using in &mut users {
        using.bypass_change_detection().elapsed += time.delta_secs();
    }
    for mut arriving in &mut arriving {
        arriving.bypass_change_detection().elapsed += time.delta_secs();
    }
}
