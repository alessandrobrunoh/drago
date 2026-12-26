//! The orders of one market, always in line: who has the best price first, and
//! among those who came first.

use std::collections::BTreeSet;

use bevy::platform::collections::HashMap;
use serde::{Deserialize, Serialize};

use super::fees::Tab;
use crate::{
    config::ORDER_DAYS,
    items::{
        catalog::{ItemId, MarketId},
        inventory::Item,
    },
};

/// Lower numbers came first. A number belongs to one order of all the markets.
#[derive(
    Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize,
)]
pub struct OrderId(pub u64);

/// What the owner of an order wants to do.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Side {
    Sell,
    Buy,
}

impl Side {
    pub const ALL: [Self; 2] = [Self::Sell, Self::Buy];

    /// Name used in the database. It must never change.
    pub const fn key(self) -> &'static str {
        match self {
            Self::Sell => "sell",
            Self::Buy => "buy",
        }
    }

    pub fn from_key(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|side| side.key() == key)
    }

    /// Whether an order of this side at this price suits who asks for `limit`,
    /// or for something better.
    pub(super) fn suits(self, price: u32, limit: u32) -> bool {
        match self {
            Self::Sell => price <= limit,
            Self::Buy => price >= limit,
        }
    }

    /// Lower for the prices that are served first.
    fn rank(self, price: u32) -> u32 {
        match self {
            Self::Sell => price,
            Self::Buy => u32::MAX - price,
        }
    }
}

/// Something that waits for another person.
#[derive(Clone, Debug, PartialEq)]
pub struct MarketOrder {
    pub id: OrderId,
    pub market: MarketId,
    /// Number of the character.
    pub owner: u64,
    pub side: Side,
    pub kind: ItemId,
    /// Of each piece. It never changes.
    pub price: u32,
    /// Pieces still to sell or to buy.
    pub left: u16,
    /// Who sells leaves here the real items.
    pub items: Vec<Item>,
    /// Fees of who sells. The rate is that of the merchant who took the order.
    pub tab: Tab,
    /// In seconds from 1970.
    pub created_at: u64,
}

impl MarketOrder {
    /// Gold of who buys, kept here until something arrives.
    pub fn locked_gold(&self) -> u64 {
        match self.side {
            Side::Sell => 0,
            Side::Buy => u64::from(self.price) * u64::from(self.left),
        }
    }

    pub fn ends_at(&self) -> u64 {
        self.created_at + ORDER_DAYS * 24 * 60 * 60
    }

    fn place(&self) -> (u32, OrderId) {
        (self.side.rank(self.price), self.id)
    }
}

#[derive(Clone, Debug, Default)]
pub struct Book {
    orders: HashMap<OrderId, MarketOrder>,
    lines: HashMap<(ItemId, Side), BTreeSet<(u32, OrderId)>>,
    owners: HashMap<u64, BTreeSet<OrderId>>,
}

impl Book {
    pub fn get(&self, id: OrderId) -> Option<&MarketOrder> {
        self.orders.get(&id)
    }

    /// Only for pieces, items and fees: an order never changes place.
    pub(super) fn get_mut(&mut self, id: OrderId) -> Option<&mut MarketOrder> {
        self.orders.get_mut(&id)
    }

    /// From who is served first.
    pub fn line(&self, kind: ItemId, side: Side) -> impl Iterator<Item = &MarketOrder> {
        let line = self.lines.get(&(kind, side)).into_iter().flatten();
        line.filter_map(|(_, id)| self.get(*id))
    }

    /// Orders of a person, from the oldest.
    pub fn of(&self, person: u64) -> impl Iterator<Item = &MarketOrder> {
        let own = self.owners.get(&person).into_iter().flatten();
        own.filter_map(|id| self.get(*id))
    }

    pub fn iter(&self) -> impl Iterator<Item = &MarketOrder> {
        self.orders.values()
    }

    pub(super) fn insert(&mut self, order: MarketOrder) {
        self.lines
            .entry((order.kind, order.side))
            .or_default()
            .insert(order.place());
        self.owners.entry(order.owner).or_default().insert(order.id);
        self.orders.insert(order.id, order);
    }

    pub(super) fn remove(&mut self, id: OrderId) -> Option<MarketOrder> {
        let order = self.orders.remove(&id)?;
        if let Some(line) = self.lines.get_mut(&(order.kind, order.side)) {
            line.remove(&order.place());
        }
        if let Some(own) = self.owners.get_mut(&order.owner) {
            own.remove(&id);
            if own.is_empty() {
                self.owners.remove(&order.owner);
            }
        }
        Some(order)
    }
}
