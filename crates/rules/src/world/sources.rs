//! What can be gathered from a tile. It depends only on what the map already
//! has there, so server and clients agree without sending anything.

use bevy::prelude::*;

use super::{
    grid::{Ground, Map, Prop, Zone},
    random::cell,
};
use crate::items::catalog::{ItemId, Source};

/// Share of the rocks that show a vein of ore.
const VEINS: f32 = 0.25;
/// Share of the trees that are giants.
const GIANTS: f32 = 0.05;

/// What a tree or a rock gives.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Vein {
    pub source: Source,
    /// From 1 to 3.
    pub tier: u8,
}

impl Vein {
    pub fn material(self) -> ItemId {
        ItemId::material(self.source, self.tier).expect("one for each source and tier")
    }
}

impl Zone {
    /// Tier of what is gathered there.
    pub fn tier(self) -> u8 {
        match self {
            Self::Meadow => 1,
            Self::Forest | Self::Rocks => 2,
            Self::Ash => 3,
        }
    }
}

impl Prop {
    pub fn is_tree(self) -> bool {
        matches!(self, Self::Oak | Self::Birch | Self::Pine | Self::DeadTree)
    }
}

/// Whether a rock on this tile has a vein. The same for everybody, for ever.
pub(super) fn has_vein(at: IVec2) -> bool {
    cell(0x81, at.x, at.y) < VEINS
}

/// Whether a tree on this tile is a giant.
pub(super) fn grows_giant(at: IVec2) -> bool {
    cell(0x82, at.x, at.y) < GIANTS
}

impl Map {
    /// What can be gathered from a tile. Only wild ground gives something: not
    /// the arena, the paving of the city or the island of the battles.
    pub fn vein(&self, at: IVec2) -> Option<Vein> {
        let tile = self
            .tile(at)
            .filter(|tile| tile.ground() == Ground::Wild && !tile.is_void())?;
        let source = match tile.prop()? {
            tree if tree.is_tree() => (!grows_giant(at)).then_some(Source::Wood)?,
            Prop::Boulder if has_vein(at) => Source::Ore,
            Prop::Boulder => Source::Stone,
            _ => return None,
        };
        Some(Vein {
            source,
            tier: tile.zone().tier(),
        })
    }

    /// Whether a tree here is so big that nobody can cut it. It takes one tile,
    /// as the others.
    pub fn is_giant(&self, at: IVec2) -> bool {
        self.tile(at).is_some_and(|tile| {
            tile.ground() == Ground::Wild
                && !tile.is_void()
                && tile.prop().is_some_and(Prop::is_tree)
        }) && grows_giant(at)
    }
}
