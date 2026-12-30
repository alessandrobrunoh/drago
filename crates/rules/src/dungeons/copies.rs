//! The life of a copy: its portal appears, somebody goes in, the enemies fall,
//! then the boss, and everything goes away.

use bevy::prelude::*;
use bevy_replicon::prelude::Replicated;
use drago_content::{DungeonId, definition::MOST_FLOORS};
use serde::{Deserialize, Serialize};

use super::{Fixture, Inside, SLOTS, Slot, Stragglers, doors::bring_back, floors};
use crate::{
    actors::{
        Actor, ActorKind, Mover, Player, Position,
        enemies::{Corpse, Minion},
    },
    combat::{
        attack::AutoAttack,
        cast::{Casting, Channeling, Cooldowns},
        damage::{Dead, Died, Health, Shielded},
        knocked_out::KnockedOut,
        mana::Mana,
        status::Statuses,
    },
    config::{
        DUNGEON_ABANDONED, DUNGEON_END, PORTAL_DISTANCE, PORTAL_FADE, PORTAL_REST, PORTAL_SPACING,
    },
    gold::Ledger,
    items::{
        chest::DungeonChest,
        drops::sack_of,
        pile::PileClock,
        sack::{Fallen, SackContent},
    },
    social::tell,
    state::AppState,
    world::{grid::Map, random::Rng},
};

/// Seconds the body of a boss stays: the big ones take their time to fall.
const BOSS_BODY: f32 = 3.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Phase {
    /// Nobody has gone through the portal yet: there is nothing inside.
    Sealed,
    Open,
    /// The boss is dead: see [`Closing`].
    Finished,
}

/// A copy, from when its portal appears to when it closes. It has no place of
/// its own, so every client knows about it.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Dungeon {
    pub slot: Slot,
    pub phase: Phase,
    /// Enemies still alive on each floor, without the boss. Once a floor is free
    /// it stays so: those that the boss calls do not count.
    pub left: [u16; MOST_FLOORS],
    /// The deepest floor where somebody has been.
    pub reached: u8,
}

impl Dungeon {
    fn sealed(slot: Slot) -> Self {
        Self {
            slot,
            phase: Phase::Sealed,
            left: [0; MOST_FLOORS],
            reached: 0,
        }
    }

    pub fn left_on(&self, level: u8) -> u16 {
        self.left.get(usize::from(level)).copied().unwrap_or(0)
    }

    /// Whether all the enemies of a floor are dead: then one can go on.
    pub fn is_clear(&self, level: u8) -> bool {
        self.phase != Phase::Sealed && self.left_on(level) == 0
    }
}

/// Seconds before a finished copy closes. They run on each computer.
#[derive(Component, Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Closing(pub f32);

/// Seconds since the last person left.
#[derive(Component, Clone, Copy, Debug, Default)]
pub(super) struct Quiet(f32);

/// Whatever goes away together with a copy: enemies, chest and portals.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Belongs(pub Slot);

/// Guards the chest. It is [`Shielded`] and does nothing while another enemy of
/// the last floor is alive, or nobody is in its room.
#[derive(Component, Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Boss {
    pub slot: Slot,
    pub home: Vec2,
    /// Distance from there at which its room ends.
    pub arena: f32,
}

/// For each slot without a copy, the seconds before the next one.
#[derive(Resource, Debug)]
pub(super) struct Vacancies([Option<f32>; SLOTS]);

impl Default for Vacancies {
    fn default() -> Self {
        Self([Some(0.0); SLOTS])
    }
}

pub(super) fn forget(mut vacancies: ResMut<Vacancies>) {
    *vacancies = Vacancies::default();
}

