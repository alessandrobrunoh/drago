//! The floors of a copy: the ways between them, what opens when their enemies are
//! dead, and where the last ones hide.
//!
//! Nothing can be skipped. Every way to the next floor, holes included, is closed
//! while an enemy of its floor is alive. Then it stays open, for who comes later
//! too.

use bevy::prelude::*;
use bevy_replicon::prelude::Replicated;
use drago_content::DungeonId;
use serde::{Deserialize, Serialize};

use super::{
    Belongs, Boss, Dungeon, Fixture, Inside, Layout, Slot, Storey,
    doors::{self, Used},
};
use crate::{
    actors::{ActorKind, Position, enemies::Minion},
    combat::damage::Dead,
    config::{CHEST_GUARD, STRAGGLERS},
    items::chest::DungeonChest,
    social::tell,
    state::AppState,
    world::random::Rng,
};

/// How one goes from a floor to another, or to another place of the same one.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Way {
    /// To the next floor.
    On,
    /// To the floor before.
    Back,
    /// To the next floor, without a way back.
    Hole,
    /// To another place of the same floor. It is hard to see.
    Secret,
    /// From the first floor to the deepest one that somebody has reached, and
    /// from the others to the first.
    Shortcut,
}

/// Where a way ends. The shortcut of the first floor does not have it: it
/// depends on how far people have been.
#[derive(Component, Clone, Copy, Debug)]
pub(super) struct Leads(Vec2);

/// The last enemies of a floor, when there are few of them: they are shown on the
/// map, or one would look for them in every corner.
#[derive(Component, Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Stragglers(pub Vec<Vec2>);

/// Puts in place the ways of a floor and its small chests.
pub(super) fn furnish(world: &mut World, storey: Storey, layout: &Layout) {
    let slot = storey.slot;
    let dungeon = slot.dungeon();
    let common = || (Belongs(slot), Replicated, DespawnOnExit(AppState::Playing));
    let passage = |way, is_open| Fixture::Passage {
        dungeon,
        way,
        is_open,
    };
    let mut lead = |way, from: Vec2, to: Vec2| {
        let is_open = !matches!(way, Way::On | Way::Hole);
        world.spawn((passage(way, is_open), Position(from), Leads(to), common()));
    };
    if let Some(next) = storey.next().map(Storey::layout) {
        if let Some(on) = layout.on {
            lead(Way::On, on, next.arrival);
        }
        if let Some((hole, landing)) = layout.hole.zip(next.landing) {
            lead(Way::Hole, hole, landing);
        }
    }
    for [one, other] in &layout.secrets {
        lead(Way::Secret, *one, storey.beside(*other));
        lead(Way::Secret, *other, storey.beside(*one));
    }
    if let Some(previous) = storey.previous() {
        if let Some(on) = previous.layout().on {
            lead(Way::Back, layout.back, previous.beside(on));
        }
        let first = slot.first();
        let entrance = first.beside(first.layout().shortcut);
        lead(Way::Shortcut, layout.shortcut, entrance);
    } else {
        world.spawn((Fixture::Exit(slot), Position(layout.back), common()));
        world.spawn((
            passage(Way::Shortcut, false),
            Position(layout.shortcut),
            common(),
        ));
    }
    for at in &layout.small_chests {
        world.spawn((
            Fixture::SmallChest,
            DungeonChest::default(),
            Position(*at),
            common(),
        ));
    }
}

type Alive = (With<ActorKind>, Without<Boss>, Without<Dead>);

pub(super) fn count_enemies(
    mut dungeons: Query<&mut Dungeon>,
    enemies: Query<(&Belongs, &Minion), Alive>,
) {
    let mut left = [[0; drago_content::definition::MOST_FLOORS]; super::SLOTS];
    for (owner, minion) in &enemies {
        // Where it was born: a chase does not change its floor.
        if let Some(storey) = Storey::at(minion.home) {
            left[owner.0.index()][usize::from(storey.level)] += 1;
        }
    }
    for mut dungeon in &mut dungeons {
        let mut next = *dungeon;
        for (before, now) in next.left.iter_mut().zip(left[dungeon.slot.index()]) {
            // A floor that was free stays so.
            *before = now.min(*before);
        }
        dungeon.set_if_neq(next);
    }
}

/// Opens the ways of the floors where nobody is left, and the shortcut when it
/// leads somewhere.
pub(super) fn open_ways(
    dungeons: Query<&Dungeon, Changed<Dungeon>>,
    mut ways: Query<(&Position, &mut Fixture)>,
) {
    for dungeon in &dungeons {
        for (position, mut fixture) in &mut ways {
            let Fixture::Passage {
                dungeon: kind, way, ..
            } = *fixture
            else {
                continue;
            };
            let Some(storey) = Storey::at(position.0).filter(|one| one.slot == dungeon.slot) else {
                continue;
            };
            let is_open = match way {
                Way::On | Way::Hole => dungeon.is_clear(storey.level),
                Way::Shortcut => storey.level > 0 || dungeon.reached > 0,
                Way::Back | Way::Secret => true,
            };
            fixture.set_if_neq(Fixture::Passage {
                dungeon: kind,
                way,
                is_open,
            });
        }
    }
}

