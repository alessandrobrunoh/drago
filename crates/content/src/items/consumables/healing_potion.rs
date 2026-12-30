use drago_macros::consumable;

#[consumable(
    key = "healing_potion",
    name = "Pozione di Cura",
    slot = Potion,
    weight = 0.5,
    spells = [HealingDraught],
)]
pub struct HealingPotion {}
