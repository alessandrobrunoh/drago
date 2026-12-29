//! The whole map as compact data: three bytes per tile, about 2.3 MB in total.

use bevy::prelude::*;

use super::{
    city::{self, City},
    island,
    territory::{self, Plot},
};
use crate::{
    actors::ActorKind,
    config::{CHUNK_SIZE, MAP_SIZE},
    dungeons::slots,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Zone {
    Meadow,
    Forest,
    Rocks,
    Ash,
}

impl Zone {
    const ALL: [Self; 4] = [Self::Meadow, Self::Forest, Self::Rocks, Self::Ash];

    pub fn name(self) -> &'static str {
        match self {
            Self::Meadow => "Prati di Brina",
            Self::Forest => "Bosco Antico",
            Self::Rocks => "Alture Spezzate",
            Self::Ash => "Terra Bruciata",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Ground {
    Wild,
    Path,
    Arena,
    /// The grass of the island of the battles, whatever the zone.
    Sky,
}

impl Ground {
    const ALL: [Self; 4] = [Self::Wild, Self::Path, Self::Arena, Self::Sky];
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Prop {
    Oak,
    Birch,
    Pine,
    DeadTree,
    Boulder,
    Crystal,
    Pillar,
    Stump,
    Bush,
    Fern,
    Flowers,
    Grass,
    Mushrooms,
    Pebbles,
    Bones,
}

impl Prop {
    pub const ALL: [Self; 15] = [
        Self::Oak,
        Self::Birch,
        Self::Pine,
        Self::DeadTree,
        Self::Boulder,
        Self::Crystal,
        Self::Pillar,
        Self::Stump,
        Self::Bush,
        Self::Fern,
        Self::Flowers,
        Self::Grass,
        Self::Mushrooms,
        Self::Pebbles,
        Self::Bones,
    ];

    /// Whether characters have to walk around it.
    pub fn blocks(self) -> bool {
        matches!(
            self,
            Self::Oak
                | Self::Birch
                | Self::Pine
                | Self::DeadTree
                | Self::Boulder
                | Self::Crystal
                | Self::Pillar
                | Self::Stump
        )
    }

    /// Whether it can hide a character standing behind it.
    pub fn is_tall(self) -> bool {
        self.blocks() && self != Self::Stump
    }
}

/// Axis along which stairs go down. Those that go down the other way would be
/// hidden behind the high ground they lead to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Slope {
    /// Down to the right of the screen.
    X,
    /// Down to the left of the screen.
    Y,
}

/// Bits 0-1 zone, 2-3 ground, 4-7 prop (0 = none), 8-9 variant, 10 blocked,
/// 11 void, 12-14 height, 15 stairs, or a wall when the tile is also blocked.
/// Stairs keep their slope in the variant.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Tile(u16);

const BLOCKED: u16 = 1 << 10;
const VOID: u16 = 1 << 11;
const HEIGHT: u16 = 0b111 << 12;
const STAIRS: u16 = 1 << 15;

impl Tile {
    /// Nothing at all: neither walkable nor drawn.
    pub const VOID: Self = Self(VOID | BLOCKED);

    pub fn zone(self) -> Zone {
        Zone::ALL[(self.0 & 0b11) as usize]
    }

    pub fn ground(self) -> Ground {
        Ground::ALL[((self.0 >> 2) & 0b11) as usize]
    }

    pub fn prop(self) -> Option<Prop> {
        match (self.0 >> 4) & 0b1111 {
            0 => None,
            index => Some(Prop::ALL[index as usize - 1]),
        }
    }

    /// Value in `0..4` that varies the look of the tile and its prop.
    pub fn variant(self) -> usize {
        ((self.0 >> 8) & 0b11) as usize
    }

    pub fn is_blocked(self) -> bool {
        self.0 & BLOCKED != 0
    }

    pub fn is_void(self) -> bool {
        self.0 & VOID != 0
    }

    pub fn set_zone(&mut self, zone: Zone) {
        self.0 = (self.0 & !0b11) | zone as u16;
    }

    pub fn set_ground(&mut self, ground: Ground) {
        self.0 = (self.0 & !(0b11 << 2)) | ((ground as u16) << 2);
    }

    pub fn set_variant(&mut self, variant: usize) {
        self.0 = (self.0 & !(0b11 << 8)) | (((variant & 0b11) as u16) << 8);
    }

    pub fn set_prop(&mut self, prop: Option<Prop>) {
        self.0 &= !((0b1111 << 4) | BLOCKED);
        if let Some(prop) = prop {
            self.0 |= (prop as u16 + 1) << 4;
            if prop.blocks() {
                self.0 |= BLOCKED;
            }
        }
    }

    /// Blocks the tile without a prop, as under the chest.
    pub fn block(&mut self) {
        self.0 |= BLOCKED;
    }

    /// Masonry that joins the walls of the tiles next to it.
    pub fn is_wall(self) -> bool {
        self.0 & (STAIRS | BLOCKED) == STAIRS | BLOCKED
    }

    pub fn build_wall(&mut self) {
        self.set_height(self.height());
        self.set_prop(None);
        self.0 |= STAIRS | BLOCKED;
    }

    /// Height of the ground, in steps. For stairs, of their lower side.
    pub fn height(self) -> u8 {
        ((self.0 & HEIGHT) >> 12) as u8
    }

    pub fn stairs(self) -> Option<Slope> {
        (self.0 & (STAIRS | BLOCKED) == STAIRS).then(|| {
            if self.variant() == 0 {
                Slope::X
            } else {
                Slope::Y
            }
        })
    }

    /// Whether it is higher than the plain, stairs included.
    pub fn is_uneven(self) -> bool {
        self.height() > 0 || self.stairs().is_some()
    }

    /// Whatever was built on the tile goes away.
    pub fn set_height(&mut self, height: u8) {
        if self.is_wall() {
            self.0 &= !BLOCKED;
        }
        self.0 = (self.0 & !(HEIGHT | STAIRS)) | (u16::from(height & 0b111) << 12);
    }

    /// Turns the tile into a step that goes from `height` to one more.
    pub fn set_stairs(&mut self, slope: Slope, height: u8) {
        self.set_prop(None);
        self.set_height(height);
        self.set_variant(slope as usize);
        self.0 |= STAIRS;
    }
}

/// A group of small enemies that belongs to one place.
#[derive(Clone, Debug, PartialEq)]
pub struct Camp {
    pub position: Vec2,
    pub members: Vec<ActorKind>,
}

/// The dragon's clearing, closed by rocks except for two exits.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Arena {
    pub center: Vec2,
    pub radius: f32,
    pub chest: Vec2,
    pub exits: [Vec2; 2],
}

impl Arena {
    pub fn contains(&self, position: Vec2) -> bool {
        position.distance(self.center) <= self.radius
    }
}

#[derive(Resource, Clone, Debug, PartialEq)]
pub struct Map {
    tiles: Vec<Tile>,
    /// See [`Map::round_edges`].
    bends: Vec<i8>,
    pub start: Vec2,
    pub arena: Arena,
    pub camps: Vec<Camp>,
    /// Where the portals of the dungeons can appear. None in most tests.
    pub portals: Vec<Vec2>,
    /// Around the start. Missing in most tests, where people fight right there.
    pub city: Option<City>,
    /// The territory that guilds fight for. Missing in dungeon tests and most
    /// others, and then there is no siege.
    pub plot: Option<Plot>,
}

impl Map {
    pub(super) fn new(start: Vec2, arena: Arena) -> Self {
        Self {
            tiles: vec![Tile::default(); MAP_SIZE * MAP_SIZE],
            bends: vec![0; MAP_SIZE * MAP_SIZE],
            start,
            arena,
            camps: Vec::new(),
            portals: Vec::new(),
            city: None,
            plot: None,
        }
    }

    /// The open world of [`Map::open`] with a territory east of the start.
    pub fn open_with_plot(start: Vec2, arena: Arena) -> Self {
        let mut map = Self::open(start, arena);
        let plot = Plot {
            center: tile_center(tile_of(start) + IVec2::X * 30),
        };
        territory::clear(&mut map, plot);
        map.plot = Some(plot);
        map
    }

    /// An open world without scenery, enemies or city, for tests. The island and
    /// the dungeons are there.
    pub fn open(start: Vec2, arena: Arena) -> Self {
        let mut map = Self::new(start, arena);
        island::build(&mut map, 0);
        slots::build(&mut map);
        map.round_edges();
        map
    }

    /// The same with the city around the start.
    pub fn open_with_city(start: Vec2, arena: Arena) -> Self {
        let mut map = Self::new(start, arena);
        city::build(&mut map);
        island::build(&mut map, 0);
        slots::build(&mut map);
        map.round_edges();
        map
    }

    /// Whether nobody can be hurt in this place of the open world.
    pub fn is_safe(&self, position: Vec2) -> bool {
        self.city.is_some_and(|city| city.contains(position))
    }

    /// Whether the ground of a tile is the paving of the city.
    pub fn is_paved(&self, at: IVec2) -> bool {
        self.city.is_some_and(|city| city.is_paved(at))
    }

    pub fn tile(&self, at: IVec2) -> Option<Tile> {
        index(at).map(|index| self.tiles[index])
    }

    pub fn tile_mut(&mut self, at: IVec2) -> Option<&mut Tile> {
        index(at).map(|index| &mut self.tiles[index])
    }

    pub fn tile_at(&self, position: Vec2) -> Option<Tile> {
        self.tile(tile_of(position))
    }

    /// Tiles outside the map are never walkable.
    pub fn is_walkable(&self, at: IVec2) -> bool {
        self.tile(at).is_some_and(|tile| !tile.is_blocked())
    }

    pub fn memory(&self) -> usize {
        self.tiles.len() * size_of::<Tile>() + self.bends.len()
    }

    pub(super) fn bend(&self, at: IVec2) -> i8 {
        index(at).map_or(0, |index| self.bends[index])
    }

    pub(super) fn set_bend(&mut self, at: IVec2, bend: i8) {
        if let Some(index) = index(at) {
            self.bends[index] = bend;
        }
    }

    pub(super) fn clear_bends(&mut self) {
        self.bends.fill(0);
    }
}

fn index(at: IVec2) -> Option<usize> {
    let range = 0..MAP_SIZE as i32;
    (range.contains(&at.x) && range.contains(&at.y))
        .then(|| at.y as usize * MAP_SIZE + at.x as usize)
}

/// Tile under a ground position.
pub fn tile_of(position: Vec2) -> IVec2 {
    position.floor().as_ivec2()
}

pub fn tile_center(tile: IVec2) -> Vec2 {
    tile.as_vec2() + 0.5
}

/// Chunk under a ground position.
pub fn chunk_of(position: Vec2) -> IVec2 {
    (position / CHUNK_SIZE as f32).floor().as_ivec2()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tile_fields_do_not_overlap() {
        let mut tile = Tile::default();
        tile.set_zone(Zone::Ash);
        tile.set_ground(Ground::Arena);
        tile.set_variant(3);
        for prop in Prop::ALL {
            tile.set_prop(Some(prop));
            assert_eq!(tile.prop(), Some(prop));
            assert_eq!(tile.is_blocked(), prop.blocks());
            assert_eq!(tile.zone(), Zone::Ash);
            assert_eq!(tile.ground(), Ground::Arena);
            assert_eq!(tile.variant(), 3);
        }
        tile.set_prop(None);
        assert_eq!(tile.prop(), None);
        assert!(!tile.is_blocked());
        for ground in Ground::ALL {
            tile.set_ground(ground);
            assert_eq!(tile.ground(), ground);
            assert!(!tile.is_blocked() && !tile.is_void());
        }
        assert!(Tile::VOID.is_blocked() && Tile::VOID.is_void());
    }

    #[test]
    fn heights_leave_the_rest_of_the_tile_alone() {
        let mut tile = Tile::default();
        tile.set_zone(Zone::Rocks);
        tile.set_prop(Some(Prop::Bones));
        for height in 0..=super::super::heights::HIGHEST {
            tile.set_height(height);
            assert_eq!((tile.height(), tile.stairs()), (height, None));
            assert_eq!((tile.zone(), tile.prop()), (Zone::Rocks, Some(Prop::Bones)));
            assert!(!tile.is_blocked() && !tile.is_void());
        }
        for slope in [Slope::X, Slope::Y] {
            tile.set_stairs(slope, 3);
            assert_eq!((tile.height(), tile.stairs()), (3, Some(slope)));
            assert_eq!((tile.zone(), tile.prop()), (Zone::Rocks, None));
        }
        tile.set_height(0);
        assert!(!tile.is_uneven());
    }

    #[test]
    fn walls_are_not_stairs() {
        let mut tile = Tile::default();
        tile.set_variant(1);
        tile.set_height(2);
        tile.build_wall();
        assert!(tile.is_wall() && tile.is_blocked() && !tile.is_void());
        assert_eq!((tile.stairs(), tile.height()), (None, 2));
        assert_eq!((tile.prop(), tile.variant()), (None, 1));
        tile.set_height(0);
        assert!(!tile.is_wall() && !tile.is_blocked() && !tile.is_uneven());
        tile.block();
        assert!(!tile.is_wall());
    }
}