/// Where the last enemies of each floor are.
pub(super) fn point_out(
    mut dungeons: Query<(&Dungeon, &mut Stragglers)>,
    enemies: Query<(&Belongs, &Minion, &Position), Alive>,
) {
    for (dungeon, mut stragglers) in &mut dungeons {
        let is_wanted = |level: u8| (1..=STRAGGLERS).contains(&dungeon.left_on(level));
        let last = if dungeon.slot.storeys().any(|one| is_wanted(one.level)) {
            enemies
                .iter()
                .filter(|(owner, ..)| owner.0 == dungeon.slot)
                .filter(|(_, minion, _)| {
                    Storey::at(minion.home).is_some_and(|storey| is_wanted(storey.level))
                })
                .map(|(.., position)| position.0)
                .collect()
        } else {
            Vec::new()
        };
        stragglers.set_if_neq(Stragglers(last));
    }
}

/// The small chests open when who was around them is dead.
pub(super) fn open_small_chests(
    mut chests: Query<(&Fixture, &Position, &Belongs, &mut DungeonChest)>,
    enemies: Query<(&Belongs, &Minion), Alive>,
    mut rng: ResMut<Rng>,
) {
    for (fixture, position, owner, mut chest) in &mut chests {
        if *fixture != Fixture::SmallChest || chest.0.is_unlocked {
            continue;
        }
        // From where they live, or somebody could lead them away.
        let is_guarded = enemies.iter().any(|(other, minion)| {
            other == owner && minion.home.distance(position.0) <= CHEST_GUARD
        });
        if !is_guarded {
            chest.0.fill_a_small_one(&mut rng);
            chest.0.is_unlocked = true;
        }
    }
}

/// Takes to another floor who has used a way.
pub(super) fn go_through(
    mut commands: Commands,
    mut used: MessageReader<Used>,
    fixtures: Query<&Fixture>,
) {
    for &Used { by, what } in used.read() {
        if matches!(fixtures.get(what), Ok(Fixture::Passage { .. })) {
            commands.queue(move |world: &mut World| pass(world, by, what));
        }
    }
}

fn pass(world: &mut World, player: Entity, what: Entity) {
    let Some(&Inside { slot, .. }) = world.get::<Inside>(player) else {
        return;
    };
    let (Some(&Fixture::Passage { way, is_open, .. }), Some(&Position(from))) =
        (world.get::<Fixture>(what), world.get::<Position>(what))
    else {
        return;
    };
    let Some(from) = Storey::at(from).filter(|storey| storey.slot == slot) else {
        return;
    };
    let mut dungeons = world.query::<&mut Dungeon>();
    let copy = dungeons.iter(world).find(|copy| copy.slot == slot).copied();
    let Some(copy) = copy.filter(|_| world.get::<Dead>(player).is_none()) else {
        return;
    };
    if !is_open {
        tell(world, player, why_closed(way, copy.left_on(from.level)));
        return;
    }
    let to = match world.get::<Leads>(what) {
        Some(leads) => leads.0,
        None => {
            let Some(deepest) = slot.storey(copy.reached) else {
                return;
            };
            deepest.beside(deepest.layout().shortcut)
        }
    };
    let Some(storey) = Storey::at(to) else {
        return;
    };
    if storey.level > copy.reached {
        let mut dungeons = world.query::<&mut Dungeon>();
        for mut copy in dungeons.iter_mut(world) {
            if copy.slot == slot {
                copy.reached = storey.level;
            }
        }
    }
    doors::carry(world, player, to, Some(storey));
}

fn why_closed(way: Way, left: u16) -> String {
    match left {
        _ if way == Way::Shortcut => "Nessuno è ancora arrivato a un altro piano".to_owned(),
        1 => "Manca ancora un nemico su questo piano".to_owned(),
        left => format!("Mancano ancora {left} nemici su questo piano"),
    }
}

/// Names of the floors where somebody is: nobody else needs to think.
pub(crate) fn busy_floors(people: impl Iterator<Item = Vec2>) -> Vec<Storey> {
    let mut busy: Vec<Storey> = people.filter_map(Storey::at).collect();
    busy.sort_unstable_by_key(|storey| (storey.slot.index(), storey.level));
    busy.dedup();
    busy
}

/// Whether the copy of a dungeon has a floor with this number.
pub(super) fn has_floor(dungeon: DungeonId, level: u8) -> bool {
    usize::from(level) < dungeon.def().floors.len()
}

/// For the first one who comes in: how many enemies there are on each floor from
/// a certain one on. Those before are empty.
pub(super) fn enemies_from(slot: Slot, level: u8) -> [u16; drago_content::definition::MOST_FLOORS] {
    let mut left = [0; drago_content::definition::MOST_FLOORS];
    for storey in slot.storeys().filter(|storey| storey.level >= level) {
        left[usize::from(storey.level)] = storey.layout().mobs.len() as u16;
    }
    left
}