pub(super) fn open_portals(
    mut commands: Commands,
    time: Res<Time>,
    map: Res<Map>,
    mut vacancies: ResMut<Vacancies>,
    mut rng: ResMut<Rng>,
    portals: Query<(&Fixture, &Position)>,
    players: Query<&Position, With<Player>>,
) {
    /// Places tried for each portal in one step.
    const ATTEMPTS: usize = 8;
    if map.portals.is_empty() {
        return;
    }
    let mut taken: Vec<Vec2> = portals
        .iter()
        .filter(|(fixture, _)| matches!(fixture, Fixture::Portal(_)))
        .map(|(_, position)| position.0)
        .collect();
    for slot in Slot::all() {
        let Some(wait) = &mut vacancies.0[slot.index()] else {
            continue;
        };
        *wait -= time.delta_secs();
        if *wait > 0.0 {
            continue;
        }
        let spot = (0..ATTEMPTS).map(|_| rng.pick(&map.portals)).find(|spot| {
            let is_free = taken
                .iter()
                .all(|other| other.distance(*spot) >= PORTAL_SPACING);
            let is_hidden = players
                .iter()
                .all(|player| player.0.distance(*spot) >= PORTAL_DISTANCE);
            is_free && is_hidden
        });
        let Some(spot) = spot else {
            continue;
        };
        taken.push(spot);
        vacancies.0[slot.index()] = None;
        commands.spawn((
            Fixture::Portal(slot),
            Position(spot),
            Belongs(slot),
            Replicated,
            DespawnOnExit(AppState::Playing),
        ));
        commands.spawn((
            Dungeon::sealed(slot),
            Stragglers::default(),
            Quiet::default(),
            Replicated,
            DespawnOnExit(AppState::Playing),
        ));
    }
}

/// Whether somebody can go in. The first one finds everything in its place, from
/// the floor where they arrive on.
pub(super) fn admit(world: &mut World, slot: Slot, level: u8) -> bool {
    let mut dungeons = world.query::<&mut Dungeon>();
    let Some(mut dungeon) = dungeons
        .iter_mut(world)
        .find(|dungeon| dungeon.slot == slot)
    else {
        return false;
    };
    if dungeon.phase == Phase::Sealed {
        dungeon.phase = Phase::Open;
        dungeon.left = floors::enemies_from(slot, level);
        dungeon.reached = level;
        furnish(world, slot, level);
    }
    true
}

/// The deepest floor of a copy where somebody has been.
pub(super) fn reached(world: &mut World, slot: Slot) -> u8 {
    let mut dungeons = world.query::<&Dungeon>();
    let copy = dungeons.iter(world).find(|copy| copy.slot == slot);
    copy.map_or(0, |copy| copy.reached)
}

/// A copy of a dungeon where nobody is, as it was at the beginning: the enemies
/// that others have left behind are taken away. For who does not come from a
/// portal.
pub(super) fn prepare(world: &mut World, dungeon: DungeonId) -> Option<Slot> {
    let mut people = world.query::<&Inside>();
    let taken: Vec<Slot> = people.iter(world).map(|inside| inside.slot).collect();
    let mut dungeons = world.query::<&mut Dungeon>();
    let mut copy = dungeons
        .iter_mut(world)
        .filter(|copy| {
            copy.slot.dungeon() == dungeon
                && copy.phase != Phase::Finished
                && !taken.contains(&copy.slot)
        })
        .min_by_key(|copy| copy.phase == Phase::Open)?;
    let slot = copy.slot;
    if copy.phase == Phase::Open {
        *copy = Dungeon::sealed(slot);
        clear(world, slot);
    }
    Some(slot)
}

/// Takes away everything inside. The portal stays.
fn clear(world: &mut World, slot: Slot) {
    let mut belongings = world.query::<(Entity, &Belongs, Option<&Fixture>)>();
    let old: Vec<Entity> = belongings
        .iter(world)
        .filter(|(_, owner, fixture)| {
            owner.0 == slot && !matches!(fixture, Some(Fixture::Portal(_)))
        })
        .map(|(entity, ..)| entity)
        .collect();
    for entity in old {
        world.despawn(entity);
    }
    let mut sacks = world.query::<(&Position, &mut SackContent)>();
    let lost = sacks.iter_mut(world).filter(|(at, _)| slot.contains(at.0));
    for (_, mut content) in lost {
        content.expire();
    }
    let mut piles = world.query::<(&Position, &mut PileClock)>();
    let lost = piles.iter_mut(world).filter(|(at, _)| slot.contains(at.0));
    for (_, mut clock) in lost {
        clock.expire();
    }
}

