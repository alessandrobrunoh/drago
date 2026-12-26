//! What the markets keep for themselves. The client uses the same numbers to show
//! in advance what the server will do.

use std::ops::Add;

use crate::{
    config::{CITY_RADIUS, MERCHANT_FEE},
    items::catalog::{MarketId, NpcId},
    world::city::City,
};

/// Parts of a whole value.
const WHOLE: u64 = 10_000;

/// A percentage, in hundredths: 3% is 300. With whole numbers the result is the
/// same on every computer.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Rate(pub u32);

impl Rate {
    fn percent(value: f32) -> Self {
        Self((value.max(0.0) * 100.0).round() as u32)
    }

    /// What a market asks for a sale.
    pub fn of_sales(market: MarketId) -> Self {
        Self::percent(market.def().fee)
    }

    /// What a market asks for an order that waits.
    pub fn of_orders(market: MarketId) -> Self {
        Self::percent(market.def().order_fee)
    }

    /// What a merchant adds to the sales: less when it is far from the middle of
    /// the city.
    pub fn of_merchant(city: &City, npc: NpcId) -> Self {
        let distance = city
            .place_of(npc)
            .map_or(0.0, |place| place.distance(city.center));
        Self::percent(MERCHANT_FEE * (1.0 - distance / CITY_RADIUS))
    }

    /// This part of a value, rounded up: many small sales pay as well.
    pub fn of(self, value: u64) -> u64 {
        value.saturating_mul(self.0.into()).div_ceil(WHOLE)
    }

    pub fn percentage(self) -> f32 {
        self.0 as f32 / 100.0
    }
}

impl Add for Rate {
    type Output = Self;

    fn add(self, other: Self) -> Self {
        Self(self.0 + other.0)
    }
}

/// What somebody sold so far and what they paid for it. The fee is always
/// counted on the whole: whoever sells one piece at a time loses to the rounding
/// only once.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Tab {
    pub rate: Rate,
    pub sold: u64,
    pub paid: u64,
}

impl Tab {
    pub fn new(rate: Rate) -> Self {
        Self {
            rate,
            sold: 0,
            paid: 0,
        }
    }

    /// Adds a sale, and returns its fee.
    pub fn charge(&mut self, value: u64) -> u64 {
        self.sold += value;
        let fee = self.rate.of(self.sold).saturating_sub(self.paid).min(value);
        self.paid += fee;
        fee
    }
}
