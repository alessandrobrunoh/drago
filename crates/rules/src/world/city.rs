//! The city around the starting point: paving, palisade, buildings, crafters and
//! a few trees and rocks to begin with. It is built on top of the map.
//!
//! Tiles have no room for one more kind of ground, so the paving is a path
//! inside the city: see [`City::is_paved`]. In the same way nothing on a tile
//! says that it is under a building or a palisade: [`City`] does.

use bevy::prelude::*;

use super::{
    grid::{Ground, Map, Prop, Zone, tile_center, tile_of},
    heights::square,
    sources::{grows_giant, has_vein},
};
use crate::{
    config::CITY_RADIUS,
    items::catalog::{NpcId, Source},
};

/// The palisade is the ring just outside the paving, one tile thick.
const PAVING: f32 = 14.0;
const PALISADE: f32 = 15.0;
const GATE_WIDTH: f32 = 5.0;
/// Trees and rocks of the city, for each kind of material.
const VEINS: usize = 5;
/// Ring outside the palisade where they are.
const FIELD: std::ops::Range<f32> = 16.5..19.0;
/// Ground in front of a gate, on each side of its middle, where nothing grows.
const WAY_OUT: f32 = 3.5;

/// A square of three tiles that nobody can enter.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BuildingKind {
    /// Behind the crafter who asks for nothing.
    FreeShop,
    /// Behind the crafter who asks for materials.
    Shop,
    House,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Building {
    pub kind: BuildingKind,
    /// Middle of the tile in the middle.
    pub center: Vec2,
}

impl Building {
    pub fn covers(&self, at: IVec2) -> bool {
        (at - tile_of(self.center)).abs().max_element() <= 1
    }
}

/// Where each crafter stands, from the center. Whoever removes one changes
/// `net::PROTOCOL` too.
const CRAFTERS: [(NpcId, IVec2); 2] = [
    (NpcId::FreeCrafter, IVec2::new(-6, 0)),
    (NpcId::Crafter, IVec2::new(0, -6)),
];
const BUILDINGS: [(BuildingKind, IVec2); 4] = [
    (BuildingKind::FreeShop, IVec2::new(-9, 0)),
    (BuildingKind::Shop, IVec2::new(0, -9)),
    (BuildingKind::House, IVec2::new(-8, -8)),
    (BuildingKind::House, IVec2::new(8, -8)),
];
/// East, on the trail, then north and south.
const GATES: [Vec2; 3] = [Vec2::X, Vec2::NEG_Y, Vec2::Y];

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct City {
    /// The starting point.
    pub center: Vec2,
}

impl City {
    /// Whether a position is in the safe zone.
    pub fn contains(&self, position: Vec2) -> bool {
        position.distance(self.center) <= CITY_RADIUS
    }

    /// Whether the ground of a tile is paved. Buildings stand on paving too.
    pub fn is_paved(&self, at: IVec2) -> bool {
        tile_center(at).distance(self.center) <= PALISADE
    }

    /// Whether a piece of the palisade stands on a tile.
    pub fn has_palisade(&self, at: IVec2) -> bool {
        let offset = tile_center(at) - self.center;
        self.is_paved(at)
            && offset.length() > PAVING
            && !is_in_front_of_a_gate(offset, GATE_WIDTH / 2.0)
    }

    /// Middle of each gate, on the palisade.
    pub fn gates(&self) -> [Vec2; 3] {
        GATES.map(|way| self.center + way * (PAVING + PALISADE) / 2.0)
    }

    pub fn buildings(&self) -> impl Iterator<Item = Building> {
        let middle = tile_of(self.center);
        BUILDINGS.into_iter().map(move |(kind, offset)| Building {
            kind,
            center: tile_center(middle + offset),
        })
    }

    /// Everybody who lives here, with the middle of their tile.
    pub fn npcs(&self) -> impl Iterator<Item = (NpcId, Vec2)> {
        let middle = tile_of(self.center);
        CRAFTERS
            .into_iter()
            .map(move |(npc, offset)| (npc, tile_center(middle + offset)))
    }

    /// Where somebody stands. Nothing for who does not live here.
    pub fn place_of(&self, npc: NpcId) -> Option<Vec2> {
        self.npcs()
            .find(|(other, _)| *other == npc)
            .map(|(_, place)| place)
    }
}

fn is_in_front_of_a_gate(offset: Vec2, half_width: f32) -> bool {
    GATES
        .iter()
        .any(|way| offset.dot(*way) > 0.0 && offset.perp_dot(*way).abs() < half_width)
}

/// Builds the city around the starting point. The rest of the map does not
/// change.
pub(super) fn build(map: &mut Map) {
    let city = City { center: map.start };
    let middle = tile_of(city.center);
    let tiles: Vec<IVec2> = square(CITY_RADIUS.ceil() as i32)
        .map(|offset| middle + offset)
        .filter(|at| tile_center(*at).distance(city.center) <= CITY_RADIUS)
        .collect();
    let is_solid = |at: IVec2| {
        city.has_palisade(at)
            || city.buildings().any(|building| building.covers(at))
            || city.npcs().any(|(_, place)| tile_of(place) == at)
    };
    for at in &tiles {
        let Some(tile) = map.tile_mut(*at) else {
            continue;
        };
        tile.set_height(0);
        if !city.is_paved(*at) {
            continue;
        }
        tile.set_ground(Ground::Path);
        tile.set_prop(None);
        if is_solid(*at) {
            tile.block();
        }
    }
    plant(map, &city, &tiles);
    map.city = Some(city);
}

/// Trees and rocks of the first tier outside the gate of the trail, so that
/// nobody starts by looking for them.
fn plant(map: &mut Map, city: &City, tiles: &[IVec2]) {
    let field: Vec<IVec2> = tiles
        .iter()
        .copied()
        .filter(|at| {
            let offset = tile_center(*at) - city.center;
            offset.x > 0.0
                && FIELD.contains(&offset.length())
                && !is_in_front_of_a_gate(offset, WAY_OUT)
                && map
                    .tile(*at)
                    .is_some_and(|tile| tile.ground() == Ground::Wild)
        })
        .collect();
    let mut planted: Vec<IVec2> = Vec::new();
    // Ore first: it can be only where a rock has a vein.
    for source in [Source::Ore, Source::Stone, Source::Wood] {
        let suits = |at: IVec2| match source {
            Source::Ore => has_vein(at),
            Source::Stone => !has_vein(at),
            Source::Wood => !grows_giant(at),
        };
        for _ in 0..VEINS {
            // The farthest from the others, so that they fill the whole field.
            let room = |at: IVec2| {
                let distances = planted.iter().map(|other| other.distance_squared(at));
                distances.min().unwrap_or(i32::MAX)
            };
            let best = field
                .iter()
                .copied()
                .filter(|at| suits(*at) && room(*at) > 2)
                .max_by_key(|at| (room(*at), at.x, at.y));
            let Some(at) = best else { break };
            if let Some(tile) = map.tile_mut(at) {
                tile.set_zone(Zone::Meadow);
                tile.set_prop(Some(match source {
                    Source::Wood if at.x % 2 == 0 => Prop::Birch,
                    Source::Wood => Prop::Oak,
                    Source::Stone | Source::Ore => Prop::Boulder,
                }));
            }
            planted.push(at);
        }
    }
}