/// The enemies are only from a certain floor on.
fn furnish(world: &mut World, slot: Slot, level: u8) {
    for storey in slot.storeys() {
        let layout = storey.layout();
        floors::furnish(world, storey, &layout);
        if storey.level < level {
            continue;
        }
        for (kind, home) in layout.mobs {
            world.spawn((
                Actor::new(kind, home),
                Minion::new(None, home),
                Belongs(slot),
                DespawnOnExit(AppState::Playing),
            ));
        }
    }
    let lair = slot.lair();
    let def = slot.dungeon().def();
    world.spawn((
        Fixture::Chest,
        DungeonChest::default(),
        Position(lair.chest),
        Belongs(slot),
        Replicated,
        DespawnOnExit(AppState::Playing),
    ));
    world.spawn((
        Actor::new(def.boss, lair.boss),
        // Until its own module says otherwise, it thinks as any enemy.
        Minion::new(None, lair.boss),
        Boss {
            slot,
            home: lair.boss,
            arena: def.arena,
        },
        Shielded,
        Belongs(slot),
        DespawnOnExit(AppState::Playing),
    ));
}

type Guardians<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        &'static Boss,
        &'static Position,
        &'static mut Mover,
        &'static mut Health,
        &'static mut Mana,
        &'static mut Statuses,
        &'static mut Cooldowns,
        &'static mut AutoAttack,
        Has<Shielded>,
    ),
    Without<Dead>,
>;

/// Wakes a boss when it is alone with somebody. Left alone, it starts over.
pub(super) fn guard_bosses(
    mut commands: Commands,
    map: Res<Map>,
    dungeons: Query<&Dungeon>,
    players: Query<(&Inside, &Position), (With<Player>, Without<Dead>)>,
    mut bosses: Guardians,
) {
    for (
        entity,
        boss,
        position,
        mut mover,
        mut health,
        mut mana,
        mut statuses,
        mut cooldowns,
        mut auto,
        is_shielded,
    ) in &mut bosses
    {
        let is_last = dungeons
            .iter()
            .any(|dungeon| dungeon.slot == boss.slot && dungeon.is_clear(boss.slot.last().level));
        let is_challenged = players.iter().any(|(inside, player)| {
            inside.slot == boss.slot && player.0.distance(boss.home) <= boss.arena
        });
        let is_awake = is_last && is_challenged;
        if is_awake && is_shielded {
            commands.entity(entity).remove::<Shielded>();
        } else if !is_awake && !is_shielded {
            commands
                .entity(entity)
                .insert(Shielded)
                .remove::<(Casting, Channeling)>();
            *auto = AutoAttack::default();
            health.current = health.max;
            mana.current = mana.max;
            statuses.clear();
            cooldowns.clear();
            mover.go_to(&map, position.0, boss.home);
        }
    }
}

