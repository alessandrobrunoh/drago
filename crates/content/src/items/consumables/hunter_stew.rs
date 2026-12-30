use drago_macros::consumable;

#[consumable(
    key = "hunter_stew",
    name = "Stufato del Cacciatore",
    slot = Food,
    weight = 1.0,
    gives = StewFed,
)]
pub struct HunterStew {}
