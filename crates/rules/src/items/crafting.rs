//! What the crafters of the city do for a player.

use bevy::prelude::*;
use serde::{Deserialize, Serialize};

use super::{
    catalog::{ItemId, NpcId},
    inventory::{Inventory, Item, Signature},
};

/// The player is looking at the window of a crafter. It stays open until the
/// player closes it or walks away.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AtCrafter(pub NpcId);

/// Why a crafter says no.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    /// Nobody can craft it.
    NoRecipe,
    MissingMaterials,
    FullBag,
}

/// The bag after crafting an item. The client uses it too, to know in advance
/// what the server will answer: then the signature does not matter.
pub fn craft(
    inventory: &Inventory,
    item: ItemId,
    crafter: NpcId,
    signature: Option<Signature>,
) -> Result<Inventory, Refusal> {
    if !item.is_craftable() {
        return Err(Refusal::NoRecipe);
    }
    // On a copy, so that it cannot stop halfway.
    let mut after = inventory.clone();
    if !crafter.def().is_free {
        for (material, count) in item.recipe() {
            if !after.take(material, count) {
                return Err(Refusal::MissingMaterials);
            }
        }
    }
    let crafted = Item {
        created_by: signature,
        ..Item::new(item)
    };
    // The materials may have left the only free slot.
    if after.add(crafted) {
        Ok(after)
    } else {
        Err(Refusal::FullBag)
    }
}
