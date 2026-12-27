use super::NpcService;
use crate::{ItemId, MarketId};

/// Somebody friendly who lives in the city. For the rules it is only a place on
/// the map: nothing can hit it, or aim at it.
///
/// Each one does a single thing: crafts, sells at a fixed price, brings into the
/// dungeons, opens a market or looks after runes and wear.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NpcDef {
    pub name: &'static str,
    /// What it does, in a word or two, under its name.
    pub trade: &'static str,
    /// Whether it crafts without asking for materials.
    pub is_free: bool,
    /// Whether it brings into the dungeons, instead of crafting.
    pub opens_dungeons: bool,
    /// The market where it lets people sell and buy, instead of crafting.
    pub opens: Option<MarketId>,
    /// What it sells instead of crafting, each item with its price in Gold. It
    /// never runs out.
    pub sells: &'static [(ItemId, u32)],
    /// What it does with runes and wear, instead of crafting.
    pub service: Option<NpcService>,
}

impl NpcDef {
    pub(crate) const PLAIN: Self = Self {
        name: "",
        trade: "",
        is_free: false,
        opens_dungeons: false,
        opens: None,
        sells: &[],
        service: None,
    };

    pub(crate) const fn check(&self) {
        assert!(!self.name.is_empty(), "the name is empty");
        assert!(!self.trade.is_empty(), "the trade is empty");
        assert!(
            self.opens.is_none() || !(self.is_free || self.opens_dungeons),
            "who `opens` a market does nothing else"
        );
        assert!(
            self.sells.is_empty() || !(self.is_free || self.opens_dungeons || self.opens.is_some()),
            "who `sells` does nothing else"
        );
        assert!(
            self.service.is_none()
                || !(self.is_free
                    || self.opens_dungeons
                    || self.opens.is_some()
                    || !self.sells.is_empty()),
            "who has a `service` does nothing else"
        );
        if let Some(NpcService::Repairs { fee }) = self.service {
            assert!(fee <= 100, "a fee higher than the price");
        }
        let mut index = 0;
        while index < self.sells.len() {
            assert!(self.sells[index].1 > 0, "something on sale for nothing");
            index += 1;
        }
    }

    /// Whether its window is the one of the crafters. Who sells uses it too, with
    /// a price in place of the recipe.
    pub const fn is_crafter(&self) -> bool {
        !self.opens_dungeons && self.opens.is_none() && self.service.is_none()
    }

    /// What it asks for this item, if it sells it.
    pub fn price(&self, item: ItemId) -> Option<u32> {
        self.sells
            .iter()
            .find(|(sold, _)| *sold == item)
            .map(|(_, price)| *price)
    }
}