/// The boss is dead: it leaves a sack, its chest opens, a portal to get out
/// appears, and the end begins.
pub(super) fn celebrate(
    mut commands: Commands,
    mut deaths: MessageReader<Died>,
    bosses: Query<(&Boss, &ActorKind, &Position)>,
    mut dungeons: Query<(Entity, &mut Dungeon)>,
    mut chests: Query<(&Belongs, &Fixture, &mut DungeonChest)>,
    people: Query<(Entity, &Inside)>,
    mut rng: ResMut<Rng>,
    mut ledger: ResMut<Ledger>,
    mut sacks: MessageWriter<Fallen>,
) {
    for death in deaths.read() {
        let Ok((&Boss { slot, .. }, kind, position)) = bosses.get(death.0) else {
            continue;
        };
        sacks.write(sack_of(*kind, position.0, &mut rng, &mut ledger));
        commands.entity(death.0).insert(Corpse::lasting(BOSS_BODY));
        for (entity, mut dungeon) in &mut dungeons {
            if dungeon.slot == slot {
                dungeon.phase = Phase::Finished;
                commands.entity(entity).insert(Closing(DUNGEON_END));
            }
        }
        for (owner, fixture, mut chest) in &mut chests {
            if owner.0 == slot && *fixture == Fixture::Chest {
                chest.0.fill_for_a_dungeon(&mut rng);
                chest.0.is_unlocked = true;
            }
        }
        commands.spawn((
            Fixture::Exit(slot),
            Position(slot.lair().exit),
            Belongs(slot),
            Replicated,
            DespawnOnExit(AppState::Playing),
        ));
        let name = slot.dungeon().def().boss.def().name;
        let minutes = (DUNGEON_END / 60.0).round();
        let news = format!(
            "{name} non c'è più. La cassa è aperta: il dungeon si chiude tra {minutes} minuti"
        );
        for (person, _) in people.iter().filter(|(_, inside)| inside.slot == slot) {
            let news = news.clone();
            commands.queue(move |world: &mut World| tell(world, person, news));
        }
    }
}

type Lives<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        &'static Dungeon,
        &'static mut Quiet,
        Option<&'static mut Closing>,
    ),
>;

pub(super) fn close(
    mut commands: Commands,
    time: Res<Time>,
    mut dungeons: Lives,
    portals: Query<(Entity, &Fixture)>,
    people: Query<(Entity, &Inside)>,
    belongings: Query<(Entity, &Belongs)>,
    mut sacks: Query<(&Position, &mut SackContent)>,
    mut piles: Query<(&Position, &mut PileClock)>,
    mut vacancies: ResMut<Vacancies>,
    dead: Query<(), (With<Dead>, Without<KnockedOut>)>,
) {
    let seconds = time.delta_secs();
    for (entity, dungeon, mut quiet, closing) in &mut dungeons {
        let slot = dungeon.slot;
        let inside = || people.iter().filter(move |(_, inside)| inside.slot == slot);
        // Who is dead and has not asked to come back keeps nobody's place.
        let is_empty = inside().all(|(person, _)| dead.contains(person));
        quiet.0 = if is_empty && dungeon.phase == Phase::Open {
            quiet.0 + seconds
        } else {
            0.0
        };
        let is_over = if let Some(mut closing) = closing {
            let left = &mut closing.bypass_change_detection().0;
            *left -= seconds;
            let has_faded = *left <= DUNGEON_END - PORTAL_FADE;
            if has_faded {
                let portal = portals
                    .iter()
                    .find(|(_, fixture)| **fixture == Fixture::Portal(slot));
                if let Some((portal, _)) = portal {
                    commands.entity(portal).despawn();
                }
            }
            *left <= 0.0 || (has_faded && is_empty)
        } else {
            quiet.0 >= DUNGEON_ABANDONED
        };
        if !is_over {
            continue;
        }
        for (person, _) in inside() {
            commands.queue(move |world: &mut World| bring_back(world, person));
        }
        for (thing, _) in belongings.iter().filter(|(_, owner)| owner.0 == slot) {
            // The portal may have been removed a moment ago.
            commands.entity(thing).try_despawn();
        }
        // Nobody can go back for what is left inside.
        for (_, mut content) in sacks.iter_mut().filter(|(at, _)| slot.contains(at.0)) {
            content.expire();
        }
        for (_, mut clock) in piles.iter_mut().filter(|(at, _)| slot.contains(at.0)) {
            clock.expire();
        }
        commands.entity(entity).despawn();
        vacancies.0[slot.index()] = Some(PORTAL_REST);
    }
}

/// On a client only the clock runs.
pub(crate) fn follow_closing(time: Res<Time>, mut closing: Query<&mut Closing>) {
    for mut closing in &mut closing {
        let left = &mut closing.bypass_change_detection().0;
        *left = (*left - time.delta_secs()).max(0.0);
    }
}
