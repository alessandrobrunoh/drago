//! A piece of equipment as who inspects a person sees it.

use serde::{Deserialize, Serialize};

use super::{
    catalog::{ItemId, Rune},
    inventory::Item,
    rarity::Rarity,
};
use crate::combat::spells::SpellId;

/// Without the exact durability, which is nobody else's business.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct WornPiece {
    pub id: ItemId,
    pub rune: Option<Rune>,
    pub is_rune_broken: bool,
    pub rarity: Rarity,
    pub spells: Vec<SpellId>,
}

impl From<&Item> for WornPiece {
    fn from(item: &Item) -> Self {
        Self {
            id: item.id,
            rune: item.rune,
            is_rune_broken: item.rune_broken,
            rarity: item.rarity,
            spells: item.spells().collect(),
        }
    }
}
