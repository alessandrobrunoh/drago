use drago_macros::item;

#[item(
    key = "cloth_robe",
    name = "Tunica di stoffa",
    weight = 3.0,
    tier = 1,
    slot = Armor,
    health = 80.0,
    mana = 80.0,
    mana_regen = 0.8,
    healing = 0.12,
    physical_defence = 4.0,
    magic_defence = 12.0,
    spells = [Barrier, ProtectionCircle, WindWall],
    recipe = [(Wood, 10), (Stone, 2)],
)]
pub struct ClothRobe {}
