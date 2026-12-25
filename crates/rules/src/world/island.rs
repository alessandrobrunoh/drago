//! The island in the sky where battles are fought. It lies in a corner of the
//! same map, too far from the open world to see it or to walk there.

use bevy::prelude::*;

use super::{
    grid::{Ground, Map, Prop, Tile, tile_center},
    random::{cell, noise},
};
use crate::config::{BASE_RADIUS, MAP_SIZE, TOWER_RADIUS, WORLD_SIZE};

/// Side of the square that holds the island, void included.
const SIDE: usize = 96;
const MIDDLE: f32 = (MAP_SIZE - SIDE / 2) as f32;
/// Half length from base to base, and half width along the towers.
const LENGTH: f32 = 48.0;
const WIDTH: f32 = 38.0;
/// Tiles from the middle, on each axis, to the bases and to the outer towers.
const TO_BASE: f32 = 26.0;
const TO_TOWER: f32 = 17.0;
const PATH_WIDTH: f32 = 1.6;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Island {
    pub center: Vec2,
    pub bases: [Vec2; 2],
    pub towers: [Vec2; 3],
}

/// On the screen the bases are at the two sides, the towers in a column.
pub const ISLAND: Island = Island {
    center: Vec2::splat(MIDDLE),
    bases: [
        Vec2::new(MIDDLE - TO_BASE, MIDDLE + TO_BASE),
        Vec2::new(MIDDLE + TO_BASE, MIDDLE - TO_BASE),
    ],
    towers: [
        Vec2::splat(MIDDLE - TO_TOWER),
        Vec2::splat(MIDDLE),
        Vec2::splat(MIDDLE + TO_TOWER),
    ],
};

/// Whether a position is in the sky and not in the open world.
pub fn is_in_the_sky(position: Vec2) -> bool {
    position.min_element() >= (MAP_SIZE - SIDE) as f32
}

/// Fills what is outside the open world: void, and the island in the middle of it.
pub(super) fn build(map: &mut Map, seed: u64) {
    let side = MAP_SIZE as i32;
    let world = WORLD_SIZE as i32;
    for y in 0..side {
        let from = if y < world { world } else { 0 };
        for x in from..side {
            let at = IVec2::new(x, y);
            if let Some(tile) = map.tile_mut(at) {
                *tile = island_tile(at, seed);
            }
        }
    }
}

fn island_tile(at: IVec2, seed: u64) -> Tile {
    let center = tile_center(at);
    if !is_in_the_sky(center) || !is_land(center, seed) {
        return Tile::VOID;
    }
    let mut tile = Tile::default();
    tile.set_variant((cell(seed ^ 0x71, at.x, at.y) * 4.0) as usize);
    let near =
        |spots: &[Vec2], radius: f32| spots.iter().any(|spot| center.distance(*spot) <= radius);
    let is_paved = near(&ISLAND.bases, BASE_RADIUS) || near(&ISLAND.towers, TOWER_RADIUS);
    let is_path = ISLAND.bases.iter().any(|base| {
        let ways = ISLAND.towers.iter();
        ways.map(|tower| gap(center, *base, *tower))
            .any(|gap| gap <= PATH_WIDTH)
    });
    tile.set_ground(if is_paved {
        Ground::Arena
    } else if is_path {
        Ground::Path
    } else {
        Ground::Sky
    });
    // One tile of room around bases and towers, to walk all around.
    let is_clear = is_path
        || near(&ISLAND.bases, BASE_RADIUS + 1.5)
        || near(&ISLAND.towers, TOWER_RADIUS + 1.5);
    if !is_clear {
        tile.set_prop(scenery(at, seed));
    }
    if ISLAND.towers.iter().any(|tower| {
        // Each tower stands on the four tiles around its center.
        (center - *tower).abs().max_element() < 1.0
    }) {
        tile.block();
    }
    tile
}

/// Turned by half a circle around the middle, the island is the same: no team
/// has an advantage.
fn is_land(at: Vec2, seed: u64) -> bool {
    let offset = at - ISLAND.center;
    let along = (offset.x - offset.y) * std::f32::consts::FRAC_1_SQRT_2;
    let across = (offset.x + offset.y) * std::f32::consts::FRAC_1_SQRT_2;
    let bumps = |offset: Vec2| noise(seed ^ 0x72, offset.x / 7.0 + 50.0, offset.y / 7.0 + 50.0);
    let bump = (bumps(offset) + bumps(-offset)) / 2.0 - 0.5;
    Vec2::new(along / LENGTH, across / WIDTH).length() + bump * 0.22 < 1.0
}

/// Distance from the segment between two points.
fn gap(point: Vec2, from: Vec2, to: Vec2) -> f32 {
    let way = to - from;
    let part = ((point - from).dot(way) / way.length_squared()).clamp(0.0, 1.0);
    point.distance(from + way * part)
}

fn scenery(at: IVec2, seed: u64) -> Option<Prop> {
    // The same value on both halves.
    let opposite = (ISLAND.center * 2.0).as_ivec2() - IVec2::ONE - at;
    let key = if (at.x, at.y) < (opposite.x, opposite.y) {
        at
    } else {
        opposite
    };
    let mut left = cell(seed ^ 0x73, key.x, key.y);
    [
        (Prop::Pillar, 0.012),
        (Prop::Birch, 0.018),
        (Prop::Boulder, 0.022),
        (Prop::Crystal, 0.008),
        (Prop::Flowers, 0.09),
        (Prop::Grass, 0.14),
        (Prop::Pebbles, 0.05),
    ]
    .into_iter()
    .find_map(|(prop, chance)| {
        left -= chance;
        (left < 0.0).then_some(prop)
    })
}
