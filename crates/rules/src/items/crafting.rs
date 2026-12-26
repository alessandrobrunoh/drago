//! What the crafters of the city do for a player.

use bevy::prelude::*;
use serde::{Deserialize, Serialize};

use super::{
    catalog::{ItemId, NpcId, Rune},
    inventory::{Inventory, Item, Signature},
    rarity::Rarity,
};
use crate::{
    actors::Position, combat::damage::Dead, config::WALK_AWAY, gold::Gold, world::grid::Map,
};

/// The player is looking at the window of a crafter, or of anybody else in the
/// city. It stays open until the player closes it, walks away or dies.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AtCrafter(pub NpcId);

/// Why a crafter says no.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    /// This crafter cannot make it.
    NoRecipe,
    MissingMaterials,
    NoGold,
    FullBag,
}

/// The bag and the Gold after crafting an item, or buying it from who sells it.
/// The client uses it too, to know in advance what the server will answer: then
/// the signature does not matter.
pub fn craft(
    inventory: &Inventory,
    gold: Gold,
    item: ItemId,
    crafter: NpcId,
    signature: Option<Signature>,
) -> Result<(Inventory, Gold), Refusal> {
    craft_drawn(inventory, gold, item, crafter, signature, Rarity::Normal)
}

/// Like [`craft`], with the rarity that was drawn. It counts only for gear made
/// with materials: what is given or sold is always Normal, or people would ask
/// again until it comes out good.
pub(crate) fn craft_drawn(
    inventory: &Inventory,
    mut gold: Gold,
    item: ItemId,
    crafter: NpcId,
    signature: Option<Signature>,
    drawn: Rarity,
) -> Result<(Inventory, Gold), Refusal> {
    let rune_item = item.is_runic() || Rune::from_item(item).is_some();
    let is_oreste = crafter == NpcId::FreeCrafter;
    if rune_item && is_oreste && !cfg!(debug_assertions) {
        return Err(Refusal::NoRecipe);
    }
    let rune_trial_stock = cfg!(debug_assertions) && is_oreste && rune_item;
    if !item.is_made_by(crafter) && !rune_trial_stock {
        return Err(Refusal::NoRecipe);
    }
    // On a copy, so that it cannot stop halfway.
    let mut after = inventory.clone();
    let price = crafter.def().price(item);
    if let Some(price) = price {
        if !gold.take(price.into()) {
            return Err(Refusal::NoGold);
        }
    } else if !crafter.def().is_free {
        for (material, count) in item.recipe() {
            if !after.take(material, count) {
                return Err(Refusal::MissingMaterials);
            }
        }
    }
    let mut crafted = Item::new(item);
    // Nobody creates an animal, or what is only bought.
    crafted.created_by = signature.filter(|_| item.is_craftable() && price.is_none());
    if price.is_none() && !crafter.def().is_free && crafted.has_rarity() {
        crafted.rarity = drawn;
    }
    // The materials may have left the only free slot.
    if after.add(crafted) {
        Ok((after, gold))
    } else {
        Err(Refusal::FullBag)
    }
}

pub(crate) fn close_when_far(
    mut commands: Commands,
    map: Res<Map>,
    players: Query<(Entity, &Position, &AtCrafter, Has<Dead>)>,
) {
    for (entity, position, crafter, is_dead) in &players {
        let is_near = map
            .city
            .and_then(|city| city.place_of(crafter.0))
            .is_some_and(|place| position.0.distance(place) <= WALK_AWAY);
        if is_dead || !is_near {
            commands.entity(entity).remove::<AtCrafter>();
        }
    }
}
