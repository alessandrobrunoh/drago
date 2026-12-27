//! The city around the starting point: paving, palisade, buildings, crafters,
//! merchants, vault and a few trees and rocks to begin with. It is built on top
//! of the map.
//!
//! Tiles have no room for one more kind of ground, so the paving is a path
//! inside the city: see [`City::is_paved`]. In the same way nothing on a tile
//! says that it is under a building or a palisade: [`City`] does.

use bevy::prelude::*;

use super::{
    generate::TRAIL_WIDTH,
    grid::{Ground, Map, Prop, Zone, tile_center, tile_of},
    heights::square,
    sources::{grows_giant, has_vein},
};
use crate::{
    actors::{Player, Position},
    battle::{Queued, Team},
    combat::damage::Shielded,
    config::CITY_RADIUS,
    dungeons::Arriving,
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
/// Ground in front of a gate, on each side of its middle, without trees and
/// rocks.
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

/// Where each one stands, from the center. Whoever moves or removes one changes
/// `net::PROTOCOL` too. The merchants ask for less when they are farther.
const PEOPLE: [(NpcId, IVec2); 10] = [
    // Runes and repairs stand in a row: one is often needed after the other.
    (NpcId::RuneMerchant, IVec2::new(-4, 6)),
    (NpcId::RuneKeeper, IVec2::new(-6, 8)),
    (NpcId::Repairer, IVec2::new(-8, 10)),
    (NpcId::FreeCrafter, IVec2::new(-6, 0)),
    (NpcId::Crafter, IVec2::new(0, -6)),
    (NpcId::DungeonGuide, IVec2::new(5, -5)),
    (NpcId::Merchant, IVec2::new(-3, 3)),
    (NpcId::GateMerchant, IVec2::new(5, 11)),
    (NpcId::Smuggler, IVec2::new(-11, 5)),
    // On the way out to the trail.
    (NpcId::Stableman, IVec2::new(11, 4)),
];
const BUILDINGS: [(BuildingKind, IVec2); 4] = [
    (BuildingKind::FreeShop, IVec2::new(-9, 0)),
    (BuildingKind::Shop, IVec2::new(0, -9)),
    (BuildingKind::House, IVec2::new(-8, -8)),
    (BuildingKind::House, IVec2::new(8, -8)),
];
/// Chests that open the vault, from the center. They all show the same items.
const VAULTS: [IVec2; 1] = [IVec2::new(4, 4)];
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
        PEOPLE
            .into_iter()
            .map(move |(npc, offset)| (npc, tile_center(middle + offset)))
    }

    /// Where somebody stands. Nothing for who does not live here.
    pub fn place_of(&self, npc: NpcId) -> Option<Vec2> {
        self.npcs()
            .find(|(other, _)| *other == npc)
            .map(|(_, place)| place)
    }

    /// Middle of the tile of each chest that opens the vault.
    pub fn vaults(&self) -> impl Iterator<Item = Vec2> {
        let middle = tile_of(self.center);
        VAULTS
            .into_iter()
            .map(move |offset| tile_center(middle + offset))
    }

    pub fn nearest_vault(&self, position: Vec2) -> Option<Vec2> {
        let distance = |place: &Vec2| position.distance_squared(*place);
        self.vaults()
            .min_by(|a, b| distance(a).total_cmp(&distance(b)))
    }
}

fn is_in_front_of_a_gate(offset: Vec2, half_width: f32) -> bool {
    GATES
        .iter()
        .any(|way| offset.dot(*way) > 0.0 && offset.perp_dot(*way).abs() < half_width)
}

/// Players that the city looks after. In a battle the bases do, before it the
/// room does, and after a portal there are some seconds of peace.
type Citizen = (
    With<Player>,
    Without<Team>,
    Without<Queued>,
    Without<Arriving>,
);

/// The city protects who is inside.
pub(super) fn guard_city(
    mut commands: Commands,
    map: Res<Map>,
    players: Query<(Entity, &Position, Has<Shielded>), Citizen>,
) {
    let Some(city) = map.city else {
        return;
    };
    for (entity, position, is_shielded) in &players {
        let is_safe = city.contains(position.0);
        if is_safe && !is_shielded {
            commands.entity(entity).insert(Shielded);
        } else if !is_safe && is_shielded {
            commands.entity(entity).remove::<Shielded>();
        }
    }
}

