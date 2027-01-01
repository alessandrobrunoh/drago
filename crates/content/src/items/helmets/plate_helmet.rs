use drago_macros::item;

#[item(
    key = "plate_helmet",
    name = "Elmo",
    weight = 2.0,
    tier = 1,
    slot = Helmet,
    health = 110.0,
    mana = 30.0,
    mana_regen = 0.4,
    damage = 0.01,
    healing = 0.01,
    physical_defence = 5.0,
    magic_defence = 5.0,
    spells = [VitalShield, Purification, Concentration],
    recipe = [(Ore, 5), (Wood, 2)],
)]
pub struct PlateHelmet {}
