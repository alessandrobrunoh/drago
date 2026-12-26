//! The island in the sky where battles are fought. It lies in a corner of the
//! same map, too far from the open world to see it or to walk there.

use bevy::prelude::*;

use super::{
    grid::{Ground, Map, Prop, Slope, Tile, tile_center},
    heights::FLOOR,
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
/// The high ground under the tower in the middle. It is wider than the circle
/// to capture: nobody takes the tower from below.
const BASTION_RADIUS: f32 = 7.5;
/// Tiles from the middle to the top of its stairs, and half their width.
const TO_STAIRS: i32 = 7;
const HALF_STAIRS: i32 = 2;
/// Ruins to hide behind, as first and last tile counted from the middle. Each
/// one is there twice, the second time on the other side of the towers.
const WALLS: [(IVec2, IVec2); 9] = [
    // Two corners between the towers, one half for each side.
    (IVec2::new(7, 11), IVec2::new(11, 11)),
    (IVec2::new(-12, -9), IVec2::new(-12, -12)),
    // Beside the stairs.
    (IVec2::new(-6, 8), IVec2::new(-6, 11)),
    (IVec2::new(5, 14), IVec2::new(8, 14)),
    // On the way to the middle.
    (IVec2::new(-15, 6), IVec2::new(-15, 11)),
    (IVec2::new(-11, 19), IVec2::new(-6, 19)),
    // Around the other two towers.
    (IVec2::new(-16, -6), IVec2::new(-12, -6)),
    (IVec2::new(10, 24), IVec2::new(14, 24)),
    (IVec2::new(-25, -14), IVec2::new(-25, -10)),
];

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
    let is_high = center.distance(ISLAND.center) <= BASTION_RADIUS;
    let is_paved =
        is_high || near(&ISLAND.bases, BASE_RADIUS) || near(&ISLAND.towers, TOWER_RADIUS);
    let to_foot = (TO_STAIRS + i32::from(FLOOR)) as f32 + 1.0;
    let is_path = ISLAND
        .bases
        .iter()
        .zip([Vec2::Y, Vec2::X])
        .any(|(base, side)| {
            // Each team has its own stairs to the tower in the middle.
            let foot = ISLAND.center + side * to_foot;
            let [first, _, last] = ISLAND.towers;
            [first, foot, last]
                .into_iter()
                .any(|end| gap(center, *base, end) <= PATH_WIDTH)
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
        || near(&ISLAND.towers, TOWER_RADIUS + 1.5)
        || center.distance(ISLAND.center) <= BASTION_RADIUS + 2.5;
    let offset = at - ISLAND.center.as_ivec2();
    if !is_clear {
        if is_ruin(offset) {
            tile.build_wall();
        } else if !(-1..=1).any(|y| (-1..=1).any(|x| is_ruin(offset + IVec2::new(x, y)))) {
            tile.set_prop(scenery(offset, seed));
        }
    }
    if is_high {
        tile.set_height(FLOOR);
    }
    for (slope, down, side) in [
        (Slope::X, offset.x, offset.y),
        (Slope::Y, offset.y, offset.x),
    ] {
        let step = down - TO_STAIRS;
        if (0..i32::from(FLOOR)).contains(&step) && (-HALF_STAIRS..HALF_STAIRS).contains(&side) {
            tile.set_stairs(slope, FLOOR - 1 - step as u8);
        }
    }
    if ISLAND.towers.iter().any(|tower| {
        // Each tower stands on the four tiles around its center.
        (center - *tower).abs().max_element() < 1.0
    }) {
        tile.block();
    }
    tile
}

/// Seen in a mirror that runs along the towers, the island is the same: no team
/// has an advantage. Stairs would not allow to turn it by half a circle, since
/// they all face the player.
fn is_land(at: Vec2, seed: u64) -> bool {
    let offset = at - ISLAND.center;
    let along = (offset.x - offset.y) * std::f32::consts::FRAC_1_SQRT_2;
    let across = (offset.x + offset.y) * std::f32::consts::FRAC_1_SQRT_2;
    let bumps = |offset: Vec2| noise(seed ^ 0x72, offset.x / 7.0 + 50.0, offset.y / 7.0 + 50.0);
    let bump = (bumps(offset) + bumps(offset.yx())) / 2.0 - 0.5;
    Vec2::new(along / LENGTH, across / WIDTH).length() + bump * 0.22 < 1.0
}

/// Distance from the segment between two points.
fn gap(point: Vec2, from: Vec2, to: Vec2) -> f32 {
    let way = to - from;
    let part = ((point - from).dot(way) / way.length_squared()).clamp(0.0, 1.0);
    point.distance(from + way * part)
}

fn is_ruin(offset: IVec2) -> bool {
    WALLS.into_iter().any(|(from, to)| {
        [offset, offset.yx()]
            .into_iter()
            .any(|at| at.cmpge(from.min(to)).all() && at.cmple(from.max(to)).all())
    })
}

fn scenery(offset: IVec2, seed: u64) -> Option<Prop> {
    // The same value on both halves.
    let mut left = cell(seed ^ 0x73, offset.min_element(), offset.max_element());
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
