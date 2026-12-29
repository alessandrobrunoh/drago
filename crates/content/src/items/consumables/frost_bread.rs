use drago_macros::consumable;

#[consumable(
    key = "frost_bread",
    name = "Pane di Brina",
    slot = Food,
    weight = 0.5,
    gives = BreadFed,
)]
pub struct FrostBread {}
