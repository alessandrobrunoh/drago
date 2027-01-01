use drago_macros::item;

#[item(
    key = "plate_armor",
    name = "Armatura",
    weight = 8.0,
    tier = 1,
    slot = Armor,
    health = 280.0,
    mana = 40.0,
    mana_regen = 0.6,
    damage = 0.02,
    healing = 0.02,
    physical_defence = 9.0,
    magic_defence = 9.0,
    spells = [Bubble],
    recipe = [(Ore, 9), (Wood, 4)],
)]
pub struct PlateArmor {}
