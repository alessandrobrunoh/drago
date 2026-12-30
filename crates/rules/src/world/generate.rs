//! Builds the map from a seed: zones, trail, dragon arena, scenery, mountains
//! and camps of the open world, then the city, the island of the battles and the
//! dungeons with the places for their portals.

use std::f32::consts::PI;

use bevy::prelude::*;

use super::{
    city,
    grid::{Arena, Camp, Ground, Map, Prop, Zone, tile_center, tile_of},
    heights::square,
    island, mountains,
    pathfinding::can_step,
    random::{Rng, cell, layered_noise, noise},
    territory::{self, Plot},
};
use crate::{actors::ActorKind, config::WORLD_SIZE, dungeons::slots};

const SIZE: f32 = WORLD_SIZE as f32;
const START: Vec2 = Vec2::new(28.5, SIZE / 2.0);
const START_CLEARING: f32 = 7.0;
const ARENA_CENTER: Vec2 = Vec2::new(SIZE - 44.0, SIZE / 2.0);
const ARENA_RADIUS: f32 = 14.0;
/// Thickness of the rocks around the arena.
const WALL: f32 = 2.5;
/// Free ring outside the rocks, which joins both exits to the trail.
const RING: f32 = 4.0;
const EXIT_WIDTH: f32 = 5.0;
/// Directions of the exits from the arena center: the trail and next to the chest.
const EXIT_ANGLES: [f32; 2] = [PI, -0.75];
/// On each side of its middle.
pub(super) const TRAIL_WIDTH: f32 = 1.9;
const TRAIL_BENDS: f32 = 150.0;
const CAMP_SPACING: i32 = 24;
/// Side of the squares that have a place for a portal each, and tiles between
/// the place and the start, the dragon or a camp.
const PORTAL_CELL: i32 = 44;
const FROM_START: f32 = 45.0;
const FROM_ARENA: f32 = 32.0;
const FROM_CAMP: f32 = 11.0;
/// Core of the territory from the start: south of the city, off the trail.
const PLOT: Vec2 = Vec2::new(12.0, 44.0);
/// Tiles between the core and a camp, or the place of a portal.
const CAMP_FROM_PLOT: f32 = 22.0;
const PORTAL_FROM_PLOT: f32 = 30.0;

pub fn generate(seed: u64) -> Map {
    let exit = |angle: f32| ARENA_CENTER + Vec2::from_angle(angle) * (ARENA_RADIUS + WALL / 2.0);
    let arena = Arena {
        center: ARENA_CENTER,
        radius: ARENA_RADIUS,
        chest: ARENA_CENTER + Vec2::new(ARENA_RADIUS - 3.5, 0.0),
        exits: EXIT_ANGLES.map(exit),
    };
    let mut map = Map::new(START, arena);
    paint_zones(&mut map, seed);
    carve_trail(&mut map, seed);
    build_arena(&mut map, seed);
    scatter_scenery(&mut map, seed);
    let plot = Plot {
        center: tile_center(tile_of(START + PLOT)),
    };
    territory::clear(&mut map, plot);
    map.plot = Some(plot);
    mountains::raise(&mut map, seed);
    place_camps(&mut map, seed);
    city::build(&mut map);
    island::build(&mut map, seed);
    slots::build(&mut map);
    place_portals(&mut map, seed);
    map.round_edges();
    map
}

fn tiles() -> impl Iterator<Item = IVec2> {
    let side = 0..WORLD_SIZE as i32;
    side.clone()
        .flat_map(move |y| side.clone().map(move |x| IVec2::new(x, y)))
}

