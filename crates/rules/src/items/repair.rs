//! Repairing a weapon or a piece of clothing.

use super::{
    inventory::{Inventory, Place},
    repair_quote::RepairQuote,
    service_refusal::ServiceRefusal,
};
use crate::gold::{Gold, GoldReason, Ledger};

/// Brings the item back to 100% for the Gold of its [`RepairQuote`], or does
/// nothing. A broken rune stays broken.
pub fn repair(
    inventory: &mut Inventory,
    gold: &mut Gold,
    place: Place,
    fee_percent: u32,
    ledger: &mut Ledger,
) -> Result<(), ServiceRefusal> {
    let item = inventory.carried(place).ok_or(ServiceRefusal::NoItem)?;
    let quote = RepairQuote::of(&item, fee_percent).ok_or(ServiceRefusal::NotWorn)?;
    if !gold.take(quote.total()) {
        return Err(ServiceRefusal::NoGold);
    }
    inventory.restore(place);
    ledger.count(GoldReason::Repairs, quote.total());
    Ok(())
}
