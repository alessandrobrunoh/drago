use drago_macros::item;

#[item(
    key = "cloth_robe",
    name = "Tunica di stoffa",
    tier = 1,
    slot = Armor,
    health = 80.0,
    mana = 80.0,
    mana_regen = 0.8,
    healing = 0.12,
    physical_defence = 4.0,
    magic_defence = 12.0,
    spells = [Regeneration, Barrier, ProtectionCircle, Chrysalis, RuneLining],
    recipe = [(Wood, 10), (Stone, 2)],
)]
pub struct ClothRobe {}

#[item(
    key = "cloth_robe_2",
    tier = 2,
    like = ClothRobe,
    health = 110.0,
    mana = 120.0,
    mana_regen = 1.2,
    healing = 0.18,
    physical_defence = 6.0,
    magic_defence = 18.0
)]
pub struct ClothRobe2 {}

#[item(
    key = "cloth_robe_3",
    tier = 3,
    like = ClothRobe,
    health = 150.0,
    mana = 170.0,
    mana_regen = 1.7,
    healing = 0.25,
    physical_defence = 9.0,
    magic_defence = 26.0
)]
pub struct ClothRobe3 {}