/// Zones change from the start towards the dragon, with irregular borders.
fn paint_zones(map: &mut Map, seed: u64) {
    for at in tiles() {
        let (x, y) = (at.x as f32, at.y as f32);
        let progress = x / SIZE + (layered_noise(seed ^ 0x21, x / 90.0, y / 90.0) - 0.5) * 0.4;
        let zone = if progress < 0.25 {
            Zone::Meadow
        } else if progress > 0.8 {
            Zone::Ash
        } else if noise(seed ^ 0x22, x / 110.0, y / 110.0) < 0.52 {
            Zone::Forest
        } else {
            Zone::Rocks
        };
        let variant = (cell(seed ^ 0x23, at.x, at.y) * 4.0) as usize;
        if let Some(tile) = map.tile_mut(at) {
            tile.set_zone(zone);
            tile.set_variant(variant);
        }
    }
}

/// Height of the trail at a given `x`; it meets the start and the arena exactly.
fn trail(seed: u64, x: f32) -> Vec2 {
    let progress = ((x - START.x) / (ARENA_CENTER.x - START.x)).clamp(0.0, 1.0);
    let bend = layered_noise(seed ^ 0x31, x / 120.0, 0.0) - 0.5;
    Vec2::new(
        x,
        START.y + bend * TRAIL_BENDS * (progress * PI).sin().max(0.0).sqrt(),
    )
}

fn carve_trail(map: &mut Map, seed: u64) {
    let mut x = START.x;
    while x < ARENA_CENTER.x {
        let (from, to) = (trail(seed, x), trail(seed, x + 1.0));
        let steps = (from.distance(to) * 2.0).ceil() as i32;
        for step in 0..=steps {
            let point = from.lerp(to, step as f32 / steps as f32);
            fill_circle(map, point, TRAIL_WIDTH, Ground::Path);
        }
        x += 1.0;
    }
    fill_circle(map, START, START_CLEARING - 2.0, Ground::Path);
}

fn fill_circle(map: &mut Map, center: Vec2, radius: f32, ground: Ground) {
    let reach = radius.ceil() as i32;
    let middle = center.floor().as_ivec2();
    for dy in -reach..=reach {
        for dx in -reach..=reach {
            let at = middle + IVec2::new(dx, dy);
            if tile_center(at).distance(center) <= radius
                && let Some(tile) = map.tile_mut(at)
            {
                tile.set_ground(ground);
            }
        }
    }
}

fn build_arena(map: &mut Map, seed: u64) {
    let arena = map.arena;
    let reach = (arena.radius + WALL + RING).ceil() as i32 + 1;
    let middle = arena.center.floor().as_ivec2();
    for dy in -reach..=reach {
        for dx in -reach..=reach {
            let at = middle + IVec2::new(dx, dy);
            let center = tile_center(at);
            let distance = center.distance(arena.center);
            let in_exit = arena.exits.iter().any(|exit| {
                let direction = (*exit - arena.center).normalize();
                let offset = center - arena.center;
                offset.dot(direction) > 0.0 && offset.perp_dot(direction).abs() < EXIT_WIDTH / 2.0
            });
            let random = cell(seed ^ 0x41, at.x, at.y);
            let Some(tile) = map.tile_mut(at) else {
                continue;
            };
            if distance <= arena.radius {
                tile.set_ground(Ground::Arena);
                let bones = distance > 6.0 && random < 0.04 && !in_exit;
                tile.set_prop(bones.then_some(Prop::Bones));
            } else if distance <= arena.radius + WALL && !in_exit {
                tile.set_ground(Ground::Arena);
                tile.set_prop(Some(if random < 0.15 {
                    Prop::Crystal
                } else {
                    Prop::Boulder
                }));
            } else if distance <= arena.radius + WALL + RING {
                tile.set_ground(Ground::Path);
            }
        }
    }
    let chest = arena.chest.floor().as_ivec2();
    if let Some(tile) = map.tile_mut(chest) {
        tile.set_prop(None);
        tile.block();
    }
}

