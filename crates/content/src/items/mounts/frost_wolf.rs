use drago_macros::item;

/// The fastest and the frailest. Small enemies drop it, rarely.
#[item(
    key = "frost_wolf",
    name = "Lupo di brina",
    weight = 20.0,
    slot = Mount,
    mount = steed(1.0, 150.0, 3.0, 150.0),
    spells = [],
)]
pub struct FrostWolf {}
