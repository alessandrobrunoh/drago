//! What a repair costs, shown before paying.

use super::{
    durability::{FULL, SPENT},
    inventory::Item,
};
use crate::config::REPAIR_PRICES;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RepairQuote {
    /// For the part that is missing.
    pub price: u64,
    /// Of who repairs.
    pub fee: u64,
    /// Whether the rune is already broken: repairing does not bring it back.
    pub is_rune_broken: bool,
}

impl RepairQuote {
    /// `fee_percent` is written on the card of who repairs. Nothing for what
    /// does not wear out or is already whole.
    pub fn of(item: &Item, fee_percent: u32) -> Option<Self> {
        if !item.has_wear() || item.durability >= FULL {
            return None;
        }
        let tier = item.def().tier?;
        let place = usize::from(tier.saturating_sub(1)).min(REPAIR_PRICES.len() - 1);
        let missing = u64::from(FULL - item.durability.max(SPENT));
        let price = (REPAIR_PRICES[place] * missing).div_ceil(u64::from(FULL - SPENT));
        Some(Self {
            price,
            fee: (price * u64::from(fee_percent)).div_ceil(100),
            is_rune_broken: item.rune_broken,
        })
    }

    pub fn total(&self) -> u64 {
        self.price + self.fee
    }
}