/// Chance of each prop on a wild tile; `thick` is the local density in `0..1`.
fn scenery(zone: Zone, thick: f32) -> &'static [(Prop, f32)] {
    let dense = thick > 0.5;
    match (zone, dense) {
        (Zone::Meadow, false) => &[
            (Prop::Oak, 0.012),
            (Prop::Birch, 0.006),
            (Prop::Bush, 0.02),
            (Prop::Flowers, 0.08),
            (Prop::Grass, 0.2),
            (Prop::Pebbles, 0.01),
        ],
        (Zone::Meadow, true) => &[
            (Prop::Oak, 0.05),
            (Prop::Birch, 0.04),
            (Prop::Boulder, 0.006),
            (Prop::Bush, 0.05),
            (Prop::Flowers, 0.14),
            (Prop::Grass, 0.25),
        ],
        (Zone::Forest, false) => &[
            (Prop::Pine, 0.05),
            (Prop::Oak, 0.03),
            (Prop::Stump, 0.008),
            (Prop::Fern, 0.13),
            (Prop::Bush, 0.03),
            (Prop::Mushrooms, 0.03),
            (Prop::Grass, 0.12),
        ],
        (Zone::Forest, true) => &[
            (Prop::Pine, 0.12),
            (Prop::Oak, 0.05),
            (Prop::Stump, 0.012),
            (Prop::Fern, 0.2),
            (Prop::Bush, 0.04),
            (Prop::Mushrooms, 0.05),
        ],
        (Zone::Rocks, false) => &[
            (Prop::Boulder, 0.03),
            (Prop::Pine, 0.012),
            (Prop::Pillar, 0.004),
            (Prop::Pebbles, 0.1),
            (Prop::Grass, 0.12),
            (Prop::Flowers, 0.02),
        ],
        (Zone::Rocks, true) => &[
            (Prop::Boulder, 0.1),
            (Prop::Pillar, 0.012),
            (Prop::Crystal, 0.008),
            (Prop::Birch, 0.02),
            (Prop::Pebbles, 0.14),
            (Prop::Grass, 0.06),
        ],
        (Zone::Ash, false) => &[
            (Prop::DeadTree, 0.03),
            (Prop::Crystal, 0.006),
            (Prop::Pebbles, 0.07),
            (Prop::Bones, 0.02),
        ],
        (Zone::Ash, true) => &[
            (Prop::DeadTree, 0.08),
            (Prop::Boulder, 0.04),
            (Prop::Crystal, 0.02),
            (Prop::Pillar, 0.006),
            (Prop::Pebbles, 0.08),
            (Prop::Bones, 0.03),
        ],
    }
}

fn scatter_scenery(map: &mut Map, seed: u64) {
    for at in tiles() {
        let center = tile_center(at);
        let Some(tile) = map.tile(at) else { continue };
        if tile.ground() != Ground::Wild || center.distance(START) < START_CLEARING {
            continue;
        }
        let thick = layered_noise(seed ^ 0x51, center.x / 22.0, center.y / 22.0);
        let mut left = cell(seed ^ 0x52, at.x, at.y);
        let prop = scenery(tile.zone(), thick)
            .iter()
            .find_map(|&(prop, chance)| {
                left -= chance;
                (left < 0.0).then_some(prop)
            });
        if let Some(tile) = map.tile_mut(at) {
            tile.set_prop(prop);
        }
    }
}

fn place_camps(map: &mut Map, seed: u64) {
    let mut rng = Rng::new(seed ^ 0x61);
    let cells = WORLD_SIZE as i32 / CAMP_SPACING;
    for cy in 0..cells {
        for cx in 0..cells {
            let corner = IVec2::new(cx, cy) * CAMP_SPACING;
            let offset = IVec2::new(
                rng.below(CAMP_SPACING as usize) as i32,
                rng.below(CAMP_SPACING as usize) as i32,
            );
            let used = rng.unit() < 0.6;
            let at = corner + offset;
            let position = tile_center(at);
            let arena = map.arena;
            if !used
                || position.distance(START) < 26.0
                || position.distance(arena.center) < arena.radius + 12.0
                || !map.is_walkable(at)
            {
                continue;
            }
            let Some(tile) = map.tile(at).filter(|tile| tile.stairs().is_none()) else {
                continue;
            };
            let progress = position.x / SIZE;
            let members = members(tile.zone(), progress, &mut rng);
            // After the draws, or every camp that follows would change.
            if !is_far_from_plot(map, position, CAMP_FROM_PLOT) {
                continue;
            }
            map.camps.push(Camp { position, members });
        }
    }
}

