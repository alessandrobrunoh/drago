use crate::MarketId;

/// Somebody friendly who lives in the city. For the rules it is only a place on
/// the map: nothing can hit it, or aim at it.
///
/// Each one does a single thing: crafts, brings into the dungeons or opens a
/// market.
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
}

impl NpcDef {
    pub(crate) const PLAIN: Self = Self {
        name: "",
        trade: "",
        is_free: false,
        opens_dungeons: false,
        opens: None,
    };

    pub(crate) const fn check(&self) {
        assert!(!self.name.is_empty(), "the name is empty");
        assert!(!self.trade.is_empty(), "the trade is empty");
        assert!(
            self.opens.is_none() || !(self.is_free || self.opens_dungeons),
            "who `opens` a market does nothing else"
        );
    }

    /// Whether its window is the one of the crafters.
    pub const fn is_crafter(&self) -> bool {
        !self.opens_dungeons && self.opens.is_none()
    }
}
