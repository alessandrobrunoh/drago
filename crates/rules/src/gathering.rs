//! Wood, stone and ore from the trees and the rocks of the world.
//!
//! `GATHERING_TIME` and `Phase::Gathering` have nothing to do with this: they
//! are about people who wait for a battle.

use bevy::prelude::*;
use serde::{Deserialize, Serialize};

use crate::{
    config::{GATHER_TIMES, PIECES, TOOL_FACTORS},
    items::catalog::ItemId,
    world::sources::Vein,
};

/// The player is taking pieces from a tree or a rock.
#[derive(Component, Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Gathering {
    /// Tile of the tree or of the rock.
    pub at: IVec2,
    /// Tool worn when this piece started. Changing it starts the piece again.
    pub tool: Option<ItemId>,
    pub elapsed: f32,
    /// Seconds for one piece.
    pub time: f32,
}

impl Gathering {
    pub fn new(at: IVec2, vein: Vein, tool: Option<ItemId>) -> Self {
        Self {
            at,
            tool,
            elapsed: 0.0,
            time: piece_time(vein, tool),
        }
    }

    pub fn progress(&self) -> f32 {
        (self.elapsed / self.time).clamp(0.0, 1.0)
    }
}

/// Pieces left in a tree or a rock from which somebody took at least one. The
/// others are only on the map, and are full.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Deposit {
    pub at: IVec2,
    /// Less than [`PIECES`]. Zero when nothing is left.
    pub left: u8,
}

/// Seconds to gather one piece.
pub fn piece_time(vein: Vein, tool: Option<ItemId>) -> f32 {
    GATHER_TIMES[usize::from(vein.tier) - 1] * tool_factor(vein, tool)
}

/// A tool helps only with its own material, whatever the tier.
fn tool_factor(vein: Vein, tool: Option<ItemId>) -> f32 {
    tool.map(ItemId::def)
        .filter(|def| def.gathers == Some(vein.source))
        .and_then(|def| def.tier)
        .map_or(1.0, |tier| TOOL_FACTORS[usize::from(tier) - 1])
}

/// Pieces left on a tile, if there is something to gather.
pub fn pieces_left<'a>(at: IVec2, deposits: impl IntoIterator<Item = &'a Deposit>) -> u8 {
    deposits
        .into_iter()
        .find(|deposit| deposit.at == at)
        .map_or(PIECES, |deposit| deposit.left)
}
