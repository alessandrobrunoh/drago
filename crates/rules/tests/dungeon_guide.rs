//! The guide of the city: who ends up in which copy of a dungeon.

mod common;

use bevy::prelude::*;
use common::{ARENA, Game, START};
use drago_rules::{
    actors::{Position, player::PlayerCommand},
    dungeons::{Dungeon, DungeonId, Fixture, Inside, SLOTS, Slot, Storey, Way},
    items::catalog::NpcId,
    social::Party,
    world::grid::Map,
};

/// The city, with the portals of every copy already open far from it.
fn city() -> Game {
    let mut map = Map::open_with_city(START, ARENA);
    map.portals = (0..24)
        .map(|index| Vec2::new((index % 4) as f32, (index / 4) as f32))
        .map(|spot| Vec2::new(20.5, 200.5) + spot * 61.0)
        .collect();
    let mut game = Game::on(map);
    game.seconds(5.0);
    let world = game.app.world_mut();
    assert_eq!(world.query::<&Dungeon>().iter(world).count(), SLOTS);
    game
}

/// Somebody next to the guide, alone or in a party.
fn visitor(game: &mut Game, id: u64, party: Option<u32>) -> Entity {
    let city = game.resource::<Map>().city.expect("a city");
    let guide = city.place_of(NpcId::DungeonGuide).expect("he lives here");
    let visitor = game.guest(id, guide.move_towards(START, 1.0));
    if let Some(party) = party {
        game.set(visitor, Party(party));
    }
    visitor
}

fn ask(game: &mut Game, player: Entity, dungeon: DungeonId, level: u8) {
    game.command_from(player, PlayerCommand::Talk(NpcId::DungeonGuide));
    game.steps(3);
    game.command_from(player, PlayerCommand::Explore(dungeon, level));
    game.steps(3);
}

fn floor(game: &Game, player: Entity) -> Option<Storey> {
    Storey::at(game.get::<Position>(player).0)
}

fn explore(game: &mut Game, player: Entity, dungeon: DungeonId) -> Slot {
    ask(game, player, dungeon, 0);
    let slot = game.get::<Inside>(player).slot;
    assert_eq!(slot.dungeon(), dungeon);
    slot
}

#[test]
fn a_party_ends_up_in_the_same_copy() {
    let mut game = city();
    let anna = visitor(&mut game, 1, Some(7));
    let bruno = visitor(&mut game, 2, Some(7));
    let carla = visitor(&mut game, 3, Some(7));

    let slot = explore(&mut game, anna, DungeonId::Masquerade);
    assert!(!game.has::<Inside>(bruno), "nobody goes without asking");
    assert_eq!(explore(&mut game, bruno, DungeonId::Masquerade), slot);
    assert_eq!(explore(&mut game, carla, DungeonId::Masquerade), slot);
}

#[test]
fn a_party_that_asks_together_stays_together() {
    let mut game = city();
    let anna = visitor(&mut game, 1, Some(7));
    let bruno = visitor(&mut game, 2, Some(7));
    for person in [anna, bruno] {
        game.command_from(person, PlayerCommand::Talk(NpcId::DungeonGuide));
    }
    game.steps(3);
    for person in [anna, bruno] {
        game.command_from(person, PlayerCommand::Explore(DungeonId::Lighthouse, 0));
    }
    game.steps(3);
    let slot = game.get::<Inside>(anna).slot;
    assert_eq!(game.get::<Inside>(bruno).slot, slot);
}

#[test]
fn strangers_and_other_parties_get_their_own_copy() {
    let mut game = city();
    let anna = visitor(&mut game, 1, Some(7));
    let bruno = visitor(&mut game, 2, Some(8));
    let carla = visitor(&mut game, 3, None);
    let dungeon = DungeonId::Masquerade;

    let slots = [anna, bruno, carla].map(|person| explore(&mut game, person, dungeon));
    assert_ne!(slots[0], slots[1]);
    assert_ne!(slots[0], slots[2]);
    assert_ne!(slots[1], slots[2]);
}

#[test]
fn the_choice_of_another_dungeon_is_respected() {
    let mut game = city();
    let anna = visitor(&mut game, 1, Some(7));
    let bruno = visitor(&mut game, 2, Some(7));
    explore(&mut game, anna, DungeonId::Masquerade);
    explore(&mut game, bruno, DungeonId::Lighthouse);
}

#[test]
fn a_copy_without_a_portal_takes_nobody_else() {
    let mut game = city();
    let anna = visitor(&mut game, 1, Some(7));
    let bruno = visitor(&mut game, 2, Some(7));
    let slot = explore(&mut game, anna, DungeonId::Masquerade);

    let world = game.app.world_mut();
    let portal = world
        .query::<(Entity, &Fixture)>()
        .iter(world)
        .find(|(_, fixture)| **fixture == Fixture::Portal(slot))
        .map(|(entity, _)| entity);
    world.despawn(portal.expect("still open"));
    assert_ne!(explore(&mut game, bruno, DungeonId::Masquerade), slot);
}

#[test]
fn he_brings_to_any_floor_and_those_before_are_free() {
    let mut game = city();
    let anna = visitor(&mut game, 1, None);
    let dungeon = DungeonId::DeadDragon;
    // What comes from a client can be anything.
    for level in [3, u8::MAX] {
        ask(&mut game, anna, dungeon, level);
        assert!(!game.has::<Inside>(anna));
    }

    ask(&mut game, anna, dungeon, 1);
    let storey = floor(&game, anna).expect("in the dungeon");
    assert_eq!(storey.level, 1);
    let world = game.app.world_mut();
    let mut dungeons = world.query::<&Dungeon>();
    let copy = dungeons.iter(world).find(|copy| copy.slot == storey.slot);
    let copy = copy.unwrap();
    assert_eq!(copy.reached, 1);
    assert!(copy.is_clear(0) && !copy.is_clear(1) && !copy.is_clear(2));

    let mut ways = world.query::<(&Fixture, &Position)>();
    for (fixture, at) in ways.iter(world) {
        if let Fixture::Passage {
            way: Way::On,
            is_open,
            ..
        } = *fixture
        {
            let floor = Storey::at(at.0).unwrap();
            assert_eq!(is_open, floor.level == 0, "{floor:?}");
        }
    }
}

#[test]
fn he_brings_nobody_beyond_their_party() {
    let mut game = city();
    let people = [1, 2, 3].map(|id| visitor(&mut game, id, Some(7)));
    let dungeon = DungeonId::Lighthouse;
    ask(&mut game, people[0], dungeon, 2);
    ask(&mut game, people[1], dungeon, 4);
    ask(&mut game, people[2], dungeon, 1);
    let floors = people.map(|person| floor(&game, person).unwrap());
    assert_eq!(floors.map(|floor| floor.level), [2, 2, 1]);
    assert!(floors.iter().all(|floor| floor.slot == floors[0].slot));
}
