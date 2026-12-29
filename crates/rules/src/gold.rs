//! The money of the game: what each person has, and how much of it exists.

use bevy::prelude::*;
use serde::{Deserialize, Serialize};

use crate::config::START_GOLD;

/// What a person can spend. It is never lost with death.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct Gold(pub u64);

impl Default for Gold {
    fn default() -> Self {
        Self(START_GOLD)
    }
}

impl Gold {
    pub fn add(&mut self, amount: u64) {
        self.0 = self.0.saturating_add(amount);
    }

    /// Spends an amount. When there is not enough it returns false, and nothing
    /// changes.
    pub fn take(&mut self, amount: u64) -> bool {
        let left = self.0.checked_sub(amount);
        if let Some(left) = left {
            self.0 = left;
        }
        left.is_some()
    }
}

/// Why some Gold appeared in the game, or left it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum GoldReason {
    /// Given to a new character. The accounts service writes this one down.
    Start,
    /// Left by the enemies.
    Enemies,
    /// Lost with a sack that nobody emptied.
    Expired,
    /// Kept by a market out of what somebody sold.
    SaleFees,
    /// Paid to a market to put an order.
    OrderFees,
    /// Paid to the stableman, or to anybody else who sells at a fixed price.
    Shops,
    /// Paid for a rune.
    Runes,
    /// Paid to change the rune of a weapon.
    RuneChanges,
    /// Paid to repair an item, fee included.
    Repairs,
    /// Paid for a tab of the vault.
    VaultTabs,
    /// Paid to create a guild.
    Guilds,
}

impl GoldReason {
    pub const ALL: [Self; 11] = [
        Self::Start,
        Self::Enemies,
        Self::Expired,
        Self::SaleFees,
        Self::OrderFees,
        Self::Shops,
        Self::Runes,
        Self::RuneChanges,
        Self::Repairs,
        Self::VaultTabs,
        Self::Guilds,
    ];

    /// Name used in the database. It must never change.
    pub const fn key(self) -> &'static str {
        match self {
            Self::Start => "start",
            Self::Enemies => "enemies",
            Self::Expired => "expired",
            Self::SaleFees => "sale_fees",
            Self::OrderFees => "order_fees",
            Self::Shops => "shops",
            Self::Runes => "runes",
            Self::RuneChanges => "rune_changes",
            Self::Repairs => "repairs",
            Self::VaultTabs => "vault_tabs",
            Self::Guilds => "guilds",
        }
    }

    pub fn from_key(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|reason| reason.key() == key)
    }

    /// Whether this Gold is new. Otherwise it left the game.
    pub const fn is_new(self) -> bool {
        matches!(self, Self::Start | Self::Enemies)
    }
}

/// All the Gold that appeared in the game and that left it. What is new less
/// what is gone is what people, sacks and markets hold.
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Ledger([u64; GoldReason::ALL.len()]);

impl Ledger {
    pub fn count(&mut self, reason: GoldReason, amount: u64) {
        let total = &mut self.0[reason as usize];
        *total = total.saturating_add(amount);
    }

    pub fn total(&self, reason: GoldReason) -> u64 {
        self.0[reason as usize]
    }
}
