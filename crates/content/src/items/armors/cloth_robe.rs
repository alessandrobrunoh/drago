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
