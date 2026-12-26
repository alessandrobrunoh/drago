use drago_macros::item;

#[item(
    key = "plate_helmet",
    name = "Elmo di piastre",
    tier = 1,
    slot = Helmet,
    health = 115.0,
    physical_defence = 12.0,
    magic_defence = 8.0,
    threat = 0.1,
    spells = [Taunt, BattleRoar, Headbutt, LoweredVisor, Rally],
    recipe = [(Ore, 8), (Wood, 2)],
)]
pub struct PlateHelmet {}
