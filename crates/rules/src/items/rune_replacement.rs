//! Changing the rune of a weapon, which destroys the old one.

use super::{
    catalog::Rune,
    durability::RUNE_BREAKS,
    inventory::{Inventory, Place},
    service_refusal::ServiceRefusal,
};
use crate::{
    config::RUNE_CHANGE_PRICES,
    gold::{Gold, GoldReason, Ledger},
};

/// Gold asked to change the rune of a weapon of this tier.
pub fn rune_change_price(tier: u8) -> u64 {
    let place = usize::from(tier.saturating_sub(1)).min(RUNE_CHANGE_PRICES.len() - 1);
    RUNE_CHANGE_PRICES[place]
}

/// Takes the Gold and the new rune, and changes the weapon, all at once. When
/// something is missing nothing happens.
pub fn replace_rune(
    inventory: &mut Inventory,
    gold: &mut Gold,
    weapon: Place,
    rune: Place,
    ledger: &mut Ledger,
) -> Result<(), ServiceRefusal> {
    let item = inventory.carried(weapon).ok_or(ServiceRefusal::NoItem)?;
    if !item.id.is_runic() || item.rune.is_none() {
        return Err(ServiceRefusal::WrongWeapon);
    }
    if item.durability < RUNE_BREAKS {
        return Err(ServiceRefusal::TooWorn);
    }
    let offered = inventory
        .carried(rune)
        .and_then(|offered| Rune::from_item(offered.id))
        .ok_or(ServiceRefusal::NoItem)?;
    // Nothing would change, and a command sent twice would be paid twice.
    if item.rune == Some(offered) && !item.rune_broken {
        return Err(ServiceRefusal::SameRune);
    }
    let price = rune_change_price(item.def().tier.unwrap_or(1));
    if gold.0 < price {
        return Err(ServiceRefusal::NoGold);
    }
    if !inventory.set_rune(weapon, rune, true) {
        return Err(ServiceRefusal::NoItem);
    }
    gold.take(price);
    ledger.count(GoldReason::RuneChanges, price);
    Ok(())
}
