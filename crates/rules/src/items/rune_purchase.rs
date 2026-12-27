//! Buying a rune, the only way to get a new one.

use super::{
    catalog::Rune,
    inventory::{Inventory, Item},
    service_refusal::ServiceRefusal,
};
use crate::{
    config::RUNE_PRICE,
    gold::{Gold, GoldReason, Ledger},
};

/// Puts the rune in the bag and takes its price, or does nothing.
pub fn buy_rune(
    inventory: &mut Inventory,
    gold: &mut Gold,
    rune: Rune,
    ledger: &mut Ledger,
) -> Result<(), ServiceRefusal> {
    if gold.0 < RUNE_PRICE {
        return Err(ServiceRefusal::NoGold);
    }
    if !inventory.add(Item::new(rune.item())) {
        return Err(ServiceRefusal::FullBag);
    }
    gold.take(RUNE_PRICE);
    ledger.count(GoldReason::Runes, RUNE_PRICE);
    Ok(())
}
