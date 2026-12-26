/// Highest percentage that a market can ask.
const MOST_FEE: f32 = 50.0;

/// A list of orders that belongs to a place. Who opens it is somebody of the
/// city: see `opens` in [`NpcDef`](super::NpcDef). Many can open the same one.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MarketDef {
    pub name: &'static str,
    /// Percentage of a sale that the seller pays. Who is asked adds their own,
    /// that depends on where they stand.
    pub fee: f32,
    /// Percentage of its value that an order costs when it has to wait.
    pub order_fee: f32,
}

impl MarketDef {
    pub(crate) const PLAIN: Self = Self {
        name: "",
        fee: 0.0,
        order_fee: 0.0,
    };

    pub(crate) const fn check(&self) {
        assert!(!self.name.is_empty(), "the name is empty");
        assert!(
            self.fee >= 0.0 && self.fee <= MOST_FEE,
            "`fee` is a percentage from 0 to 50"
        );
        assert!(
            self.order_fee >= 0.0 && self.order_fee <= MOST_FEE,
            "`order_fee` is a percentage from 0 to 50"
        );
    }
}
