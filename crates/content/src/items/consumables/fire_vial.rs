use drago_macros::consumable;

#[consumable(
    key = "fire_vial",
    name = "Fiala Incendiaria",
    slot = Potion,
    weight = 0.5,
    spells = [FireFlask],
)]
pub struct FireVial {}
