//! The generated map: nobody checks it by hand, so these tests do.

use std::{collections::VecDeque, sync::LazyLock};

use bevy::{platform::collections::HashSet, prelude::*};
use drago_rules::{
    actors::{ActorKind, Faction},
    config::{BASE_RADIUS, CHUNK_SIZE, MAP_SEED, MAP_SIZE, PATH_RADIUS, TOWER_RADIUS, WORLD_SIZE},
    world::{
        generate::generate,
        grid::{Ground, Map, Slope, Zone, tile_center, tile_of},
        heights::{FLOOR, HIGHEST},
        island::{ISLAND, is_in_the_sky},
        pathfinding::find_path,
    },
};

static MAP: LazyLock<Map> = LazyLock::new(|| generate(MAP_SEED));

fn square(size: usize) -> impl Iterator<Item = IVec2> {
    let size = size as i32;
    (0..size).flat_map(move |y| (0..size).map(move |x| IVec2::new(x, y)))
}

/// Tiles of the open world.
fn all_tiles() -> impl Iterator<Item = IVec2> {
    square(WORLD_SIZE)
}

/// Tiles that can be reached on foot, except those refused by `allowed`.
fn reachable(from: Vec2, allowed: impl Fn(IVec2) -> bool) -> HashSet<IVec2> {
    let start = tile_of(from);
    let mut seen = HashSet::from([start]);
    let mut queue = VecDeque::from([start]);
    while let Some(at) = queue.pop_front() {
        for step in [IVec2::X, IVec2::Y, IVec2::NEG_X, IVec2::NEG_Y] {
            let next = at + step;
            let is_open = MAP.is_walkable(next) && MAP.is_joined(at, next);
            if is_open && allowed(next) && seen.insert(next) {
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

/// Client and server build this map on their own, and must get the same one.
/// Whoever changes it on purpose changes this number and `net::PROTOCOL`.
#[test]
fn the_open_world_never_changes() {
    let mut print: u64 = 0xCBF2_9CE4_8422_2325;
    let mut add = |value: u64| {
        print = (print ^ value).wrapping_mul(0x0100_0000_01B3);
    };
    for at in all_tiles() {
        let tile = MAP.tile(at).unwrap();
        add(tile.zone() as u64);
        add(tile.ground() as u64);
        add(tile.variant() as u64);
        add(tile.prop().map_or(99, |prop| prop as u64));
        add(u64::from(tile.is_blocked()));
        add(tile.height().into());
        add(tile.stairs().map_or(99, |slope| slope as u64));
    }
    for camp in &MAP.camps {
        add(camp.position.x.to_bits().into());
        add(camp.position.y.to_bits().into());
        for kind in &camp.members {
            // Their numbers when the map was published.
            add(match kind {
                ActorKind::Goblin => 1,
                ActorKind::Archer => 2,
                ActorKind::Shaman => 3,
                other => panic!("{other:?} in a camp"),
            });
        }
    }
    assert_eq!(print, 0xF7A8_F2CF_5CAA_7F34);
}

#[test]
fn the_map_takes_little_more_than_two_megabytes() {
    let memory = MAP.memory();
    assert!(memory < 2_400_000, "{memory}");
}

#[test]
fn the_island_is_the_same_for_both_teams() {
    // Each team sees the island of the other in a mirror.
    let mut land = 0;
    for at in square(MAP_SIZE).filter(|at| is_in_the_sky(tile_center(*at))) {
        let (one, other) = (MAP.tile(at).unwrap(), MAP.tile(at.yx()).unwrap());
        assert_eq!(one.height(), other.height(), "{at}");
        assert_eq!(one.is_wall(), other.is_wall(), "{at}");
        let turned = other.stairs().map(|slope| match slope {
            Slope::X => Slope::Y,
            Slope::Y => Slope::X,
        });
        assert_eq!(one.stairs(), turned, "{at}");
        assert_eq!(one.is_void(), other.is_void(), "{at}");
        assert_eq!(one.ground(), other.ground(), "{at}");
        assert_eq!(one.prop(), other.prop(), "{at}");
        assert_eq!(one.is_blocked(), other.is_blocked(), "{at}");
        land += usize::from(!one.is_void());
    }
    assert!((3_000..8_000).contains(&land), "{land} tiles");
    let [blue, red] = ISLAND.bases;
    for tower in ISLAND.towers {
        assert!((tower.distance(blue) - tower.distance(red)).abs() < 1e-3);
        assert!(tower.distance(blue) > BASE_RADIUS + TOWER_RADIUS);
    }
}

#[test]
fn each_tower_can_be_reached_from_both_bases() {
    for base in ISLAND.bases {
        let tiles = reachable(base, |_| true);
        for tower in ISLAND.towers {
            for side in [Vec2::X, Vec2::Y, Vec2::NEG_X, Vec2::NEG_Y] {
                let beside = tower + side * (TOWER_RADIUS - 1.0);
                assert!(tiles.contains(&tile_of(beside)), "{base} {tower}");
            }
        }
    }
}

#[test]
fn the_tower_in_the_middle_is_captured_only_from_above() {
    let middle = ISLAND.towers[1];
    for angle in 0..32 {
        let way = Vec2::from_angle(angle as f32 * std::f32::consts::TAU / 32.0);
        let edge = MAP.height(middle + way * TOWER_RADIUS);
        assert_eq!(edge, f32::from(FLOOR), "{way}");
    }
    for tower in [ISLAND.towers[0], ISLAND.towers[2]] {
        assert_eq!(MAP.height(tower), 0.0);
    }
    // Each team climbs its own stairs, both in the same time.
    let length = |base: Vec2| {
        let mut from = base;
        let mut length = 0.0;
        while from.distance(middle) > TOWER_RADIUS {
            let path = find_path(&MAP, from, middle + (base - middle).normalize() * 3.0);
            assert!(!path.is_empty(), "stuck at {from}");
            for to in path {
                length += from.distance(to);
                from = to;
            }
        }
        length
    };
    let [blue, red] = ISLAND.bases.map(length);
    assert!((blue - red).abs() < 1.5, "{blue} {red}");
}

#[test]
fn ruins_leave_the_whole_island_open() {
    let is_sky = |at: &IVec2| is_in_the_sky(tile_center(*at));
    let tiles = reachable(ISLAND.bases[0], |_| true);
    let walls = square(MAP_SIZE).filter(|at| MAP.tile(*at).unwrap().is_wall());
    assert!((40..120).contains(&walls.count()));
    let closed = square(MAP_SIZE)
        .filter(is_sky)
        .filter(|at| MAP.is_walkable(*at) && !tiles.contains(at));
    // A tile or two may be behind trees, on the shore.
    let closed: Vec<IVec2> = closed.collect();
    assert!(closed.len() < 6, "{closed:?}");
}

#[test]
fn island_and_open_world_are_apart() {
    let from_start = reachable(MAP.start, |_| true);
    let from_island = reachable(ISLAND.bases[0], |_| true);
    assert!(from_start.is_disjoint(&from_island));
    // Nobody can see one from the other: views are two chunks wide.
    let world = from_start.iter().map(|at| at.max_element()).max().unwrap();
    let island = from_island.iter().map(|at| at.min_element()).min().unwrap();
    assert!(island - world > 3 * CHUNK_SIZE as i32);
    for at in square(MAP_SIZE) {
        let is_world = at.max_element() < WORLD_SIZE as i32;
        let is_void = MAP.tile(at).unwrap().is_void();
        if !is_in_the_sky(tile_center(at)) {
            assert_eq!(is_void, !is_world, "{at}");
        }
    }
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
    let total = WORLD_SIZE * WORLD_SIZE;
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
        for kind in &camp.members {
            let def = kind.def();
            assert_eq!(def.faction, Faction::Enemies);
            assert!(def.stats.mana_regen > 0.0);
            assert!(
                def.spells
                    .iter()
                    .all(|spell| spell.def().mana <= def.stats.mana)
            );
        }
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

/// Middle of the lowest step of each flight of stairs, one tile below it.
fn landings() -> impl Iterator<Item = (IVec2, IVec2)> {
    all_tiles().filter_map(|at| {
        let tile = MAP.tile(at).unwrap();
        let (down, side) = match tile.stairs()? {
            Slope::X => (IVec2::X, IVec2::Y),
            Slope::Y => (IVec2::Y, IVec2::X),
        };
        let is_stairs = |at: IVec2| MAP.tile(at).unwrap().stairs().is_some();
        let is_foot = is_stairs(at + side) && is_stairs(at - side) && !is_stairs(at + down);
        is_foot.then(|| (at + down, -down))
    })
}

#[test]
fn mountains_rise_in_the_open_world() {
    let mut tiles = [0usize; HIGHEST as usize + 1];
    for at in all_tiles() {
        let tile = MAP.tile(at).unwrap();
        tiles[usize::from(tile.height())] += 1;
        if tile.ground() != Ground::Wild {
            assert!(!tile.is_uneven(), "{at}");
        }
    }
    let total = WORLD_SIZE * WORLD_SIZE;
    let high = tiles[1..].iter().sum::<usize>();
    assert!((total / 40..total / 4).contains(&high), "{high} high tiles");
    for floor in 1..=HIGHEST / FLOOR {
        let tiles = tiles[usize::from(floor * FLOOR)];
        assert!(tiles > 200, "floor {floor}: {tiles} tiles");
    }
    let near = |at: &(IVec2, IVec2)| tile_center(at.0).distance(MAP.start) < 25.0;
    assert!(landings().any(|at| near(&at)), "no hill near the start");
}

#[test]
fn round_edges_leave_the_middle_of_each_tile_where_it_was() {
    let moved = square(MAP_SIZE).filter(|at| {
        let tile = MAP.tile(*at).unwrap();
        let height = f32::from(tile.height());
        let middle = tile_center(*at);
        tile.stairs().is_none() && (MAP.height(middle) != height || !MAP.is_whole(middle, 0.24))
    });
    assert_eq!(moved.collect::<Vec<_>>(), []);
}

#[test]
fn all_the_high_ground_can_be_reached() {
    let tiles = reachable(MAP.start, |_| true);
    for at in all_tiles() {
        let tile = MAP.tile(at).unwrap();
        if tile.is_uneven() && !tile.is_blocked() {
            assert!(tiles.contains(&at), "{at}");
        }
    }
}

#[test]
fn characters_climb_the_stairs_and_go_around_the_cliffs() {
    let mut climbed = 0;
    for (foot, up) in landings() {
        let from = tile_center(foot);
        let height = i32::from(FLOOR);
        let top = tile_center(foot + up * (height + 1));
        let path = find_path(&MAP, from, top);
        assert!(
            path.last().is_some_and(|end| end.distance(top) < 0.1),
            "{foot}"
        );
        // Beside the stairs there is a wall: the way up is still the stairs.
        let mut last = from;
        for to in path {
            assert!(!MAP.has_barrier(last, to), "{last} {to}");
            last = to;
        }
        climbed += 1;
    }
    assert!(climbed > 50, "{climbed} flights of stairs");
}

#[test]
fn a_target_that_is_too_far_is_approached() {
    let far = MAP.start + Vec2::new(PATH_RADIUS as f32 * 3.0, 0.0);
    let path = find_path(&MAP, MAP.start, far);
    let end = path.last().expect("some path");
    assert!(end.distance(far) < MAP.start.distance(far) - 10.0);
}
