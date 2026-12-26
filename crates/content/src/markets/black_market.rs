use drago_macros::market;

/// The two fees together are the same as in the other market: with a lower sum
/// everybody would use only this one.
#[market(
    key = "black_market",
    name = "Mercato nero",
    fee = 1.0,
    order_fee = 3.0
)]
pub struct BlackMarket {}
