use drago_macros::item;

/// Everybody has one from the start.
#[item(
    key = "horse",
    name = "Cavallo",
    weight = 20.0,
    slot = Mount,
    mount = steed(0.7, 300.0, 3.0, 250.0),
    spells = [],
)]
pub struct Horse {}