/// Places where a portal can appear: flat and free ground, that people can reach
/// and where no camp sees who waits.
fn place_portals(map: &mut Map, seed: u64) {
    const ATTEMPTS: usize = 12;
    let mut rng = Rng::new(seed ^ 0xD0);
    let reached = reachable(map);
    let cells = WORLD_SIZE as i32 / PORTAL_CELL;
    let mut portals = Vec::new();
    for cy in 0..cells {
        for cx in 0..cells {
            let corner = IVec2::new(cx, cy) * PORTAL_CELL;
            let spot = (0..ATTEMPTS)
                .map(|_| {
                    let mut inside = || rng.below(PORTAL_CELL as usize) as i32;
                    corner + IVec2::new(inside(), inside())
                })
                .find(|at| {
                    let place = tile_center(*at);
                    let is_quiet = place.distance(map.start) >= FROM_START
                        && place.distance(map.arena.center) >= FROM_ARENA
                        && map
                            .camps
                            .iter()
                            .all(|camp| camp.position.distance(place) >= FROM_CAMP);
                    is_quiet && square(1).all(|offset| is_free(map, &reached, at + offset))
                });
            portals.extend(spot.map(tile_center));
        }
    }
    portals.retain(|place| is_far_from_plot(map, *place, PORTAL_FROM_PLOT));
    map.portals = portals;
}

fn is_far_from_plot(map: &Map, position: Vec2, far: f32) -> bool {
    map.plot
        .is_none_or(|plot| plot.center.distance(position) >= far)
}

/// Wild ground without anything on it, where one gets from the start.
fn is_free(map: &Map, reached: &[bool], at: IVec2) -> bool {
    map.tile(at).is_some_and(|tile| {
        !tile.is_blocked()
            && tile.prop().is_none_or(|prop| !prop.is_tall())
            && !tile.is_uneven()
            && tile.ground() == Ground::Wild
    }) && index(at).is_some_and(|index| reached[index])
}

/// Tiles of the open world where one can walk from the start, row by row.
fn reachable(map: &Map) -> Vec<bool> {
    let mut reached = vec![false; WORLD_SIZE * WORLD_SIZE];
    let mut open = vec![tile_of(map.start)];
    while let Some(at) = open.pop() {
        for step in [IVec2::X, IVec2::Y, IVec2::NEG_X, IVec2::NEG_Y] {
            let next = at + step;
            let Some(index) = index(next).filter(|index| !reached[*index]) else {
                continue;
            };
            if can_step(map, at, next) {
                reached[index] = true;
                open.push(next);
            }
        }
    }
    reached
}

fn index(at: IVec2) -> Option<usize> {
    let side = 0..WORLD_SIZE as i32;
    (side.contains(&at.x) && side.contains(&at.y))
        .then(|| at.y as usize * WORLD_SIZE + at.x as usize)
}

/// Camps grow from one or two enemies near the start to four near the arena.
fn members(zone: Zone, progress: f32, rng: &mut Rng) -> Vec<ActorKind> {
    use ActorKind::{Archer, Goblin, Shaman};
    let count = 1 + (progress * 2.6) as usize + rng.below(2);
    let kinds: &[ActorKind] = match zone {
        Zone::Meadow => &[Goblin],
        Zone::Forest => &[Archer, Archer, Goblin],
        Zone::Rocks => &[Shaman, Goblin, Goblin],
        Zone::Ash => {
            return (0..count)
                .map(|i| [Goblin, Archer, Shaman][i % 3])
                .collect();
        }
    };
    (0..count).map(|_| rng.pick(kinds)).collect()
}
