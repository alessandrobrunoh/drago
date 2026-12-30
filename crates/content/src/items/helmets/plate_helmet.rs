use drago_macros::item;

#[item(
    key = "plate_helmet",
    name = "Elmo di piastre",
    weight = 6.0,
    tier = 1,
    slot = Helmet,
    health = 115.0,
    physical_defence = 12.0,
    magic_defence = 8.0,
    threat = 0.1,
    spells = [LoweredVisor, BattleRoar, Taunt, DauntingAura],
    recipe = [(Ore, 8), (Wood, 2)],
)]
pub struct PlateHelmet {}