/// Builds the city around the starting point. The rest of the map does not
/// change.
pub(super) fn build(map: &mut Map) {
    let city = City { center: map.start };
    let middle = tile_of(city.center);
    let tiles: Vec<IVec2> = square(CITY_RADIUS.ceil() as i32)
        .map(|offset| middle + offset)
        .filter(|at| city.contains(tile_center(*at)))
        .collect();
    let is_solid = |at: IVec2| {
        city.has_palisade(at)
            || city.buildings().any(|building| building.covers(at))
            || city.npcs().any(|(_, place)| tile_of(place) == at)
            || city.vaults().any(|place| tile_of(place) == at)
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
    let mut outside = tiles;
    outside.retain(|at| !city.is_paved(*at));
    lead_trail(map, &city, &outside);
    thin_out(map, &city, &outside);
    plant(map, &city, &outside);
    map.city = Some(city);
}

/// Brings the trail to its gate. It leaves the start in any direction, and would
/// end against the palisade.
fn lead_trail(map: &mut Map, city: &City, outside: &[IVec2]) {
    const PARTS: i32 = 20;
    let border: Vec<Vec2> = outside
        .iter()
        .filter(|at| {
            map.tile(**at)
                .is_some_and(|tile| tile.ground() == Ground::Path)
        })
        .map(|at| tile_center(*at) - city.center)
        .filter(|offset| offset.length() > CITY_RADIUS - 1.0)
        .collect();
    if border.is_empty() {
        return;
    }
    // From there on the trail stays where it was.
    let crossing = border.iter().sum::<Vec2>() / border.len() as f32;
    // It goes around the palisade while it moves away from it.
    let way: Vec<Vec2> = (0..=PARTS)
        .map(|part| {
            let share = part as f32 / PARTS as f32;
            Vec2::from_angle(crossing.to_angle() * share) * PALISADE.lerp(CITY_RADIUS, share)
        })
        .collect();
    for at in outside {
        let offset = tile_center(*at) - city.center;
        let is_trail = way.iter().any(|spot| spot.distance(offset) <= TRAIL_WIDTH);
        let Some(tile) = map.tile_mut(*at) else {
            continue;
        };
        if is_trail {
            tile.set_ground(Ground::Path);
            tile.set_prop(None);
        } else {
            tile.set_ground(Ground::Wild);
        }
    }
}

/// Takes away the trees and rocks in front of the gates, and those that touch
/// each other or the palisade: no free tile stays closed among them.
fn thin_out(map: &mut Map, city: &City, outside: &[IVec2]) {
    for at in outside {
        if map.is_walkable(*at) {
            continue;
        }
        let is_crowded = square(1)
            .filter(|step| *step != IVec2::ZERO)
            .any(|step| !map.is_walkable(*at + step));
        let offset = tile_center(*at) - city.center;
        if (is_crowded || is_in_front_of_a_gate(offset, WAY_OUT))
            && let Some(tile) = map.tile_mut(*at)
        {
            tile.set_prop(None);
        }
    }
}

/// Trees and rocks of the first tier outside the gate of the trail, so that
/// nobody starts by looking for them.
fn plant(map: &mut Map, city: &City, outside: &[IVec2]) {
    let field: Vec<IVec2> = outside
        .iter()
        .copied()
        .filter(|at| {
            let offset = tile_center(*at) - city.center;
            offset.x > 0.0
                && FIELD.contains(&offset.length())
                && !is_in_front_of_a_gate(offset, WAY_OUT)
                // What is around each one is cleared, and the rest of the world
                // must not change.
                && square(1).all(|step| city.contains(tile_center(*at + step)))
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
                // Never side by side: there is always a way to each of them.
                .filter(|at| suits(*at) && room(*at) > 1)
                .max_by_key(|at| (room(*at), at.x, at.y));
            let Some(at) = best else { break };
            for near in square(1).map(|step| at + step) {
                if !planted.contains(&near)
                    && !map.is_walkable(near)
                    && let Some(tile) = map.tile_mut(near)
                {
                    tile.set_prop(None);
                }
            }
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
