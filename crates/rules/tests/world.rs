//! The generated map: nobody checks it by hand, so these tests do.

use std::{collections::VecDeque, sync::LazyLock};

use bevy::{platform::collections::HashSet, prelude::*};
use drago_rules::{
    actors::ActorKind,
    config::{MAP_SEED, MAP_SIZE, PATH_RADIUS},
    world::{
        generate::generate,
        grid::{Ground, Map, Zone, tile_center, tile_of},
        pathfinding::find_path,
    },
};

static MAP: LazyLock<Map> = LazyLock::new(|| generate(MAP_SEED));

fn all_tiles() -> impl Iterator<Item = IVec2> {
    let size = MAP_SIZE as i32;
    (0..size).flat_map(move |y| (0..size).map(move |x| IVec2::new(x, y)))
}

/// Tiles that can be reached on foot, except those refused by `allowed`.
fn reachable(from: Vec2, allowed: impl Fn(IVec2) -> bool) -> HashSet<IVec2> {
    let start = tile_of(from);
    let mut seen = HashSet::from([start]);
    let mut queue = VecDeque::from([start]);
    while let Some(at) = queue.pop_front() {
        for step in [IVec2::X, IVec2::Y, IVec2::NEG_X, IVec2::NEG_Y] {
            let next = at + step;
            if MAP.is_walkable(next) && allowed(next) && seen.insert(next) {
                queue.push_back(next);
            }
        }
    }
    seen
}

#[test]
fn the_same_seed_gives_the_same_map() {
    assert_eq!(*MAP, generate(MAP_SEED));
    assert_ne!(*MAP, generate(MAP_SEED + 1));
}

#[test]
fn the_map_takes_about_one_megabyte() {
    assert!(MAP.memory() < 1_100_000);
}

#[test]
fn the_arena_can_be_reached_from_both_exits() {
    let arena = MAP.arena;
    for blocked in 0..2 {
        // Each exit must work without the other.
        let far_from_other = |at: IVec2| tile_center(at).distance(arena.exits[blocked]) > 4.0;
        let tiles = reachable(MAP.start, far_from_other);
        assert!(
            tiles.contains(&tile_of(arena.center)),
            "exit {blocked} closed"
        );
    }
}

#[test]
fn the_chest_blocks_its_tile_but_can_be_reached() {
    let chest = tile_of(MAP.arena.chest);
    assert!(!MAP.is_walkable(chest));
    let tiles = reachable(MAP.start, |_| true);
    assert!(tiles.contains(&(chest + IVec2::NEG_X)));
}

#[test]
fn the_trail_is_free_and_leads_to_the_arena() {
    for at in all_tiles() {
        let tile = MAP.tile(at).unwrap();
        if tile.ground() == Ground::Path {
            assert!(!tile.is_blocked(), "{at}");
        }
    }
    let trail = reachable(MAP.start, |at| {
        MAP.tile(at).unwrap().ground() != Ground::Wild || tile_center(at).distance(MAP.start) < 8.0
    });
    assert!(trail.contains(&tile_of(MAP.arena.center)));
}

#[test]
fn every_zone_is_large_and_has_scenery() {
    let mut tiles = [0usize; 4];
    let mut props = [0usize; 4];
    for at in all_tiles() {
        let tile = MAP.tile(at).unwrap();
        tiles[tile.zone() as usize] += 1;
        props[tile.zone() as usize] += usize::from(tile.prop().is_some());
    }
    let total = MAP_SIZE * MAP_SIZE;
    for zone in [Zone::Meadow, Zone::Forest, Zone::Rocks, Zone::Ash] {
        let index = zone as usize;
        assert!(
            tiles[index] > total / 20,
            "{zone:?}: {} tiles",
            tiles[index]
        );
        let density = props[index] as f32 / tiles[index] as f32;
        assert!((0.1..0.7).contains(&density), "{zone:?}: {density}");
    }
}

#[test]
fn camps_are_reachable_and_away_from_the_start() {
    let tiles = reachable(MAP.start, |_| true);
    assert!(MAP.camps.len() > 30, "{} camps", MAP.camps.len());
    for camp in &MAP.camps {
        assert!(tiles.contains(&tile_of(camp.position)), "{}", camp.position);
        assert!(camp.position.distance(MAP.start) > 15.0);
        assert!(!MAP.arena.contains(camp.position));
        assert!(!camp.members.contains(&ActorKind::Dragon));
    }
}

#[test]
fn paths_never_cross_an_obstacle() {
    let map = &*MAP;
    let start = MAP.camps[0].position;
    for angle in 0..16 {
        let target = start + Vec2::from_angle(angle as f32 * 0.4) * 14.0;
        let mut from = start;
        for to in find_path(map, start, target) {
            let steps = (from.distance(to) * 10.0).ceil().max(1.0);
            for step in 0..=steps as i32 {
                let at = from.lerp(to, step as f32 / steps);
                assert!(map.is_walkable(tile_of(at)), "{at}");
            }
            from = to;
        }
    }
}

#[test]
fn a_target_that_is_too_far_is_approached() {
    let far = MAP.start + Vec2::new(PATH_RADIUS as f32 * 3.0, 0.0);
    let path = find_path(&MAP, MAP.start, far);
    let end = path.last().expect("some path");
    assert!(end.distance(far) < MAP.start.distance(far) - 10.0);
}
