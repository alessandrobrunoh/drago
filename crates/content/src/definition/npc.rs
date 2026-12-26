/// Somebody friendly who lives in the city. For the rules it is only a place on
/// the map: nothing can hit it, or aim at it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NpcDef {
    pub name: &'static str,
    /// What it does, in a word or two, under its name.
    pub trade: &'static str,
    /// Whether it crafts without asking for materials.
    pub is_free: bool,
    /// Whether it brings into the dungeons, instead of crafting.
    pub opens_dungeons: bool,
}

impl NpcDef {
    pub(crate) const PLAIN: Self = Self {
        name: "",
        trade: "",
        is_free: false,
        opens_dungeons: false,
    };

    pub(crate) const fn check(&self) {
        assert!(!self.name.is_empty(), "the name is empty");
        assert!(!self.trade.is_empty(), "the trade is empty");
    }
}
