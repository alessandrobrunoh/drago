use drago_macros::consumable;

/// Oreste gives it for nothing: whoever could sell it would make Gold out of
/// thin air.
#[consumable(
    key = "fame_elixir",
    name = "Elisir della Fama",
    slot = Potion,
    weight = 0.5,
    gives = Renowned,
    tradable = false,
)]
pub struct FameElixir {}
