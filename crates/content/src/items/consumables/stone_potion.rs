use drago_macros::consumable;

#[consumable(
    key = "stone_potion",
    name = "Pozione di Pietra",
    slot = Potion,
    weight = 0.5,
    spells = [StoneDraught],
)]
pub struct StonePotion {}
